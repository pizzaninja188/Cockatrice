//! Actual-card scenarios for the queue-v155 simple-Saga token cohort.
//!
//! History of Benalia, The Birth of Meletis, Oath of the Grey Host and Origin of the Hulk are
//! three-chapter Sagas whose chapter effects use existing typed instructions. Expectations below
//! are printed Oracle values; they do not read the authored definition under test.
//!
//! CR 715.2b (chapter abilities trigger as lore counters reach their chapter number), 715.3a
//! (a Saga enters with a lore counter), 715.3c (precombat-main lore action) and 715.4 (sacrifice
//! after the final chapter ability leaves the stack). History of Benalia's 2018-04-27 ruling fixes
//! the final chapter to the Knights controlled when it resolves.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{Color, CounterKind, Keyword};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{ChooseTriggerTarget, TargetRef};

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("plains", &[]), deck_with("island", &[])]);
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

fn three_player_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("swamp", &[]),
        deck_with("forest", &[]),
        deck_with("island", &[]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1, 2],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn add_lore(e: &mut GameEngine) {
    e.state.turn_step = TurnStep::Draw;
    e.state.priority_idx = 0;
    e.state.passes_since_stack_change = 0;
    pass_priority_round(e);
}

/// Resolve the stack in a two- or three-player game: pass a complete priority round, then repeat
/// until the stack is empty. A parked resolution choice stops the loop with the stack empty.
fn resolve_stack(e: &mut GameEngine) {
    loop {
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        if e.state.stack.is_empty() {
            break;
        }
        pass_priority_round(e);
    }
}

fn choose_trigger_targets(targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

fn pending_search_candidates(e: &GameEngine) -> Vec<u32> {
    e.state
        .pending_resolution
        .as_ref()
        .expect("private library search")
        .presentation
        .candidates
        .clone()
}

fn shuffle_log_count(batch: &RuledEventBatch, player: i32) -> usize {
    batch
        .events
        .iter()
        .filter(|event| {
            matches!(
                &event.ev,
                Some(Ev::Log(log)) if log.text == format!("P{player} shuffles their library.")
            )
        })
        .count()
}

#[test]
fn q155_saga_canary_simplest_birth_of_meletis_tutors_wall_and_gains_two() {
    let mut e = engine(155_010_001);
    e.state.players[0].library.clear();
    let plains = inject_library_card(&mut e, 0, "plains");
    let forest = inject_library_card(&mut e, 0, "forest");
    let tundra = inject_library_card(&mut e, 0, "tundra");
    inject_card_into_hand(&mut e, 0, "the_birth_of_meletis");
    let saga = move_ready_to_battlefield(&mut e, 0, "the_birth_of_meletis");
    resolve_stack(&mut e);

    assert_eq!(
        e.state.objects[&saga].counter_count(CounterKind::Lore),
        1,
        "the Saga enters with its first lore counter"
    );
    let search = e
        .state
        .pending_resolution
        .as_ref()
        .expect("chapter I is a private library search");
    assert_eq!(search.deciding_player, 0, "the controller searches");
    let candidates = pending_search_candidates(&e);
    assert!(candidates.contains(&plains), "a basic Plains is offered");
    assert!(
        !candidates.contains(&forest),
        "a basic Forest is not a Plains"
    );
    assert!(
        !candidates.contains(&tundra),
        "a nonbasic Plains is not a basic Plains card"
    );
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![plains]))
        .expect("choose the basic Plains");
    assert_eq!(e.state.objects[&plains].zone, Zone::Hand);
    assert_eq!(shuffle_log_count(&completion, 0), 1, "the search shuffles");
    assert!(
        completion.events.iter().any(|event| matches!(
            &event.ev,
            Some(Ev::CardsRevealed(reveal))
                if reveal.cards.len() == 1 && reveal.cards[0].object_id == plains
        )),
        "only the chosen Plains is revealed"
    );
    assert!(e.state.pending_resolution.is_none());

    add_lore(&mut e);
    assert_eq!(e.state.objects[&saga].counter_count(CounterKind::Lore), 2);
    resolve_stack(&mut e);
    let walls = battlefield_token_oids(&e, 0, "wall_c_0_4_defender");
    assert_eq!(walls.len(), 1, "chapter II creates exactly one Wall");
    let wall = e.characteristics(walls[0]).expect("Wall characteristics");
    assert_eq!((wall.power, wall.toughness), (Some(0), Some(4)));
    assert_eq!(wall.colors, Vec::<Color>::new(), "the Wall is colorless");
    assert!(wall.types.iter().any(|t| t == "Artifact"), "artifact Wall");
    assert!(wall.types.iter().any(|t| t == "Creature"), "creature Wall");
    assert!(wall.types.iter().any(|t| t == "Wall"), "Wall subtype");
    assert!(wall.keywords.contains(&Keyword::Defender), "defender");

    add_lore(&mut e);
    assert_eq!(e.state.objects[&saga].counter_count(CounterKind::Lore), 3);
    resolve_stack(&mut e);
    assert_eq!(e.state.players[0].life, 22, "chapter III gains exactly 2");
    assert_eq!(
        e.state.objects[&saga].zone,
        Zone::Graveyard,
        "the Saga is sacrificed after chapter III"
    );
}

#[test]
fn q155_saga_canary_hardest_oath_of_the_grey_host_scopes_target_and_each_opponent() {
    let mut e = three_player_engine(155_010_002);
    inject_card_into_hand(&mut e, 0, "oath_of_the_grey_host");
    let saga = move_ready_to_battlefield(&mut e, 0, "oath_of_the_grey_host");
    assert_eq!(e.state.pending_triggers.len(), 1, "chapter I is pending");
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(target_player(0)))
            .is_err(),
        "the controller is not a legal target opponent"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(target_player(1)))
        .expect("target the first opponent");

    resolve_stack(&mut e);
    assert_eq!(
        battlefield_token_oids(&e, 0, "food").len(),
        1,
        "the controller creates one Food"
    );
    assert_eq!(
        battlefield_token_oids(&e, 1, "food").len(),
        1,
        "the targeted opponent creates one Food"
    );
    assert!(
        battlefield_token_oids(&e, 2, "food").is_empty(),
        "the untargeted opponent creates no Food"
    );

    add_lore(&mut e);
    assert_eq!(e.state.objects[&saga].counter_count(CounterKind::Lore), 2);
    resolve_stack(&mut e);
    assert_eq!(e.state.players[1].life, 17, "each opponent loses 3 life");
    assert_eq!(e.state.players[2].life, 17, "each opponent loses 3 life");
    assert_eq!(e.state.players[0].life, 20, "the controller loses no life");
    assert_eq!(
        battlefield_token_oids(&e, 0, "treasure").len(),
        1,
        "chapter II creates exactly one Treasure for the controller"
    );

    add_lore(&mut e);
    assert_eq!(e.state.objects[&saga].counter_count(CounterKind::Lore), 3);
    resolve_stack(&mut e);
    let spirits = battlefield_token_oids(&e, 0, "spirit_w_1_1_flying");
    assert_eq!(
        spirits.len(),
        3,
        "chapter III creates exactly three Spirits"
    );
    for spirit in spirits {
        let c = e.characteristics(spirit).expect("Spirit characteristics");
        assert_eq!((c.power, c.toughness), (Some(1), Some(1)));
        assert_eq!(c.colors, vec![Color::White]);
        assert!(c.keywords.contains(&Keyword::Flying));
        assert!(e.state.objects[&spirit].tapped, "the Spirits enter tapped");
    }
    assert_eq!(
        e.state.objects[&saga].zone,
        Zone::Graveyard,
        "the Saga is sacrificed after chapter III"
    );
}

#[test]
fn q155_saga_history_of_benalia_makes_two_knights_then_pumps_only_knights() {
    let mut e = engine(155_010_003);
    let bears = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let opponent_knight = inject_permanent_on_battlefield(&mut e, 1, "knight_w_2_2_vigilance");
    inject_card_into_hand(&mut e, 0, "history_of_benalia");
    let saga = move_ready_to_battlefield(&mut e, 0, "history_of_benalia");
    resolve_stack(&mut e);
    assert_eq!(
        battlefield_token_oids(&e, 0, "knight_w_2_2_vigilance").len(),
        1,
        "chapter I creates one Knight"
    );
    add_lore(&mut e);
    resolve_stack(&mut e);
    let knights = battlefield_token_oids(&e, 0, "knight_w_2_2_vigilance");
    assert_eq!(knights.len(), 2, "chapter II creates the second Knight");
    for &knight in &knights {
        let c = e.characteristics(knight).expect("Knight characteristics");
        assert_eq!((c.power, c.toughness), (Some(2), Some(2)));
        assert_eq!(c.colors, vec![Color::White]);
        assert!(c.keywords.contains(&Keyword::Vigilance));
    }

    add_lore(&mut e);
    resolve_stack(&mut e);
    for &knight in &knights {
        let c = e.characteristics(knight).expect("pumped Knight");
        assert_eq!(
            (c.power, c.toughness),
            (Some(4), Some(3)),
            "Knights get +2/+1"
        );
    }
    assert_eq!(
        e.characteristics(bears).map(|c| (c.power, c.toughness)),
        Some((Some(2), Some(2))),
        "a non-Knight is unaffected"
    );
    assert_eq!(
        e.characteristics(opponent_knight)
            .map(|c| (c.power, c.toughness)),
        Some((Some(2), Some(2))),
        "an opponent's Knight is unaffected"
    );
    assert_eq!(e.state.objects[&saga].zone, Zone::Graveyard);
}

#[test]
fn q155_saga_origin_of_the_hulk_makes_a_citizen_and_pumps_one_creature() {
    let mut e = engine(155_010_004);
    let bears = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let opponent_bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "origin_of_the_hulk");
    let saga = move_ready_to_battlefield(&mut e, 0, "origin_of_the_hulk");
    resolve_stack(&mut e);
    let citizens = battlefield_token_oids(&e, 0, "citizen_gw_1_1");
    assert_eq!(citizens.len(), 1, "chapter I creates one Citizen");
    let citizen = e
        .characteristics(citizens[0])
        .expect("Citizen characteristics");
    assert_eq!((citizen.power, citizen.toughness), (Some(1), Some(1)));
    assert_eq!(citizen.colors, vec![Color::Green, Color::White]);

    add_lore(&mut e);
    assert_eq!(e.state.objects[&saga].counter_count(CounterKind::Lore), 2);
    assert_eq!(e.state.pending_triggers.len(), 1, "chapter II is pending");
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(target_object(opponent_bears)))
            .is_err(),
        "chapter II targets only a creature you control"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(target_object(bears)))
        .expect("target your own creature");
    resolve_stack(&mut e);
    assert_eq!(
        e.state.objects[&bears].counter_count(CounterKind::PlusOnePlusOne),
        2,
        "two +1/+1 counters"
    );

    add_lore(&mut e);
    assert_eq!(e.state.objects[&saga].counter_count(CounterKind::Lore), 3);
    assert_eq!(e.state.pending_triggers.len(), 1, "chapter III is pending");
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(target_object(opponent_bears)))
            .is_err(),
        "chapter III targets only a creature you control"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(target_object(bears)))
        .expect("target your own creature");
    resolve_stack(&mut e);
    let pumped = e.characteristics(bears).expect("pumped Bear");
    assert_eq!((pumped.power, pumped.toughness), (Some(7), Some(7)));
    assert!(pumped.keywords.contains(&Keyword::Trample));
    assert_eq!(
        e.characteristics(opponent_bears)
            .map(|c| (c.power, c.toughness)),
        Some((Some(2), Some(2))),
        "the opponent's creature is unaffected"
    );
    assert_eq!(e.state.objects[&saga].zone, Zone::Graveyard);
}

#[test]
fn q155_saga_birth_of_meletis_fails_to_find_without_a_basic_plains() {
    let mut e = engine(155_010_005);
    e.state.players[0].library.clear();
    let forest = inject_library_card(&mut e, 0, "forest");
    inject_card_into_hand(&mut e, 0, "the_birth_of_meletis");
    let saga = move_ready_to_battlefield(&mut e, 0, "the_birth_of_meletis");
    resolve_stack(&mut e);
    let search = e
        .state
        .pending_resolution
        .as_ref()
        .expect("chapter I is a private library search");
    assert_eq!(search.deciding_player, 0, "the controller searches");
    assert!(
        pending_search_candidates(&e).is_empty(),
        "no basic Plains is offered"
    );
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(Vec::new()))
        .expect("decline to find");
    assert_eq!(e.state.objects[&forest].zone, Zone::Library);
    assert_eq!(
        shuffle_log_count(&completion, 0),
        1,
        "the search still shuffles"
    );
    assert!(
        !completion
            .events
            .iter()
            .any(|event| matches!(&event.ev, Some(Ev::CardsRevealed(_)))),
        "failing to find reveals no card"
    );

    add_lore(&mut e);
    resolve_stack(&mut e);
    assert_eq!(
        battlefield_token_oids(&e, 0, "wall_c_0_4_defender").len(),
        1,
        "chapter II still resolves after the failed search"
    );
    add_lore(&mut e);
    resolve_stack(&mut e);
    assert_eq!(e.state.players[0].life, 22, "chapter III still resolves");
    assert_eq!(e.state.objects[&saga].zone, Zone::Graveyard);
}

#[test]
fn q155_saga_history_of_benalia_does_not_pump_a_later_knight() {
    let mut e = engine(155_010_006);
    let bears = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "history_of_benalia");
    let saga = move_ready_to_battlefield(&mut e, 0, "history_of_benalia");
    resolve_stack(&mut e);
    add_lore(&mut e);
    resolve_stack(&mut e);
    add_lore(&mut e);
    resolve_stack(&mut e);
    assert_eq!(e.state.objects[&saga].zone, Zone::Graveyard);

    inject_card_into_hand(&mut e, 0, "dub");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "dub");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(bears)))
        .expect("cast Dub on the Bear");
    resolve_stack(&mut e);
    let pumped = e.characteristics(bears).expect("Dub Bear");
    assert!(
        pumped.types.iter().any(|t| t == "Knight"),
        "Dub makes the Bear a Knight"
    );
    assert_eq!(
        (pumped.power, pumped.toughness),
        (Some(4), Some(4)),
        "Dub's +2/+2 applies, but the earlier History pump does not"
    );
}
