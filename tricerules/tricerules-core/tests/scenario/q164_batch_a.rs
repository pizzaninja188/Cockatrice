//! Actual-card scenarios for the queue-v164 cohorts.
//!
//! * `q164-01-amass-zombie-spells`: Toll of the Invasion, Crush Dissent, Callous Dismissal,
//!   Relentless Advance.
//! * `q164-02-aura-regeneration-cycle`: Thrull Retainer, Stamina, Carapace.
//! * `q164-03-mercenary-search`: Rathi Fiend, Cateran Slaver, Cateran Overlord, Rathi Assassin,
//!   Bog Glider.
//!
//! Every expected value comes from the pinned printed Oracle text or the Comprehensive Rules.
use super::helpers::{first_player_mana, mana_gift, stack_target};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Evasion;
use tricerules_cards::{Color, CounterKind, Keyword};
use tricerules_core::{EngineError, TurnStep, Zone};

fn game(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("swamp", &[]), deck_with("forest", &[])]),
    )
}

fn cast_from_hand(
    engine: &mut GameEngine,
    player: i32,
    card_id: &str,
    gift: ManaGift,
    targets: Vec<TargetRef>,
) {
    inject_card_into_hand(engine, player as usize, card_id);
    give_mana(engine, player, gift);
    let slot = hand_index_for_card(engine, player as usize, card_id);
    engine
        .apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
}

fn resolve_to_choice(
    engine: &mut GameEngine,
    mut batch: RuledEventBatch,
) -> ResolutionChoiceRequired {
    for _ in 0..12 {
        if let Some(choice) = find_resolution_choice(&batch) {
            return choice;
        }
        batch = pass_both_players_with_batch(engine);
    }
    panic!("resolution choice never parked");
}

fn seat_library(engine: &mut GameEngine, player: usize, cards: &[&str]) -> Vec<u32> {
    engine.state.players[player].library.clear();
    cards
        .iter()
        .map(|card| inject_library_card(engine, player, card))
        .collect()
}

fn activate_with_costs(
    engine: &GameEngine,
    source: u32,
    ability_index: u32,
    targets: Vec<TargetRef>,
    costs: Vec<CostSelection>,
) -> RuledCommand {
    let mut command = activate_ability_with_costs(source, ability_index, targets, costs);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.expected_zone_change_generation = engine
        .state
        .zone_change_generation
        .get(&source)
        .copied()
        .unwrap_or(0);
    command
}

fn cast_murder(engine: &mut GameEngine, target: u32) {
    inject_card_into_hand(engine, 0, "murder");
    cast_targeted_instant_and_resolve(
        engine,
        0,
        "murder",
        mana_gift(0, 0, 2, 0, 0, 1),
        target_object(target),
    );
}

fn make_ready(engine: &mut GameEngine, permanent: u32) {
    let object = engine
        .state
        .objects
        .get_mut(&permanent)
        .expect("permanent object");
    object.summoning_sick = false;
}

fn inject_army(engine: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let army = inject_creature_on_battlefield(engine, player, card_id);
    let object = engine.state.objects.get_mut(&army).expect("Army object");
    object.power = None;
    object.toughness = None;
    army
}

// ---------------------------------------------------------------------------
// q164-01-amass-zombie-spells
// ---------------------------------------------------------------------------

#[test]
fn q164_canary_simplest_relentless_advance_amasses_zombies_three() {
    let mut engine = game(164_010_001);
    cast_from_hand(
        &mut engine,
        0,
        "relentless_advance",
        mana_gift(0, 1, 0, 0, 0, 3),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    let armies = battlefield_token_oids(&engine, 0, "zombie_army_b_0_0");
    let [army] = armies.as_slice() else {
        panic!("Amass Zombies 3 must create exactly one Zombie Army token");
    };
    assert_eq!(engine.state.objects[army].owner, 0);
    assert_eq!(engine.state.objects[army].controller, 0);
    assert_eq!(
        engine.state.objects[army].counter_count(CounterKind::PlusOnePlusOne),
        3,
        "Amass Zombies 3 places three +1/+1 counters"
    );
    let characteristics = engine.characteristics(*army).expect("Army characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Army"));
    assert!(characteristics.has_type("Zombie"));
    assert_eq!(characteristics.colors, [Color::Black]);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(3), Some(3)),
        "base 0/0 plus three +1/+1 counters"
    );
    assert!(battlefield_token_oids(&engine, 1, "zombie_army_b_0_0").is_empty());
    assert_eq!(
        count_card_id_in_graveyard(&engine, 0, "relentless_advance"),
        1
    );
    assert!(engine.state.stack.is_empty());

    // Underfunded cast is rejected atomically.
    let mut poor = game(164_010_002);
    let card = inject_card_into_hand(&mut poor, 0, "relentless_advance");
    give_mana(&mut poor, 0, mana_gift(0, 1, 0, 0, 0, 2));
    let before = first_player_mana(&poor);
    let slot = hand_index_for_card(&poor, 0, "relentless_advance");
    let error = poor
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect_err("Relentless Advance needs {3}{U}");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert_eq!(
        first_player_mana(&poor),
        before,
        "rejected cast spends no mana"
    );
    assert_eq!(poor.state.objects[&card].zone, Zone::Hand);
    assert!(poor.state.stack.is_empty());
    assert!(battlefield_token_oids(&poor, 0, "zombie_army_b_0_0").is_empty());
}

#[test]
fn q164_canary_hardest_toll_of_the_invasion_reveals_and_discards_and_amasses() {
    let mut engine = game(164_010_011);
    let cleared = std::mem::take(&mut engine.state.players[1].hand);
    engine.state.players[1].library.extend(cleared);
    let bear = inject_card_into_hand(&mut engine, 1, "grizzly_bears");
    let land = inject_card_into_hand(&mut engine, 1, "forest");
    cast_from_hand(
        &mut engine,
        0,
        "toll_of_the_invasion",
        mana_gift(0, 0, 1, 0, 0, 2),
        target_player(1),
    );
    let batch = pass_both_players_with_batch(&mut engine);
    let choice = resolve_to_choice(&mut engine, batch);
    assert_eq!(choice.deciding_player_id, 0, "the controller chooses");
    assert_eq!(choice.choice_kind(), ChoiceKind::OpponentHand);
    let reveal = choice
        .public_reveal
        .as_ref()
        .expect("Target opponent reveals their hand");
    assert_eq!(reveal.zone_owner_player_id, 1);
    let index = |oid: u32| {
        choice
            .candidate_object_ids
            .iter()
            .position(|candidate| *candidate == oid)
            .expect("the opponent's hand is published")
    };
    assert!(
        choice.candidate_selectable[index(bear)],
        "nonland selectable"
    );
    assert!(
        !choice.candidate_selectable[index(land)],
        "land not selectable"
    );
    assert!(
        engine
            .apply_scenario_command(1, &submit_resolution_choice(vec![bear]))
            .is_err(),
        "the affected opponent may not make the controller's choice"
    );
    assert!(
        engine
            .apply_scenario_command(0, &submit_resolution_choice(vec![land]))
            .is_err(),
        "a land card is not a legal nonland choice"
    );
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![bear]))
        .expect("controller chooses the nonland card");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    assert_eq!(engine.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&land].zone, Zone::Hand);
    let armies = battlefield_token_oids(&engine, 0, "zombie_army_b_0_0");
    let [army] = armies.as_slice() else {
        panic!("Toll of the Invasion amasses Zombies 1");
    };
    assert_eq!(
        engine.state.objects[army].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    let characteristics = engine.characteristics(*army).expect("Army characteristics");
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(1), Some(1))
    );
    assert!(battlefield_token_oids(&engine, 1, "zombie_army_b_0_0").is_empty());

    // "Target opponent" cannot target the controller.
    let mut self_target = game(164_010_012);
    let card = inject_card_into_hand(&mut self_target, 0, "toll_of_the_invasion");
    give_mana(&mut self_target, 0, mana_gift(0, 0, 1, 0, 0, 2));
    let before = first_player_mana(&self_target);
    let slot = hand_index_for_card(&self_target, 0, "toll_of_the_invasion");
    let error = self_target
        .apply_scenario_command(0, &cast_spell(slot, target_player(0)))
        .expect_err("Toll of the Invasion must target an opponent");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert_eq!(first_player_mana(&self_target), before);
    assert_eq!(self_target.state.objects[&card].zone, Zone::Hand);
    assert!(self_target.state.stack.is_empty());
}

#[test]
fn q164_amass_zombie_spells_toll_hand_without_nonland_still_amasses() {
    let mut engine = game(164_011_001);
    let cleared = std::mem::take(&mut engine.state.players[1].hand);
    engine.state.players[1].library.extend(cleared);
    let land = inject_card_into_hand(&mut engine, 1, "forest");
    cast_from_hand(
        &mut engine,
        0,
        "toll_of_the_invasion",
        mana_gift(0, 0, 1, 0, 0, 2),
        target_player(1),
    );
    let batch = pass_both_players_with_batch(&mut engine);
    if let Some(choice) = find_resolution_choice(&batch) {
        assert_eq!(choice.deciding_player_id, 0);
        assert!(
            choice
                .candidate_selectable
                .iter()
                .all(|selectable| !*selectable),
            "only lands are in hand, so no nonland card is selectable"
        );
        engine
            .apply_scenario_command(0, &submit_resolution_choice(vec![]))
            .expect("no nonland card to discard");
    }
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&land].zone,
        Zone::Hand,
        "the land is not discarded"
    );
    let armies = battlefield_token_oids(&engine, 0, "zombie_army_b_0_0");
    let [army] = armies.as_slice() else {
        panic!("the 2019-05-03 ruling: still amass 1 without a nonland card");
    };
    assert_eq!(
        engine.state.objects[army].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0));
    assert!(engine.state.stack.is_empty());

    // Completely empty hand follows the same ruling.
    let mut empty = game(164_011_002);
    let cleared = std::mem::take(&mut empty.state.players[1].hand);
    empty.state.players[1].library.extend(cleared);
    cast_from_hand(
        &mut empty,
        0,
        "toll_of_the_invasion",
        mana_gift(0, 0, 1, 0, 0, 2),
        target_player(1),
    );
    let batch = pass_both_players_with_batch(&mut empty);
    if let Some(choice) = find_resolution_choice(&batch) {
        assert_eq!(choice.deciding_player_id, 0);
        assert!(choice
            .candidate_selectable
            .iter()
            .all(|selectable| !*selectable));
        empty
            .apply_scenario_command(0, &submit_resolution_choice(vec![]))
            .expect("empty hand completes without a discard");
    }
    resolve_entire_stack_two_player(&mut empty);
    assert!(!battlefield_token_oids(&empty, 0, "zombie_army_b_0_0").is_empty());
    assert_eq!(first_player_mana(&empty), (0, 0, 0, 0, 0, 0));
}

#[test]
fn q164_amass_zombie_spells_crush_dissent_counters_or_takes_payment_and_amasses() {
    // Decline the {2} payment: the target spell is countered and Crush Dissent still amasses 2.
    let mut engine = game(164_012_001);
    inject_card_into_hand(&mut engine, 0, "lightning_bolt");
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 1, 0, 0));
    let bolt_slot = hand_index_for_card(&engine, 0, "lightning_bolt");
    engine
        .apply_scenario_command(0, &cast_spell(bolt_slot, target_player(1)))
        .expect("cast Lightning Bolt");
    let bolt = engine.state.stack.last().expect("Bolt on stack").id;
    engine
        .apply_scenario_command(0, &pass())
        .expect("active player passes");
    inject_card_into_hand(&mut engine, 1, "crush_dissent");
    give_mana(&mut engine, 1, mana_gift(0, 1, 0, 0, 0, 3));
    let crush_slot = hand_index_for_card(&engine, 1, "crush_dissent");
    engine
        .apply_scenario_command(1, &cast_spell(crush_slot, stack_target(bolt)))
        .expect("cast Crush Dissent");
    let crush = engine
        .state
        .stack
        .last()
        .expect("Crush Dissent on stack")
        .id;
    engine
        .apply_scenario_command(1, &pass())
        .expect("Crush controller passes");
    let parked = engine
        .apply_scenario_command(0, &pass())
        .expect("target controller passes to resolution");
    let choice = find_resolution_choice(&parked).expect("payment choice");
    assert_eq!(
        choice.deciding_player_id, 0,
        "target spell's controller pays"
    );
    assert_eq!(choice.choice_kind(), ChoiceKind::ManaPayment);
    assert_eq!(choice.generic_mana_cost, 2);
    submit_mana_resolution_decision(&mut engine, 0, ResolutionChoiceDecision::Decline)
        .expect("decline the payment");
    assert_eq!(engine.state.objects[&bolt].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&crush].zone, Zone::Graveyard);
    assert!(engine.state.stack.is_empty());
    let armies = battlefield_token_oids(&engine, 1, "zombie_army_b_0_0");
    let [army] = armies.as_slice() else {
        panic!("Crush Dissent amasses Zombies 2 for its controller");
    };
    assert_eq!(
        engine.state.objects[army].counter_count(CounterKind::PlusOnePlusOne),
        2
    );
    let characteristics = engine.characteristics(*army).expect("Army characteristics");
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(2), Some(2))
    );
    assert!(battlefield_token_oids(&engine, 0, "zombie_army_b_0_0").is_empty());
    assert_eq!(engine.state.players[1].life, 20);

    // Pay {2}: the targeted spell resolves and Crush Dissent still amasses 2.
    let mut paid = game(164_012_002);
    inject_card_into_hand(&mut paid, 0, "lightning_bolt");
    give_mana(&mut paid, 0, mana_gift(0, 0, 0, 1, 0, 0));
    let bolt_slot = hand_index_for_card(&paid, 0, "lightning_bolt");
    paid.apply_scenario_command(0, &cast_spell(bolt_slot, target_player(1)))
        .expect("cast Lightning Bolt");
    let bolt = paid.state.stack.last().expect("Bolt on stack").id;
    paid.apply_scenario_command(0, &pass())
        .expect("active player passes");
    inject_card_into_hand(&mut paid, 1, "crush_dissent");
    give_mana(&mut paid, 1, mana_gift(0, 1, 0, 0, 0, 3));
    let crush_slot = hand_index_for_card(&paid, 1, "crush_dissent");
    paid.apply_scenario_command(1, &cast_spell(crush_slot, stack_target(bolt)))
        .expect("cast Crush Dissent");
    paid.apply_scenario_command(1, &pass())
        .expect("Crush controller passes");
    let parked = paid
        .apply_scenario_command(0, &pass())
        .expect("target controller passes to resolution");
    let choice = find_resolution_choice(&parked).expect("payment choice");
    assert_eq!(choice.generic_mana_cost, 2);
    give_mana(&mut paid, 0, mana_gift(0, 0, 0, 0, 0, 2));
    submit_mana_resolution_decision(&mut paid, 0, ResolutionChoiceDecision::PayMana)
        .expect("pay {2}");
    assert_eq!(
        first_player_mana(&paid),
        (0, 0, 0, 0, 0, 0),
        "the {{2}} payment is deducted from the target spell's controller"
    );
    let armies = battlefield_token_oids(&paid, 1, "zombie_army_b_0_0");
    assert_eq!(
        armies.len(),
        1,
        "the 2019-05-03 ruling: still amass 2 after paying {{2}}"
    );
    assert_eq!(
        paid.state.objects[&armies[0]].counter_count(CounterKind::PlusOnePlusOne),
        2
    );
    resolve_entire_stack_two_player(&mut paid);
    assert_eq!(paid.state.objects[&bolt].zone, Zone::Graveyard);
    assert_eq!(paid.state.players[1].life, 17, "the Bolt resolves for 3");
    assert!(paid.state.stack.is_empty());

    // Existing non-Zombie Army receives both counters and gains Zombie without a new token.
    let mut existing = game(164_012_003);
    let goblin_army = inject_creature_on_battlefield(&mut existing, 1, "goblin_army_b_0_0");
    existing
        .state
        .objects
        .get_mut(&goblin_army)
        .expect("Goblin Army")
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    inject_card_into_hand(&mut existing, 0, "lightning_bolt");
    give_mana(&mut existing, 0, mana_gift(0, 0, 0, 1, 0, 0));
    let bolt_slot = hand_index_for_card(&existing, 0, "lightning_bolt");
    existing
        .apply_scenario_command(0, &cast_spell(bolt_slot, target_player(1)))
        .expect("cast Lightning Bolt");
    let bolt = existing.state.stack.last().expect("Bolt on stack").id;
    existing
        .apply_scenario_command(0, &pass())
        .expect("active player passes");
    inject_card_into_hand(&mut existing, 1, "crush_dissent");
    give_mana(&mut existing, 1, mana_gift(0, 1, 0, 0, 0, 3));
    let crush_slot = hand_index_for_card(&existing, 1, "crush_dissent");
    existing
        .apply_scenario_command(1, &cast_spell(crush_slot, stack_target(bolt)))
        .expect("cast Crush Dissent");
    existing
        .apply_scenario_command(1, &pass())
        .expect("Crush controller passes");
    let parked = existing
        .apply_scenario_command(0, &pass())
        .expect("target controller passes");
    assert!(find_resolution_choice(&parked).is_some());
    submit_mana_resolution_decision(&mut existing, 0, ResolutionChoiceDecision::Decline)
        .expect("decline the payment");
    assert!(battlefield_token_oids(&existing, 1, "zombie_army_b_0_0").is_empty());
    assert_eq!(
        existing.state.objects[&goblin_army].counter_count(CounterKind::PlusOnePlusOne),
        3,
        "the existing Army gains two more +1/+1 counters"
    );
    assert!(existing
        .characteristics(goblin_army)
        .expect("Goblin Army characteristics")
        .has_type("Zombie"));

    // A stale sole target makes Crush Dissent fail to resolve, so no Zombies are amassed.
    let mut stale = game(164_012_004);
    inject_card_into_hand(&mut stale, 0, "lightning_bolt");
    give_mana(&mut stale, 0, mana_gift(0, 0, 0, 1, 0, 0));
    let bolt_slot = hand_index_for_card(&stale, 0, "lightning_bolt");
    stale
        .apply_scenario_command(0, &cast_spell(bolt_slot, target_player(1)))
        .expect("cast Lightning Bolt");
    let bolt = stale.state.stack.last().expect("Bolt on stack").id;
    stale
        .apply_scenario_command(0, &pass())
        .expect("active player passes");
    inject_card_into_hand(&mut stale, 1, "crush_dissent");
    give_mana(&mut stale, 1, mana_gift(0, 1, 0, 0, 0, 3));
    let crush_slot = hand_index_for_card(&stale, 1, "crush_dissent");
    stale
        .apply_scenario_command(1, &cast_spell(crush_slot, stack_target(bolt)))
        .expect("cast Crush Dissent");
    stale.state.stack.retain(|item| item.id != bolt);
    stale.state.players[0].graveyard.push(bolt);
    stale.state.objects.get_mut(&bolt).expect("object").zone = Zone::Graveyard;
    *stale.state.zone_change_generation.entry(bolt).or_default() += 1;
    stale
        .apply_scenario_command(1, &pass())
        .expect("Crush controller passes");
    let parked = stale
        .apply_scenario_command(0, &pass())
        .expect("target controller passes");
    assert!(
        find_resolution_choice(&parked).is_none(),
        "a stale sole target offers no payment"
    );
    assert!(
        battlefield_token_oids(&stale, 1, "zombie_army_b_0_0").is_empty(),
        "the 2023-06-16 ruling: won't resolve, won't amass Zombies"
    );
    assert!(stale.state.stack.is_empty());

    // Crush Dissent targets spells, not battlefield permanents.
    let mut wrong_target = game(164_012_005);
    let bear = inject_creature_on_battlefield(&mut wrong_target, 1, "grizzly_bears");
    let card = inject_card_into_hand(&mut wrong_target, 0, "crush_dissent");
    give_mana(&mut wrong_target, 0, mana_gift(0, 1, 0, 0, 0, 3));
    let before = first_player_mana(&wrong_target);
    let slot = hand_index_for_card(&wrong_target, 0, "crush_dissent");
    let error = wrong_target
        .apply_scenario_command(0, &cast_spell(slot, target_object(bear)))
        .expect_err("Crush Dissent cannot target a permanent");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert_eq!(first_player_mana(&wrong_target), before);
    assert_eq!(wrong_target.state.objects[&card].zone, Zone::Hand);
    assert!(wrong_target.state.stack.is_empty());
}

#[test]
fn q164_amass_zombie_spells_callous_dismissal_bounces_nonland_and_amasses() {
    let mut engine = game(164_013_001);
    let bear = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    cast_from_hand(
        &mut engine,
        0,
        "callous_dismissal",
        mana_gift(0, 1, 0, 0, 0, 1),
        target_object(bear),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    assert_eq!(engine.state.objects[&bear].zone, Zone::Hand);
    assert!(engine.state.players[1].hand.contains(&bear));
    assert!(!engine.state.players[1].battlefield.contains(&bear));
    let armies = battlefield_token_oids(&engine, 0, "zombie_army_b_0_0");
    let [army] = armies.as_slice() else {
        panic!("Callous Dismissal amasses Zombies 1 after bouncing");
    };
    assert_eq!(
        engine.state.objects[army].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        count_card_id_in_graveyard(&engine, 0, "callous_dismissal"),
        1
    );
    assert!(engine.state.stack.is_empty());

    // Lands are not legal targets.
    let mut land_target = game(164_013_002);
    let land = inject_permanent_on_battlefield(&mut land_target, 1, "forest");
    let card = inject_card_into_hand(&mut land_target, 0, "callous_dismissal");
    give_mana(&mut land_target, 0, mana_gift(0, 1, 0, 0, 0, 1));
    let before = first_player_mana(&land_target);
    let slot = hand_index_for_card(&land_target, 0, "callous_dismissal");
    let error = land_target
        .apply_scenario_command(0, &cast_spell(slot, target_object(land)))
        .expect_err("Callous Dismissal cannot target a land");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert_eq!(first_player_mana(&land_target), before);
    assert_eq!(land_target.state.objects[&card].zone, Zone::Hand);
    assert!(land_target.state.stack.is_empty());
    assert!(battlefield_token_oids(&land_target, 0, "zombie_army_b_0_0").is_empty());

    // A stale sole target fizzles the entire spell, including Amass.
    let mut stale = game(164_013_003);
    let bear = inject_creature_on_battlefield(&mut stale, 1, "grizzly_bears");
    cast_from_hand(
        &mut stale,
        0,
        "callous_dismissal",
        mana_gift(0, 1, 0, 0, 0, 1),
        target_object(bear),
    );
    move_permanent_to_graveyard(&mut stale, 1, bear);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(
        count_card_id_in_graveyard(&stale, 0, "callous_dismissal"),
        1
    );
    assert!(
        battlefield_token_oids(&stale, 0, "zombie_army_b_0_0").is_empty(),
        "the 2023-06-16 ruling: won't resolve, won't amass Zombies"
    );
    assert!(stale.state.stack.is_empty());
}

#[test]
fn q164_amass_zombie_spells_existing_multiple_and_opponent_armies() {
    let mut engine = game(164_014_001);
    let goblin = inject_army(&mut engine, 0, "goblin_army_b_0_0");
    let zombie = inject_army(&mut engine, 0, "zombie_army_b_0_0");
    let opposing = inject_army(&mut engine, 1, "zombie_army_b_0_0");
    for army in [goblin, zombie, opposing] {
        engine
            .state
            .objects
            .get_mut(&army)
            .expect("Army")
            .set_counter(CounterKind::PlusOnePlusOne, 1);
    }
    cast_from_hand(
        &mut engine,
        0,
        "relentless_advance",
        mana_gift(0, 1, 0, 0, 0, 3),
        vec![],
    );
    for _ in 0..8 {
        if engine.state.pending_resolution.is_some() {
            break;
        }
        pass_both_players(&mut engine);
    }
    let pending = engine
        .state
        .pending_resolution
        .as_ref()
        .expect("multiple Armies require a choice");
    assert_eq!(pending.deciding_player, 0);
    assert_eq!(
        pending.presentation.choice_kind,
        ChoiceKind::PermanentObjects
    );
    assert_eq!(pending.presentation.candidates, vec![goblin, zombie]);
    *engine
        .state
        .zone_change_generation
        .entry(zombie)
        .or_insert(0) += 1;
    assert!(
        engine
            .apply_scenario_command(0, &submit_resolution_choice(vec![zombie]))
            .is_err(),
        "a stale Army choice is rejected"
    );
    assert!(engine.state.pending_resolution.is_some());
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![goblin]))
        .expect("choose the Goblin Army");
    resolve_entire_stack_two_player(&mut engine);
    assert!(battlefield_token_oids(&engine, 0, "zombie_army_b_0_0").contains(&zombie));
    assert_eq!(
        engine.state.objects[&goblin].counter_count(CounterKind::PlusOnePlusOne),
        4,
        "the chosen non-Zombie Army gains three counters"
    );
    assert_eq!(
        engine.state.objects[&zombie].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "the unchosen Army is untouched"
    );
    assert_eq!(
        engine.state.objects[&opposing].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "an opponent's Army is never chosen or modified"
    );
    let chosen = engine.characteristics(goblin).expect("chosen Army");
    assert!(chosen.has_type("Zombie"));
    assert_eq!((chosen.power, chosen.toughness), (Some(4), Some(4)));
    assert_eq!(
        battlefield_token_oids(&engine, 0, "zombie_army_b_0_0").len(),
        1
    );
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0));
}

// ---------------------------------------------------------------------------
// q164-02-aura-regeneration-cycle
// ---------------------------------------------------------------------------

#[test]
fn q164_canary_simplest_carapace_pumps_and_sacrifices_for_regeneration() {
    let mut engine = game(164_020_001);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    cast_from_hand(
        &mut engine,
        0,
        "carapace",
        mana_gift(0, 0, 0, 0, 1, 0),
        target_object(bears),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    let aura = battlefield_object_for_card(&engine, 0, "carapace");
    assert_eq!(
        engine.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );
    assert_eq!(
        (
            engine.effective_power(bears),
            engine.effective_toughness(bears)
        ),
        (Some(2), Some(4)),
        "Enchanted creature gets +0/+2"
    );
    apply_ability(&mut engine, 0, aura, 0, vec![]).expect("sacrifice this Aura");
    assert_eq!(
        engine.state.objects[&aura].zone,
        Zone::Graveyard,
        "the Aura is sacrificed as an activation cost"
    );
    assert_eq!(engine.state.stack.len(), 1, "the ability uses the stack");
    assert_eq!(
        (
            engine.effective_power(bears),
            engine.effective_toughness(bears)
        ),
        (Some(2), Some(2)),
        "the +0/+2 bonus ends as soon as the Aura leaves"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&bears].regeneration_shields, 1);
    assert_eq!(
        zone_view_rules_annotation_labels(&mut engine, 0, bears),
        vec!["Regeneration shield"]
    );
    assert_eq!(count_card_id_in_graveyard(&engine, 0, "carapace"), 1);

    cast_murder(&mut engine, bears);
    assert_eq!(
        engine.state.objects[&bears].zone,
        Zone::Battlefield,
        "the shield replaces the next destruction"
    );
    assert!(engine.state.objects[&bears].tapped);
    assert_eq!(engine.state.objects[&bears].regeneration_shields, 0);
    cast_murder(&mut engine, bears);
    assert_eq!(
        engine.state.objects[&bears].zone,
        Zone::Graveyard,
        "only one destruction is replaced"
    );
    assert!(engine.state.stack.is_empty());

    // Pinned 2004-10-04 ruling: the Aura leaves when the cost is paid, the creature loses the
    // toughness bonus before the shield resolves, and lethal damage can destroy it in between.
    let mut lethal = game(164_020_002);
    let bears = inject_creature_on_battlefield(&mut lethal, 0, "grizzly_bears");
    cast_from_hand(
        &mut lethal,
        0,
        "carapace",
        mana_gift(0, 0, 0, 0, 1, 0),
        target_object(bears),
    );
    resolve_entire_stack_two_player(&mut lethal);
    let aura = battlefield_object_for_card(&lethal, 0, "carapace");
    lethal.state.objects.get_mut(&bears).expect("bears").damage = 3;
    apply_ability(&mut lethal, 0, aura, 0, vec![]).expect("sacrifice Carapace");
    assert_eq!(
        (
            lethal.effective_power(bears),
            lethal.effective_toughness(bears)
        ),
        (Some(2), Some(2)),
        "the +0/+2 bonus is gone before the regeneration ability resolves"
    );
    resolve_entire_stack_two_player(&mut lethal);
    assert_eq!(
        lethal.state.objects[&bears].zone,
        Zone::Graveyard,
        "a 2/2 with 3 damage is destroyed before the shield is created"
    );
    assert!(lethal.state.stack.is_empty());
}

#[test]
fn q164_canary_hardest_thrull_retainer_leaves_before_shield_resolves() {
    let mut engine = game(164_021_001);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    cast_from_hand(
        &mut engine,
        0,
        "thrull_retainer",
        mana_gift(0, 0, 1, 0, 0, 0),
        target_object(bears),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    let aura = battlefield_object_for_card(&engine, 0, "thrull_retainer");
    assert_eq!(
        engine.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );
    assert_eq!(
        (
            engine.effective_power(bears),
            engine.effective_toughness(bears)
        ),
        (Some(3), Some(3)),
        "Enchanted creature gets +1/+1"
    );

    // 2004-10-04 ruling: the Aura leaves when the cost is paid, the creature loses the bonus
    // before the shield is created, and lethal damage can destroy it in between.
    engine.state.objects.get_mut(&bears).expect("bears").damage = 2;
    apply_ability(&mut engine, 0, aura, 0, vec![]).expect("sacrifice Thrull Retainer");
    assert_eq!(engine.state.objects[&aura].zone, Zone::Graveyard);
    assert_eq!(engine.state.stack.len(), 1);
    assert_eq!(
        (
            engine.effective_power(bears),
            engine.effective_toughness(bears)
        ),
        (Some(2), Some(2)),
        "the +1/+1 bonus is gone before the regeneration ability resolves"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&bears].zone,
        Zone::Graveyard,
        "a 2/2 with 2 damage is destroyed before the shield is created"
    );
    assert!(engine.state.stack.is_empty());

    // Normal resolution order still shields the enchanted creature after the Aura is gone.
    let mut normal = game(164_021_002);
    let bears = inject_creature_on_battlefield(&mut normal, 0, "grizzly_bears");
    cast_from_hand(
        &mut normal,
        0,
        "thrull_retainer",
        mana_gift(0, 0, 1, 0, 0, 0),
        target_object(bears),
    );
    resolve_entire_stack_two_player(&mut normal);
    let aura = battlefield_object_for_card(&normal, 0, "thrull_retainer");
    apply_ability(&mut normal, 0, aura, 0, vec![]).expect("sacrifice Thrull Retainer");
    assert_eq!(normal.state.objects[&aura].zone, Zone::Graveyard);
    assert_eq!(
        (
            normal.effective_power(bears),
            normal.effective_toughness(bears)
        ),
        (Some(2), Some(2))
    );
    resolve_entire_stack_two_player(&mut normal);
    assert_eq!(normal.state.objects[&bears].regeneration_shields, 1);
    cast_murder(&mut normal, bears);
    assert_eq!(normal.state.objects[&bears].zone, Zone::Battlefield);
    assert!(normal.state.objects[&bears].tapped);
    assert_eq!(normal.state.objects[&bears].regeneration_shields, 0);
    cast_murder(&mut normal, bears);
    assert_eq!(normal.state.objects[&bears].zone, Zone::Graveyard);
}

#[test]
fn q164_aura_regeneration_cycle_modifiers_vigilance_and_shield_expiry() {
    let cases = [
        (
            "thrull_retainer",
            mana_gift(0, 0, 1, 0, 0, 0),
            (3, 3),
            false,
        ),
        ("stamina", mana_gift(0, 0, 0, 0, 1, 2), (2, 2), true),
        ("carapace", mana_gift(0, 0, 0, 0, 1, 0), (2, 4), false),
    ];
    for (index, (id, gift, expected_pt, vigilance)) in cases.into_iter().enumerate() {
        let mut engine = game(164_022_000 + index as u64);
        let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        cast_from_hand(&mut engine, 0, id, gift, target_object(bears));
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            first_player_mana(&engine),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact printed cast cost"
        );
        let aura = battlefield_object_for_card(&engine, 0, id);
        assert_eq!(
            engine.state.objects[&aura].attached_to,
            Some(AttachmentRecipient::Object(bears)),
            "{id}"
        );
        assert_eq!(
            (
                engine.effective_power(bears),
                engine.effective_toughness(bears)
            ),
            (Some(expected_pt.0), Some(expected_pt.1)),
            "{id}: printed attached modifier"
        );
        assert_eq!(
            engine.effective_has_keyword(bears, Keyword::Vigilance),
            vigilance,
            "{id}: printed vigilance presence"
        );
        apply_ability(&mut engine, 0, aura, 0, vec![])
            .unwrap_or_else(|error| panic!("{id}: sacrifice Aura: {error:?}"));
        assert_eq!(
            engine.state.objects[&aura].zone,
            Zone::Graveyard,
            "{id}: the Aura is sacrificed as a cost"
        );
        assert_eq!(
            (
                engine.effective_power(bears),
                engine.effective_toughness(bears)
            ),
            (Some(2), Some(2)),
            "{id}: the modifier ends when the Aura leaves"
        );
        assert!(
            !engine.effective_has_keyword(bears, Keyword::Vigilance),
            "{id}: granted vigilance ends with the Aura"
        );
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(engine.state.objects[&bears].regeneration_shields, 1, "{id}");
        end_active_turn(&mut engine, 0);
        assert_eq!(
            engine.state.objects[&bears].regeneration_shields, 0,
            "{id}: the shield expires at cleanup"
        );
        assert_eq!(engine.state.objects[&bears].zone, Zone::Battlefield, "{id}");
    }
}

#[test]
fn q164_aura_regeneration_cycle_reject_land_and_stale_targets() {
    let cases = [
        ("thrull_retainer", mana_gift(0, 0, 1, 0, 0, 0)),
        ("stamina", mana_gift(0, 0, 0, 0, 1, 2)),
        ("carapace", mana_gift(0, 0, 0, 0, 1, 0)),
    ];
    for (index, (id, gift)) in cases.into_iter().enumerate() {
        // Enchant creature cannot target a land.
        let mut land_target = game(164_023_000 + index as u64);
        let land = inject_permanent_on_battlefield(&mut land_target, 0, "forest");
        let card = inject_card_into_hand(&mut land_target, 0, id);
        give_mana(&mut land_target, 0, gift);
        let before = first_player_mana(&land_target);
        let slot = hand_index_for_card(&land_target, 0, id);
        let error = land_target
            .apply_scenario_command(0, &cast_spell(slot, target_object(land)))
            .expect_err("Enchant creature cannot target a land");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert_eq!(
            first_player_mana(&land_target),
            before,
            "{id}: rejected cast spends no mana"
        );
        assert_eq!(land_target.state.objects[&card].zone, Zone::Hand, "{id}");
        assert!(land_target.state.stack.is_empty(), "{id}");
        assert!(
            land_target.state.players[0]
                .battlefield
                .iter()
                .all(|oid| land_target.state.objects[oid].card_id != id),
            "{id}: no Aura entered"
        );

        // A stale creature target fizzles the Aura spell without attaching or granting anything.
        let mut stale = game(164_023_100 + index as u64);
        let bears = inject_creature_on_battlefield(&mut stale, 0, "grizzly_bears");
        cast_from_hand(&mut stale, 0, id, gift, target_object(bears));
        assert_eq!(stale.state.stack.len(), 1, "{id}");
        move_permanent_to_graveyard(&mut stale, 0, bears);
        resolve_entire_stack_two_player(&mut stale);
        assert_eq!(
            count_card_id_in_graveyard(&stale, 0, id),
            1,
            "{id}: the fizzled Aura spell goes to the graveyard"
        );
        assert!(
            stale.state.players[0]
                .battlefield
                .iter()
                .all(|oid| stale.state.objects[oid].card_id != id),
            "{id}: no Aura entered the battlefield"
        );
        assert!(stale.state.stack.is_empty(), "{id}");
        assert!(stale.state.pending_resolution.is_none(), "{id}");
    }
}

// ---------------------------------------------------------------------------
// q164-03-mercenary-search
// ---------------------------------------------------------------------------

fn search_candidates(
    engine: &mut GameEngine,
    source: u32,
    ability_index: u32,
    gift: ManaGift,
) -> Vec<u32> {
    give_mana(engine, 0, gift);
    apply_ability(engine, 0, source, ability_index, vec![])
        .unwrap_or_else(|error| panic!("activate search ability: {error:?}"));
    assert!(
        engine.state.objects[&source].tapped,
        "{{T}} is part of the activation cost"
    );
    let batch = pass_both_players_with_batch(engine);
    let choice = find_resolution_choice(&batch).expect("library search choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibrarySearch);
    assert_eq!(choice.deciding_player_id, 0);
    assert!(
        choice.public_reveal.is_none(),
        "the library search is private"
    );
    choice.candidate_object_ids
}

#[test]
fn q164_canary_simplest_cateran_slaver_swampwalks_and_searches() {
    let mut engine = game(164_030_001);
    cast_from_hand(
        &mut engine,
        0,
        "cateran_slaver",
        mana_gift(0, 0, 2, 0, 0, 4),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    let slaver = battlefield_object_for_card(&engine, 0, "cateran_slaver");
    assert_eq!(
        (
            engine.effective_power(slaver),
            engine.effective_toughness(slaver)
        ),
        (Some(5), Some(5)),
        "printed 5/5 body"
    );
    assert!(engine
        .characteristics(slaver)
        .expect("Slaver characteristics")
        .evasions
        .contains(&Evasion::Landwalk {
            land_subtype: "Swamp".into()
        }));
    make_ready(&mut engine, slaver);
    let [at_cap, below_cap, non_mercenary, above_cap] = seat_library(
        &mut engine,
        0,
        &[
            "primeval_shambler",
            "bog_smugglers",
            "grizzly_bears",
            "cateran_slaver",
        ],
    )[..] else {
        unreachable!()
    };
    let candidates = search_candidates(&mut engine, slaver, 0, mana_gift(0, 0, 0, 0, 0, 5));
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact {{5}} activation cost"
    );
    let mut sorted = candidates.clone();
    sorted.sort_unstable();
    let mut expected = vec![at_cap, below_cap];
    expected.sort_unstable();
    assert_eq!(
        sorted, expected,
        "only Mercenary cards with mana value 5 or less (MV5 Primeval Shambler and MV3 Bog Smugglers)"
    );
    assert!(candidates.contains(&at_cap), "mana value 5 is within 5");
    assert!(candidates.contains(&below_cap), "mana value 3 is within 5");
    assert!(!candidates.contains(&non_mercenary), "wrong subtype");
    assert!(!candidates.contains(&above_cap), "mana value 6 is above 5");
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![at_cap]))
        .expect("find Primeval Shambler");
    assert_eq!(engine.state.objects[&at_cap].zone, Zone::Battlefield);
    assert!(!engine.state.objects[&at_cap].tapped, "enters untapped");
    assert_eq!(engine.state.objects[&at_cap].controller, 0);
    assert_eq!(engine.state.objects[&slaver].controller, 0);
    assert!(engine.state.objects[&slaver].tapped);
    assert_eq!(engine.state.objects[&non_mercenary].zone, Zone::Library);
    assert_eq!(engine.state.objects[&above_cap].zone, Zone::Library);
}

#[test]
fn q164_canary_hardest_rathi_assassin_destroys_filtered_creature_and_searches() {
    let mut engine = game(164_031_001);
    cast_from_hand(
        &mut engine,
        0,
        "rathi_assassin",
        mana_gift(0, 0, 2, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    let assassin = battlefield_object_for_card(&engine, 0, "rathi_assassin");
    assert_eq!(
        (
            engine.effective_power(assassin),
            engine.effective_toughness(assassin)
        ),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );
    make_ready(&mut engine, assassin);

    let tapped_nonblack = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    engine
        .state
        .objects
        .get_mut(&tapped_nonblack)
        .expect("bear")
        .tapped = true;
    give_mana(&mut engine, 0, mana_gift(0, 0, 2, 0, 0, 1));
    apply_ability(&mut engine, 0, assassin, 0, target_object(tapped_nonblack))
        .expect("destroy target tapped nonblack creature");
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact {{1}}{{B}}{{B}} cost"
    );
    assert!(engine.state.objects[&assassin].tapped, "Tap is a cost");
    assert_eq!(engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&tapped_nonblack].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&assassin].zone, Zone::Battlefield);

    // A tapped source cannot pay the second ability's tap cost.
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 0, 3));
    let before = first_player_mana(&engine);
    let error = apply_ability(&mut engine, 0, assassin, 1, vec![])
        .expect_err("a tapped source cannot activate its tap ability");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert_eq!(
        first_player_mana(&engine),
        before,
        "rejected activation pays nothing"
    );
    assert!(engine.state.stack.is_empty());

    engine
        .state
        .objects
        .get_mut(&assassin)
        .expect("assassin")
        .tapped = false;
    let [at_cap, above_cap, non_mercenary] = seat_library(
        &mut engine,
        0,
        &["bog_smugglers", "cateran_kidnappers", "grizzly_bears"],
    )[..] else {
        unreachable!()
    };
    // The rejected tapped activation kept the {3} already in the pool.
    let candidates = search_candidates(&mut engine, assassin, 1, mana_gift(0, 0, 0, 0, 0, 0));
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact {{3}} activation cost"
    );
    assert_eq!(
        candidates,
        vec![at_cap],
        "only Bog Smugglers (MV3 Mercenary) is offered; MV4 Cateran Kidnappers and non-Mercenary Grizzly Bears are not"
    );
    assert!(!candidates.contains(&above_cap), "mana value 4 is above 3");
    assert!(!candidates.contains(&non_mercenary), "wrong subtype");
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![at_cap]))
        .expect("find Bog Smugglers");
    assert_eq!(engine.state.objects[&at_cap].zone, Zone::Battlefield);
    assert!(!engine.state.objects[&at_cap].tapped);
    assert!(engine.state.objects[&assassin].tapped);
    assert_eq!(engine.state.objects[&above_cap].zone, Zone::Library);
    assert_eq!(engine.state.objects[&non_mercenary].zone, Zone::Library);

    // A legal activation on a tapped nonblack creature whose target becomes untapped before
    // resolution is illegal at resolution and fizzles; the paid costs stay paid (CR 608.2b).
    let mut untap_stale = game(164_031_050);
    cast_from_hand(
        &mut untap_stale,
        0,
        "rathi_assassin",
        mana_gift(0, 0, 2, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut untap_stale);
    let assassin = battlefield_object_for_card(&untap_stale, 0, "rathi_assassin");
    make_ready(&mut untap_stale, assassin);
    let bear = inject_creature_on_battlefield(&mut untap_stale, 1, "grizzly_bears");
    untap_stale
        .state
        .objects
        .get_mut(&bear)
        .expect("bear")
        .tapped = true;
    give_mana(&mut untap_stale, 0, mana_gift(0, 0, 2, 0, 0, 1));
    apply_ability(&mut untap_stale, 0, assassin, 0, target_object(bear))
        .expect("activate on a legal tapped nonblack creature");
    assert_eq!(
        first_player_mana(&untap_stale),
        (0, 0, 0, 0, 0, 0),
        "exact {{1}}{{B}}{{B}} cost"
    );
    assert!(untap_stale.state.objects[&assassin].tapped, "Tap is a cost");
    assert_eq!(untap_stale.state.stack.len(), 1);
    untap_stale
        .state
        .objects
        .get_mut(&bear)
        .expect("bear")
        .tapped = false;
    resolve_entire_stack_two_player(&mut untap_stale);
    assert_eq!(
        untap_stale.state.objects[&bear].zone,
        Zone::Battlefield,
        "the now-untapped target is illegal at resolution and survives"
    );
    assert_eq!(untap_stale.state.objects[&assassin].zone, Zone::Battlefield);
    assert!(untap_stale.state.objects[&assassin].tapped);
    assert_eq!(first_player_mana(&untap_stale), (0, 0, 0, 0, 0, 0));
    assert!(untap_stale.state.stack.is_empty());

    // A target that already left the battlefield is not destroyed again.
    let mut gone_stale = game(164_031_051);
    cast_from_hand(
        &mut gone_stale,
        0,
        "rathi_assassin",
        mana_gift(0, 0, 2, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut gone_stale);
    let assassin = battlefield_object_for_card(&gone_stale, 0, "rathi_assassin");
    make_ready(&mut gone_stale, assassin);
    let bear = inject_creature_on_battlefield(&mut gone_stale, 1, "grizzly_bears");
    gone_stale
        .state
        .objects
        .get_mut(&bear)
        .expect("bear")
        .tapped = true;
    give_mana(&mut gone_stale, 0, mana_gift(0, 0, 2, 0, 0, 1));
    apply_ability(&mut gone_stale, 0, assassin, 0, target_object(bear))
        .expect("activate on a legal tapped nonblack creature");
    move_permanent_to_graveyard(&mut gone_stale, 1, bear);
    let generation = gone_stale.state.zone_change_generation[&bear];
    resolve_entire_stack_two_player(&mut gone_stale);
    assert_eq!(
        gone_stale.state.zone_change_generation[&bear], generation,
        "the departed target is not destroyed again"
    );
    assert_eq!(gone_stale.state.objects[&bear].zone, Zone::Graveyard);
    assert!(gone_stale.state.objects[&assassin].tapped);
    assert_eq!(first_player_mana(&gone_stale), (0, 0, 0, 0, 0, 0));
    assert!(gone_stale.state.stack.is_empty());

    // Illegal targets reject atomically without tapping or spending mana.
    for (index, (target_card, tapped)) in [
        ("grizzly_bears", false),
        ("spineless_thug", true),
        ("forest", true),
    ]
    .into_iter()
    .enumerate()
    {
        let mut rejected = game(164_031_100 + index as u64);
        cast_from_hand(
            &mut rejected,
            0,
            "rathi_assassin",
            mana_gift(0, 0, 2, 0, 0, 2),
            vec![],
        );
        resolve_entire_stack_two_player(&mut rejected);
        let assassin = battlefield_object_for_card(&rejected, 0, "rathi_assassin");
        make_ready(&mut rejected, assassin);
        let target = if target_card == "forest" {
            inject_permanent_on_battlefield(&mut rejected, 1, target_card)
        } else {
            inject_creature_on_battlefield(&mut rejected, 1, target_card)
        };
        if tapped {
            rejected
                .state
                .objects
                .get_mut(&target)
                .expect("target")
                .tapped = true;
        }
        give_mana(&mut rejected, 0, mana_gift(0, 0, 2, 0, 0, 1));
        let before = first_player_mana(&rejected);
        let error = apply_ability(&mut rejected, 0, assassin, 0, target_object(target))
            .expect_err("not a legal tapped nonblack creature");
        assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
        assert_eq!(
            first_player_mana(&rejected),
            before,
            "rejected activation pays nothing"
        );
        assert!(!rejected.state.objects[&assassin].tapped);
        assert_eq!(rejected.state.objects[&target].zone, Zone::Battlefield);
        assert!(rejected.state.stack.is_empty());
    }

    // The first ability's exact {1}{B}{B} cost is required.
    let mut poor = game(164_031_200);
    cast_from_hand(
        &mut poor,
        0,
        "rathi_assassin",
        mana_gift(0, 0, 2, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut poor);
    let assassin = battlefield_object_for_card(&poor, 0, "rathi_assassin");
    make_ready(&mut poor, assassin);
    let bear = inject_creature_on_battlefield(&mut poor, 1, "grizzly_bears");
    poor.state.objects.get_mut(&bear).expect("bear").tapped = true;
    give_mana(&mut poor, 0, mana_gift(0, 0, 0, 0, 0, 1));
    let before = first_player_mana(&poor);
    let error = apply_ability(&mut poor, 0, assassin, 0, target_object(bear))
        .expect_err("the first ability needs its two black mana");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert_eq!(first_player_mana(&poor), before);
    assert!(!poor.state.objects[&assassin].tapped);
    assert_eq!(poor.state.objects[&bear].zone, Zone::Battlefield);
    assert!(poor.state.stack.is_empty());
}

#[test]
fn q164_mercenary_search_rathi_fiend_loses_life_and_searches() {
    let mut engine = game(164_032_001);
    cast_from_hand(
        &mut engine,
        0,
        "rathi_fiend",
        mana_gift(0, 0, 1, 0, 0, 3),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    let fiend = battlefield_object_for_card(&engine, 0, "rathi_fiend");
    assert_eq!(
        (
            engine.effective_power(fiend),
            engine.effective_toughness(fiend)
        ),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );
    assert_eq!(engine.state.players[0].life, 17, "each player loses 3 life");
    assert_eq!(engine.state.players[1].life, 17, "each player loses 3 life");
    make_ready(&mut engine, fiend);
    let [at_cap, above_cap, non_mercenary] = seat_library(
        &mut engine,
        0,
        &["bog_smugglers", "highway_robber", "grizzly_bears"],
    )[..] else {
        unreachable!()
    };
    let candidates = search_candidates(&mut engine, fiend, 0, mana_gift(0, 0, 0, 0, 0, 3));
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact {{3}} activation cost"
    );
    assert_eq!(
        candidates,
        vec![at_cap],
        "only Bog Smugglers (MV3 Mercenary) is offered; MV4 Highway Robber and non-Mercenary Grizzly Bears are not"
    );
    assert!(!candidates.contains(&above_cap), "mana value 4 is above 3");
    assert!(!candidates.contains(&non_mercenary), "wrong subtype");
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![at_cap]))
        .expect("find Bog Smugglers");
    assert_eq!(engine.state.objects[&at_cap].zone, Zone::Battlefield);
    assert!(!engine.state.objects[&at_cap].tapped);
    assert!(engine.state.objects[&fiend].tapped);
    assert_eq!(engine.state.objects[&above_cap].zone, Zone::Library);
    assert_eq!(engine.state.objects[&non_mercenary].zone, Zone::Library);

    // A search with a stated quality may fail to find and still shuffles (2004-10-04).
    let mut empty = game(164_032_002);
    cast_from_hand(
        &mut empty,
        0,
        "rathi_fiend",
        mana_gift(0, 0, 1, 0, 0, 3),
        vec![],
    );
    resolve_entire_stack_two_player(&mut empty);
    let fiend = battlefield_object_for_card(&empty, 0, "rathi_fiend");
    make_ready(&mut empty, fiend);
    let [non_mercenary] = seat_library(&mut empty, 0, &["grizzly_bears"])[..] else {
        unreachable!()
    };
    let candidates = search_candidates(&mut empty, fiend, 0, mana_gift(0, 0, 0, 0, 0, 3));
    assert!(candidates.is_empty(), "no Mercenary is offered");
    let batch = empty
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("decline to find");
    assert_eq!(empty.state.objects[&non_mercenary].zone, Zone::Library);
    assert!(empty.state.objects[&fiend].tapped);
    for log in ["P0 finds no card.", "P0 shuffles their library."] {
        assert_eq!(
            batch
                .events
                .iter()
                .filter(|event| matches!(
                    &event.ev,
                    Some(tricerules_proto::ruled::v1::ruled_event::Ev::Log(message))
                        if message.text == log
                ))
                .count(),
            1,
            "the failed search emits '{log}' exactly once"
        );
    }
}

#[test]
fn q164_mercenary_search_cateran_overlord_sacrifices_regenerates_and_searches() {
    let mut engine = game(164_033_001);
    cast_from_hand(
        &mut engine,
        0,
        "cateran_overlord",
        mana_gift(0, 0, 3, 0, 0, 4),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    let overlord = battlefield_object_for_card(&engine, 0, "cateran_overlord");
    assert_eq!(
        (
            engine.effective_power(overlord),
            engine.effective_toughness(overlord)
        ),
        (Some(7), Some(5)),
        "printed 7/5 body"
    );
    let fodder = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(
            0,
            &activate_with_costs(
                &engine,
                overlord,
                0,
                vec![],
                vec![permanent_cost_selection(0, fodder)],
            ),
        )
        .expect("sacrifice a creature to regenerate Cateran Overlord");
    assert_eq!(engine.state.objects[&fodder].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&overlord].zone, Zone::Battlefield);
    assert!(
        !engine.state.objects[&overlord].tapped,
        "no tap cost on this ability"
    );
    assert_eq!(engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&overlord].regeneration_shields, 1);
    cast_murder(&mut engine, overlord);
    assert_eq!(engine.state.objects[&overlord].zone, Zone::Battlefield);
    assert!(engine.state.objects[&overlord].tapped);
    assert_eq!(engine.state.objects[&overlord].regeneration_shields, 0);
    cast_murder(&mut engine, overlord);
    assert_eq!(engine.state.objects[&overlord].zone, Zone::Graveyard);
    assert!(engine.state.stack.is_empty());

    // Casting another Overlord for the search ability and self-sacrifice check.
    let mut self_sac = game(164_033_002);
    cast_from_hand(
        &mut self_sac,
        0,
        "cateran_overlord",
        mana_gift(0, 0, 3, 0, 0, 4),
        vec![],
    );
    resolve_entire_stack_two_player(&mut self_sac);
    let overlord = battlefield_object_for_card(&self_sac, 0, "cateran_overlord");
    self_sac
        .apply_scenario_command(
            0,
            &activate_with_costs(
                &self_sac,
                overlord,
                0,
                vec![],
                vec![permanent_cost_selection(0, overlord)],
            ),
        )
        .expect("Sacrifice a creature includes the source itself");
    assert_eq!(self_sac.state.objects[&overlord].zone, Zone::Graveyard);
    assert_eq!(self_sac.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut self_sac);
    assert!(self_sac.state.stack.is_empty());
    assert_eq!(
        self_sac.state.objects[&overlord].regeneration_shields, 0,
        "the departed source receives no shield"
    );

    // An opponent's creature cannot pay the sacrifice cost.
    let mut opposing = game(164_033_003);
    cast_from_hand(
        &mut opposing,
        0,
        "cateran_overlord",
        mana_gift(0, 0, 3, 0, 0, 4),
        vec![],
    );
    resolve_entire_stack_two_player(&mut opposing);
    let overlord = battlefield_object_for_card(&opposing, 0, "cateran_overlord");
    let enemy = inject_creature_on_battlefield(&mut opposing, 1, "grizzly_bears");
    let error = opposing
        .apply_scenario_command(
            0,
            &activate_with_costs(
                &opposing,
                overlord,
                0,
                vec![],
                vec![permanent_cost_selection(0, enemy)],
            ),
        )
        .expect_err("an opponent's creature is not a legal sacrifice");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert_eq!(opposing.state.objects[&overlord].zone, Zone::Battlefield);
    assert_eq!(opposing.state.objects[&enemy].zone, Zone::Battlefield);
    assert!(opposing.state.stack.is_empty());

    // {6}, {T} search respects the printed mana-value cap and subtype filter.
    let mut search = game(164_033_004);
    cast_from_hand(
        &mut search,
        0,
        "cateran_overlord",
        mana_gift(0, 0, 3, 0, 0, 4),
        vec![],
    );
    resolve_entire_stack_two_player(&mut search);
    let overlord = battlefield_object_for_card(&search, 0, "cateran_overlord");
    make_ready(&mut search, overlord);
    let [at_cap, above_cap, non_mercenary] = seat_library(
        &mut search,
        0,
        &["cateran_slaver", "cateran_overlord", "grizzly_bears"],
    )[..] else {
        unreachable!()
    };
    let candidates = search_candidates(&mut search, overlord, 1, mana_gift(0, 0, 0, 0, 0, 6));
    assert_eq!(
        first_player_mana(&search),
        (0, 0, 0, 0, 0, 0),
        "exact {{6}} activation cost"
    );
    assert_eq!(
        candidates,
        vec![at_cap],
        "only Cateran Slaver (MV6 Mercenary) is offered; MV7 Cateran Overlord and non-Mercenary Grizzly Bears are not"
    );
    assert!(!candidates.contains(&above_cap), "mana value 7 is above 6");
    assert!(!candidates.contains(&non_mercenary), "wrong subtype");
    search
        .apply_scenario_command(0, &submit_resolution_choice(vec![at_cap]))
        .expect("find Cateran Slaver");
    assert_eq!(search.state.objects[&at_cap].zone, Zone::Battlefield);
    assert!(!search.state.objects[&at_cap].tapped);
    assert!(search.state.objects[&overlord].tapped);
    assert_eq!(search.state.objects[&above_cap].zone, Zone::Library);
    assert_eq!(search.state.objects[&non_mercenary].zone, Zone::Library);
}

#[test]
fn q164_mercenary_search_bog_glider_sacrifices_land_for_capped_search() {
    let mut engine = game(164_034_001);
    cast_from_hand(
        &mut engine,
        0,
        "bog_glider",
        mana_gift(0, 0, 1, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    let glider = battlefield_object_for_card(&engine, 0, "bog_glider");
    assert_eq!(
        (
            engine.effective_power(glider),
            engine.effective_toughness(glider)
        ),
        (Some(1), Some(1)),
        "printed 1/1 body"
    );
    assert!(engine.effective_has_keyword(glider, Keyword::Flying));
    make_ready(&mut engine, glider);
    let forest = inject_permanent_on_battlefield(&mut engine, 0, "forest");
    let [at_cap, above_cap, non_mercenary] = seat_library(
        &mut engine,
        0,
        &["cateran_persuader", "bog_smugglers", "grizzly_bears"],
    )[..] else {
        unreachable!()
    };
    engine
        .apply_scenario_command(
            0,
            &activate_with_costs(
                &engine,
                glider,
                0,
                vec![],
                vec![permanent_cost_selection(1, forest)],
            ),
        )
        .expect("tap and sacrifice a land");
    assert_eq!(
        engine.state.objects[&forest].zone,
        Zone::Graveyard,
        "the land is sacrificed as a cost"
    );
    assert!(engine.state.objects[&glider].tapped, "Tap is a cost");
    assert_eq!(engine.state.stack.len(), 1);
    let batch = pass_both_players_with_batch(&mut engine);
    let choice = find_resolution_choice(&batch).expect("library search choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibrarySearch);
    assert_eq!(choice.deciding_player_id, 0, "the searcher chooses");
    assert!(
        choice.public_reveal.is_none(),
        "the library search is private"
    );
    assert_eq!(
        choice.candidate_object_ids,
        vec![at_cap],
        "only Cateran Persuader (MV2 Mercenary) is offered; MV3 Bog Smugglers and non-Mercenary Grizzly Bears are not"
    );
    assert!(!choice.candidate_object_ids.contains(&above_cap));
    assert!(!choice.candidate_object_ids.contains(&non_mercenary));
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![at_cap]))
        .expect("find Cateran Persuader");
    assert_eq!(engine.state.objects[&at_cap].zone, Zone::Battlefield);
    assert!(!engine.state.objects[&at_cap].tapped);
    assert_eq!(engine.state.objects[&at_cap].controller, 0);
    assert_eq!(engine.state.objects[&above_cap].zone, Zone::Library);
    assert_eq!(engine.state.objects[&non_mercenary].zone, Zone::Library);
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0));

    // Sacrificing a nonland, an opponent's land, or paying no selection is rejected atomically.
    for (index, (target_owner, target_card)) in [(0usize, "grizzly_bears"), (1, "forest")]
        .into_iter()
        .enumerate()
    {
        let mut rejected = game(164_034_100 + index as u64);
        cast_from_hand(
            &mut rejected,
            0,
            "bog_glider",
            mana_gift(0, 0, 1, 0, 0, 2),
            vec![],
        );
        resolve_entire_stack_two_player(&mut rejected);
        let glider = battlefield_object_for_card(&rejected, 0, "bog_glider");
        make_ready(&mut rejected, glider);
        let target = if target_card == "forest" {
            inject_permanent_on_battlefield(&mut rejected, target_owner, target_card)
        } else {
            inject_creature_on_battlefield(&mut rejected, target_owner, target_card)
        };
        let command = activate_with_costs(
            &rejected,
            glider,
            0,
            vec![],
            vec![permanent_cost_selection(1, target)],
        );
        let error = rejected
            .apply_scenario_command(0, &command)
            .expect_err("not a land you control");
        assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
        assert_eq!(rejected.state.objects[&target].zone, Zone::Battlefield);
        assert_eq!(rejected.state.objects[&glider].zone, Zone::Battlefield);
        assert!(!rejected.state.objects[&glider].tapped);
        assert!(rejected.state.stack.is_empty());
    }

    // A missing sacrifice selection is rejected even when a controlled land is available.
    let mut no_selection = game(164_034_200);
    cast_from_hand(
        &mut no_selection,
        0,
        "bog_glider",
        mana_gift(0, 0, 1, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut no_selection);
    let glider = battlefield_object_for_card(&no_selection, 0, "bog_glider");
    make_ready(&mut no_selection, glider);
    let available_land = inject_permanent_on_battlefield(&mut no_selection, 0, "forest");
    let error = no_selection
        .apply_scenario_command(0, &activate_ability_for(&no_selection, glider, 0, vec![]))
        .expect_err("the sacrifice cost must be supplied");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert!(!no_selection.state.objects[&glider].tapped);
    assert_eq!(
        no_selection.state.objects[&available_land].zone,
        Zone::Battlefield
    );
    assert!(no_selection.state.stack.is_empty());

    // A tapped source cannot pay the tap cost even with a legal land.
    let mut tapped = game(164_034_201);
    cast_from_hand(
        &mut tapped,
        0,
        "bog_glider",
        mana_gift(0, 0, 1, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut tapped);
    let glider = battlefield_object_for_card(&tapped, 0, "bog_glider");
    make_ready(&mut tapped, glider);
    tapped
        .state
        .objects
        .get_mut(&glider)
        .expect("glider")
        .tapped = true;
    let forest = inject_permanent_on_battlefield(&mut tapped, 0, "forest");
    let error = tapped
        .apply_scenario_command(
            0,
            &activate_with_costs(
                &tapped,
                glider,
                0,
                vec![],
                vec![permanent_cost_selection(1, forest)],
            ),
        )
        .expect_err("a tapped source cannot activate");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert_eq!(tapped.state.objects[&forest].zone, Zone::Battlefield);
    assert!(tapped.state.stack.is_empty());
}

#[test]
fn q164_mercenary_search_cateran_slaver_swampwalk_blocking_restriction() {
    fn attack_to_blocks(seed: u64, defender_land: &str) -> GameEngine {
        let mut engine = game(seed);
        cast_from_hand(
            &mut engine,
            0,
            "cateran_slaver",
            mana_gift(0, 0, 2, 0, 0, 4),
            vec![],
        );
        resolve_entire_stack_two_player(&mut engine);
        let slaver = battlefield_object_for_card(&engine, 0, "cateran_slaver");
        make_ready(&mut engine, slaver);
        let vanilla_attacker = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        let blocker = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
        inject_permanent_on_battlefield(&mut engine, 1, defender_land);
        engine
            .apply_scenario_command(0, &primitive_yield())
            .expect("main1 to beginning of combat");
        engine
            .apply_scenario_command(0, &pass())
            .expect("active player passes begin combat");
        engine
            .apply_scenario_command(1, &pass())
            .expect("defender passes begin combat");
        assert_eq!(engine.state.turn_step, TurnStep::DeclareAttackers);
        engine
            .apply_scenario_command(0, &declare_attackers(vec![slaver, vanilla_attacker]))
            .expect("declare Cateran Slaver and a vanilla attacker");
        engine
            .apply_scenario_command(0, &pass())
            .expect("active player passes declare attackers");
        engine
            .apply_scenario_command(1, &pass())
            .expect("defender passes declare attackers");
        assert_eq!(engine.state.turn_step, TurnStep::DeclareBlockers);
        let _ = blocker;
        engine
    }

    let mut swamp_engine = attack_to_blocks(164_035_001, "swamp");
    let slaver = battlefield_object_for_card(&swamp_engine, 0, "cateran_slaver");
    let blocker = battlefield_object_for_card(&swamp_engine, 1, "grizzly_bears");
    let error = swamp_engine
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: slaver,
                blocker_id: blocker,
            }]),
        )
        .expect_err("swampwalk cannot be blocked while defender controls a Swamp");
    assert!(
        error.to_string().contains("evasion"),
        "unexpected error: {error}"
    );

    let mut forest_engine = attack_to_blocks(164_035_002, "forest");
    let slaver = battlefield_object_for_card(&forest_engine, 0, "cateran_slaver");
    let blocker = battlefield_object_for_card(&forest_engine, 1, "grizzly_bears");
    forest_engine
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: slaver,
                blocker_id: blocker,
            }]),
        )
        .expect("without a Swamp, swampwalk does not prevent blocking");
}
