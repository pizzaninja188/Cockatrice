//! Actual-card scenarios for Red Herring (#349), Oracle f0ee45b5-697b-48f8-b1a6-cb3ae75e4a29.
//!
//! Expectations are printed values: a 2/2 with haste (CR 702.10b) that attacks each combat if
//! able (CR 508.1d) and "{2}, Sacrifice this creature: Draw a card." (CR 602.2, 701.21a, 121.1).
//! The 2024-02-02 ruling: a Red Herring that can't attack, such as a tapped one, doesn't.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_core::Zone;

const CARD: &str = "red_herring";

fn combat_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("mountain", &[CARD]),
        deck_with("forest", &[]),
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
    advance_to_declare_attackers(&mut e);
    e
}

fn main1_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("mountain", &[CARD]),
        deck_with("forest", &[]),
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

fn attacking(e: &GameEngine, source: u32) -> bool {
    e.state
        .combat
        .as_ref()
        .is_some_and(|combat| combat.attacking.contains(&source))
}

#[test]
fn issue_349_red_herring_must_attack_the_turn_it_arrives_because_it_has_haste() {
    let mut e = combat_engine(349_000_001);
    let source = move_ready_to_battlefield(&mut e, 0, CARD);
    // It arrived this turn: only haste (CR 702.10b) makes it able to attack.
    e.state
        .objects
        .get_mut(&source)
        .expect("source")
        .summoning_sick = true;
    assert_eq!(e.effective_power(source), Some(2), "printed power");
    assert_eq!(e.effective_toughness(source), Some(2), "printed toughness");
    assert!(
        e.effective_has_keyword(source, Keyword::Haste),
        "Oracle line 1"
    );
    assert!(
        e.effective_combat_restriction(source).must_attack,
        "Oracle line 2"
    );
    assert!(
        e.apply_scenario_command(0, &declare_attackers(vec![]))
            .is_err(),
        "omitting the able must-attack creature is illegal"
    );
    assert!(
        !attacking(&e, source),
        "the rejected declaration leaves no attacker"
    );
    e.apply_scenario_command(0, &declare_attackers(vec![source]))
        .expect("declaring it is legal");
    assert!(attacking(&e, source), "it attacks");
}

#[test]
fn issue_349_a_tapped_red_herring_need_not_attack() {
    let mut e = combat_engine(349_000_002);
    let source = move_ready_to_battlefield(&mut e, 0, CARD);
    e.state.objects.get_mut(&source).expect("source").tapped = true;
    e.apply_scenario_command(0, &declare_attackers(vec![]))
        .expect("the 2024-02-02 ruling: a tapped Red Herring can't attack, so it doesn't");
    assert!(!attacking(&e, source));
}

#[test]
fn issue_349_red_herring_sacrifices_itself_for_exactly_two_to_draw_one() {
    let mut e = main1_engine(349_000_003);
    let source = inject_permanent_on_battlefield(&mut e, 0, CARD);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();

    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    assert!(
        e.apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
            .is_err(),
        "{{1}} cannot pay the printed {{2}}"
    );
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Battlefield,
        "the rejected activation sacrifices nothing"
    );
    assert_eq!(e.state.players[0].mana_pool.unrestricted().colorless, 1);
    assert_eq!(e.state.players[0].hand.len(), hand_before);

    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
        .expect("{2} and the sacrifice pay the cost");
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Graveyard,
        "the sacrifice is paid on activation (CR 602.2b), before resolution"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1, "draws one");
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().colorless,
        0,
        "exactly the printed {{2}} was spent"
    );
}
