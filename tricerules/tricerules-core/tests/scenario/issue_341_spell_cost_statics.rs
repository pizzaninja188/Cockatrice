//! The #341 cards in `card_rows/spell_cost_statics.ron`, where a row cannot say it: colored
//! reductions, bending and transforming, actions limited to once each turn, linked exile, divided
//! counters, token copies, Adventure faces and responses.
use super::helpers::ScenarioCommandExt;
use super::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::ResolutionChoiceDecision;

const AANG: &str = "avatar_aang_aang,_master_of_elements";
const GLAMDRING: &str = "glamdring,_foe-hammer_gleam_of_death";
const DARKNESS: &str = "the_darkness_crystal";

fn game(seed: u64) -> GameEngine {
    let deck = deck_with("forest", &[]);
    engine_at_main1(seed, Some([deck.clone(), deck]))
}

fn cast(e: &mut GameEngine, player: usize, card: &str, targets: Vec<TargetRef>) -> u32 {
    let oid = inject_card_into_hand(e, player, card);
    grant_pool(e, player);
    let slot = hand_index_for_card(e, player, card);
    let id = e.state.players[player].id;
    e.apply_scenario_command(id, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    oid
}

fn activate(e: &mut GameEngine, source: u32, ability: u32, targets: Vec<TargetRef>) {
    grant_pool(e, 0);
    apply_ability(e, 0, source, ability, targets)
        .unwrap_or_else(|error| panic!("activate {source}: {error:?}"));
}

/// Resolves until the stack is empty or a player must choose.
fn resolve(e: &mut GameEngine) {
    loop {
        answer_trigger_order_in_engine_order(e);
        if e.state.stack.is_empty() || e.state.blocking_choice().is_some() {
            return;
        }
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass()).unwrap();
    }
}

/// Resolves only the top object of the stack.
fn resolve_top(e: &mut GameEngine) {
    answer_trigger_order_in_engine_order(e);
    pass_both_players(e);
}

fn decide(e: &mut GameEngine, decision: ResolutionChoiceDecision) {
    let player = e.state.pending_resolution.as_ref().unwrap().deciding_player;
    e.apply_scenario_command(player, &submit_resolution_decision(decision))
        .unwrap();
}

/// Passes until `player`'s next such step, declining anything optional on the way.
fn advance_to(e: &mut GameEngine, player: usize, step: TurnStep) {
    let start = e.state.turn;
    for _ in 0..200 {
        if e.state.turn > start && e.state.active_player_idx == player && e.state.turn_step == step
        {
            return;
        }
        if e.state.cleanup_discard_player.is_some() {
            resolve_cleanup_discards_if_any(e);
            continue;
        }
        if e.state.pending_resolution.is_some() {
            decide(e, ResolutionChoiceDecision::Decline);
            continue;
        }
        answer_trigger_order_in_engine_order(e);
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass()).unwrap();
    }
    panic!("never reached {step:?}");
}

fn zone(e: &GameEngine, oid: u32) -> Zone {
    e.state.objects[&oid].zone
}

fn life(e: &GameEngine) -> [i32; 2] {
    [e.state.players[0].life, e.state.players[1].life]
}

fn plus_counters(e: &GameEngine, oid: u32) -> u32 {
    e.state.objects[&oid].counter_count(CounterKind::PlusOnePlusOne)
}

fn library(e: &GameEngine, player: usize) -> usize {
    e.state.players[player].library.len()
}

fn in_group(oid: u32, group_index: u32) -> TargetRef {
    TargetRef {
        object_id: oid,
        group_index,
        ..Default::default()
    }
}

fn exile_target(e: &GameEngine, oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: oid,
        kind: TargetRefKind::Exile as i32,
        expected_zone_change_generation: Some(e.state.zone_change_generation[&oid]),
        ..Default::default()
    }]
}

fn only_mana(e: &mut GameEngine, mana: ManaGift) {
    e.state.players[0].mana_pool = Default::default();
    give_mana(e, 0, mana);
}

fn hand_action(e: &mut GameEngine, card: &str) -> tricerules_proto::ruled::v1::LegalHandAction {
    let slot = hand_index_for_card(e, 0, card) as u32;
    e.initial_response_batch().legal_by_player[&0]
        .hand_actions
        .iter()
        .find(|action| action.hand_index == slot)
        .unwrap()
        .clone()
}

fn aang_master(e: &mut GameEngine) -> u32 {
    let aang = inject_permanent_on_battlefield(e, 0, AANG);
    e.state.objects.get_mut(&aang).unwrap().face_up_index = 1;
    aang
}

#[test]
fn aang_reduces_each_color_first_and_spills_the_rest_into_generic() {
    let mut e = game(341_100);
    aang_master(&mut e);
    // {3}{U}{U}: {U} takes one {U}; the other four take the generic mana and no {U}.
    inject_card_into_hand(&mut e, 0, "air_elemental");
    let slot = hand_index_for_card(&e, 0, "air_elemental");
    let action = hand_action(&mut e, "air_elemental");
    assert_eq!(action.typed_cost_reduction, "{W}{U}{B}{R}{G}");
    assert_eq!(action.generic_cost_reduction, 0);
    only_mana(
        &mut e,
        ManaGift {
            c: 5,
            ..Default::default()
        },
    );
    assert!(e
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .is_err());
    only_mana(
        &mut e,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap();
    resolve(&mut e);
    // {1}{G}: nothing is left to pay.
    let bears = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let slot = hand_index_for_card(&e, 0, "grizzly_bears");
    only_mana(&mut e, ManaGift::default());
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap();
    resolve(&mut e);
    assert_eq!(zone(&e, bears), Zone::Battlefield);
}

#[test]
fn aang_adds_to_a_generic_reduction() {
    let mut e = game(341_110);
    aang_master(&mut e);
    inject_permanent_on_battlefield(&mut e, 0, "the_sibsig_ceremony");
    // {5}{G}{G}: two less for the Ceremony, {G}, then four of the remaining generic mana.
    inject_card_into_hand(&mut e, 0, "colossal_dreadmaw");
    let action = hand_action(&mut e, "colossal_dreadmaw");
    assert_eq!(action.generic_cost_reduction, 2);
    let slot = hand_index_for_card(&e, 0, "colossal_dreadmaw");
    only_mana(&mut e, ManaGift::default());
    assert!(e
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .is_err());
    only_mana(
        &mut e,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap();
}

/// Earthbends, airbends and waterbends, each time checking that Aang's ability draws.
fn bend_three(e: &mut GameEngine, watching: bool) {
    let drawn = |e: &GameEngine, before: usize, own: usize| {
        assert_eq!(before - library(e, 0), own + usize::from(watching));
    };
    let land = inject_permanent_on_battlefield(e, 0, "forest");
    let city = inject_permanent_on_battlefield(e, 0, "ba_sing_se");
    let before = library(e, 0);
    activate(e, city, 1, target_object(land));
    resolve(e);
    assert_eq!(plus_counters(e, land), 2);
    drawn(e, before, 0);

    let theirs = inject_permanent_on_battlefield(e, 1, "sol_ring");
    let before = library(e, 0);
    cast(e, 0, "airbending_lesson", target_object(theirs));
    resolve(e);
    assert_eq!(zone(e, theirs), Zone::Exile);
    drawn(e, before, 1);

    inject_card_into_hand(e, 0, "benevolent_river_spirit");
    let slot = hand_index_for_card(e, 0, "benevolent_river_spirit");
    grant_pool(e, 0);
    let before = library(e, 0);
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(
            slot,
            vec![],
            vec![CastCostGroupSelection {
                group_index: 0,
                option_index: 0,
                ..Default::default()
            }],
        ),
    )
    .unwrap();
    assert_eq!(e.state.stack.len(), 1 + usize::from(watching));
    if watching {
        resolve_top(e);
    }
    drawn(e, before, 0);
}

#[test]
fn aang_transforms_once_all_four_bending_actions_happened() {
    let mut e = game(341_200);
    let aang = inject_permanent_on_battlefield(&mut e, 0, AANG);
    bend_three(&mut e, true);
    assert_eq!(e.state.objects[&aang].face_up_index, 0);
    e.state.stack.clear();
    advance_main1_to_declare_attackers(&mut e);
    let before = library(&e, 0);
    e.apply_scenario_command(0, &declare_attackers(vec![aang]))
        .unwrap();
    resolve_top(&mut e);
    resolve_top(&mut e);
    assert_eq!(before - library(&e, 0), 1);
    assert_eq!(e.state.objects[&aang].face_up_index, 1);
}

#[test]
fn aang_counts_bending_from_before_he_entered_and_only_this_turn() {
    let mut e = game(341_210);
    bend_three(&mut e, false);
    e.state.stack.clear();
    let aang = inject_permanent_on_battlefield(&mut e, 0, AANG);
    advance_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![aang]))
        .unwrap();
    resolve(&mut e);
    assert_eq!(e.state.objects[&aang].face_up_index, 1);

    // The same three actions last turn don't help.
    let mut e = game(341_211);
    bend_three(&mut e, false);
    e.state.stack.clear();
    let aang = inject_permanent_on_battlefield(&mut e, 0, AANG);
    advance_to(&mut e, 0, TurnStep::BeginCombat);
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![aang]))
        .unwrap();
    resolve(&mut e);
    assert_eq!(e.state.objects[&aang].face_up_index, 0);
}

#[test]
fn aang_master_transforms_back_at_any_upkeep_for_the_reward() {
    let mut e = game(341_300);
    let aang = aang_master(&mut e);
    advance_to(&mut e, 1, TurnStep::Upkeep);
    resolve(&mut e);
    decide(&mut e, ResolutionChoiceDecision::Decline);
    assert_eq!(e.state.objects[&aang].face_up_index, 1);
    assert_eq!(life(&e), [20, 20]);

    advance_to(&mut e, 0, TurnStep::Upkeep);
    resolve(&mut e);
    let before = library(&e, 0);
    e.apply_scenario_command(0, &select_resolution_branch(0))
        .unwrap();
    resolve(&mut e);
    assert_eq!(e.state.objects[&aang].face_up_index, 0);
    assert_eq!(life(&e), [24, 16]);
    assert_eq!(before - library(&e, 0), 4);
    assert_eq!(plus_counters(&e, aang), 4);
}

#[test]
fn aang_master_gives_nothing_when_he_cannot_transform() {
    let mut e = game(341_310);
    let aang = aang_master(&mut e);
    advance_to(&mut e, 0, TurnStep::Upkeep);
    answer_trigger_order_in_engine_order(&mut e);
    assert_eq!(e.state.stack.len(), 1);
    cast(&mut e, 0, "boomerang", target_object(aang));
    resolve(&mut e);
    assert_eq!(zone(&e, aang), Zone::Hand);
    assert!(e.state.pending_resolution.is_none(), "nothing to choose");
    assert_eq!(life(&e), [20, 20]);
}

/// Two Villains enter with both triggers on the stack.
fn two_baron_triggers(seed: u64) -> GameEngine {
    let mut e = game(seed);
    inject_permanent_on_battlefield(&mut e, 0, "baron_strucker,_hydra_overlord");
    cast(&mut e, 0, "hire_a_crew", vec![]);
    resolve_top(&mut e);
    cast(&mut e, 0, "hire_a_crew", vec![]);
    resolve_top(&mut e);
    assert_eq!(e.state.stack.len(), 2);
    e
}

#[test]
fn baron_strucker_connives_once_although_two_triggers_wait() {
    let mut e = two_baron_triggers(341_400);
    resolve(&mut e);
    answer_optional_triggered_ability_choice(&mut e, ResolutionChoiceDecision::SelectBranch);
    let discard = e.state.players[0].hand[0];
    e.apply_scenario_command(0, &submit_resolution_choice(vec![discard]))
        .unwrap();
    resolve(&mut e);
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());

    // Declining the first leaves the second available.
    let mut e = two_baron_triggers(341_401);
    resolve(&mut e);
    answer_optional_triggered_ability_choice(&mut e, ResolutionChoiceDecision::Decline);
    resolve(&mut e);
    assert!(e.state.pending_resolution.is_some());
}

#[test]
fn gleam_of_death_takes_every_instant_and_sorcery_it_milled() {
    let mut e = game(341_500);
    let below = put_on_library_top(&mut e, 0, "divination");
    let bears = put_on_library_top(&mut e, 0, "grizzly_bears");
    let shock = put_on_library_top(&mut e, 0, "shock");
    // An adventurer card is only its permanent half in the graveyard.
    let adventurer = put_on_library_top(&mut e, 0, GLAMDRING);
    let sorcery = put_on_library_top(&mut e, 0, "divination");
    let forests = [
        put_on_library_top(&mut e, 0, "forest"),
        put_on_library_top(&mut e, 0, "forest"),
    ];
    let gleam = inject_card_into_hand(&mut e, 0, GLAMDRING);
    let slot = hand_index_for_card(&e, 0, GLAMDRING);
    grant_pool(&mut e, 0);
    e.apply_scenario_command(0, &cast_spell_face(slot, vec![], 1))
        .unwrap();
    resolve(&mut e);
    for card in [shock, sorcery] {
        assert_eq!(zone(&e, card), Zone::Hand);
    }
    for card in [bears, adventurer, forests[0], forests[1]] {
        assert_eq!(zone(&e, card), Zone::Graveyard);
    }
    assert_eq!(zone(&e, below), Zone::Library);
    assert_eq!(zone(&e, gleam), Zone::Exile);
    let offer = e.initial_response_batch().legal_by_player[&0]
        .zone_cast_actions
        .iter()
        .find(|action| action.object_id == gleam)
        .unwrap()
        .clone();
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(CastSpell {
                cast_method: CastMethod::Normal as i32,
                source: Some(exile_cast_source(gleam, offer.zone_change_generation)),
                face_index: offer.face_index,
                casting_permission_id: offer.casting_permission_id,
                ..Default::default()
            })),
        },
    )
    .unwrap();
    resolve(&mut e);
    assert_eq!(zone(&e, gleam), Zone::Battlefield);
}

#[test]
fn inquisitive_glimmer_reduces_unlocking_a_door() {
    let mut e = game(341_600);
    inject_permanent_on_battlefield(&mut e, 0, "inquisitive_glimmer");
    let room = inject_card_into_hand(&mut e, 0, "glassworks_shattered_yard");
    let slot = hand_index_for_card(&e, 0, "glassworks_shattered_yard");
    grant_pool(&mut e, 0);
    e.apply_scenario_command(0, &cast_spell_face(slot, vec![], 1))
        .unwrap();
    resolve(&mut e);
    // {2}{R}, one less.
    let unlock = RuledCommand {
        cmd: Some(Cmd::ExecutePermanentAction(ExecutePermanentAction {
            kind: PermanentActionKind::UnlockRoomDoor as i32,
            object_id: room,
            expected_zone_change_generation: e.state.zone_change_generation[&room],
            face_index: Some(0),
            ..Default::default()
        })),
    };
    only_mana(
        &mut e,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    assert!(execute_permanent_action_with_payment(&mut e, 0, unlock.clone()).is_err());
    only_mana(
        &mut e,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    execute_permanent_action_with_payment(&mut e, 0, unlock).unwrap();
    assert_eq!(e.state.room_states[&room].unlocked, [true, true]);
}

fn two_artifacts(e: &mut GameEngine) -> (u32, u32, u32) {
    (
        inject_permanent_on_battlefield(e, 0, "shuri,_wakandan_inventor"),
        inject_permanent_on_battlefield(e, 0, "sol_ring"),
        inject_permanent_on_battlefield(e, 0, GLAMDRING),
    )
}

#[test]
fn shuri_copies_until_end_of_turn_only_while_both_targets_are_legal() {
    let mut e = game(341_700);
    let (shuri, ring, sword) = two_artifacts(&mut e);
    activate(
        &mut e,
        shuri,
        0,
        vec![in_group(ring, 0), in_group(sword, 1)],
    );
    resolve(&mut e);
    let copy = e.characteristics(ring).unwrap();
    assert_eq!(copy.names, ["Glamdring, Foe-hammer"]);
    assert!(!copy.types.contains(&"Legendary".to_string()));
    assert_eq!(zone(&e, ring), Zone::Battlefield);
    assert_eq!(zone(&e, sword), Zone::Battlefield);
    advance_to(&mut e, 1, TurnStep::Upkeep);
    assert_eq!(e.characteristics(ring).unwrap().names, ["Sol Ring"]);

    let mut e = game(341_701);
    let (shuri, ring, sword) = two_artifacts(&mut e);
    activate(
        &mut e,
        shuri,
        0,
        vec![in_group(ring, 0), in_group(sword, 1)],
    );
    cast(&mut e, 0, "boomerang", target_object(sword));
    resolve(&mut e);
    assert_eq!(e.characteristics(ring).unwrap().names, ["Sol Ring"]);
}

#[test]
fn the_earth_crystal_divides_two_counters_and_doubles_them() {
    let mut e = game(341_800);
    let crystal = inject_permanent_on_battlefield(&mut e, 0, "the_earth_crystal");
    let one = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let two = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let theirs = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let share = |oid: u32, counter_amount: u32| TargetRef {
        object_id: oid,
        kind: TargetRefKind::Permanent as i32,
        expected_zone_change_generation: Some(0),
        counter_amount,
        ..Default::default()
    };
    grant_pool(&mut e, 0);
    for illegal in [
        vec![share(one, 2), share(two, 0)],
        vec![share(one, 1)],
        vec![share(theirs, 2)],
    ] {
        assert!(apply_ability(&mut e, 0, crystal, 0, illegal).is_err());
    }
    activate(&mut e, crystal, 0, vec![share(one, 1), share(two, 1)]);
    resolve(&mut e);
    assert_eq!([plus_counters(&e, one), plus_counters(&e, two)], [2, 2]);

    // The counter meant for a target that left is lost.
    e.state.objects.get_mut(&crystal).unwrap().tapped = false;
    activate(&mut e, crystal, 0, vec![share(one, 1), share(two, 1)]);
    cast(&mut e, 0, "boomerang", target_object(two));
    resolve(&mut e);
    assert_eq!(plus_counters(&e, one), 4);
}

#[test]
fn the_fire_crystal_token_is_sacrificed_at_the_next_end_step() {
    let mut e = game(341_900);
    let crystal = cast(&mut e, 0, "the_fire_crystal", vec![]);
    resolve(&mut e);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let before = e.state.players[0].battlefield.clone();
    activate(&mut e, crystal, 0, target_object(bears));
    resolve(&mut e);
    let token = *e.state.players[0]
        .battlefield
        .iter()
        .find(|oid| !before.contains(oid))
        .unwrap();
    let copy = e.characteristics(token).unwrap();
    assert_eq!(copy.names, ["Grizzly Bears"]);
    assert!(copy.has_keyword(Keyword::Haste));
    assert!(e.state.objects[&token].is_token());
    advance_to(&mut e, 1, TurnStep::Upkeep);
    assert!(!e.state.players[0].battlefield.contains(&token));
    assert!(e.state.players[0].battlefield.contains(&bears));
}

#[test]
fn the_sibsig_ceremony_still_makes_a_zombie_if_the_creature_already_left() {
    let mut e = game(342_000);
    inject_permanent_on_battlefield(&mut e, 0, "the_sibsig_ceremony");
    let bears = cast(&mut e, 0, "grizzly_bears", vec![]);
    resolve_top(&mut e);
    cast(&mut e, 0, "boomerang", target_object(bears));
    resolve(&mut e);
    assert_eq!(zone(&e, bears), Zone::Hand);
    assert_eq!(battlefield_token_oids(&e, 0, "zombie_b_2_2_druid").len(), 1);
    // Another player's creature spell doesn't trigger it.
    advance_to(&mut e, 1, TurnStep::Main1);
    let theirs = cast(&mut e, 1, "grizzly_bears", vec![]);
    resolve(&mut e);
    assert_eq!(zone(&e, theirs), Zone::Battlefield);
}

#[test]
fn the_darkness_crystal_applies_to_everything_that_dies_with_it() {
    let mut e = game(342_100);
    let crystal = inject_permanent_on_battlefield(&mut e, 0, DARKNESS);
    inject_permanent_on_battlefield(&mut e, 0, "the_wind_crystal");
    let mine = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let theirs = [
        inject_creature_on_battlefield(&mut e, 1, "grizzly_bears"),
        inject_creature_on_battlefield(&mut e, 1, "grizzly_bears"),
    ];
    let token = inject_creature_on_battlefield(&mut e, 1, "soldier_w_1_1");
    cast(&mut e, 0, "nevinyrrals_disk", vec![]);
    resolve(&mut e);
    let disk = battlefield_object_for_card(&e, 0, "nevinyrrals_disk");
    e.state.objects.get_mut(&disk).unwrap().tapped = false;
    activate(&mut e, disk, 0, vec![]);
    resolve(&mut e);
    assert_eq!(zone(&e, crystal), Zone::Graveyard);
    assert_eq!(zone(&e, mine), Zone::Graveyard);
    assert!(theirs.iter().all(|oid| zone(&e, *oid) == Zone::Exile));
    assert!(!e.state.objects.contains_key(&token));
    // Two for each creature, each doubled by The Wind Crystal, which left in the same event.
    assert_eq!(life(&e), [28, 20]);
}

/// Rampaging Ferocidon forbids the life gain of the very event that exiles it.
#[test]
fn the_darkness_crystal_gains_nothing_when_it_exiles_what_forbids_the_gain() {
    let mut e = game(342_150);
    inject_permanent_on_battlefield(&mut e, 0, DARKNESS);
    let ferocidon = inject_creature_on_battlefield(&mut e, 1, "rampaging_ferocidon");
    cast(&mut e, 0, "murder", target_object(ferocidon));
    resolve(&mut e);
    assert_eq!(zone(&e, ferocidon), Zone::Exile);
    assert_eq!(life(&e), [20, 20]);
}

/// The Darkness Crystal with their Grizzly Bears exiled by it.
fn crystal_with_exiled_bears(seed: u64) -> (GameEngine, u32, u32) {
    let mut e = game(seed);
    let crystal = inject_permanent_on_battlefield(&mut e, 0, DARKNESS);
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast(&mut e, 0, "murder", target_object(bears));
    resolve(&mut e);
    assert_eq!(zone(&e, bears), Zone::Exile);
    assert_eq!(life(&e), [22, 20]);
    (e, crystal, bears)
}

#[test]
fn the_darkness_crystal_offers_only_the_cards_it_exiled() {
    let (mut e, crystal, bears) = crystal_with_exiled_bears(342_200);
    let other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast(&mut e, 0, "swords_to_plowshares", target_object(other));
    resolve(&mut e);
    cast(&mut e, 0, "swords_to_plowshares", target_object(own));
    resolve(&mut e);
    grant_pool(&mut e, 0);
    let legal = e.initial_response_batch();
    let offered = &legal.legal_by_player[&0].valid_targets_by_ability[&(u64::from(crystal) << 32)];
    assert_eq!(offered.groups[0].valid_exile_ids, [bears]);
    for illegal in [other, own] {
        let target = exile_target(&e, illegal);
        assert!(apply_ability(&mut e, 0, crystal, 0, target).is_err());
    }
    let graveyard = TargetRef {
        kind: TargetRefKind::Graveyard as i32,
        ..exile_target(&e, bears)[0]
    };
    assert!(apply_ability(&mut e, 0, crystal, 0, vec![graveyard]).is_err());

    // Targeting an opponent's card in exile is not a crime (CR 700.13).
    let crimes = e.state.turn_history.current.player(0).crimes_committed;
    let target = exile_target(&e, bears);
    activate(&mut e, crystal, 0, target);
    assert_eq!(
        e.state.turn_history.current.player(0).crimes_committed,
        crimes
    );
    resolve(&mut e);
    assert_eq!(zone(&e, bears), Zone::Battlefield);
    assert_eq!(e.characteristics(bears).unwrap().controller, 0);
    assert!(e.state.objects[&bears].tapped);
    assert_eq!(plus_counters(&e, bears), 2);
    // It is a new object: dying again puts it into its owner's graveyard.
    cast(&mut e, 0, "murder", target_object(bears));
    resolve(&mut e);
    assert_eq!(zone(&e, bears), Zone::Graveyard);
}

#[test]
fn the_darkness_crystal_ability_outlives_its_source_but_a_new_crystal_forgets() {
    let (mut e, crystal, bears) = crystal_with_exiled_bears(342_300);
    let target = exile_target(&e, bears);
    activate(&mut e, crystal, 0, target);
    cast(&mut e, 0, "boomerang", target_object(crystal));
    resolve(&mut e);
    assert_eq!(zone(&e, crystal), Zone::Hand);
    assert_eq!(zone(&e, bears), Zone::Battlefield);

    let (mut e, crystal, bears) = crystal_with_exiled_bears(342_301);
    cast(&mut e, 0, "boomerang", target_object(crystal));
    resolve(&mut e);
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, DARKNESS);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap();
    resolve(&mut e);
    assert_eq!(zone(&e, crystal), Zone::Battlefield);
    grant_pool(&mut e, 0);
    let target = exile_target(&e, bears);
    assert!(apply_ability(&mut e, 0, crystal, 0, target).is_err());
}

#[test]
fn a_plain_exile_replacement_applies_before_the_darkness_crystal() {
    let mut e = game(342_400);
    inject_permanent_on_battlefield(&mut e, 0, DARKNESS);
    inject_permanent_on_battlefield(&mut e, 1, "rest_in_peace");
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast(&mut e, 0, "murder", target_object(bears));
    resolve(&mut e);
    assert_eq!(zone(&e, bears), Zone::Exile);
    assert_eq!(life(&e), [20, 20]);
}
