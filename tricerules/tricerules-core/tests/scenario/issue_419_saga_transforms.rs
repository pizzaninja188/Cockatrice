//! Issue #419: the Avatar Sagas, whose final chapter exiles the Saga and returns it transformed.
//!
//! Expected values come from the Oracle text, the rulings of 2025-10-02, and CR 101.4 and 608.2d
//! (each player's choice), 201.4 and 701.23 (choose a name, then search for it), 400.7, 712.14a and
//! 714.4 (the transform), 603.12 and 202.3 (the {X} reflexive ability). `card_rows/issue_419_*`
//! covers each card's ordinary play.
use super::helpers::semantic::accepted;
use super::helpers::*;
use tricerules_cards::primitives::CounterKind;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{self as rv1, ruled_event::Ev, ChoiceKind};

const SOZIN: &str = "the_rise_of_sozin_fire_lord_sozin";
const YANGCHEN: &str = "the_legend_of_yangchen_avatar_yangchen";
const KURUK: &str = "the_legend_of_kuruk_avatar_kuruk";
const KYOSHI: &str = "the_legend_of_kyoshi_avatar_kyoshi";

/// Two or three players with empty hands; player 0 is active.
fn players(seed: u64, count: usize) -> GameEngine {
    let mut e = engine_at_main1(
        seed,
        Some([deck_with("swamp", &[]), deck_with("forest", &[])]),
    );
    if count == 3 {
        append_third_player(&mut e);
    }
    for player in 0..count {
        let hand = std::mem::take(&mut e.state.players[player].hand);
        for object in &hand {
            e.state.objects.get_mut(object).expect("card").zone = Zone::Library;
        }
        e.state.players[player].library.extend(hand);
    }
    e
}

fn all_pass(e: &mut GameEngine) -> RuledEventBatch {
    let mut last = RuledEventBatch::default();
    let live = e.state.players.iter().filter(|p| !p.has_lost).count();
    for _ in e.state.passes_since_stack_change as usize..live {
        let player = e.state.priority_player_id();
        last = accepted(e, player, &pass());
    }
    last
}

/// Add the lore counter that puts `chapter` on the stack.
fn reach_chapter(e: &mut GameEngine, saga: u32, chapter: u32) {
    let object = e.state.objects.get_mut(&saga).expect("Saga");
    object.set_counter(CounterKind::Lore, chapter - 1);
    e.state.turn_step = TurnStep::Draw;
    e.state.priority_idx = 0;
    e.state.passes_since_stack_change = 0;
    all_pass(e);
    assert_eq!(e.state.turn_step, TurnStep::Main1);
}

fn saga_at(e: &mut GameEngine, card: &str, chapter: u32) -> u32 {
    let saga = inject_permanent_on_battlefield(e, 0, card);
    reach_chapter(e, saga, chapter);
    saga
}

fn asked(e: &GameEngine) -> Option<(i32, ChoiceKind)> {
    let pending = e.state.pending_resolution.as_ref()?;
    Some((pending.deciding_player, pending.presentation.choice_kind))
}

fn answer(e: &mut GameEngine, player: i32, chosen: &[u32]) -> RuledEventBatch {
    assert_eq!(asked(e).map(|(player, _)| player), Some(player));
    accepted(e, player, &submit_resolution_choice(chosen.to_vec()))
}

fn zone(e: &GameEngine, object: u32) -> Zone {
    e.state.objects[&object].zone
}

fn lore(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object].counter_count(CounterKind::Lore)
}

fn sacrificed(e: &GameEngine, object: u32) -> bool {
    let facts = &e.state.turn_history.current.permanents_sacrificed;
    facts.iter().any(|fact| fact.object_id == object)
}

fn give_control(e: &mut GameEngine, object: u32, from: usize, to: usize) {
    let controller = e.state.players[to].id;
    let permanent = e.state.objects.get_mut(&object).expect("permanent");
    permanent.base_controller = controller;
    permanent.controller = controller;
    e.state.players[from].battlefield.retain(|id| *id != object);
    e.state.players[to].battlefield.push(object);
}

// ---------------------------------------------------------------------------
// Chapter III
// ---------------------------------------------------------------------------

#[test]
fn the_final_chapter_returns_a_new_object_that_is_no_longer_a_saga() {
    let mut e = players(419_001, 2);
    let saga = saga_at(&mut e, KURUK, 3);
    // CR 714.4: not sacrificed while its final chapter is on the stack.
    assert_eq!((zone(&e, saga), lore(&e, saga)), (Zone::Battlefield, 3));
    assert_eq!(e.state.stack.len(), 1);
    let before = generation_of(&e, saga);
    all_pass(&mut e);
    let object = &e.state.objects[&saga];
    assert_eq!((object.zone, object.face_up_index), (Zone::Battlefield, 1));
    assert!(object.summoning_sick);
    assert_eq!(lore(&e, saga), 0);
    assert!(!sacrificed(&e, saga));
    // It left for exile and came back: two zone changes.
    assert_eq!(generation_of(&e, saga), before + 2);
    let avatar = e.characteristics(saga).expect("Avatar Kuruk");
    assert_eq!((avatar.power, avatar.toughness), (Some(4), Some(3)));
    // No later turn gives it a lore counter or a chapter ability.
    advance_to_next_own_main1(&mut e);
    assert_eq!((lore(&e, saga), e.state.stack.len()), (0, 0));
    assert_eq!(zone(&e, saga), Zone::Battlefield);
}

/// "Return it ... under your control": the ability's controller, whoever owns or now controls the
/// Saga.
#[test]
fn the_ability_controller_gets_the_avatar_whoever_owns_or_took_the_saga() {
    let mut e = players(419_002, 2);
    let borrowed = inject_permanent_on_battlefield(&mut e, 1, KURUK);
    give_control(&mut e, borrowed, 1, 0);
    reach_chapter(&mut e, borrowed, 3);
    all_pass(&mut e);
    let object = &e.state.objects[&borrowed];
    assert_eq!(
        (object.owner, object.controller, object.face_up_index),
        (1, 0, 1)
    );
    assert!(e.state.players[0].battlefield.contains(&borrowed));

    let mut e = players(419_003, 2);
    let taken = saga_at(&mut e, KURUK, 3);
    give_control(&mut e, taken, 0, 1);
    all_pass(&mut e);
    let object = &e.state.objects[&taken];
    assert_eq!((object.controller, object.face_up_index), (0, 1));
}

/// CR 400.7: the ability can't find a Saga that left, even one that came back.
#[test]
fn a_saga_that_left_in_response_is_not_returned() {
    let mut e = players(419_004, 2);
    let saga = saga_at(&mut e, KURUK, 3);
    move_permanent_to_graveyard(&mut e, 0, saga);
    all_pass(&mut e);
    assert_eq!(zone(&e, saga), Zone::Graveyard);
    assert!(e.state.stack.is_empty());
}

/// CR 712.14a: a single-faced card can't be put onto the battlefield transformed, so it stays in
/// exile. A copy starts from its own lore counter; none of these Sagas has read ahead.
#[test]
fn a_single_faced_copy_starts_at_chapter_one_and_stays_exiled_after_the_last() {
    let mut e = players(419_005, 2);
    let original = inject_permanent_on_battlefield(&mut e, 1, KURUK);
    let copy = inject_card_into_hand(&mut e, 0, "mirrormade");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "mirrormade");
    accepted(&mut e, 0, &cast_spell(slot, vec![]));
    all_pass(&mut e);
    answer(&mut e, 0, &[original]);
    assert_eq!((zone(&e, copy), lore(&e, copy)), (Zone::Battlefield, 1));
    all_pass(&mut e);
    assert_eq!(asked(&e), Some((0, ChoiceKind::LibraryTop)));
    answer(&mut e, 0, &[]);
    while let Some((player, _)) = asked(&e) {
        let order = e.state.pending_resolution.as_ref().unwrap();
        let order = order.presentation.candidates.clone();
        answer(&mut e, player, &order);
    }
    reach_chapter(&mut e, copy, 3);
    all_pass(&mut e);
    assert_eq!(zone(&e, copy), Zone::Exile);
    assert!(!sacrificed(&e, copy));
    assert_eq!(zone(&e, original), Zone::Battlefield);
}

// ---------------------------------------------------------------------------
// The Legend of Yangchen: each player chooses
// ---------------------------------------------------------------------------

#[test]
fn each_player_chooses_among_the_controllers_opponents_permanents_in_turn() {
    let mut e = players(419_010, 3);
    let own = inject_permanent_on_battlefield(&mut e, 0, "air_elemental");
    let angel = inject_permanent_on_battlefield(&mut e, 1, "serra_angel");
    let giant = inject_permanent_on_battlefield(&mut e, 2, "hill_giant");
    let bears = inject_permanent_on_battlefield(&mut e, 2, "grizzly_bears");
    saga_at(&mut e, YANGCHEN, 1);
    let first = find_resolution_choice(&all_pass(&mut e)).expect("the controller chooses first");
    assert_eq!(first.deciding_player_id, 0);
    assert_eq!((first.min, first.max), (0, 1));
    assert_eq!(first.candidate_object_ids, [angel, giant]);
    for illegal in [vec![own], vec![bears], vec![angel, giant]] {
        reject_unchanged(&mut e, 0, &submit_resolution_choice(illegal));
    }
    reject_unchanged(&mut e, 1, &submit_resolution_choice(vec![angel]));

    let second = find_resolution_choice(&answer(&mut e, 0, &[angel])).expect("player 1");
    // Everyone sees the earlier choices, and "your opponents" stays the ability controller's.
    assert_eq!(second.deciding_player_id, 1);
    assert_eq!(second.candidate_object_ids, [angel, giant]);
    let shown = &second.accepted_permanent_selections;
    assert_eq!(shown.len(), 1);
    assert_eq!(
        (shown[0].selecting_player_id, shown[0].object_id),
        (0, angel)
    );
    // The same permanent may be chosen again.
    let third = find_resolution_choice(&answer(&mut e, 1, &[angel])).expect("player 2");
    assert_eq!(third.deciding_player_id, 2);
    assert_eq!(third.accepted_permanent_selections.len(), 1);
    assert_eq!(zone(&e, angel), Zone::Battlefield, "nothing moves yet");

    let last = answer(&mut e, 2, &[giant]);
    let moved = permanents_moved_in(&last);
    assert_eq!(
        moved
            .iter()
            .filter(|m| [angel, giant].contains(&m.object_id))
            .count(),
        2
    );
    assert_eq!([angel, giant, own, bears].map(|o| zone(&e, o)), {
        [
            Zone::Exile,
            Zone::Exile,
            Zone::Battlefield,
            Zone::Battlefield,
        ]
    });
    assert_eq!(asked(&e), None);
}

/// CR 800.4a: a player who leaves takes their permanents, their turn to choose, and nothing else.
#[test]
fn a_departing_player_leaves_the_other_choices_standing() {
    for leaver in [1, 2] {
        let mut e = players(419_011, 3);
        let angel = inject_permanent_on_battlefield(&mut e, 1, "serra_angel");
        let giant = inject_permanent_on_battlefield(&mut e, 2, "hill_giant");
        saga_at(&mut e, YANGCHEN, 1);
        all_pass(&mut e);
        answer(&mut e, 0, &[if leaver == 1 { giant } else { angel }]);
        accepted(&mut e, leaver, &concede());
        let (left, kept) = (3 - leaver, if leaver == 1 { giant } else { angel });
        assert_eq!(asked(&e).map(|(player, _)| player), Some(left));
        assert_eq!(zone(&e, kept), Zone::Battlefield);
        answer(&mut e, left, &[]);
        assert_eq!(zone(&e, kept), Zone::Exile);
        assert_eq!(asked(&e), None);
    }
    // CR 608.2m: the ability is already resolving, so the others still choose without its controller.
    let mut e = players(419_012, 3);
    let angel = inject_permanent_on_battlefield(&mut e, 1, "serra_angel");
    saga_at(&mut e, YANGCHEN, 1);
    all_pass(&mut e);
    accepted(&mut e, 0, &concede());
    answer(&mut e, 1, &[]);
    answer(&mut e, 2, &[angel]);
    assert_eq!((asked(&e), zone(&e, angel)), (None, Zone::Exile));
}

#[test]
fn yangchen_chapter_one_with_nothing_to_choose_asks_nobody() {
    let mut e = players(419_013, 3);
    inject_permanent_on_battlefield(&mut e, 0, "serra_angel");
    saga_at(&mut e, YANGCHEN, 1);
    all_pass(&mut e);
    assert_eq!((asked(&e), e.state.stack.len()), (None, 0));
}

// ---------------------------------------------------------------------------
// The Rise of Sozin: name a card, then search three zones for it
// ---------------------------------------------------------------------------

/// Chapter II targets `target` and is waiting for the card name.
fn naming(e: &mut GameEngine, target: i32) -> RuledEventBatch {
    saga_at(e, SOZIN, 2);
    accepted(e, 0, &choose_trigger_targets(target_player(target)));
    all_pass(e)
}

#[test]
fn a_named_search_hides_the_zones_until_the_name_is_chosen_and_then_only_from_the_others() {
    let run = || {
        let mut e = players(419_020, 3);
        let in_graveyard = inject_graveyard_card(&mut e, 1, "shock");
        let in_hand = inject_card_into_hand(&mut e, 1, "shock");
        let in_library = [(); 3].map(|_| inject_library_card(&mut e, 1, "shock"));
        let kept = inject_card_into_hand(&mut e, 1, "serra_angel");
        let elsewhere = inject_card_into_hand(&mut e, 2, "shock");
        let naming = naming(&mut e, 1);
        let asked_name = find_resolution_choice(&naming).expect("a name is asked for");
        assert_eq!(asked_name.choice_kind, ChoiceKind::CardName as i32);
        assert_eq!(asked_name.deciding_player_id, 0);
        assert!(asked_name.candidate_object_ids.is_empty());
        assert!(asked_name.candidate_names.is_empty());

        for wrong in ["", "Shok", "Assault // Battery", "Clue"] {
            reject_unchanged(&mut e, 0, &submit_card_name(wrong));
        }
        reject_unchanged(&mut e, 1, &submit_card_name("Shock"));
        reject_unchanged(&mut e, 0, &submit_resolution_choice(vec![in_graveyard]));
        reject_unchanged(
            &mut e,
            0,
            &submit_resolution_decision(rv1::ResolutionChoiceDecision::Decline),
        );

        let batch = accepted(&mut e, 0, &submit_card_name(" shock "));
        let search = find_resolution_choice(&batch).expect("the search");
        assert_eq!(search.choice_kind, ChoiceKind::ZoneSearch as i32);
        assert_eq!((search.min, search.max), (0, 4));
        let size = search.candidate_object_ids.len();
        let zones = &e.state.players[1];
        assert_eq!(size, 1 + zones.hand.len() + zones.library.len());
        assert_eq!(search.candidate_selectable.len(), size);
        for (object, selectable) in search
            .candidate_object_ids
            .iter()
            .zip(&search.candidate_selectable)
        {
            assert_eq!(*selectable, e.state.objects[object].card_id == "shock");
        }
        // The library's order stays hidden, and no log line tells the others what is in hand.
        let library = &search.candidate_names[size - zones.library.len()..];
        assert!(library.is_sorted());
        for event in &batch.events {
            if let Some(Ev::Log(log)) = &event.ev {
                assert!(!format!("{log:?}").contains("Serra Angel"));
            }
        }

        reject_unchanged(&mut e, 0, &submit_resolution_choice(vec![kept]));
        reject_unchanged(&mut e, 0, &submit_resolution_choice(vec![elsewhere]));
        reject_unchanged(&mut e, 0, &submit_resolution_choice(vec![in_hand, in_hand]));
        let five = vec![
            in_graveyard,
            in_hand,
            in_library[0],
            in_library[1],
            in_library[2],
        ];
        reject_unchanged(&mut e, 0, &submit_resolution_choice(five.clone()));
        reject_unchanged(&mut e, 0, &submit_card_name("Shock"));
        let done = answer(&mut e, 0, &five[..4]);
        for object in &five[..4] {
            assert_eq!(zone(&e, *object), Zone::Exile);
            assert_eq!(e.state.objects[object].owner, 1);
        }
        assert_eq!(zone(&e, five[4]), Zone::Library);
        assert_eq!(
            (zone(&e, kept), zone(&e, elsewhere)),
            (Zone::Hand, Zone::Hand)
        );
        assert_eq!(asked(&e), None);
        assert_eq!(shuffle_log_count(&done, 1), 1);
        format!(
            "{naming:?}{batch:?}{done:?}{:?}",
            e.state.players[1].library
        )
    };
    assert_eq!(run(), run(), "the same commands replay identically");
}

/// CR 201.4b: either face of a double-faced card has a name to choose, and the front one is what
/// the card is called off the battlefield (CR 712.8a). Split cards have both names.
#[test]
fn a_named_search_uses_the_names_a_card_has_in_each_zone() {
    for (card, name, found) in [
        (KURUK, "The Legend of Kuruk", true),
        (KURUK, "Avatar Kuruk", false),
        ("assault_battery", "Battery", true),
    ] {
        let mut e = players(419_021, 2);
        let object = inject_card_into_hand(&mut e, 1, card);
        naming(&mut e, 1);
        let batch = accepted(&mut e, 0, &submit_card_name(name));
        let search = find_resolution_choice(&batch).expect("the search");
        let slot = search
            .candidate_object_ids
            .iter()
            .position(|o| *o == object);
        assert_eq!(search.candidate_selectable[slot.unwrap()], found, "{name}");
    }
}

/// Finding nothing, or nothing to find, still shuffles; the zone's owner leaving ends the search.
#[test]
fn a_named_search_finishes_when_nothing_is_taken_or_the_searched_player_leaves() {
    let mut e = players(419_022, 3);
    naming(&mut e, 1);
    accepted(&mut e, 0, &submit_card_name("Shock"));
    let done = answer(&mut e, 0, &[]);
    assert_eq!(shuffle_log_count(&done, 1), 1);
    for named in [false, true] {
        for leaver in [0, 1, 2] {
            let mut e = players(419_023, 3);
            let shock = inject_card_into_hand(&mut e, 1, "shock");
            naming(&mut e, 1);
            if named {
                accepted(&mut e, 0, &submit_card_name("Shock"));
            }
            accepted(&mut e, leaver, &concede());
            if leaver == 2 {
                if !named {
                    accepted(&mut e, 0, &submit_card_name("Shock"));
                }
                answer(&mut e, 0, &[shock]);
                assert_eq!(zone(&e, shock), Zone::Exile);
            }
            assert_eq!(asked(&e), None, "named={named} leaver={leaver}");
        }
    }
}

// ---------------------------------------------------------------------------
// Fire Lord Sozin: pay {X}, then return cards worth X
// ---------------------------------------------------------------------------

fn generic(amount: u32) -> rv1::PaymentMana {
    rv1::PaymentMana {
        c: amount,
        ..Default::default()
    }
}

/// Sozin has dealt combat damage to player 1, whose graveyard holds cards worth 0, 2, 2 and 5. The
/// {X} payment is offered with `mana` colorless mana available. Firebending's {R}{R}{R} is spent.
fn sozin_connects(e: &mut GameEngine, mana: u32) -> ([u32; 4], RuledEventBatch) {
    let yard = [
        "ornithopter",
        "grizzly_bears",
        "white_knight",
        "serra_angel",
    ]
    .map(|card| inject_graveyard_card(e, 1, card));
    inject_graveyard_card(e, 1, "shock");
    inject_graveyard_card(e, 0, "grizzly_bears");
    let sozin = inject_permanent_on_battlefield(e, 0, SOZIN);
    e.state
        .objects
        .get_mut(&sozin)
        .expect("Sozin")
        .face_up_index = 1;
    accepted(e, 0, &primitive_yield());
    all_pass(e);
    let mut attack = declare_attackers(vec![sozin]);
    if let Some(Cmd::DeclareAttackers(declaration)) = attack.cmd.as_mut() {
        declaration.assignments[0].defending_player_id = 1;
        declaration.assignments[0].defender = Some(TargetRef {
            object_id: 1,
            kind: TargetRefKind::Player as i32,
            ..Default::default()
        });
    }
    accepted(e, 0, &attack);
    while e.state.stack.is_empty() || e.state.turn_step != TurnStep::CombatDamage {
        let player = e.state.priority_player_id();
        if e.apply_scenario_command(player, &pass()).is_err() {
            accepted(e, 1, &declare_blockers(vec![]));
        }
    }
    e.state.players[0].mana_pool = Default::default();
    give_mana(e, 0, mana_gift(0, 0, 0, 0, 0, mana));
    let batch = all_pass(e);
    (yard, batch)
}

fn accept_offer(e: &mut GameEngine) -> ResolutionChoiceRequired {
    let batch = accepted(e, 0, &select_resolution_branch(0));
    find_resolution_choice(&batch).expect("the {X} payment")
}

fn pay_x(e: &mut GameEngine, amount: u32) -> RuledEventBatch {
    let answer = variable_resolution_payment(e, generic(amount));
    submit_mana_resolution(e, 0, answer).expect("pay {X}")
}

fn yard_targets(objects: &[u32]) -> RuledCommand {
    choose_trigger_targets(objects.iter().flat_map(|&o| graveyard_target(o)).collect())
}

fn graveyard_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Graveyard as i32,
        ..Default::default()
    }]
}

#[test]
fn sozin_returns_any_number_of_cards_worth_x_in_total() {
    let mut e = players(419_030, 2);
    let ([thopter, bears, knight, angel], offer) = sozin_connects(&mut e, 5);
    let own = e.state.players[0].graveyard[0];
    assert!(find_resolution_choice(&offer).is_some());
    let payment = accept_offer(&mut e);
    assert!(payment.variable_mana_contribution && payment.variable_mana_may_decline);
    assert_eq!(payment.mana_cost, "");
    let paid = pay_x(&mut e, 4);
    let offer = paid.events.iter().find_map(|event| match &event.ev {
        Some(Ev::TriggerNeedsTarget(offer)) => offer.targets.as_ref(),
        _ => None,
    });
    let group = &offer.expect("the reflexive ability's targets").groups[0];
    let budget = group.mana_value_budget.as_ref().expect("a shared limit");
    assert_eq!(budget.maximum, 4);
    // Serra Angel alone is over the limit, and Shock isn't a creature card.
    assert_eq!(group.valid_graveyard_ids, [thopter, bears, knight]);
    assert_eq!(budget.graveyard_mana_values, [0, 2, 2]);
    for illegal in [vec![angel], vec![own], vec![bears, bears]] {
        reject_unchanged(&mut e, 0, &yard_targets(&illegal));
    }
    accepted(&mut e, 0, &yard_targets(&[thopter, bears, knight]));
    all_pass(&mut e);
    answer_simultaneous_entry_order_in_engine_order(&mut e);
    for object in [thopter, bears, knight] {
        let card = &e.state.objects[&object];
        assert_eq!((card.zone, card.controller), (Zone::Battlefield, 0));
        assert_eq!(card.owner, 1);
    }
    assert_eq!(zone(&e, angel), Zone::Graveyard);
    let left = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(left.colorless, 1, "exactly {{X}} was spent");
}

/// The shared limit counts every target together.
#[test]
fn sozin_rejects_cards_worth_more_than_x_together() {
    let mut e = players(419_031, 2);
    let ([_, bears, knight, _], _) = sozin_connects(&mut e, 3);
    accept_offer(&mut e);
    pay_x(&mut e, 3);
    reject_unchanged(&mut e, 0, &yard_targets(&[bears, knight]));
    accepted(&mut e, 0, &yard_targets(&[knight]));
    all_pass(&mut e);
    assert_eq!(
        (zone(&e, bears), zone(&e, knight)),
        (Zone::Graveyard, Zone::Battlefield)
    );
}

/// CR 107.3 and 603.12: paying {0} is paying, so "when you do" triggers; not paying isn't.
#[test]
fn paying_zero_triggers_but_refusing_does_not() {
    let mut e = players(419_032, 2);
    let ([thopter, bears, ..], _) = sozin_connects(&mut e, 0);
    accept_offer(&mut e);
    pay_x(&mut e, 0);
    reject_unchanged(&mut e, 0, &yard_targets(&[bears]));
    accepted(&mut e, 0, &yard_targets(&[thopter]));
    all_pass(&mut e);
    assert_eq!(zone(&e, thopter), Zone::Battlefield);

    for at_payment in [false, true] {
        let mut e = players(419_033, 2);
        let ([thopter, ..], _) = sozin_connects(&mut e, 5);
        if at_payment {
            accept_offer(&mut e);
        }
        accepted(
            &mut e,
            0,
            &submit_resolution_decision(rv1::ResolutionChoiceDecision::Decline),
        );
        assert_eq!(asked(&e), None);
        assert!(e.state.stack.is_empty() && e.state.pending_triggers.is_empty());
        assert_eq!(zone(&e, thopter), Zone::Graveyard);
        assert_eq!(e.state.players[0].mana_pool.unrestricted().colorless, 5);
    }
}

/// CR 707.10: a copy of the reflexive ability keeps X and the damaged player.
#[test]
fn a_copy_of_the_reflexive_ability_keeps_x_and_the_damaged_player() {
    let mut e = players(419_034, 2);
    let ([thopter, bears, knight, angel], _) = sozin_connects(&mut e, 2);
    accept_offer(&mut e);
    pay_x(&mut e, 2);
    accepted(&mut e, 0, &yard_targets(&[bears]));
    let ability = e.state.stack.last().expect("the ability").id;
    inject_card_into_hand(&mut e, 0, "return_the_favor");
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 3, 0, 0));
    let slot = hand_index_for_card(&e, 0, "return_the_favor");
    let mut command = cast_modal_spell(slot, vec![(0, stack_target(ability))]);
    if let Some(Cmd::CastSpell(cast)) = command.cmd.as_mut() {
        cast.cast_cost_group_selections = vec![spree_option(0)];
    }
    accepted(&mut e, 0, &command);
    let retarget = find_resolution_choice(&all_pass(&mut e)).expect("new targets");
    assert!(retarget.candidate_object_ids.contains(&knight));
    assert!(!retarget.candidate_object_ids.contains(&angel));
    answer(&mut e, 0, &[knight]);
    let copy = e.state.stack.last().expect("the copy");
    assert!(copy.is_copy);
    assert_eq!(copy.chosen_x, 2);
    all_pass(&mut e);
    assert_eq!(
        (zone(&e, bears), zone(&e, knight)),
        (Zone::Graveyard, Zone::Battlefield)
    );
    all_pass(&mut e);
    assert_eq!(zone(&e, bears), Zone::Battlefield);
    assert_eq!(zone(&e, thopter), Zone::Graveyard);
}

/// CR 800.4a: the damaged player's graveyard leaves with them, whichever choice is open.
#[test]
fn the_damaged_player_may_leave_at_any_point() {
    for stage in 0..4 {
        let mut e = players(419_035, 3);
        let ([_, bears, ..], _) = sozin_connects(&mut e, 2);
        if stage > 0 {
            accept_offer(&mut e);
        }
        if stage > 1 {
            pay_x(&mut e, 2);
        }
        if stage > 2 {
            accepted(&mut e, 0, &yard_targets(&[bears]));
        }
        accepted(&mut e, 1, &concede());
        if stage == 0 {
            accept_offer(&mut e);
        }
        if stage < 2 {
            pay_x(&mut e, 2);
        }
        if e.state.pending_triggers.front().is_some() {
            accepted(&mut e, 0, &yard_targets(&[]));
        }
        while !e.state.stack.is_empty() {
            all_pass(&mut e);
        }
        assert_eq!(asked(&e), None, "stage {stage}");
        assert!(!e.state.players[0].battlefield.contains(&bears));
    }
}

// ---------------------------------------------------------------------------
// The Legend of Kyoshi
// ---------------------------------------------------------------------------

fn mana_option(e: &GameEngine, source: u32, option: u32) -> RuledCommand {
    let mut command = activate_ability_for(e, source, 0, vec![]);
    if let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() {
        activation.mana_option_index = option;
    }
    command
}

/// CR 205.1b and 305.6: the land keeps what it was, gains {T}: Add {U}, and stays an Island after
/// the turn; X counts the hand as chapter II resolves.
#[test]
fn kyoshi_adds_island_to_a_land_for_good_and_her_avatar_makes_mana() {
    let mut e = players(419_040, 2);
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let saga = saga_at(&mut e, KYOSHI, 2);
    accepted(&mut e, 0, &choose_trigger_targets(permanent_target(land)));
    for _ in 0..3 {
        inject_card_into_hand(&mut e, 0, "forest");
    }
    let hand = hand_size(&e, 0) as u32;
    all_pass(&mut e);
    assert_eq!(plus_one_counters(&e, land), hand);
    all_pass(&mut e);
    advance_to_next_own_main1(&mut e);
    let types = e.characteristics(land).expect("land").types;
    for subtype in ["Forest", "Island"] {
        assert!(types.iter().any(|s| *s == subtype), "{subtype}");
    }
    let mana = |e: &GameEngine| first_player_mana(e);
    let command = mana_option(&e, land, 1);
    accepted(&mut e, 0, &command);
    assert_eq!(mana(&e), (0, 1, 0, 0, 0, 0));

    // Chapter III went on the stack as this main phase began.
    all_pass(&mut e);
    assert_eq!(e.state.objects[&saga].face_up_index, 1);
    inject_permanent_on_battlefield(&mut e, 0, "craw_wurm");
    e.state
        .objects
        .get_mut(&saga)
        .expect("Avatar")
        .summoning_sick = false;
    e.state.players[0].mana_pool = Default::default();
    let command = mana_option(&e, saga, 1);
    accepted(&mut e, 0, &command);
    // The greatest power among creatures you control: the land's or the Wurm's 6.
    assert_eq!(mana(&e), (0, 6.max(hand), 0, 0, 0, 0));
}
