//! Issue #564: the last five `{Q}` cards and the shared contracts they needed.
//!
//! CR 611.2 / 601.3b: Knacksaw Clique lets its controller play a card an opponent exiled. CR 608.2d:
//! a player other than the controller can make a resolving ability's choice (Pale Wayfarer).
//! CR 702.149a: training compares power as attackers are declared. CR 120.10: excess damage dealt
//! to a creature (Vikya). Expectations come from the printed Oracle text and rulings of each card.

use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_cards::primitives::{Color, ProtectionQuality};
use tricerules_cards::CounterKind;
use tricerules_core::{GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    land_source, CastMethod, CastSpell, LandSource, PlayLand, ResolutionChoiceRequired,
};

const VIKYA: &str = "vikya,_scorching_stalwart";

fn new_engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("plains", &[]), deck_with("island", &[])]),
    )
}

fn game_of(seed: u64, players: &[i32]) -> GameEngine {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        players,
        20,
        Some(vec![deck_with("plains", &[]); players.len()]),
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn tapped(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let object = inject_permanent_on_battlefield(e, player, card_id);
    e.state.objects.get_mut(&object).unwrap().tapped = true;
    e.initial_response_batch();
    object
}

fn library_top(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let object = inject_library_card(e, player, card_id);
    let library = &mut e.state.players[player].library;
    let bottom = library.pop_back().unwrap();
    library.push_front(bottom);
    object
}

fn generation(e: &GameEngine, object: u32) -> u64 {
    e.state
        .zone_change_generation
        .get(&object)
        .copied()
        .unwrap_or(0)
}

/// Every player passes until the stack is empty or a choice is waiting.
fn resolve(e: &mut GameEngine) -> Option<ResolutionChoiceRequired> {
    while !e.state.stack.is_empty() {
        let actor = e.state.priority_player_id();
        let batch = e.apply_scenario_command(actor, &pass()).expect("pass");
        if e.state.pending_resolution.is_some() {
            return Some(find_resolution_choice(&batch).expect("the choice is published"));
        }
    }
    None
}

fn clique_exiles(e: &mut GameEngine, targets: Vec<tricerules_proto::ruled::v1::TargetRef>) {
    let me = e.state.players[0].id;
    let clique = tapped(e, 0, "knacksaw_clique");
    give_mana(
        e,
        me,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    apply_ability(e, me, clique, 0, targets).expect("{1}{U}, {Q}");
    assert!(!e.state.objects[&clique].tapped);
    assert!(resolve(e).is_none());
}

fn permission_cast(e: &GameEngine, object: u32) -> tricerules_proto::ruled::v1::RuledCommand {
    let permission = &e.state.active_exile_play_permissions[0];
    tricerules_proto::ruled::v1::RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            source: Some(exile_cast_source(object, generation(e, object))),
            cast_method: CastMethod::Normal as i32,
            casting_permission_id: Some(permission.group_id),
            ..Default::default()
        })),
    }
}

#[test]
fn issue_564_knacksaw_clique_lets_only_its_controller_cast_the_targeted_opponents_card() {
    let mut e = game_of(564_101, &[4, 9, 15]);
    let own_top = e.state.players[0].library[0];
    let bystander_top = e.state.players[1].library[0];
    let bears = library_top(&mut e, 2, "grizzly_bears");

    // "Target opponent": its controller is not a legal target.
    let clique = tapped(&mut e, 0, "knacksaw_clique");
    give_mana(
        &mut e,
        4,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    assert!(apply_ability(&mut e, 4, clique, 0, target_player(4)).is_err());
    assert!(
        e.state.objects[&clique].tapped,
        "a rejected activation pays nothing"
    );

    clique_exiles(&mut e, target_player(15));
    assert_eq!(e.state.objects[&bears].zone, Zone::Exile);
    assert!(
        e.state.players[2].exile.contains(&bears),
        "its owner's exile zone"
    );
    assert_eq!(e.state.players[0].library[0], own_top);
    assert_eq!(e.state.players[1].library[0], bystander_top);
    let legal = e.initial_response_batch().legal_by_player;
    assert_eq!(
        legal[&4].exile_play_permission_groups[0].object_ids,
        [bears]
    );
    assert!(legal[&9].exile_play_permission_groups.is_empty());
    assert!(legal[&15].exile_play_permission_groups.is_empty());

    // Ruling: its mana cost must be paid.
    let cast = permission_cast(&e, bears);
    e.state.players[0].mana_pool = Default::default();
    assert!(e.apply_scenario_command(4, &cast).is_err());
    give_mana(
        &mut e,
        4,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(4, &cast)
        .expect("cast the opponent's card");
    assert!(resolve(&mut e).is_none());
    let object = &e.state.objects[&bears];
    assert_eq!(
        (object.zone, object.controller, object.owner),
        (Zone::Battlefield, 4, 15)
    );
}

#[test]
fn issue_564_knacksaw_clique_land_uses_the_land_play_and_the_permission_ends_this_turn() {
    // Uncharted Haven waits for its as-enters color choice before the entry finishes.
    for (seed, card_id) in [(564_102, "forest"), (564_104, "uncharted_haven")] {
        opponents_exiled_land(seed, card_id);
    }

    // Ruling: a card that isn't played stays exiled, and can't be played after this turn.
    let mut e = new_engine(564_105);
    let bears = library_top(&mut e, 1, "grizzly_bears");
    clique_exiles(&mut e, target_player(1));
    end_active_turn(&mut e, 0);
    assert!(e.state.active_exile_play_permissions.is_empty());
    assert_eq!(e.state.objects[&bears].zone, Zone::Exile);

    // An empty library exiles nothing and grants nothing.
    let mut e = new_engine(564_103);
    for object in std::mem::take(&mut e.state.players[1].library) {
        e.state.objects.remove(&object);
    }
    clique_exiles(&mut e, target_player(1));
    assert!(e.state.active_exile_play_permissions.is_empty());
}

fn opponents_exiled_land(seed: u64, card_id: &str) {
    let mut e = new_engine(seed);
    let land = library_top(&mut e, 1, card_id);
    clique_exiles(&mut e, target_player(1));
    let play = |e: &GameEngine| tricerules_proto::ruled::v1::RuledCommand {
        cmd: Some(Cmd::PlayLand(PlayLand {
            source: Some(LandSource {
                location: Some(land_source::Location::ExileObjectId(land)),
                expected_zone_change_generation: Some(generation(e, land)),
            }),
            ..Default::default()
        })),
    };
    e.state.lands_played_this_turn = 1;
    let command = play(&e);
    assert!(e.apply_scenario_command(0, &command).is_err());
    e.state.lands_played_this_turn = 0;
    let mut batch = e
        .apply_scenario_command(0, &command)
        .expect("play the opponent's land");
    if e.state.pending_resolution.is_some() {
        batch = e
            .apply_scenario_command(0, &select_resolution_branch(0))
            .expect("choose a color as it enters");
    }
    let object = &e.state.objects[&land];
    assert_eq!((object.zone, object.controller), (Zone::Battlefield, 0));
    let moved = permanents_moved_in(&batch);
    let moved = moved
        .iter()
        .find(|moved| moved.object_id == land)
        .expect("published move");
    assert_eq!(
        moved.owner_player_id, 1,
        "the relay is told whose card it is"
    );
}

#[test]
fn issue_564_pale_wayfarers_color_is_chosen_by_the_targets_controller() {
    let mut e = game_of(564_110, &[4, 9, 15]);
    let wayfarer = tapped(&mut e, 0, "pale_wayfarer");
    let bears = inject_permanent_on_battlefield(&mut e, 2, "grizzly_bears");
    give_mana(
        &mut e,
        4,
        ManaGift {
            w: 2,
            c: 2,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 4, wayfarer, 0, target_object(bears)).expect("{2}{W}{W}, {Q}");
    let prompt = resolve(&mut e).expect("a color is chosen as the ability resolves");
    assert_eq!(prompt.deciding_player_id, 15);
    let labels: Vec<_> = prompt
        .resolution_branches
        .iter()
        .map(|b| b.label.as_str())
        .collect();
    assert_eq!(labels, ["White", "Blue", "Black", "Red", "Green"]);

    for player in [4, 9] {
        assert!(e
            .apply_scenario_command(player, &select_resolution_branch(3))
            .is_err());
    }
    e.apply_scenario_command(15, &select_resolution_branch(3))
        .expect("the controller chooses red");
    let protected = |e: &GameEngine, object| {
        e.characteristics(object)
            .unwrap()
            .protections
            .contains(&ProtectionQuality::Color(Color::Red))
    };
    assert!(protected(&e, bears));
    assert!(!protected(&e, wayfarer));

    // Its own controller chooses when it targets itself.
    e.state.objects.get_mut(&wayfarer).unwrap().tapped = true;
    give_mana(
        &mut e,
        4,
        ManaGift {
            w: 2,
            c: 2,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 4, wayfarer, 0, target_object(wayfarer)).expect("target itself");
    assert_eq!(resolve(&mut e).expect("choice").deciding_player_id, 4);
    e.apply_scenario_command(4, &select_resolution_branch(0))
        .unwrap();
    assert!(!protected(&e, wayfarer), "white was chosen, not red");
}

#[test]
fn issue_564_puresight_merrow_may_exile_the_card_it_looked_at() {
    for exile in [true, false] {
        let mut e = new_engine(564_120 + u64::from(exile));
        let merrow = tapped(&mut e, 0, "puresight_merrow");
        let top = library_top(&mut e, 0, "grizzly_bears");
        let next = e.state.players[0].library[1];
        give_mana(
            &mut e,
            0,
            ManaGift {
                w: 1,
                ..Default::default()
            },
        );
        apply_ability(&mut e, 0, merrow, 0, vec![]).expect("{W/U}, {Q}");
        let prompt = resolve(&mut e).expect("the looked-at card is offered");
        assert_eq!(prompt.deciding_player_id, 0);
        assert_eq!(prompt.candidate_object_ids, [top]);
        assert_eq!((prompt.min, prompt.max), (0, 1));
        assert!(
            prompt.prompt_text.contains("exile"),
            "{}",
            prompt.prompt_text
        );
        assert!(e
            .apply_scenario_command(1, &submit_resolution_choice(vec![top]))
            .is_err());
        assert!(e
            .apply_scenario_command(0, &submit_resolution_choice(vec![next]))
            .is_err());

        let hand = e.state.players[0].hand.len();
        let chosen = if exile { vec![top] } else { vec![] };
        let batch = e
            .apply_scenario_command(0, &submit_resolution_choice(chosen))
            .expect("answer the look");
        assert_eq!(e.state.players[0].hand.len(), hand);
        assert!(e.state.pending_resolution.is_none() && e.state.stack.is_empty());
        if exile {
            assert_eq!(e.state.objects[&top].zone, Zone::Exile);
            assert_eq!(e.state.players[0].library[0], next);
            assert!(permanents_moved_in(&batch)
                .iter()
                .any(|moved| moved.object_id == top));
        } else {
            assert_eq!(e.state.players[0].library[0], top);
            assert!(permanents_moved_in(&batch).is_empty());
            let public = batch.events.iter().filter_map(|event| match &event.ev {
                Some(Ev::Log(log)) if log.visible_to_player_id.is_none() => Some(&log.text),
                _ => None,
            });
            assert!(public
                .into_iter()
                .all(|text| !text.contains("Grizzly Bears")));
        }
    }
}

/// Attack with Vikya and `others`; returns how many triggers were put on the stack.
fn train(seed: u64, others: &[&str], shrunk: bool) -> (GameEngine, u32, usize) {
    let mut e = new_engine(seed);
    let vikya = inject_permanent_on_battlefield(&mut e, 0, VIKYA);
    // A powerful creature that stays home never counts.
    inject_permanent_on_battlefield(&mut e, 0, "colossal_dreadmaw");
    let mut attackers = vec![vikya];
    for other in others {
        attackers.push(inject_permanent_on_battlefield(&mut e, 0, other));
    }
    if shrunk {
        let object = e.state.objects.get_mut(&vikya).unwrap();
        object.set_counter(CounterKind::MinusOneMinusOne, 3);
    }
    e.initial_response_batch();
    e.apply_scenario_command(0, &primitive_yield()).unwrap();
    for player in [0, 1] {
        e.apply_scenario_command(player, &pass()).unwrap();
    }
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(0, &declare_attackers(attackers))
        .expect("attack");
    let triggers = e.state.stack.len();
    (e, vikya, triggers)
}

#[test]
fn issue_564_training_needs_another_attacker_with_greater_power() {
    // Printed 2/4. Equal power is not greater, and neither count nor a creature at home matters.
    for (index, others) in [&[][..], &["grizzly_bears", "grizzly_bears"][..]]
        .iter()
        .enumerate()
    {
        let (e, vikya, triggers) = train(564_130 + index as u64, others, false);
        assert_eq!(triggers, 0, "{others:?}");
        assert_eq!(
            e.state.objects[&vikya].counter_count(CounterKind::PlusOnePlusOne),
            0
        );
    }
    // Two stronger attackers still make one trigger.
    for (index, others) in [
        &["trained_armodon"][..],
        &["grizzly_bears", "trained_armodon", "colossal_dreadmaw"][..],
    ]
    .iter()
    .enumerate()
    {
        let (mut e, vikya, triggers) = train(564_140 + index as u64, others, false);
        assert_eq!(triggers, 1, "{others:?}");
        assert!(resolve(&mut e).is_none());
        assert_eq!(
            e.state.objects[&vikya].counter_count(CounterKind::PlusOnePlusOne),
            1
        );
    }
    // A power of -1 is less than an ornithopter's 0 (CR 107.1b).
    let (_, _, triggers) = train(564_150, &["ornithopter"], true);
    assert_eq!(triggers, 1);
}

/// Vikya (power 2) deals its damage to `targets`; returns the cards drawn after the discard.
fn vikya_hits(e: &mut GameEngine, targets: Vec<tricerules_proto::ruled::v1::TargetRef>) -> usize {
    let vikya = tapped(e, 0, VIKYA);
    give_mana(
        e,
        0,
        ManaGift {
            r: 1,
            c: 4,
            ..Default::default()
        },
    );
    let graveyard = e.state.players[0].graveyard.len();
    let command = activate_ability_with_costs(vikya, 0, targets, vec![hand_cost_selection(2, 0)]);
    e.apply_scenario_command(0, &command)
        .expect("{4}{R}, {Q}, Discard a card");
    assert!(!e.state.objects[&vikya].tapped);
    assert_eq!(e.state.players[0].graveyard.len(), graveyard + 1);
    let hand = e.state.players[0].hand.len();
    assert!(resolve(e).is_none());
    e.state.players[0].hand.len() - hand
}

#[test]
fn issue_564_vikya_draws_only_for_excess_damage_dealt_to_a_creature() {
    let mut e = new_engine(564_160);
    let exact = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    assert_eq!(
        vikya_hits(&mut e, target_object(exact)),
        0,
        "2 damage is exactly lethal"
    );
    assert_eq!(e.state.objects[&exact].zone, Zone::Graveyard);

    let mut e = new_engine(564_161);
    let small = inject_permanent_on_battlefield(&mut e, 1, "savannah_lions");
    assert_eq!(
        vikya_hits(&mut e, target_object(small)),
        1,
        "1 excess draws exactly one card"
    );

    // Damage already marked lowers what is lethal (CR 120.10).
    let mut e = new_engine(564_162);
    let marked = inject_permanent_on_battlefield(&mut e, 1, "colossal_dreadmaw");
    e.state.objects.get_mut(&marked).unwrap().damage = 5;
    assert_eq!(vikya_hits(&mut e, target_object(marked)), 1);

    let mut e = new_engine(564_163);
    assert_eq!(vikya_hits(&mut e, target_player(1)), 0);
    assert_eq!(e.state.players[1].life, 18);

    // Excess damage to a planeswalker isn't excess damage to a creature.
    let mut e = new_engine(564_164);
    let walker = inject_permanent_on_battlefield(&mut e, 1, "ajani_steadfast");
    let object = e.state.objects.get_mut(&walker).unwrap();
    object.set_counter(CounterKind::Loyalty, 1);
    e.initial_response_batch();
    assert_eq!(vikya_hits(&mut e, target_object(walker)), 0);
    assert_eq!(e.state.objects[&walker].zone, Zone::Graveyard);
}
