//! Actual-card scenarios for the queue-v151 bloodrush cohort.
//!
//! Rubblebelt Maaka, Skinbrand Goblin and Slaughterhorn each print one ability word plus a
//! hand-zone activated ability: pay the printed mana, discard this card, and target one attacking
//! creature for an until-end-of-turn pump. Expectations are printed Oracle values.
//!
//! CR 207.2c (ability words have no rules meaning), 508.1a (an attacking creature), 602.1/602.2
//! (activated abilities), 701.8 (discard as a cost), 611.2a/514.2 (until-end-of-turn duration) and
//! 613.4c (layer-7c pump). No card has a pinned ruling.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{AbilitySourceZone, ActivateAbility, RuledCommand, TargetRef};

struct BloodrushCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    pump_power: i32,
    pump_toughness: i32,
}

const fn gift(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn cases() -> [BloodrushCase; 3] {
    [
        BloodrushCase {
            id: "rubblebelt_maaka",
            mana: gift(0, 0, 0, 1, 0, 0),
            power: 3,
            toughness: 3,
            pump_power: 3,
            pump_toughness: 3,
        },
        BloodrushCase {
            id: "skinbrand_goblin",
            mana: gift(0, 0, 0, 1, 0, 0),
            power: 2,
            toughness: 1,
            pump_power: 2,
            pump_toughness: 1,
        },
        BloodrushCase {
            id: "slaughterhorn",
            mana: gift(0, 0, 0, 0, 1, 0),
            power: 3,
            toughness: 2,
            pump_power: 3,
            pump_toughness: 2,
        },
    ]
}

fn case(id: &str) -> BloodrushCase {
    cases()
        .into_iter()
        .find(|case| case.id == id)
        .unwrap_or_else(|| panic!("{id}: case"))
}

fn engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", &[card, card]),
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

fn hand_ability(e: &GameEngine, source: u32, targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index: 0,
            targets,
            ..Default::default()
        })),
    }
}

fn put_attacker(e: &mut GameEngine, card_id: &str, player: usize) -> u32 {
    let attacker = inject_creature_on_battlefield(e, player, card_id);
    e.state
        .objects
        .get_mut(&attacker)
        .expect("attacker")
        .summoning_sick = false;
    attacker
}

fn attack_and_reach_blockers(e: &mut GameEngine, attacker: u32) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    pass_both_players(e);
    assert_eq!(
        e.state.priority_player_id(),
        0,
        "the active player has priority in the declare blockers step"
    );
}

fn activate_bloodrush(e: &mut GameEngine, case: &BloodrushCase, target: u32) -> u32 {
    ensure_in_hand(e, 0, case.id);
    let source = e.state.players[0].hand[hand_index_for_card(e, 0, case.id)];
    give_mana(e, 0, case.mana);
    let before_hand = e.state.players[0].hand.len();
    e.apply_scenario_command(0, &hand_ability(e, source, target_object(target)))
        .unwrap_or_else(|error| panic!("activate {}: {error:?}", case.id));
    assert_eq!(
        e.state.players[0].hand.len(),
        before_hand - 1,
        "{}: discarding the card is a cost",
        case.id
    );
    resolve_entire_stack_two_player(e);
    assert!(
        e.state.players[0]
            .hand
            .iter()
            .all(|object| { e.state.objects[object].card_id != case.id }),
        "{}: the discarded card is no longer in hand",
        case.id
    );
    assert_eq!(
        e.state.players[0]
            .graveyard
            .iter()
            .filter(|object| e.state.objects[object].card_id == case.id)
            .count(),
        1,
        "{}: exactly one copy reaches the graveyard",
        case.id
    );
    source
}

#[test]
fn q151_bloodrush_canary_simplest_skinbrand_goblin_pumps_only_the_attacker() {
    let case = case("skinbrand_goblin");
    let mut e = engine(151_020_001, case.id);
    let attacker = put_attacker(&mut e, "grizzly_bears", 0);
    let bystander = inject_creature_on_battlefield(&mut e, 0, "savannah_lions");
    attack_and_reach_blockers(&mut e, attacker);
    activate_bloodrush(&mut e, &case, attacker);

    assert_eq!(
        e.effective_power(attacker),
        Some(2 + case.pump_power as u32),
        "+2/+1"
    );
    assert_eq!(
        e.effective_toughness(attacker),
        Some(2 + case.pump_toughness as u32),
        "+2/+1"
    );
    assert_eq!(e.effective_power(bystander), Some(2));
    assert_eq!(e.effective_toughness(bystander), Some(2));
    assert_eq!(e.state.players[0].mana_pool.unrestricted().red, 0);
    assert_eq!(e.state.players[0].mana_pool.unrestricted().colorless, 0);
}

#[test]
fn q151_bloodrush_canary_hardest_slaughterhorn_pays_one_green_and_pumps_three_two() {
    let case = case("slaughterhorn");
    let mut e = engine(151_020_002, case.id);
    let attacker = put_attacker(&mut e, "grizzly_bears", 0);
    attack_and_reach_blockers(&mut e, attacker);
    activate_bloodrush(&mut e, &case, attacker);

    assert_eq!(e.effective_power(attacker), Some(5), "+3/+2");
    assert_eq!(e.effective_toughness(attacker), Some(4), "+3/+2");
    assert_eq!(e.state.players[0].mana_pool.unrestricted().green, 0);
    assert_eq!(e.state.players[0].mana_pool.unrestricted().colorless, 0);
}

#[test]
fn q151_bloodrush_cards_use_their_exact_printed_bodies_and_pumps() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(151_021_000 + index as u64, case.id);
        let source = move_ready_to_battlefield(&mut e, 0, case.id);
        assert_eq!(e.effective_power(source), Some(case.power), "{}", case.id);
        assert_eq!(
            e.effective_toughness(source),
            Some(case.toughness),
            "{}",
            case.id
        );
        let attacker = put_attacker(&mut e, "grizzly_bears", 0);
        attack_and_reach_blockers(&mut e, attacker);
        activate_bloodrush(&mut e, case, attacker);
        assert_eq!(
            e.effective_power(attacker),
            Some(2 + case.pump_power as u32),
            "{}",
            case.id
        );
        assert_eq!(
            e.effective_toughness(attacker),
            Some(2 + case.pump_toughness as u32),
            "{}",
            case.id
        );
    }
}

#[test]
fn q151_bloodrush_rejects_a_nonattacking_creature_and_spends_no_mana() {
    let case = case("rubblebelt_maaka");
    let mut e = engine(151_022_000, case.id);
    let nonattacking = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    ensure_in_hand(&mut e, 0, case.id);
    let source = e.state.players[0].hand[hand_index_for_card(&e, 0, case.id)];
    give_mana(&mut e, 0, case.mana);
    let before = e.state.players[0].mana_pool.unrestricted().red;
    assert!(
        e.apply_scenario_command(0, &hand_ability(&e, source, target_object(nonattacking)))
            .is_err(),
        "a nonattacking creature is not a legal bloodrush target"
    );
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        before,
        "the rejected activation spends no mana"
    );
    assert_eq!(
        e.state.players[0]
            .hand
            .iter()
            .filter(|object| e.state.objects[object].card_id == case.id)
            .count(),
        1,
        "the rejected activation does not discard the card"
    );
}

#[test]
fn q151_bloodrush_fizzles_when_the_attacker_leaves_before_resolution() {
    let case = case("skinbrand_goblin");
    let mut e = engine(151_023_000, case.id);
    let attacker = put_attacker(&mut e, "grizzly_bears", 0);
    attack_and_reach_blockers(&mut e, attacker);
    ensure_in_hand(&mut e, 0, case.id);
    let source = e.state.players[0].hand[hand_index_for_card(&e, 0, case.id)];
    give_mana(&mut e, 0, case.mana);
    e.apply_scenario_command(0, &hand_ability(&e, source, target_object(attacker)))
        .expect("activate bloodrush");
    move_permanent_to_graveyard(&mut e, 0, attacker);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(e.state.players[0].mana_pool.unrestricted().red, 0);
}
