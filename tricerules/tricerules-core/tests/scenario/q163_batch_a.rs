//! Actual-card scenarios for the queue-v163 cohorts.
//!
//! * `q163-01-amass-zombies`: Invading Manticore, Lazotep Reaver, Aven Eternal.
//! * `q163-02-exile-graveyard-three`: Decompose, Rapid Decay, Scarab Feast.
//! * `q163-03-discard-sorcery-speed`: Cat Burglar, Vodalian Hypnotist, Wall of Distortion.
//!
//! Every expected value comes from the pinned printed Oracle text or the Comprehensive Rules.
use super::helpers::{activate_first_from_hand, first_player_mana, mana_gift};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{Color, CounterKind, Keyword};
use tricerules_core::{EngineError, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    AbilitySourceZone, ActivateAbility, ChoiceKind, ResolutionChoiceRequired, RuledCommand,
    RuledEventBatch, TargetRef,
};

fn target_objects(objects: &[u32]) -> Vec<TargetRef> {
    objects
        .iter()
        .map(|object_id| TargetRef {
            object_id: *object_id,
            ..Default::default()
        })
        .collect()
}

fn game(seed: u64, ours: &[&str], theirs: &[&str]) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("swamp", ours), deck_with("forest", theirs)]),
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

fn seat_library_top(engine: &mut GameEngine, player: usize, cards: &[&str]) -> Vec<u32> {
    engine.state.players[player].library.clear();
    let ids: Vec<u32> = cards
        .iter()
        .map(|card| inject_library_card(engine, player, card))
        .collect();
    engine.state.players[player]
        .library
        .retain(|object| !ids.contains(object));
    for id in ids.iter().rev() {
        engine.state.players[player].library.push_front(*id);
    }
    ids
}

fn move_graveyard_card_to_exile(engine: &mut GameEngine, player: usize, object: u32) {
    engine.state.players[player]
        .graveyard
        .retain(|candidate| *candidate != object);
    engine.state.players[player].exile.push(object);
    engine.state.objects.get_mut(&object).expect("object").zone = Zone::Exile;
    *engine
        .state
        .zone_change_generation
        .entry(object)
        .or_default() += 1;
}

#[test]
fn q163_canary_simplest_lazotep_reaver_amasses_zombies_on_entry() {
    let mut engine = game(163_010_001, &[], &[]);
    cast_from_hand(
        &mut engine,
        0,
        "lazotep_reaver",
        mana_gift(0, 0, 1, 0, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    let reaver = battlefield_object_for_card(&engine, 0, "lazotep_reaver");
    assert_eq!(
        (
            engine.effective_power(reaver),
            engine.effective_toughness(reaver),
        ),
        (Some(1), Some(2)),
        "printed 1/2 body"
    );
    let armies = battlefield_token_oids(&engine, 0, "zombie_army_b_0_0");
    let [army] = armies.as_slice() else {
        panic!("Amass Zombies 1 must create exactly one Zombie Army token");
    };
    let object = &engine.state.objects[army];
    assert_eq!(object.owner, 0);
    assert_eq!(object.controller, 0);
    assert_eq!(
        object.counter_count(CounterKind::PlusOnePlusOne),
        1,
        "amass Zombies 1 puts one +1/+1 counter on the Army"
    );
    let characteristics = engine.characteristics(*army).expect("Army characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Army"));
    assert!(characteristics.has_type("Zombie"));
    assert_eq!(characteristics.colors, [Color::Black]);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(1), Some(1))
    );
    assert!(
        battlefield_token_oids(&engine, 1, "zombie_army_b_0_0").is_empty(),
        "only the resolving controller creates an Army"
    );
}

#[test]
fn q163_canary_simplest_decompose_exiles_up_to_three_from_one_graveyard() {
    let mut engine = game(163_011_001, &[], &[]);
    let first = inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    let second = inject_graveyard_card(&mut engine, 0, "storm_crow");
    let third = inject_graveyard_card(&mut engine, 0, "hill_giant");
    let untouched = inject_graveyard_card(&mut engine, 0, "forest");
    cast_from_hand(
        &mut engine,
        0,
        "decompose",
        mana_gift(0, 0, 1, 0, 0, 1),
        target_objects(&[first, second, third]),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    for object in [first, second, third] {
        assert_eq!(engine.state.objects[&object].zone, Zone::Exile);
        assert!(engine.state.players[0].exile.contains(&object));
        assert!(!engine.state.players[0].graveyard.contains(&object));
    }
    assert_eq!(
        engine.state.objects[&untouched].zone,
        Zone::Graveyard,
        "only the targeted cards are exiled"
    );
    assert_eq!(
        count_card_id_in_graveyard(&engine, 0, "decompose"),
        1,
        "the sorcery resolves to its owner's graveyard"
    );
}

#[test]
fn q163_canary_simplest_vodalian_hypnotist_discards_at_sorcery_speed() {
    let mut engine = game(163_012_001, &[], &[]);
    cast_from_hand(
        &mut engine,
        0,
        "vodalian_hypnotist",
        mana_gift(0, 1, 0, 0, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    let hypnotist = battlefield_object_for_card(&engine, 0, "vodalian_hypnotist");
    assert_eq!(
        (
            engine.effective_power(hypnotist),
            engine.effective_toughness(hypnotist),
        ),
        (Some(1), Some(1)),
        "printed 1/1 body"
    );
    let cleared = std::mem::take(&mut engine.state.players[1].hand);
    engine.state.players[1].library.extend(cleared);
    let discarded = inject_card_into_hand(&mut engine, 1, "grizzly_bears");
    let ours_before = engine.state.players[0].hand.clone();
    engine
        .state
        .objects
        .get_mut(&hypnotist)
        .expect("hypnotist")
        .summoning_sick = false;
    give_mana(&mut engine, 0, mana_gift(0, 0, 1, 0, 0, 2));
    apply_ability(&mut engine, 0, hypnotist, 0, target_player(1)).expect("activate {2}{B}, {T}");
    assert!(engine.state.objects[&hypnotist].tapped, "Tap is a cost");
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact activation cost"
    );
    let batch = pass_both_players_with_batch(&mut engine);
    let choice = resolve_to_choice(&mut engine, batch);
    assert_eq!(
        choice.deciding_player_id, 1,
        "the targeted player chooses their own discard"
    );
    assert_eq!(choice.choice_kind(), ChoiceKind::HandCards);
    assert_eq!(choice.candidate_object_ids, vec![discarded]);
    engine
        .apply_scenario_command(1, &submit_resolution_choice(vec![discarded]))
        .expect("opponent discards the chosen card");
    assert_eq!(engine.state.objects[&discarded].zone, Zone::Graveyard);
    assert!(engine.state.players[1].hand.is_empty());
    assert_eq!(engine.state.players[0].hand, ours_before);
    assert!(engine.state.stack.is_empty());
}

#[test]
fn q163_canary_hardest_aven_eternal_flies_and_amasses_zombies() {
    let mut engine = game(163_010_002, &[], &[]);
    cast_from_hand(
        &mut engine,
        0,
        "aven_eternal",
        mana_gift(0, 1, 0, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    let aven = battlefield_object_for_card(&engine, 0, "aven_eternal");
    assert_eq!(
        (
            engine.effective_power(aven),
            engine.effective_toughness(aven),
        ),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );
    assert!(
        engine.effective_has_keyword(aven, Keyword::Flying),
        "printed Flying"
    );
    let armies = battlefield_token_oids(&engine, 0, "zombie_army_b_0_0");
    let [army] = armies.as_slice() else {
        panic!("Amass Zombies 1 must create exactly one Zombie Army token");
    };
    assert_eq!(
        engine.state.objects[army].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    let characteristics = engine.characteristics(*army).expect("Army characteristics");
    assert!(characteristics.has_type("Army"));
    assert!(characteristics.has_type("Zombie"));
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(1), Some(1))
    );
}

#[test]
fn q163_canary_hardest_rapid_decay_exiles_remaining_targets_and_cycles() {
    let mut engine = game(163_011_002, &[], &[]);
    let stale = inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    let remaining = inject_graveyard_card(&mut engine, 0, "storm_crow");
    let untouched = inject_graveyard_card(&mut engine, 0, "hill_giant");
    cast_from_hand(
        &mut engine,
        0,
        "rapid_decay",
        mana_gift(0, 0, 1, 0, 0, 1),
        target_objects(&[stale, remaining]),
    );
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    assert_eq!(engine.state.stack.len(), 1);
    move_graveyard_card_to_exile(&mut engine, 0, stale);
    let stale_generation = engine.state.zone_change_generation[&stale];
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.zone_change_generation[&stale], stale_generation,
        "the already-exiled stale target is not moved again"
    );
    assert_eq!(
        engine.state.objects[&remaining].zone,
        Zone::Exile,
        "the remaining legal target is still exiled (2004-10-04 ruling)"
    );
    assert_eq!(engine.state.objects[&untouched].zone, Zone::Graveyard);
    assert_eq!(count_card_id_in_graveyard(&engine, 0, "rapid_decay"), 1);
    assert!(engine.state.stack.is_empty());

    let mut cycle_engine = game(163_011_003, &[], &[]);
    let card = inject_card_into_hand(&mut cycle_engine, 0, "rapid_decay");
    let drawn = seat_library_top(&mut cycle_engine, 0, &["grizzly_bears"])[0];
    let hand_before = cycle_engine.state.players[0].hand.len();
    let opponent_hand = cycle_engine.state.players[1].hand.clone();
    give_mana(&mut cycle_engine, 0, mana_gift(0, 0, 0, 0, 0, 2));
    cycle_engine
        .apply_scenario_command(0, &activate_first_from_hand(&cycle_engine, card))
        .expect("cycle Rapid Decay for {2}");
    assert_eq!(
        cycle_engine.state.objects[&card].zone,
        Zone::Graveyard,
        "cycling discards the card as a cost"
    );
    assert_eq!(first_player_mana(&cycle_engine), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut cycle_engine);
    assert_eq!(cycle_engine.state.objects[&drawn].zone, Zone::Hand);
    assert_eq!(cycle_engine.state.players[0].hand.len(), hand_before);
    assert_eq!(cycle_engine.state.players[1].hand, opponent_hand);
    assert!(cycle_engine.state.stack.is_empty());
}

#[test]
fn q163_canary_hardest_wall_of_distortion_defends_and_discards_at_sorcery_speed() {
    let mut engine = game(163_012_002, &[], &[]);
    cast_from_hand(
        &mut engine,
        0,
        "wall_of_distortion",
        mana_gift(0, 0, 2, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    let wall = battlefield_object_for_card(&engine, 0, "wall_of_distortion");
    assert_eq!(
        (
            engine.effective_power(wall),
            engine.effective_toughness(wall)
        ),
        (Some(1), Some(3)),
        "printed 1/3 body"
    );
    assert!(
        engine.effective_has_keyword(wall, Keyword::Defender),
        "printed Defender"
    );
    let cleared = std::mem::take(&mut engine.state.players[1].hand);
    engine.state.players[1].library.extend(cleared);
    let discarded = inject_card_into_hand(&mut engine, 1, "grizzly_bears");
    engine
        .state
        .objects
        .get_mut(&wall)
        .expect("wall")
        .summoning_sick = false;
    give_mana(&mut engine, 0, mana_gift(0, 0, 1, 0, 0, 2));
    apply_ability(&mut engine, 0, wall, 0, target_player(1)).expect("activate {2}{B}, {T}");
    assert!(engine.state.objects[&wall].tapped, "Tap is a cost");
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact activation cost"
    );
    let batch = pass_both_players_with_batch(&mut engine);
    let choice = resolve_to_choice(&mut engine, batch);
    assert_eq!(choice.deciding_player_id, 1);
    assert_eq!(choice.candidate_object_ids, vec![discarded]);
    engine
        .apply_scenario_command(1, &submit_resolution_choice(vec![discarded]))
        .expect("opponent discards the chosen card");
    assert_eq!(engine.state.objects[&discarded].zone, Zone::Graveyard);
    assert!(engine.state.players[1].hand.is_empty());
    assert!(engine.state.stack.is_empty());

    let mut combat = game(163_012_003, &[], &[]);
    let defender = inject_creature_on_battlefield(&mut combat, 0, "wall_of_distortion");
    let _attacker = inject_creature_on_battlefield(&mut combat, 0, "grizzly_bears");
    combat
        .apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut combat);
    assert_eq!(
        combat.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers
    );
    let error = combat
        .apply_scenario_command(0, &declare_attackers(vec![defender]))
        .expect_err("Defender prevents attacking");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert!(combat.state.players[0].battlefield.contains(&defender));
}

#[test]
fn q163_amass_zombies_cards_cast_and_amass_on_entry() {
    let cases = [
        (
            "lazotep_reaver",
            mana_gift(0, 0, 1, 0, 0, 1),
            1,
            2,
            1,
            false,
        ),
        (
            "invading_manticore",
            mana_gift(0, 0, 0, 1, 0, 5),
            4,
            5,
            2,
            false,
        ),
        ("aven_eternal", mana_gift(0, 1, 0, 0, 0, 2), 2, 2, 1, true),
    ];
    for (index, (id, gift, power, toughness, amass, flying)) in cases.into_iter().enumerate() {
        let mut engine = game(163_020_000 + index as u64, &[], &[]);
        cast_from_hand(&mut engine, 0, id, gift, vec![]);
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            first_player_mana(&engine),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact printed mana cost"
        );
        let source = battlefield_object_for_card(&engine, 0, id);
        assert_eq!(
            (
                engine.effective_power(source),
                engine.effective_toughness(source)
            ),
            (Some(power), Some(toughness)),
            "{id}: printed body"
        );
        assert_eq!(
            engine.effective_has_keyword(source, Keyword::Flying),
            flying,
            "{id}: printed flying presence"
        );
        let armies = battlefield_token_oids(&engine, 0, "zombie_army_b_0_0");
        let [army] = armies.as_slice() else {
            panic!("{id}: exactly one Zombie Army token");
        };
        assert_eq!(engine.state.objects[army].owner, 0, "{id}");
        assert_eq!(engine.state.objects[army].controller, 0, "{id}");
        assert_eq!(
            engine.state.objects[army].counter_count(CounterKind::PlusOnePlusOne),
            amass,
            "{id}: amass Zombies {amass} places exactly {amass} +1/+1 counters"
        );
        let characteristics = engine.characteristics(*army).expect("Army characteristics");
        assert!(characteristics.is_creature(), "{id}");
        assert!(characteristics.has_type("Army"), "{id}");
        assert!(characteristics.has_type("Zombie"), "{id}");
        assert_eq!(characteristics.colors, [Color::Black], "{id}");
        assert_eq!(
            (characteristics.power, characteristics.toughness),
            (Some(amass), Some(amass)),
            "{id}: Army base 0/0 plus its counters"
        );
        assert!(
            battlefield_token_oids(&engine, 1, "zombie_army_b_0_0").is_empty(),
            "{id}: opponent does not create an Army"
        );
    }
}

#[test]
fn q163_amass_zombies_existing_and_multiple_army_choices() {
    // A non-Zombie Army is chosen when it is the only Army, gets the counters, and becomes a
    // Zombie in addition to its other types without creating a new token.
    let mut engine = game(163_021_001, &[], &[]);
    let goblin_army = inject_creature_on_battlefield(&mut engine, 0, "goblin_army_b_0_0");
    engine
        .state
        .objects
        .get_mut(&goblin_army)
        .expect("Goblin Army")
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    cast_from_hand(
        &mut engine,
        0,
        "invading_manticore",
        mana_gift(0, 0, 0, 1, 0, 5),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert!(
        battlefield_token_oids(&engine, 0, "zombie_army_b_0_0").is_empty(),
        "an existing Army is chosen instead of creating a token"
    );
    assert_eq!(
        engine.state.objects[&goblin_army].counter_count(CounterKind::PlusOnePlusOne),
        3,
        "amass Zombies 2 adds two counters to the existing Army"
    );
    let characteristics = engine
        .characteristics(goblin_army)
        .expect("Goblin Army characteristics");
    assert!(characteristics.has_type("Army"));
    assert!(characteristics.has_type("Goblin"));
    assert!(
        characteristics.has_type("Zombie"),
        "the non-Zombie Army becomes a Zombie in addition to its other types"
    );

    // Multiple Armies require a public controller choice; the unchosen Army is untouched.
    let mut choice_engine = game(163_021_002, &[], &[]);
    let goblin = inject_creature_on_battlefield(&mut choice_engine, 0, "goblin_army_b_0_0");
    let zombie = inject_creature_on_battlefield(&mut choice_engine, 0, "zombie_army_b_0_0");
    choice_engine
        .state
        .objects
        .get_mut(&goblin)
        .expect("Goblin Army")
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    choice_engine
        .state
        .objects
        .get_mut(&zombie)
        .expect("Zombie Army")
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    cast_from_hand(
        &mut choice_engine,
        0,
        "aven_eternal",
        mana_gift(0, 1, 0, 0, 0, 2),
        vec![],
    );
    for _ in 0..6 {
        if choice_engine.state.pending_resolution.is_some() {
            break;
        }
        pass_both_players(&mut choice_engine);
    }
    let pending = choice_engine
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
    *choice_engine
        .state
        .zone_change_generation
        .entry(zombie)
        .or_insert(0) += 1;
    assert!(
        choice_engine
            .apply_scenario_command(0, &submit_resolution_choice(vec![zombie]))
            .is_err(),
        "a stale Army choice is rejected"
    );
    assert!(
        choice_engine.state.pending_resolution.is_some(),
        "a rejected stale choice keeps the pending choice open"
    );
    choice_engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![goblin]))
        .expect("choose the Goblin Army");
    assert_eq!(
        choice_engine.state.objects[&goblin].counter_count(CounterKind::PlusOnePlusOne),
        2,
        "the chosen Army receives amass Zombies 1"
    );
    assert_eq!(
        choice_engine.state.objects[&zombie].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "the unchosen Army is untouched"
    );
    assert!(choice_engine
        .characteristics(goblin)
        .expect("chosen Army")
        .has_type("Zombie"));

    // An opponent's Army is not chosen; the resolving controller creates and amasses its own.
    let mut scope_engine = game(163_021_003, &[], &[]);
    let opposing_army = inject_creature_on_battlefield(&mut scope_engine, 1, "zombie_army_b_0_0");
    cast_from_hand(
        &mut scope_engine,
        0,
        "lazotep_reaver",
        mana_gift(0, 0, 1, 0, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut scope_engine);
    let ours = battlefield_token_oids(&scope_engine, 0, "zombie_army_b_0_0");
    assert_eq!(ours.len(), 1, "the controller creates its own Army");
    assert_eq!(
        scope_engine.state.objects[&ours[0]].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        scope_engine.state.objects[&opposing_army].counter_count(CounterKind::PlusOnePlusOne),
        0,
        "the opponent's Army is not chosen or modified"
    );
}

#[test]
fn q163_exile_graveyard_three_cards_exile_up_to_three_and_cycle() {
    let cases = [
        ("decompose", mana_gift(0, 0, 1, 0, 0, 1), None),
        (
            "rapid_decay",
            mana_gift(0, 0, 1, 0, 0, 1),
            Some(mana_gift(0, 0, 0, 0, 0, 2)),
        ),
        (
            "scarab_feast",
            mana_gift(0, 0, 1, 0, 0, 0),
            Some(mana_gift(0, 0, 1, 0, 0, 0)),
        ),
    ];
    for (index, (id, gift, cycle_gift)) in cases.into_iter().enumerate() {
        // Cast with one target from the opponent's graveyard; any graveyard is legal.
        let mut engine = game(163_022_000 + index as u64, &[], &[]);
        let target = inject_graveyard_card(&mut engine, 1, "grizzly_bears");
        let bystander = inject_graveyard_card(&mut engine, 0, "forest");
        cast_from_hand(&mut engine, 0, id, gift, target_object(target));
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            first_player_mana(&engine),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact printed cost"
        );
        assert_eq!(
            engine.state.objects[&target].zone,
            Zone::Exile,
            "{id}: the opponent's targeted graveyard card is exiled"
        );
        assert_eq!(
            engine.state.objects[&bystander].zone,
            Zone::Graveyard,
            "{id}: an untargeted card is untouched"
        );
        assert_eq!(count_card_id_in_graveyard(&engine, 0, id), 1, "{id}");
        assert!(engine.state.stack.is_empty(), "{id}");

        // Cast with no targets (legal for "up to three").
        let mut zero_engine = game(163_022_100 + index as u64, &[], &[]);
        let untouched = inject_graveyard_card(&mut zero_engine, 0, "grizzly_bears");
        cast_from_hand(&mut zero_engine, 0, id, gift, vec![]);
        resolve_entire_stack_two_player(&mut zero_engine);
        assert_eq!(
            zero_engine.state.objects[&untouched].zone,
            Zone::Graveyard,
            "{id}: zero targets exiles nothing"
        );
        assert_eq!(count_card_id_in_graveyard(&zero_engine, 0, id), 1, "{id}");

        if let Some(cycle_cost) = cycle_gift {
            let mut cycle_engine = game(163_022_200 + index as u64, &[], &[]);
            let card = inject_card_into_hand(&mut cycle_engine, 0, id);
            let drawn = seat_library_top(&mut cycle_engine, 0, &["grizzly_bears"])[0];
            let hand_before = cycle_engine.state.players[0].hand.len();
            let opponent_hand = cycle_engine.state.players[1].hand.clone();
            give_mana(&mut cycle_engine, 0, cycle_cost);
            cycle_engine
                .apply_scenario_command(0, &activate_first_from_hand(&cycle_engine, card))
                .unwrap_or_else(|error| panic!("{id}: cycle: {error:?}"));
            assert_eq!(
                cycle_engine.state.objects[&card].zone,
                Zone::Graveyard,
                "{id}: cycling discards itself"
            );
            assert_eq!(
                first_player_mana(&cycle_engine),
                (0, 0, 0, 0, 0, 0),
                "{id}: exact cycling cost"
            );
            resolve_entire_stack_two_player(&mut cycle_engine);
            assert_eq!(
                cycle_engine.state.objects[&drawn].zone,
                Zone::Hand,
                "{id}: cycling draws one"
            );
            assert_eq!(
                cycle_engine.state.players[0].hand.len(),
                hand_before,
                "{id}: cycling is one-for-one"
            );
            assert_eq!(
                cycle_engine.state.players[1].hand, opponent_hand,
                "{id}: opponent hand unchanged"
            );
            assert!(cycle_engine.state.stack.is_empty(), "{id}");
        }
    }
}

#[test]
fn q163_exile_graveyard_three_cards_reject_illegal_and_stale_paths() {
    let costs = [
        ("decompose", mana_gift(0, 0, 1, 0, 0, 1)),
        ("rapid_decay", mana_gift(0, 0, 1, 0, 0, 1)),
        ("scarab_feast", mana_gift(0, 0, 1, 0, 0, 0)),
    ];
    for (index, (id, gift)) in costs.iter().copied().enumerate() {
        // Four targets exceeds the printed up-to-three bound and is rejected atomically.
        let mut four_engine = game(163_023_000 + index as u64, &[], &[]);
        let four: Vec<u32> = ["grizzly_bears", "storm_crow", "hill_giant", "forest"]
            .into_iter()
            .map(|card| inject_graveyard_card(&mut four_engine, 0, card))
            .collect();
        let object = inject_card_into_hand(&mut four_engine, 0, id);
        give_mana(&mut four_engine, 0, gift);
        let before = first_player_mana(&four_engine);
        let hand_before = four_engine.state.players[0].hand.clone();
        let slot = hand_index_for_card(&four_engine, 0, id);
        let error = four_engine
            .apply_scenario_command(0, &cast_spell(slot, target_objects(&four)))
            .expect_err("four targets must be rejected");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert_eq!(
            first_player_mana(&four_engine),
            before,
            "{id}: rejected cast spends no mana"
        );
        assert_eq!(
            four_engine.state.players[0].hand, hand_before,
            "{id}: rejected cast keeps the card in hand"
        );
        assert_eq!(four_engine.state.objects[&object].zone, Zone::Hand, "{id}");
        assert!(four_engine.state.stack.is_empty(), "{id}");

        // Targets from two different graveyards violate the single-graveyard relation.
        let mut mixed_engine = game(163_023_100 + index as u64, &[], &[]);
        let ours = inject_graveyard_card(&mut mixed_engine, 0, "grizzly_bears");
        let theirs = inject_graveyard_card(&mut mixed_engine, 1, "storm_crow");
        let object = inject_card_into_hand(&mut mixed_engine, 0, id);
        give_mana(&mut mixed_engine, 0, gift);
        let before = first_player_mana(&mixed_engine);
        let hand_before = mixed_engine.state.players[0].hand.clone();
        let slot = hand_index_for_card(&mixed_engine, 0, id);
        let error = mixed_engine
            .apply_scenario_command(0, &cast_spell(slot, target_objects(&[ours, theirs])))
            .expect_err("mixed graveyards must be rejected");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert_eq!(
            first_player_mana(&mixed_engine),
            before,
            "{id}: rejected mixed cast spends no mana"
        );
        assert_eq!(mixed_engine.state.players[0].hand, hand_before, "{id}");
        assert_eq!(mixed_engine.state.objects[&object].zone, Zone::Hand, "{id}");
        assert!(mixed_engine.state.stack.is_empty(), "{id}");

        // A battlefield permanent is not a card in a graveyard.
        let mut wrong_engine = game(163_023_200 + index as u64, &[], &[]);
        let bear = inject_creature_on_battlefield(&mut wrong_engine, 0, "grizzly_bears");
        let object = inject_card_into_hand(&mut wrong_engine, 0, id);
        give_mana(&mut wrong_engine, 0, gift);
        let before = first_player_mana(&wrong_engine);
        let hand_before = wrong_engine.state.players[0].hand.clone();
        let slot = hand_index_for_card(&wrong_engine, 0, id);
        let error = wrong_engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(bear)))
            .expect_err("battlefield permanent is not a graveyard target");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert_eq!(
            first_player_mana(&wrong_engine),
            before,
            "{id}: rejected target spends no mana"
        );
        assert_eq!(wrong_engine.state.players[0].hand, hand_before, "{id}");
        assert_eq!(wrong_engine.state.objects[&object].zone, Zone::Hand, "{id}");
        assert!(wrong_engine.state.stack.is_empty(), "{id}");

        // All targets leaving the graveyard before resolution makes the spell fizzle cleanly.
        let mut fizzle_engine = game(163_023_300 + index as u64, &[], &[]);
        let only = inject_graveyard_card(&mut fizzle_engine, 0, "grizzly_bears");
        let spell = inject_card_into_hand(&mut fizzle_engine, 0, id);
        give_mana(&mut fizzle_engine, 0, gift);
        let slot = hand_index_for_card(&fizzle_engine, 0, id);
        fizzle_engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(only)))
            .expect("cast at the sole graveyard card");
        move_graveyard_card_to_exile(&mut fizzle_engine, 0, only);
        let generation = fizzle_engine.state.zone_change_generation[&only];
        resolve_entire_stack_two_player(&mut fizzle_engine);
        assert_eq!(
            fizzle_engine.state.zone_change_generation[&only], generation,
            "{id}: a stale sole target is not moved again"
        );
        assert_eq!(
            fizzle_engine.state.objects[&spell].zone,
            Zone::Graveyard,
            "{id}: the fizzled spell still goes to the graveyard"
        );
        assert!(fizzle_engine.state.stack.is_empty(), "{id}");

        // A mixed stale/legal target list still exiles the remaining legal target.
        let mut partial_engine = game(163_023_400 + index as u64, &[], &[]);
        let stale = inject_graveyard_card(&mut partial_engine, 0, "grizzly_bears");
        let remaining = inject_graveyard_card(&mut partial_engine, 0, "storm_crow");
        let spell = inject_card_into_hand(&mut partial_engine, 0, id);
        give_mana(&mut partial_engine, 0, gift);
        let slot = hand_index_for_card(&partial_engine, 0, id);
        partial_engine
            .apply_scenario_command(0, &cast_spell(slot, target_objects(&[stale, remaining])))
            .expect("cast at two graveyard cards");
        move_graveyard_card_to_exile(&mut partial_engine, 0, stale);
        let stale_generation = partial_engine.state.zone_change_generation[&stale];
        resolve_entire_stack_two_player(&mut partial_engine);
        assert_eq!(
            partial_engine.state.zone_change_generation[&stale], stale_generation,
            "{id}: stale target unchanged"
        );
        assert_eq!(
            partial_engine.state.objects[&remaining].zone,
            Zone::Exile,
            "{id}: remaining legal target is still exiled"
        );
        assert_eq!(partial_engine.state.objects[&spell].zone, Zone::Graveyard);
    }

    // Underfunded cycling for both cycling cards is rejected atomically.
    for (index, (id, gift)) in [
        ("rapid_decay", mana_gift(0, 0, 0, 0, 0, 1)),
        ("scarab_feast", mana_gift(0, 0, 0, 0, 0, 0)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut engine = game(163_023_500 + index as u64, &[], &[]);
        let card = inject_card_into_hand(&mut engine, 0, id);
        let hand_before = engine.state.players[0].hand.clone();
        give_mana(&mut engine, 0, gift);
        let before = first_player_mana(&engine);
        let error = engine
            .apply_scenario_command(0, &activate_first_from_hand(&engine, card))
            .expect_err("underfunded cycling must be rejected");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert_eq!(
            first_player_mana(&engine),
            before,
            "{id}: rejected cycling spends nothing"
        );
        assert_eq!(
            engine.state.players[0].hand, hand_before,
            "{id}: rejected cycling keeps the card in hand"
        );
        assert_eq!(engine.state.objects[&card].zone, Zone::Hand, "{id}");
        assert!(engine.state.stack.is_empty(), "{id}");
    }

    // Cycling exists only from hand: a card in the graveyard has no activatable cycling ability.
    let mut graveyard_engine = game(163_023_600, &[], &[]);
    let grave_card = inject_graveyard_card(&mut graveyard_engine, 0, "rapid_decay");
    give_mana(&mut graveyard_engine, 0, mana_gift(0, 0, 0, 0, 0, 2));
    let command = RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: grave_card,
            source_zone: AbilitySourceZone::Graveyard as i32,
            expected_zone_change_generation: 0,
            ability_index: 0,
            ..Default::default()
        })),
    };
    assert!(
        graveyard_engine
            .apply_scenario_command(0, &command)
            .is_err(),
        "cycling is not activatable from the graveyard"
    );
    assert!(graveyard_engine.state.stack.is_empty());
    assert_eq!(
        graveyard_engine.state.objects[&grave_card].zone,
        Zone::Graveyard
    );
}

#[test]
fn q163_discard_sorcery_speed_cards_cast_and_discard() {
    let cases = [
        ("cat_burglar", mana_gift(0, 0, 1, 0, 0, 3), 2, 2, false),
        (
            "vodalian_hypnotist",
            mana_gift(0, 1, 0, 0, 0, 1),
            1,
            1,
            false,
        ),
        (
            "wall_of_distortion",
            mana_gift(0, 0, 2, 0, 0, 2),
            1,
            3,
            true,
        ),
    ];
    for (index, (id, gift, power, toughness, defender)) in cases.into_iter().enumerate() {
        let mut engine = game(163_024_000 + index as u64, &[], &[]);
        cast_from_hand(&mut engine, 0, id, gift, vec![]);
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            first_player_mana(&engine),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact printed cast cost"
        );
        let source = battlefield_object_for_card(&engine, 0, id);
        assert_eq!(
            (
                engine.effective_power(source),
                engine.effective_toughness(source)
            ),
            (Some(power), Some(toughness)),
            "{id}: printed body"
        );
        assert_eq!(
            engine.effective_has_keyword(source, Keyword::Defender),
            defender,
            "{id}: printed Defender presence"
        );
        let cleared = std::mem::take(&mut engine.state.players[1].hand);
        engine.state.players[1].library.extend(cleared);
        let discarded = inject_card_into_hand(&mut engine, 1, "grizzly_bears");
        let ours_before = engine.state.players[0].hand.clone();
        engine
            .state
            .objects
            .get_mut(&source)
            .expect("creature")
            .summoning_sick = false;
        give_mana(&mut engine, 0, mana_gift(0, 0, 1, 0, 0, 2));
        apply_ability(&mut engine, 0, source, 0, target_player(1))
            .unwrap_or_else(|error| panic!("{id}: activate: {error:?}"));
        assert!(
            engine.state.objects[&source].tapped,
            "{id}: tapping is part of the cost"
        );
        assert_eq!(
            first_player_mana(&engine),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact activation cost"
        );
        let batch = pass_both_players_with_batch(&mut engine);
        let choice = resolve_to_choice(&mut engine, batch);
        assert_eq!(choice.deciding_player_id, 1, "{id}");
        assert_eq!(choice.choice_kind(), ChoiceKind::HandCards, "{id}");
        assert_eq!(choice.candidate_object_ids, vec![discarded], "{id}");
        engine
            .apply_scenario_command(1, &submit_resolution_choice(vec![discarded]))
            .unwrap_or_else(|error| panic!("{id}: discard: {error:?}"));
        assert_eq!(
            engine.state.objects[&discarded].zone,
            Zone::Graveyard,
            "{id}: target player discards the chosen card"
        );
        assert!(engine.state.players[1].hand.is_empty(), "{id}");
        assert_eq!(
            engine.state.players[0].hand, ours_before,
            "{id}: the controller's hand is unchanged"
        );
        assert!(engine.state.stack.is_empty(), "{id}");
    }
}

#[test]
fn q163_discard_sorcery_speed_cards_self_target_empty_hand_and_restrictions() {
    let cases = [
        ("cat_burglar", 2, 2, false),
        ("vodalian_hypnotist", 1, 1, false),
        ("wall_of_distortion", 1, 3, true),
    ];
    for (index, (id, _power, _toughness, defender)) in cases.into_iter().enumerate() {
        // Targeting the controller is legal; that player chooses their own discard.
        let mut self_engine = game(163_025_000 + index as u64, &[], &[]);
        let source = inject_creature_on_battlefield(&mut self_engine, 0, id);
        let hand_cards = std::mem::take(&mut self_engine.state.players[0].hand);
        self_engine.state.players[0].library.extend(hand_cards);
        let discarded = inject_card_into_hand(&mut self_engine, 0, "grizzly_bears");
        give_mana(&mut self_engine, 0, mana_gift(0, 0, 1, 0, 0, 2));
        apply_ability(&mut self_engine, 0, source, 0, target_player(0))
            .unwrap_or_else(|error| panic!("{id}: self target: {error:?}"));
        let batch = pass_both_players_with_batch(&mut self_engine);
        let choice = resolve_to_choice(&mut self_engine, batch);
        assert_eq!(choice.deciding_player_id, 0, "{id}");
        assert!(choice.candidate_object_ids.contains(&discarded), "{id}");
        self_engine
            .apply_scenario_command(0, &submit_resolution_choice(vec![discarded]))
            .expect("controller discards own card");
        assert_eq!(self_engine.state.objects[&discarded].zone, Zone::Graveyard);
        assert!(self_engine.state.players[0].hand.is_empty(), "{id}");

        // An empty target hand still resolves cleanly.
        let mut empty_engine = game(163_025_100 + index as u64, &[], &[]);
        let source = inject_creature_on_battlefield(&mut empty_engine, 0, id);
        let empty_hand = std::mem::take(&mut empty_engine.state.players[1].hand);
        empty_engine.state.players[1].library.extend(empty_hand);
        give_mana(&mut empty_engine, 0, mana_gift(0, 0, 1, 0, 0, 2));
        apply_ability(&mut empty_engine, 0, source, 0, target_player(1))
            .expect("activate at an empty hand");
        resolve_entire_stack_two_player(&mut empty_engine);
        assert!(empty_engine.state.players[1].hand.is_empty(), "{id}");
        assert!(empty_engine.state.stack.is_empty(), "{id}");
        assert_eq!(
            empty_engine.state.objects[&source].zone,
            Zone::Battlefield,
            "{id}"
        );

        // The ability rejects combat timing because it is sorcery-speed only.
        let mut timing_engine = game(163_025_200 + index as u64, &[], &[]);
        let source = inject_creature_on_battlefield(&mut timing_engine, 0, id);
        let _bear = inject_creature_on_battlefield(&mut timing_engine, 0, "grizzly_bears");
        timing_engine
            .apply_scenario_command(0, &primitive_yield())
            .expect("main1 to beginning of combat");
        pass_both_players(&mut timing_engine);
        assert_eq!(
            timing_engine.state.turn_step,
            tricerules_core::TurnStep::DeclareAttackers,
            "{id}"
        );
        give_mana(&mut timing_engine, 0, mana_gift(0, 0, 1, 0, 0, 2));
        let before = first_player_mana(&timing_engine);
        let error = apply_ability(&mut timing_engine, 0, source, 0, target_player(1))
            .expect_err("sorcery-speed activation must be rejected in combat");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert_eq!(
            first_player_mana(&timing_engine),
            before,
            "{id}: pays nothing"
        );
        assert!(!timing_engine.state.objects[&source].tapped, "{id}");
        assert!(timing_engine.state.stack.is_empty(), "{id}");

        // An already-tapped creature cannot activate its tap ability.
        let mut tapped_engine = game(163_025_300 + index as u64, &[], &[]);
        let source = inject_creature_on_battlefield(&mut tapped_engine, 0, id);
        tapped_engine
            .state
            .objects
            .get_mut(&source)
            .expect("creature")
            .tapped = true;
        give_mana(&mut tapped_engine, 0, mana_gift(0, 0, 1, 0, 0, 2));
        let before = first_player_mana(&tapped_engine);
        let error = apply_ability(&mut tapped_engine, 0, source, 0, target_player(1))
            .expect_err("a tapped source cannot pay the tap cost");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert_eq!(first_player_mana(&tapped_engine), before, "{id}");
        assert!(tapped_engine.state.stack.is_empty(), "{id}");

        // An underfunded activation is rejected atomically.
        let mut poor_engine = game(163_025_400 + index as u64, &[], &[]);
        let source = inject_creature_on_battlefield(&mut poor_engine, 0, id);
        give_mana(&mut poor_engine, 0, mana_gift(0, 0, 0, 0, 0, 2));
        let before = first_player_mana(&poor_engine);
        let error = apply_ability(&mut poor_engine, 0, source, 0, target_player(1))
            .expect_err("activation needs its black mana");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert_eq!(
            first_player_mana(&poor_engine),
            before,
            "{id}: pays nothing"
        );
        assert!(!poor_engine.state.objects[&source].tapped, "{id}");
        assert!(poor_engine.state.stack.is_empty(), "{id}");

        if defender {
            // A Defender creature cannot be declared as an attacker even alongside a legal attacker.
            let mut combat = game(163_025_500 + index as u64, &[], &[]);
            let wall = inject_creature_on_battlefield(&mut combat, 0, id);
            let _bear = inject_creature_on_battlefield(&mut combat, 0, "grizzly_bears");
            combat
                .apply_scenario_command(0, &primitive_yield())
                .expect("main1 to beginning of combat");
            pass_both_players(&mut combat);
            assert_eq!(
                combat.state.turn_step,
                tricerules_core::TurnStep::DeclareAttackers,
                "{id}"
            );
            let error = combat
                .apply_scenario_command(0, &declare_attackers(vec![wall]))
                .expect_err("Defender cannot attack");
            assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        }
    }
}
