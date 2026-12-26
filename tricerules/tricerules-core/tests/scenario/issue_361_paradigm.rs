//! Paradigm (#361): who gets the delayed trigger, casting its exile copy, and the cards whose
//! instructions are new shapes. `card_rows/paradigm.ron` covers each card cast from hand.
//!
//! CR 702.192a (paradigm), 707.10 and 707.12 (copies), 704.5e (copies of cards elsewhere),
//! 608.2b (illegal targets), 608.2g (casting during resolution), 800.4a (leaving).
use super::helpers::semantic::{accepted, generation, main_phase};
use super::helpers::*;
use tricerules_core::{EngineDeck, TurnStep, Zone};
use tricerules_proto::ruled::v1 as rv1;

const PRACTICUM: &str = "germination_practicum";

fn three_players(seed: u64) -> GameEngine {
    let deck = || EngineDeck {
        mainboard: deck_with("forest", &[]),
        commanders: Vec::new(),
    };
    let mut engine = GameEngine::new_with_commander_decks(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1, 2],
        20,
        Some(vec![deck(), deck(), deck()]),
        true,
    )
    .expect("three-player game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

/// Give `player` the card, pass until they have priority, and cast it.
fn cast(engine: &mut GameEngine, player: i32, card: &str, targets: Vec<TargetRef>) -> u32 {
    let object = inject_card_into_hand(engine, player as usize, card);
    while engine.state.priority_player_id() != player {
        let actor = engine.state.priority_player_id();
        accepted(engine, actor, &pass());
    }
    give_mana(engine, player, mana_gift(5, 5, 5, 5, 5, 5));
    let slot = hand_index_for_card(engine, player as usize, card);
    accepted(engine, player, &cast_spell(slot, targets));
    engine.state.players[player as usize].mana_pool = Default::default();
    object
}

/// Everyone passes once.
fn resolve_one(engine: &mut GameEngine) -> RuledEventBatch {
    let players = engine.state.players.iter().filter(|p| !p.has_lost).count();
    let mut batch = RuledEventBatch::default();
    for _ in 0..players {
        let actor = engine.state.priority_player_id();
        batch = accepted(engine, actor, &pass());
    }
    batch
}

/// Pass, declining every offer, until `player`'s next first main phase begins.
fn next_main(engine: &mut GameEngine, player: i32) {
    let start = engine.state.turn_instance;
    for _ in 0..400 {
        resolve_cleanup_discards_if_any(engine);
        if engine.state.turn_instance != start
            && engine.state.active_player_id() == player
            && engine.state.turn_step == TurnStep::Main1
        {
            return;
        }
        if engine.state.pending_resolution.is_some() {
            decline(engine);
            continue;
        }
        let actor = engine.state.priority_player_id();
        accepted(engine, actor, &pass());
    }
    panic!("never reached the first main phase of player {player}");
}

fn decline(engine: &mut GameEngine) {
    let actor = engine.state.pending_resolution.as_ref().unwrap();
    let actor = actor.deciding_player;
    let answer = submit_resolution_decision(rv1::ResolutionChoiceDecision::Decline);
    accepted(engine, actor, &answer);
}

fn offer(batch: &RuledEventBatch) -> ResolutionChoiceRequired {
    let offer = find_resolution_choice(batch).expect("an offer to cast");
    assert_eq!(offer.choice_kind(), ChoiceKind::SpecialCast);
    offer
}

/// Resolve the paradigm trigger on top of the stack; returns the offered copy.
fn offered_copy(engine: &mut GameEngine) -> u32 {
    let batch = resolve_one(engine);
    let [copy] = offer(&batch).candidate_object_ids[..] else {
        panic!("paradigm offers exactly its copy");
    };
    copy
}

fn begin(engine: &mut GameEngine, object: u32, targets: Vec<TargetRef>) -> RuledCommand {
    let offer = engine.state.pending_resolution.as_ref().unwrap();
    let actor = offer.deciding_player;
    let batch = engine.initial_response_batch();
    let permission = batch.legal_by_player[&actor]
        .zone_cast_actions
        .iter()
        .find(|action| action.object_id == object)
        .and_then(|action| action.casting_permission_id);
    let mut command = submit_resolution_choice(vec![]);
    let Some(Cmd::SubmitResolutionChoice(answer)) = command.cmd.as_mut() else {
        unreachable!()
    };
    answer.decision = rv1::ResolutionChoiceDecision::CastSpell as i32;
    answer.spell_cast_announcement = Some(rv1::SpellCastAnnouncement {
        cast_method: if permission.is_some() {
            rv1::CastMethod::Permission
        } else {
            rv1::CastMethod::WithoutManaCost
        } as i32,
        source: Some(exile_cast_source(object, generation(engine, object))),
        casting_permission_id: permission,
        targets,
        ..Default::default()
    });
    command
}

fn cast_offered(
    engine: &mut GameEngine,
    player: i32,
    object: u32,
    targets: Vec<TargetRef>,
) -> RuledEventBatch {
    let command = begin(engine, object, targets);
    accepted(engine, player, &command);
    commit(engine, player)
}

fn commit(engine: &mut GameEngine, player: i32) -> RuledEventBatch {
    let transaction_id = engine
        .state
        .pending_spell_cast
        .as_ref()
        .expect("the cast is announced")
        .transaction_id;
    accepted(
        engine,
        player,
        &RuledCommand {
            cmd: Some(Cmd::CommitSpellCast(rv1::CommitSpellCast {
                transaction_id,
                ..Default::default()
            })),
        },
    )
}

fn counters(engine: &GameEngine, object: u32) -> u32 {
    engine.state.objects[&object].counter_count(tricerules_cards::CounterKind::PlusOnePlusOne)
}

fn copies(engine: &GameEngine) -> usize {
    engine.state.card_copies.len()
}

fn in_group(mut targets: Vec<TargetRef>, group_index: u32) -> TargetRef {
    let mut target = targets.remove(0);
    target.group_index = group_index;
    target
}

#[test]
fn the_copy_is_published_cast_and_gone_without_a_second_trigger() {
    let mut engine = main_phase(361_001);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let card = cast(&mut engine, 0, PRACTICUM, vec![]);
    resolve_one(&mut engine);
    assert_eq!(counters(&engine, bears), 2);

    next_main(&mut engine, 0);
    assert_eq!(engine.state.stack.len(), 1);
    assert_eq!(
        copies(&engine),
        0,
        "the copy is made as the trigger resolves"
    );
    let batch = resolve_one(&mut engine);
    let copy = offer(&batch).candidate_object_ids[0];
    assert_ne!(copy, card);
    let view = batch
        .events
        .iter()
        .rev()
        .find_map(|event| match &event.ev {
            Some(Ev::ZoneView(view)) => Some(&view.per_player[0]),
            _ => None,
        })
        .expect("the offer publishes exile");
    assert!(view.exile_object_ids.contains(&card) && view.exile_object_ids.contains(&copy));
    let [published] = &view.exile_card_copies[..] else {
        panic!("one published copy");
    };
    assert_eq!(published.object_id, copy);
    assert_eq!(published.display_name, "Germination Practicum");
    assert!(published.preparation_source.is_none());

    // Cancelling the announcement keeps both the copy and the offer.
    let command = begin(&mut engine, copy, vec![]);
    accepted(&mut engine, 0, &command);
    let transaction_id = engine.state.pending_spell_cast.as_ref().unwrap();
    let transaction_id = transaction_id.transaction_id;
    let cancel = RuledCommand {
        cmd: Some(Cmd::CancelSpellCast(rv1::CancelSpellCast {
            transaction_id,
        })),
    };
    let batch = accepted(&mut engine, 0, &cancel);
    assert_eq!(offer(&batch).candidate_object_ids, [copy]);

    let batch = cast_offered(&mut engine, 0, copy, vec![]);
    let pushed = batch
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::StackPushed(pushed)) => Some(pushed),
            _ => None,
        })
        .expect("the copy is cast");
    assert!(pushed.object_id == copy && pushed.is_copy && !pushed.is_prepare_spell);
    resolve_one(&mut engine);
    assert_eq!(counters(&engine, bears), 4);
    assert!(!engine.state.objects.contains_key(&copy));
    assert!(!engine.state.players[0].exile.contains(&copy));
    assert_eq!(copies(&engine), 0);
    assert_eq!(engine.state.objects[&card].zone, Zone::Exile);

    next_main(&mut engine, 0);
    assert_eq!(engine.state.stack.len(), 1, "still one trigger each turn");
}

#[test]
fn a_declined_copy_ceases_and_the_trigger_does_not_need_the_exiled_card() {
    let mut engine = main_phase(361_002);
    let card = cast(&mut engine, 0, PRACTICUM, vec![]);
    resolve_one(&mut engine);
    // Another card with the name is not the first to resolve.
    cast(&mut engine, 0, PRACTICUM, vec![]);
    resolve_one(&mut engine);
    engine.state.players[0].exile.retain(|id| *id != card);
    engine.state.players[0].graveyard.push(card);
    engine.state.objects.get_mut(&card).unwrap().zone = Zone::Graveyard;
    *engine.state.zone_change_generation.entry(card).or_default() += 1;
    for _ in 0..2 {
        next_main(&mut engine, 0);
        assert_eq!(engine.state.stack.len(), 1);
        let copy = offered_copy(&mut engine);
        assert_eq!(engine.state.objects[&copy].zone, Zone::Exile);
        decline(&mut engine);
        assert!(!engine.state.objects.contains_key(&copy));
        assert_eq!(copies(&engine), 0);
    }
}

#[test]
fn copies_on_the_stack_count_for_their_own_controller() {
    // (who copies the spell, triggers for player 0, triggers for player 1)
    for (copier, mine, theirs) in [(0, 1, 0), (1, 1, 1)] {
        let mut engine = main_phase(361_003);
        let bears = inject_creature_on_battlefield(&mut engine, copier as usize, "grizzly_bears");
        let spell = cast(&mut engine, 0, PRACTICUM, vec![]);
        cast(&mut engine, copier, "twincast", stack_target(spell));
        resolve_one(&mut engine);
        resolve_one(&mut engine);
        assert_eq!(counters(&engine, bears), 2, "the copy resolved");
        resolve_one(&mut engine);
        next_main(&mut engine, 1);
        assert_eq!(engine.state.stack.len(), theirs, "copied by {copier}");
        next_main(&mut engine, 0);
        assert_eq!(engine.state.stack.len(), mine, "copied by {copier}");
    }
}

#[test]
fn a_countered_spell_establishes_nothing() {
    let mut engine = main_phase(361_004);
    let card = cast(&mut engine, 0, PRACTICUM, vec![]);
    cast(&mut engine, 1, "counterspell", stack_target(card));
    resolve_one(&mut engine);
    assert_eq!(engine.state.objects[&card].zone, Zone::Graveyard);
    next_main(&mut engine, 0);
    assert!(engine.state.stack.is_empty());
}

#[test]
fn the_trigger_waits_with_a_sagas_chapter() {
    let mut engine = main_phase(361_005);
    cast(&mut engine, 0, PRACTICUM, vec![]);
    resolve_one(&mut engine);
    cast(&mut engine, 0, "history_of_benalia", vec![]);
    resolve_one(&mut engine);
    resolve_one(&mut engine);
    next_main(&mut engine, 0);
    answer_trigger_order_in_engine_order(&mut engine);
    assert_eq!(engine.state.stack.len(), 2, "chapter II and paradigm");
}

#[test]
fn a_capstone_copy_casts_several_exiled_spells_while_it_resolves() {
    let mut engine = main_phase(361_006);
    let library = |engine: &mut GameEngine, cards: &[&str]| -> Vec<u32> {
        cards
            .iter()
            .rev()
            .map(|card| {
                let id = inject_library_card(engine, 0, card);
                engine.state.players[0].library.pop_back();
                engine.state.players[0].library.push_front(id);
                id
            })
            .collect()
    };
    library(&mut engine, &["hill_giant"]);
    cast(&mut engine, 0, "improvisation_capstone", vec![]);
    resolve_one(&mut engine);
    decline(&mut engine);
    next_main(&mut engine, 0);
    // Blaze has mana value 1 in the library, whatever X could be.
    let cards = library(
        &mut engine,
        &["forest", "blaze", "grizzly_bears", "shock", "divination"],
    );
    let [divination, shock, bears, blaze, forest] = cards[..] else {
        unreachable!()
    };
    let copy = offered_copy(&mut engine);
    cast_offered(&mut engine, 0, copy, vec![]);
    let batch = resolve_one(&mut engine);
    let mut offered = offer(&batch).candidate_object_ids;
    offered.sort_unstable();
    let mut expected = vec![shock, bears, blaze];
    expected.sort_unstable();
    assert_eq!(offered, expected, "total 1 + 2 + 1, and no land");
    assert_eq!(engine.state.objects[&divination].zone, Zone::Library);
    let land = begin(&mut engine, forest, vec![]);
    assert!(engine.apply_scenario_command(0, &land).is_err());

    let batch = cast_offered(&mut engine, 0, blaze, target_player(1));
    assert_eq!(offer(&batch).candidate_object_ids.len(), 2);
    cast_offered(&mut engine, 0, bears, vec![]);
    decline(&mut engine);
    let stack: Vec<u32> = engine.state.stack.iter().map(|item| item.id).collect();
    assert_eq!(stack, [blaze, bears], "the resolved copy left the stack");
    assert!(!engine.state.objects.contains_key(&copy));
    resolve_one(&mut engine);
    resolve_one(&mut engine);
    assert_eq!(engine.state.objects[&bears].zone, Zone::Battlefield);
    assert_eq!(engine.state.players[1].life, 20, "X is 0");
    for left in [shock, forest] {
        assert_eq!(engine.state.objects[&left].zone, Zone::Exile);
    }
}

#[test]
fn capstone_ends_when_nothing_exiled_can_be_cast() {
    let mut engine = main_phase(361_007);
    engine.state.players[0].library.clear();
    let land = inject_library_card(&mut engine, 0, "forest");
    let card = cast(&mut engine, 0, "improvisation_capstone", vec![]);
    let batch = resolve_one(&mut engine);
    assert!(find_resolution_choice(&batch).is_none());
    for exiled in [land, card] {
        assert_eq!(engine.state.objects[&exiled].zone, Zone::Exile);
    }
}

#[test]
fn echocasting_gives_the_targeted_player_the_token() {
    // (the bears leave first, tokens)
    for (leaves, tokens) in [(false, 1), (true, 0)] {
        let mut engine = main_phase(361_008);
        let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        let targets = vec![
            in_group(target_player(1), 0),
            in_group(target_object(bears), 1),
        ];
        let card = cast(&mut engine, 0, "echocasting_symposium", targets);
        if leaves {
            cast(&mut engine, 1, "unsummon", target_object(bears));
            resolve_one(&mut engine);
        }
        resolve_one(&mut engine);
        let made: Vec<_> = engine
            .state
            .objects
            .values()
            .filter(|object| object.is_token())
            .collect();
        assert_eq!(made.len(), tokens);
        for token in made {
            assert_eq!((token.owner, token.controller), (1, 1));
            assert_eq!((token.power, token.toughness), (Some(2), Some(2)));
        }
        // One legal target is enough to resolve, and so to establish paradigm.
        assert_eq!(engine.state.objects[&card].zone, Zone::Exile);
        next_main(&mut engine, 0);
        assert_eq!(engine.state.stack.len(), 1);
    }
}

#[test]
fn a_leaving_player_takes_their_cast_copy_and_trigger() {
    for on_stack in [false, true] {
        let mut engine = three_players(361_009);
        cast(&mut engine, 0, PRACTICUM, vec![]);
        resolve_one(&mut engine);
        next_main(&mut engine, 0);
        let copy = offered_copy(&mut engine);
        if on_stack {
            cast_offered(&mut engine, 0, copy, vec![]);
        }
        accepted(&mut engine, 0, &concede());
        assert!(!engine.state.objects.contains_key(&copy));
        assert_eq!(copies(&engine), 0);
        assert!(engine.state.stack.is_empty());
        assert!(engine.state.pending_resolution.is_none());
        next_main(&mut engine, 1);
        assert!(engine.state.stack.is_empty());
    }
}

#[test]
fn another_player_leaving_mid_payment_keeps_the_copy() {
    let mut engine = three_players(361_010);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    cast(&mut engine, 0, PRACTICUM, vec![]);
    resolve_one(&mut engine);
    next_main(&mut engine, 0);
    let copy = offered_copy(&mut engine);
    let command = begin(&mut engine, copy, vec![]);
    accepted(&mut engine, 0, &command);
    accepted(&mut engine, 2, &concede());
    commit(&mut engine, 0);
    resolve_one(&mut engine);
    assert_eq!(counters(&engine, bears), 4);
}

#[test]
fn a_player_leaving_while_their_copy_resolves_takes_it_along() {
    let mut engine = three_players(361_011);
    cast(&mut engine, 0, "improvisation_capstone", vec![]);
    engine.state.players[0].library.clear();
    resolve_one(&mut engine);
    for _ in 0..3 {
        inject_library_card(&mut engine, 0, "hill_giant");
    }
    next_main(&mut engine, 0);
    let copy = offered_copy(&mut engine);
    cast_offered(&mut engine, 0, copy, vec![]);
    let batch = resolve_one(&mut engine);
    assert_eq!(offer(&batch).candidate_object_ids.len(), 1);
    let batch = accepted(&mut engine, 0, &concede());
    let removed = |event: &rv1::RuledEvent| match &event.ev {
        Some(Ev::StackObjectRemoved(removed)) => removed.object_id == copy,
        _ => false,
    };
    assert!(batch.events.iter().any(removed), "clients drop the copy");
    assert!(!engine.state.objects.contains_key(&copy));
    assert_eq!(copies(&engine), 0);
    assert!(engine.state.stack.is_empty() && engine.state.pending_resolution.is_none());
    next_main(&mut engine, 1);
}
