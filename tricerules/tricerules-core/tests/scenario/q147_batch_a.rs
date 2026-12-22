//! Actual-card scenarios for the queue-v147 granted-mana Aura family.
//!
//! Karametra's Favor, Multani's Harmony and Utopia Vow all grant the enchanted creature
//! "{T}: Add one mana of any color." The tests use independent printed expectations: the Aura
//! attaches to a creature, the granted ability is a mana ability that resolves without the stack
//! and respects summoning sickness, Karametra's Favor draws on entry, and Utopia Vow forbids
//! attacking and blocking.

use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::{AttachmentRecipient, GameEngine};
use tricerules_proto::ruled::v1::{ruled_command::Cmd, RuledCommand};

fn engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", &[card, "grizzly_bears"]),
        deck_with("forest", &["grizzly_bears"]),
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

fn activate_mana_option(permanent_id: u32, ability_index: u32, option: u32) -> RuledCommand {
    let mut command = activate_ability(permanent_id, ability_index, vec![]);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.mana_option_index = option;
    command
}

fn cast_aura(e: &mut GameEngine, card_id: &str, mana: ManaGift, target: u32) -> u32 {
    ensure_in_hand(e, 0, card_id);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card_id);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error}"));
    resolve_entire_stack_two_player(e);
    battlefield_object_for_card(e, 0, card_id)
}

fn gifted_creature(e: &mut GameEngine, card_id: &str, mana: ManaGift) -> (u32, u32) {
    let creature = relocate_to_battlefield(e, 0, "grizzly_bears", false);
    let aura = cast_aura(e, card_id, mana, creature);
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(creature)),
        "{card_id}: the Aura attaches to the creature"
    );
    (creature, aura)
}

fn gift(card_id: &str) -> ManaGift {
    match card_id {
        "karametras_favor" | "utopia_vow" => ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
        "multanis_harmony" => ManaGift {
            g: 1,
            ..Default::default()
        },
        other => panic!("unknown card {other}"),
    }
}

#[test]
fn q147_granted_mana_canary_simplest_multanis_grants_any_color() {
    let mut e = engine(147_010_001, "multanis_harmony");
    let (creature, _aura) = gifted_creature(&mut e, "multanis_harmony", gift("multanis_harmony"));
    e.apply_scenario_command(0, &activate_mana_option(creature, 1, 1))
        .expect("the enchanted creature activates the granted blue option");
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().blue,
        1,
        "CR 605.1a: the granted ability adds one blue mana"
    );
    assert!(e.state.objects[&creature].tapped, "the {{T}} cost is paid");
    assert!(
        e.state.stack.is_empty(),
        "a mana ability resolves without using the stack"
    );
}

#[test]
fn q147_granted_mana_canary_hardest_karametra_draws_then_grants() {
    let mut e = engine(147_010_002, "karametras_favor");
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let hand_before = e.state.players[0].hand.len();
    let _aura = cast_aura(
        &mut e,
        "karametras_favor",
        gift("karametras_favor"),
        creature,
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the Aura itself left hand; the entry draw replaces it net-neutrally"
    );

    e.apply_scenario_command(0, &activate_mana_option(creature, 1, 4))
        .expect("the enchanted creature activates the granted green option");
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().green,
        1,
        "the fifth option is one green mana"
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn q147_granted_mana_utopia_vow_restricts_combat_and_still_grants() {
    let mut e = engine(147_010_003, "utopia_vow");
    let (creature, _aura) = gifted_creature(&mut e, "utopia_vow", gift("utopia_vow"));
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");

    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    assert!(
        e.apply_scenario_command(0, &declare_attackers(vec![creature]))
            .is_err(),
        "CR 508.1c: the enchanted creature cannot attack"
    );
    e.apply_scenario_command(0, &declare_attackers(vec![other]))
        .expect("an unenchanted creature may attack");
    resolve_entire_stack_two_player(&mut e);
    pass_both_players(&mut e);
    assert!(
        !e.initial_response_batch().legal_by_player[&1]
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == other && pair.blocker_id == creature),
        "CR 509.1b: the enchanted creature cannot block"
    );

    let mut mana = engine(147_010_004, "utopia_vow");
    let (creature, _aura) = gifted_creature(&mut mana, "utopia_vow", gift("utopia_vow"));
    mana.apply_scenario_command(0, &activate_mana_option(creature, 1, 2))
        .expect("the enchanted creature still activates the granted black option");
    assert_eq!(mana.state.players[0].mana_pool.unrestricted().black, 1);
}

#[test]
fn q147_granted_mana_all_cards_share_the_any_color_ability() {
    let cases = [
        ("karametras_favor", 0),
        ("multanis_harmony", 1),
        ("utopia_vow", 4),
    ];
    for (index, (card_id, option)) in cases.into_iter().enumerate() {
        let mut e = engine(147_020_000 + index as u64, card_id);
        let (creature, _aura) = gifted_creature(&mut e, card_id, gift(card_id));
        e.apply_scenario_command(0, &activate_mana_option(creature, 1, option))
            .unwrap_or_else(|error| panic!("{card_id}: {error}"));
        let pool = e.state.players[0].mana_pool.unrestricted();
        assert_eq!(
            (pool.white, pool.blue, pool.black, pool.red, pool.green),
            match option {
                0 => (1, 0, 0, 0, 0),
                1 => (0, 1, 0, 0, 0),
                2 => (0, 0, 1, 0, 0),
                _ => (0, 0, 0, 0, 1),
            },
            "{card_id}: printed any-color option"
        );
        assert!(e.state.objects[&creature].tapped, "{card_id}: {{T}} paid");
        assert!(e.state.stack.is_empty(), "{card_id}: mana ability");
    }
}

#[test]
fn q147_granted_mana_respects_summoning_sickness() {
    let mut e = engine(147_010_005, "multanis_harmony");
    let creature = relocate_to_battlefield(&mut e, 0, "grizzly_bears", false);
    let aura = cast_aura(
        &mut e,
        "multanis_harmony",
        gift("multanis_harmony"),
        creature,
    );
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(creature))
    );
    e.state.objects.get_mut(&creature).unwrap().summoning_sick = true;
    assert!(
        e.apply_scenario_command(0, &activate_mana_option(creature, 1, 1))
            .is_err(),
        "CR 302.6: a summoning-sick creature cannot pay {{T}} for the granted ability"
    );
    assert!(!e.state.objects[&creature].tapped);

    // The same controller and object succeed once the only difference is the sickness flag.
    e.state.objects.get_mut(&creature).unwrap().summoning_sick = false;
    e.apply_scenario_command(0, &activate_mana_option(creature, 1, 1))
        .expect("the same creature activates after summoning sickness ends");
    assert_eq!(e.state.players[0].mana_pool.unrestricted().blue, 1);
    assert!(e.state.objects[&creature].tapped);
}
