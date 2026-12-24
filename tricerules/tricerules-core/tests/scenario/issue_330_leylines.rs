//! #330: "If this card is in your opening hand, you may begin the game with it on the
//! battlefield." (CR 103.6/103.6a) through the shared `BeginGameOnBattlefield` profile, plus the
//! printed abilities of Leyline Axe and Leyline of the Guildpact.
//!
//! Oracle and rulings checked against Scryfall on 2026-12-20. Every Leyline carries the ruling
//! that the starting player takes all such actions first, then each other player in turn order,
//! and then the first turn begins. Leyline of the Guildpact's 2024-02-02 rulings: lands keep
//! their other subtypes and gain each basic land type's mana ability.
use super::helpers::reject_unchanged;
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::{Color, CounterKind, Keyword};
use tricerules_core::{AttachmentRecipient, Zone};
use tricerules_proto::ruled::v1 as rv1;

const AXE: &str = "leyline_axe";
const GUILDPACT: &str = "leyline_of_the_guildpact";
const TRANSFORMATION: &str = "leyline_of_transformation";
const CAVERNS: &str = "gemstone_caverns";

/// A two-player game still in its opening procedure, with `starting` chosen to play first and
/// every player keeping seven cards, and the batch that opened the opening-hand window.
fn opening(seed: u64, decks: Vec<Vec<String>>, starting: i32) -> (GameEngine, RuledEventBatch) {
    let players: Vec<i32> = (0..decks.len() as i32).collect();
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &players,
        20,
        Some(decks),
        false,
    )
    .unwrap();
    let chooser = engine.state.opening.as_ref().unwrap().chooser;
    engine
        .apply_scenario_command(
            chooser,
            &RuledCommand {
                cmd: Some(Cmd::ChooseStartingPlayer(rv1::ChooseStartingPlayer {
                    starting_player_id: starting,
                })),
            },
        )
        .unwrap();
    let mut last = None;
    while let Some(actor) = engine.state.opening.as_ref().unwrap().mulligan_actor {
        last = Some(
            engine
                .apply_scenario_command(
                    actor,
                    &RuledCommand {
                        cmd: Some(Cmd::Mulligan(rv1::MulliganDecision { keep: true })),
                    },
                )
                .unwrap(),
        );
    }
    (engine, last.unwrap())
}

fn reference(engine: &GameEngine, object_id: u32) -> rv1::CostObjectRef {
    rv1::CostObjectRef {
        object_id,
        zone_change_generation: engine
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0),
    }
}

fn begin(source: rv1::CostObjectRef, exile: Option<rv1::CostObjectRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::BeginGameOnBattlefield(rv1::BeginGameOnBattlefield {
            source: Some(source),
            exile,
        })),
    }
}

fn finish() -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::FinishOpeningHandActions(
            rv1::FinishOpeningHandActions {},
        )),
    }
}

/// The recipient's current opening-hand offer: (card id, exiles a hand card) per source.
fn offers(engine: &GameEngine, batch: &RuledEventBatch, player: i32) -> (i32, Vec<(String, bool)>) {
    let opening = batch.legal_by_player[&player]
        .opening
        .clone()
        .expect("opening offer");
    assert_eq!(opening.stage, rv1::OpeningStage::HandActions as i32);
    let entries = opening
        .battlefield_entries
        .iter()
        .map(|offer| {
            let object = offer.card.as_ref().unwrap().object.as_ref().unwrap();
            (
                engine.state.objects[&object.object_id].card_id.clone(),
                offer.exiles_card_from_hand,
            )
        })
        .collect();
    (opening.deciding_player_id, entries)
}

fn logs(batch: &RuledEventBatch) -> Vec<String> {
    batch
        .events
        .iter()
        .filter_map(|event| match &event.ev {
            Some(rv1::ruled_event::Ev::Log(log)) => Some(log.text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn leyline_starting_player_acts_first_then_each_other_player_before_the_first_turn() {
    // Seat 1 plays first, so CR 103.6 gives it the window before seat 0.
    let (mut engine, batch) = opening(330_001, vec![deck_with(AXE, &[]); 2], 1);
    let (decider, entries) = offers(&engine, &batch, 1);
    assert_eq!(decider, 1);
    assert_eq!(entries, vec![(AXE.to_string(), false); 7]);
    // The other player learns only who is deciding; the private hand offer stays with its owner.
    assert_eq!(offers(&engine, &batch, 0), (1, vec![]));
    reject_unchanged(&mut engine, 0, &finish());

    let first = engine.state.players[1].hand[0];
    let other = engine.state.players[1].hand[1];
    // A plain Leyline exiles nothing, and a stale generation names no current hand card.
    let with_exile = begin(reference(&engine, first), Some(reference(&engine, other)));
    reject_unchanged(&mut engine, 1, &with_exile);
    let mut stale = reference(&engine, first);
    stale.zone_change_generation += 1;
    reject_unchanged(&mut engine, 1, &begin(stale, None));
    // Only the deciding player may act.
    let seat_zero_card = engine.state.players[0].hand[0];
    let out_of_turn = begin(reference(&engine, seat_zero_card), None);
    reject_unchanged(&mut engine, 0, &out_of_turn);

    let batch = engine
        .apply_scenario_command(1, &begin(reference(&engine, first), None))
        .unwrap();
    assert_eq!(engine.state.objects[&first].zone, Zone::Battlefield);
    assert_eq!(engine.state.objects[&first].controller, 1);
    assert_eq!(
        engine.state.objects[&first].counter_count(CounterKind::Luck),
        0
    );
    assert_eq!(engine.state.objects[&other].zone, Zone::Hand);
    assert_eq!(engine.state.players[1].hand.len(), 6);
    assert!(logs(&batch)
        .iter()
        .any(|line| line == "P1 begins the game with Leyline Axe on the battlefield."));

    // Any number of such actions, in any order: the same player keeps the window.
    let (decider, entries) = offers(&engine, &batch, 1);
    assert_eq!((decider, entries.len()), (1, 6));
    let second = engine.state.players[1].hand[0];
    engine
        .apply_scenario_command(1, &begin(reference(&engine, second), None))
        .unwrap();
    let batch = engine.apply_scenario_command(1, &finish()).unwrap();

    // Then the next player in turn order.
    let (decider, entries) = offers(&engine, &batch, 0);
    assert_eq!((decider, entries.len()), (0, 7));
    let seat_zero_axe = engine.state.players[0].hand[3];
    engine
        .apply_scenario_command(0, &begin(reference(&engine, seat_zero_axe), None))
        .unwrap();
    assert!(
        engine.state.opening.is_some(),
        "no turn before every player finishes"
    );
    engine.apply_scenario_command(0, &finish()).unwrap();

    assert!(engine.state.opening.is_none());
    assert_eq!(engine.state.turn, 1);
    assert_eq!(engine.state.active_player_id(), 1);
    assert!(engine.state.stack.is_empty());
    assert_eq!(engine.state.lands_played_this_turn, 0);
    for (player, object) in [(1, first), (1, second), (0, seat_zero_axe)] {
        assert_eq!(engine.state.objects[&object].zone, Zone::Battlefield);
        assert_eq!(engine.state.objects[&object].controller, player);
        assert_eq!(engine.state.objects[&object].attached_to, None);
    }
}

#[test]
fn leyline_offers_follow_each_cards_profile_beside_gemstone_caverns() {
    let mixed = deck_with(AXE, &[CAVERNS; 10]);
    let (mut engine, batch) = opening(330_002, vec![mixed.clone(), mixed], 0);
    let kinds = |engine: &GameEngine, player: usize| {
        engine.state.players[player]
            .hand
            .iter()
            .map(|id| engine.state.objects[id].card_id.clone())
            .collect::<Vec<_>>()
    };
    for player in [0, 1] {
        let hand = kinds(&engine, player);
        assert!(
            hand.iter().any(|id| id == AXE) && hand.iter().any(|id| id == CAVERNS),
            "seeded opening hands hold both profiles: {hand:?}"
        );
    }
    // The starting player may use Leylines but not Gemstone Caverns.
    let (_, starting) = offers(&engine, &batch, 0);
    let axes = kinds(&engine, 0).iter().filter(|id| *id == AXE).count();
    assert_eq!(starting, vec![(AXE.to_string(), false); axes]);
    let batch = engine.apply_scenario_command(0, &finish()).unwrap();

    // The other player sees both, and only Gemstone Caverns asks for a hand card to exile.
    let (decider, entries) = offers(&engine, &batch, 1);
    assert_eq!(decider, 1);
    assert_eq!(entries.len(), 7);
    for (card, exiles) in &entries {
        assert_eq!(*exiles, card == CAVERNS, "{card}");
    }
    let caverns = engine.state.players[1].hand[kinds(&engine, 1)
        .iter()
        .position(|id| id == CAVERNS)
        .unwrap()];
    let axe =
        engine.state.players[1].hand[kinds(&engine, 1).iter().position(|id| id == AXE).unwrap()];
    // Gemstone Caverns still requires its exile while another card remains.
    let without_exile = begin(reference(&engine, caverns), None);
    reject_unchanged(&mut engine, 1, &without_exile);
    engine
        .apply_scenario_command(
            1,
            &begin(reference(&engine, caverns), Some(reference(&engine, axe))),
        )
        .unwrap();
    assert_eq!(engine.state.objects[&caverns].zone, Zone::Battlefield);
    assert_eq!(
        engine.state.objects[&caverns].counter_count(CounterKind::Luck),
        1
    );
    assert_eq!(engine.state.objects[&axe].zone, Zone::Exile);
    engine.apply_scenario_command(1, &finish()).unwrap();
    assert!(engine.state.opening.is_none());
}

#[test]
fn leyline_of_the_guildpact_begins_the_game_from_an_opening_hand() {
    let (mut engine, batch) = opening(
        330_003,
        vec![deck_with(GUILDPACT, &[]), deck_with("forest", &[])],
        0,
    );
    let (_, entries) = offers(&engine, &batch, 0);
    assert_eq!(entries, vec![(GUILDPACT.to_string(), false); 7]);
    let source = engine.state.players[0].hand[0];
    engine
        .apply_scenario_command(0, &begin(reference(&engine, source), None))
        .unwrap();
    engine.apply_scenario_command(0, &finish()).unwrap();
    // The other player holds no such card, so the first turn begins.
    assert!(engine.state.opening.is_none());
    assert_eq!(engine.state.objects[&source].zone, Zone::Battlefield);
    let colors = engine.characteristics(source).unwrap().colors;
    assert_eq!(
        colors.len(),
        5,
        "its own static applies once it is on the battlefield"
    );
}

fn choose_type(batch: &RuledEventBatch, creature_type: &str) -> RuledCommand {
    let choice = find_resolution_choice(batch).expect("a creature type choice");
    let branch = choice
        .resolution_branches
        .iter()
        .find(|branch| branch.label == creature_type)
        .expect("a creature type");
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            resolution_prompt_id: choice.resolution_prompt_id,
            decision: rv1::ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: branch.branch_index,
            ..Default::default()
        })),
    }
}

#[test]
fn leylines_of_transformation_choose_their_types_in_the_opening_hand_window() {
    let (mut engine, _) = opening(
        330_006,
        vec![
            deck_with(TRANSFORMATION, &["grizzly_bears"; 10]),
            deck_with("forest", &[]),
        ],
        0,
    );
    let leylines: Vec<u32> = engine.state.players[0]
        .hand
        .iter()
        .copied()
        .filter(|id| engine.state.objects[id].card_id == TRANSFORMATION)
        .take(2)
        .collect();
    let [first, second] = leylines[..] else {
        panic!("the seeded hand holds two copies");
    };
    for (leyline, creature_type) in [(first, "Dragon"), (second, "Goblin")] {
        let batch = engine
            .apply_scenario_command(0, &begin(reference(&engine, leyline), None))
            .unwrap();
        let choose = choose_type(&batch, creature_type);
        // The as-enters choice comes before anything else in the window.
        reject_unchanged(&mut engine, 0, &finish());
        reject_unchanged(&mut engine, 1, &choose);
        engine.apply_scenario_command(0, &choose).unwrap();
        reject_unchanged(&mut engine, 0, &choose);
        assert_eq!(engine.state.objects[&leyline].zone, Zone::Battlefield);
    }
    engine.apply_scenario_command(0, &finish()).unwrap();
    assert!(engine.state.opening.is_none());
    let bears = *engine.state.players[0]
        .library
        .iter()
        .find(|id| engine.state.objects[id].card_id == "grizzly_bears")
        .unwrap();
    let types = engine.characteristics(bears).unwrap().types;
    for wanted in ["Bear", "Dragon", "Goblin"] {
        assert!(types.contains(&wanted.to_string()), "{types:?}");
    }
}

fn started(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([
            deck_with("forest", &[AXE, GUILDPACT, "grizzly_bears"]),
            deck_with("forest", &["grizzly_bears"]),
        ]),
    )
}

#[test]
fn leyline_axe_equips_for_three_with_plus_one_double_strike_and_trample() {
    let mut engine = started(330_004);
    let axe = move_ready_to_battlefield(&mut engine, 0, AXE);
    let bears = move_ready_to_battlefield(&mut engine, 0, "grizzly_bears");
    let opposing = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    assert_eq!(
        (
            engine.effective_power(bears),
            engine.effective_toughness(bears)
        ),
        (Some(2), Some(2))
    );
    assert!(!engine.effective_has_keyword(bears, Keyword::DoubleStrike));

    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let equip = activate_ability_for(&engine, axe, 0, target_object(bears));
    reject_unchanged(&mut engine, 0, &equip);
    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    let opposing_equip = activate_ability_for(&engine, axe, 0, target_object(opposing));
    reject_unchanged(&mut engine, 0, &opposing_equip);
    let equip = activate_ability_for(&engine, axe, 0, target_object(bears));
    engine.apply_scenario_command(0, &equip).unwrap();
    resolve_entire_stack_two_player(&mut engine);

    assert_eq!(
        engine.state.objects[&axe].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );
    assert_eq!(
        (
            engine.effective_power(bears),
            engine.effective_toughness(bears)
        ),
        (Some(3), Some(3))
    );
    assert!(engine.effective_has_keyword(bears, Keyword::DoubleStrike));
    assert!(engine.effective_has_keyword(bears, Keyword::Trample));
    assert!(!engine.effective_has_keyword(opposing, Keyword::Trample));
    assert_eq!(engine.effective_power(opposing), Some(2));
}

#[test]
fn leyline_of_the_guildpact_colors_your_nonland_permanents_and_gives_your_lands_every_basic_type() {
    let all = [
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ];
    let mut engine = started(330_005);
    let guildpact = move_ready_to_battlefield(&mut engine, 0, GUILDPACT);
    let bears = move_ready_to_battlefield(&mut engine, 0, "grizzly_bears");
    let axe = move_ready_to_battlefield(&mut engine, 0, AXE);
    let forest = move_ready_to_battlefield(&mut engine, 0, "forest");
    let opposing = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    let opposing_forest = move_ready_to_battlefield(&mut engine, 1, "forest");

    for object in [guildpact, bears, axe] {
        let colors = engine.characteristics(object).unwrap().colors;
        assert_eq!(colors.len(), 5, "{object}: {colors:?}");
        for color in all {
            assert!(colors.contains(&color));
        }
    }
    assert!(engine.characteristics(forest).unwrap().colors.is_empty());
    assert_eq!(
        engine.characteristics(opposing).unwrap().colors,
        [Color::Green]
    );
    let types = engine.characteristics(forest).unwrap().types;
    for land_type in ["Forest", "Plains", "Island", "Swamp", "Mountain"] {
        assert!(types.contains(&land_type.to_string()), "{types:?}");
    }
    assert_eq!(
        engine.characteristics(opposing_forest).unwrap().types,
        ["Land", "Forest"]
    );

    // Each added basic land type carries its intrinsic mana ability (CR 305.6).
    let mut produced = Vec::new();
    for option in 0..5 {
        let mut engine = started(330_005);
        move_ready_to_battlefield(&mut engine, 0, GUILDPACT);
        let forest = move_ready_to_battlefield(&mut engine, 0, "forest");
        let mut tap = activate_ability_for(&engine, forest, 0, vec![]);
        let Some(Cmd::ActivateAbility(ability)) = tap.cmd.as_mut() else {
            unreachable!()
        };
        ability.mana_option_index = option;
        engine.apply_scenario_command(0, &tap).unwrap();
        let pool = engine.state.players[0].mana_pool.unrestricted();
        let amounts = [pool.white, pool.blue, pool.black, pool.red, pool.green];
        assert_eq!(amounts.iter().sum::<u32>(), 1);
        produced.push(amounts.iter().position(|amount| *amount == 1).unwrap());
    }
    produced.sort_unstable();
    assert_eq!(produced, [0, 1, 2, 3, 4]);

    // The effects end when Leyline of the Guildpact leaves the battlefield.
    move_permanent_to_graveyard(&mut engine, 0, guildpact);
    assert_eq!(
        engine.characteristics(bears).unwrap().colors,
        [Color::Green]
    );
    assert!(engine.characteristics(axe).unwrap().colors.is_empty());
    assert_eq!(
        engine.characteristics(forest).unwrap().types,
        ["Land", "Forest"]
    );
}
