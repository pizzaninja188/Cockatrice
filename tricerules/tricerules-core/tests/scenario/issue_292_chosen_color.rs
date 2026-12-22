//! Issue #292: the chosen-color lands and Heraldic Banner.
//!
//! Expectations are the printed Oracle text and rulings. CR 614.12 makes the color a choice of the
//! would-be controller before the permanent enters, CR 607.2d links it to the printed abilities of
//! that same permanent, CR 400.7 forgets it with the object, CR 707.2 leaves it out of copiable
//! values, and CR 605.3b resolves the mana abilities at once.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{BasicLandType, ContinuousEffectKind, EffectDuration};
use tricerules_core::state::PhasedOutStatus;
use tricerules_core::{AffectedScope, ContinuousEffect, Zone};
use tricerules_proto::ruled::v1::{
    land_source, AbilityInfo, AbilitySourceZone, LandSource, PlayLand,
};

type Mana = (u32, u32, u32, u32, u32, u32);

const NO_MANA: Mana = (0, 0, 0, 0, 0, 0);
const COLORS: [(&str, Mana); 5] = [
    ("White", (1, 0, 0, 0, 0, 0)),
    ("Blue", (0, 1, 0, 0, 0, 0)),
    ("Black", (0, 0, 1, 0, 0, 0)),
    ("Red", (0, 0, 0, 1, 0, 0)),
    ("Green", (0, 0, 0, 0, 1, 0)),
];
const WHITE: u32 = 0;
const BLUE: u32 = 1;
const RED: u32 = 3;
const GREEN: u32 = 4;

const LANDS: [&str; 8] = [
    "crossroads_village",
    "uncharted_haven",
    "mirage_mesa",
    "night_market",
    "valgavoths_lair",
    "edgewall_inn",
    "sunken_citadel",
    "tarnation_vista",
];

fn engine_with(seed: u64, players: &[i32]) -> GameEngine {
    let decks = Some(
        players
            .iter()
            .map(|_| deck_with("forest", &[]))
            .collect::<Vec<_>>(),
    );
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        players,
        20,
        decks,
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn engine(seed: u64) -> GameEngine {
    engine_with(seed, &[0, 1])
}

fn choose(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            decision: ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: index,
            ..Default::default()
        })),
    }
}

/// Play `card` for `player` (an index equal to its id) up to its color prompt.
fn offer_land(engine: &mut GameEngine, player: usize, card: &str) -> (u32, RuledEventBatch) {
    let id = engine.state.players[player].id;
    let land = inject_card_into_hand(engine, player, card);
    let slot = engine.state.players[player]
        .hand
        .iter()
        .position(|oid| *oid == land)
        .unwrap();
    let batch = engine
        .apply_scenario_command(id, &play_land(slot))
        .unwrap_or_else(|error| panic!("play {card}: {error:?}"));
    (land, batch)
}

fn enter_land(engine: &mut GameEngine, player: usize, card: &str, color: u32) -> u32 {
    let (land, _) = offer_land(engine, player, card);
    let id = engine.state.players[player].id;
    engine
        .apply_scenario_command(id, &choose(color))
        .unwrap_or_else(|error| panic!("{card} color: {error:?}"));
    land
}

fn enter_banner(engine: &mut GameEngine, color: u32) -> u32 {
    let banner = cast_artifact(engine, "heraldic_banner");
    engine
        .apply_scenario_command(0, &choose(color))
        .expect("choose the banner's color");
    banner
}

fn cast_artifact(engine: &mut GameEngine, card: &str) -> u32 {
    let object = inject_card_into_hand(engine, 0, card);
    grant_pool(engine, 0);
    let slot = hand_index_for_card(engine, 0, card);
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    pass_priority_round(engine);
    empty_pool(engine, 0);
    object
}

fn confiscate(engine: &mut GameEngine, player: usize, target: u32) {
    let id = engine.state.players[player].id;
    inject_card_into_hand(engine, player, "confiscate");
    grant_pool(engine, player);
    let slot = hand_index_for_card(engine, player, "confiscate");
    engine
        .apply_scenario_command(id, &cast_spell(slot, target_object(target)))
        .expect("cast Confiscate");
    pass_priority_round(engine);
    empty_pool(engine, player);
    assert_eq!(engine.state.objects[&target].controller, id);
}

fn empty_pool(engine: &mut GameEngine, player: usize) {
    *engine.state.players[player].mana_pool.ordinary_mut() = Default::default();
}

fn pool(engine: &GameEngine, player: usize) -> Mana {
    let pool = engine.state.players[player].mana_pool.unrestricted();
    (
        pool.white,
        pool.blue,
        pool.black,
        pool.red,
        pool.green,
        pool.colorless,
    )
}

fn untap(engine: &mut GameEngine, object: u32) {
    engine.state.objects.get_mut(&object).unwrap().tapped = false;
    engine.initial_response_batch();
}

fn next_own_main(engine: &mut GameEngine) {
    end_active_turn(engine, 0);
    advance_to_main1_from_game_start(engine);
    end_active_turn(engine, 1);
    advance_to_main1_from_game_start(engine);
    assert_eq!(engine.state.active_player_id(), 0);
}

fn abilities(engine: &mut GameEngine, object: u32) -> Vec<AbilityInfo> {
    engine
        .initial_response_batch()
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ZoneView(view)) => view
                .per_player
                .iter()
                .flat_map(|player| &player.battlefield_objects)
                .find(|view| view.object_id == object)
                .map(|view| view.activated_abilities.clone()),
            _ => None,
        })
        .expect("the permanent is published")
}

fn labels(engine: &mut GameEngine, object: u32) -> Vec<String> {
    let index = engine
        .state
        .players
        .iter()
        .position(|player| player.battlefield.contains(&object))
        .expect("a controller");
    zone_view_rules_annotation_labels(engine, index, object)
}

fn pt(engine: &GameEngine, object: u32) -> (u32, u32) {
    let value = engine.characteristics(object).expect("characteristics");
    (value.power.unwrap(), value.toughness.unwrap())
}

#[test]
fn chosen_color_lands_enter_tapped_and_make_only_the_chosen_color() {
    for (card_index, card) in LANDS.into_iter().enumerate() {
        for (index, (name, mana)) in COLORS.into_iter().enumerate() {
            let context = format!("{card} choosing {name}");
            let mut engine = engine(29_200_000 + (card_index * 5 + index) as u64);
            let (land, batch) = offer_land(&mut engine, 0, card);
            let prompt = find_resolution_choice(&batch).expect("a color prompt");
            assert_eq!(
                prompt.choice_kind(),
                ChoiceKind::ResolutionBranch,
                "{context}"
            );
            assert_eq!((prompt.min, prompt.max), (1, 1), "{context}");
            assert_eq!(prompt.deciding_player_id, 0, "{context}");
            assert_eq!(prompt.source_object_id, land, "{context}");
            let offered: Vec<_> = prompt
                .resolution_branches
                .iter()
                .map(|branch| (branch.label.as_str(), branch.selectable))
                .collect();
            assert_eq!(offered, COLORS.map(|(name, _)| (name, true)), "{context}");
            assert_eq!(engine.state.objects[&land].zone, Zone::Hand, "{context}");

            let chosen = engine
                .apply_scenario_command(0, &choose(index as u32))
                .unwrap_or_else(|error| panic!("{context}: {error:?}"));
            assert!(find_resolution_choice(&chosen).is_none(), "{context}");
            assert!(
                chosen.events.iter().any(|event| matches!(&event.ev,
                    Some(Ev::Log(log)) if log.text
                        == format!("P0 chooses {} for this permanent.", name.to_lowercase()))),
                "{context}: the choice is public"
            );
            assert_eq!(engine.state.objects[&land].zone, Zone::Battlefield);
            assert!(engine.state.objects[&land].tapped, "{context}");
            assert!(labels(&mut engine, land)
                .contains(&format!("Chosen color: {}", name.to_lowercase())));
            assert!(apply_ability(&mut engine, 0, land, 0, vec![]).is_err());

            next_own_main(&mut engine);
            let info = abilities(&mut engine, land)[0].clone();
            assert!(info.is_mana_ability, "{context}");
            assert_eq!(info.mana_produced, name_symbol(name), "{context}");
            let mut wrong = activate_ability_for(&engine, land, 0, vec![]);
            let Some(Cmd::ActivateAbility(command)) = wrong.cmd.as_mut() else {
                unreachable!()
            };
            command.mana_option_index = 1;
            assert!(engine.apply_scenario_command(0, &wrong).is_err());
            assert!(!engine.state.objects[&land].tapped, "{context}");
            apply_ability(&mut engine, 0, land, 0, vec![]).expect("tap for mana");
            assert_eq!(pool(&engine, 0), mana, "{context}");
            assert!(engine.state.objects[&land].tapped, "{context}");
            assert!(engine.state.stack.is_empty(), "{context}");
        }
    }
}

fn name_symbol(name: &str) -> &'static str {
    match name {
        "White" => "W",
        "Blue" => "U",
        "Black" => "B",
        "Red" => "R",
        _ => "G",
    }
}

#[test]
fn malformed_and_foreign_color_answers_leave_the_entry_waiting() {
    let mut engine = engine(29_201_000);
    let (land, _) = offer_land(&mut engine, 0, "uncharted_haven");
    assert!(engine.apply_scenario_command(1, &choose(BLUE)).is_err());
    assert!(engine.apply_scenario_command(0, &choose(5)).is_err());
    assert!(engine
        .apply_scenario_command(
            0,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline)
        )
        .is_err());
    assert!(engine.apply_scenario_command(0, &pass()).is_err());
    assert_eq!(engine.state.objects[&land].zone, Zone::Hand);
    engine
        .apply_scenario_command(0, &choose(BLUE))
        .expect("the choice is still open");
    assert!(engine.apply_scenario_command(0, &choose(RED)).is_err());
    assert!(labels(&mut engine, land).contains(&"Chosen color: blue".to_string()));
}

/// Choosing a color commutes with every other entry replacement, so CR 616.1 leaves the player
/// nothing to order: only the color is asked, even beside another "enters tapped" effect.
#[test]
fn the_color_choice_needs_no_replacement_ordering_prompt() {
    let mut engine = engine(29_202_000);
    inject_permanent_on_battlefield(&mut engine, 1, "orb_of_dreams");
    let (land, batch) = offer_land(&mut engine, 0, "uncharted_haven");
    assert_eq!(
        find_resolution_choice(&batch).unwrap().choice_kind(),
        ChoiceKind::ResolutionBranch
    );
    let chosen = engine
        .apply_scenario_command(0, &choose(GREEN))
        .expect("choose green");
    // The two "enters tapped" effects still order as before.
    let order = find_resolution_choice(&chosen).expect("two tapping effects apply");
    assert_eq!(order.choice_kind(), ChoiceKind::ReplacementEffect);
    engine
        .apply_scenario_command(
            0,
            &submit_resolution_choice(vec![order.candidate_object_ids[0]]),
        )
        .expect("order the tapping effects");
    assert!(engine.state.objects[&land].tapped);
    untap(&mut engine, land);
    apply_ability(&mut engine, 0, land, 0, vec![]).expect("tap for green");
    assert_eq!(pool(&engine, 0), (0, 0, 0, 0, 1, 0));
}

#[test]
fn a_returned_land_forgets_its_color_and_asks_again() {
    let mut engine = engine(29_203_000);
    let land = enter_land(&mut engine, 0, "uncharted_haven", BLUE);
    inject_card_into_hand(&mut engine, 0, "boomerang");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "boomerang");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(land)))
        .expect("cast Boomerang");
    pass_priority_round(&mut engine);
    assert_eq!(engine.state.objects[&land].zone, Zone::Hand);

    next_own_main(&mut engine);
    let slot = hand_index_for_card(&engine, 0, "uncharted_haven");
    let batch = engine
        .apply_scenario_command(0, &play_land(slot))
        .expect("replay the land");
    assert!(find_resolution_choice(&batch).is_some());
    engine
        .apply_scenario_command(0, &choose(RED))
        .expect("choose red");
    let labels = labels(&mut engine, land);
    assert!(labels.contains(&"Chosen color: red".to_string()));
    assert!(!labels.contains(&"Chosen color: blue".to_string()));
    untap(&mut engine, land);
    apply_ability(&mut engine, 0, land, 0, vec![]).expect("tap for red");
    assert_eq!(pool(&engine, 0), (0, 0, 0, 1, 0, 0));
}

#[test]
fn a_new_controller_keeps_the_color_and_receives_the_mana() {
    let mut engine = engine_with(29_204_000, &[0, 1, 2]);
    let land = enter_land(&mut engine, 0, "mirage_mesa", RED);
    end_active_turn(&mut engine, 0);
    advance_to_main1_from_game_start(&mut engine);
    assert_eq!(engine.state.active_player_id(), 1);
    confiscate(&mut engine, 1, land);
    untap(&mut engine, land);
    assert!(apply_ability(&mut engine, 0, land, 0, vec![]).is_err());
    apply_ability(&mut engine, 1, land, 0, vec![]).expect("the new controller taps it");
    assert_eq!(pool(&engine, 0), NO_MANA);
    assert_eq!(pool(&engine, 1), (0, 0, 0, 1, 0, 0));
}

/// Rulings: with no chosen color the mana ability makes no mana, and the banner's static ability
/// does nothing, including for colorless creatures.
#[test]
fn without_a_chosen_color_nothing_is_produced_or_pumped() {
    let mut engine = engine(29_205_000);
    let creature = inject_creature_on_battlefield(&mut engine, 0, "savannah_lions");
    let colorless = inject_creature_on_battlefield(&mut engine, 0, "memnite");
    let before = (pt(&engine, creature), pt(&engine, colorless));
    for (card, slots) in [
        ("uncharted_haven", vec![0]),
        ("sunken_citadel", vec![0, 1]),
        ("heraldic_banner", vec![0]),
    ] {
        for slot in slots {
            let source = inject_permanent_on_battlefield(&mut engine, 0, card);
            assert_eq!(
                abilities(&mut engine, source)[slot as usize].mana_produced,
                ""
            );
            apply_ability(&mut engine, 0, source, slot, vec![])
                .unwrap_or_else(|error| panic!("{card}: still activatable: {error:?}"));
            assert!(engine.state.objects[&source].tapped, "{card}");
            assert_eq!(pool(&engine, 0), NO_MANA, "{card}");
            assert!(engine.state.players[0]
                .mana_pool
                .restricted_contributions()
                .is_empty());
        }
    }
    assert_eq!((pt(&engine, creature), pt(&engine, colorless)), before);
}

#[test]
fn an_unrelated_concession_reoffers_the_color_choice() {
    let mut engine = engine_with(29_206_000, &[4, 9, 15]);
    let (land, _) = offer_land(&mut engine, 0, "uncharted_haven");
    let concession = engine
        .apply_scenario_command(9, &concede())
        .expect("an opponent may concede");
    let prompt = find_resolution_choice(&concession).expect("the choice is offered again");
    assert_eq!(prompt.deciding_player_id, 4);
    assert_eq!(prompt.resolution_branches.len(), 5);
    engine
        .apply_scenario_command(4, &choose(WHITE))
        .expect("choose white");
    assert!(engine.state.players[0].battlefield.contains(&land));
    assert!(labels(&mut engine, land).contains(&"Chosen color: white".to_string()));
}

#[test]
fn the_choosing_players_concession_abandons_the_land() {
    let mut engine = engine_with(29_207_000, &[4, 9, 15]);
    let (land, _) = offer_land(&mut engine, 0, "uncharted_haven");
    let concession = engine
        .apply_scenario_command(4, &concede())
        .expect("the chooser may concede");
    assert!(find_resolution_choice(&concession).is_none());
    assert!(engine.state.pending_resolution.is_none());
    assert!(!engine.state.objects.contains_key(&land));
    let actor = engine.state.priority_player_id();
    assert_ne!(actor, 4);
    engine
        .apply_scenario_command(actor, &pass())
        .expect("the game goes on");
}

#[test]
fn the_same_commands_replay_to_the_same_batches() {
    let run = || {
        let mut engine = engine(29_208_000);
        let (land, offered) = offer_land(&mut engine, 0, "sunken_citadel");
        let chosen = engine
            .apply_scenario_command(0, &choose(GREEN))
            .expect("choose green");
        untap(&mut engine, land);
        let tapped = apply_ability(&mut engine, 0, land, 1, vec![]).expect("tap for two green");
        (offered, chosen, tapped, engine.initial_response_batch())
    };
    assert_eq!(run(), run());
}

#[test]
fn heraldic_banner_pumps_only_its_controllers_creatures_of_the_color() {
    let mut engine = engine(29_209_000);
    let green = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let gold = inject_creature_on_battlefield(&mut engine, 0, "songcrafter_mage");
    let white = inject_creature_on_battlefield(&mut engine, 0, "savannah_lions");
    let colorless = inject_creature_on_battlefield(&mut engine, 0, "memnite");
    let foreign = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let base = [green, gold, white, colorless, foreign].map(|oid| pt(&engine, oid));
    let banner = enter_banner(&mut engine, GREEN);
    assert!(
        !engine.state.objects[&banner].tapped,
        "the banner does not enter tapped"
    );
    let up = |(power, toughness)| (power + 1, toughness);
    assert_eq!(pt(&engine, green), up(base[0]));
    assert_eq!(pt(&engine, gold), up(base[1]));
    assert_eq!(pt(&engine, white), base[2]);
    assert_eq!(pt(&engine, colorless), base[3]);
    assert_eq!(pt(&engine, foreign), base[4]);
    // Creatures that arrive later are covered too.
    let late = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    assert_eq!(pt(&engine, late), up(base[0]));
    apply_ability(&mut engine, 0, banner, 0, vec![]).expect("tap the banner");
    assert_eq!(pool(&engine, 0), (0, 0, 0, 0, 1, 0));

    end_active_turn(&mut engine, 0);
    advance_to_main1_from_game_start(&mut engine);
    confiscate(&mut engine, 1, banner);
    assert_eq!(pt(&engine, green), base[0]);
    assert_eq!(pt(&engine, foreign), up(base[4]));
}

/// CR 707.2: the copy has the abilities but not the choice, so it asks for its own color.
#[test]
fn a_copied_banner_chooses_its_own_color() {
    let mut engine = engine(29_210_000);
    let green = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let white = inject_creature_on_battlefield(&mut engine, 0, "savannah_lions");
    let base = [green, white].map(|oid| pt(&engine, oid));
    let banner = enter_banner(&mut engine, GREEN);
    let copy = cast_artifact(&mut engine, "sculpting_steel");
    let copied = engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![banner]))
        .expect("copy the banner");
    assert_eq!(
        find_resolution_choice(&copied).unwrap().source_object_id,
        copy
    );
    engine
        .apply_scenario_command(0, &choose(WHITE))
        .expect("choose white for the copy");
    assert_eq!(pt(&engine, green), (base[0].0 + 1, base[0].1));
    assert_eq!(pt(&engine, white), (base[1].0 + 1, base[1].1));
    apply_ability(&mut engine, 0, copy, 0, vec![]).expect("tap the copy");
    assert_eq!(pool(&engine, 0), (1, 0, 0, 0, 0, 0));
    apply_ability(&mut engine, 0, banner, 0, vec![]).expect("tap the original");
    assert_eq!(pool(&engine, 0), (1, 0, 0, 0, 1, 0));
}

/// CR 106.7 and 614.1: other mana effects read the chosen color, not all five.
#[test]
fn exotic_orchard_and_mana_reflection_see_the_chosen_color() {
    let mut engine = engine(29_211_000);
    let land = enter_land(&mut engine, 0, "uncharted_haven", BLUE);
    let orchard = inject_permanent_on_battlefield(&mut engine, 1, "exotic_orchard");
    assert_eq!(abilities(&mut engine, orchard)[0].mana_produced, "U");
    inject_permanent_on_battlefield(&mut engine, 0, "mana_reflection");
    untap(&mut engine, land);
    apply_ability(&mut engine, 0, land, 0, vec![]).expect("tap for doubled mana");
    assert_eq!(pool(&engine, 0), (0, 2, 0, 0, 0, 0));
}

#[test]
fn sunken_citadel_mana_pays_only_for_abilities_of_land_sources() {
    let mut engine = engine(29_212_000);
    let citadel = enter_land(&mut engine, 0, "sunken_citadel", RED);
    let vista = inject_permanent_on_battlefield(&mut engine, 0, "tarnation_vista");
    let hellhound = inject_creature_on_battlefield(&mut engine, 0, "fiery_hellhound");
    let market = inject_card_into_hand(&mut engine, 0, "night_market");
    let shock = inject_card_into_hand(&mut engine, 0, "shock");
    untap(&mut engine, citadel);
    apply_ability(&mut engine, 0, citadel, 1, vec![]).expect("tap for two red");
    assert_eq!(pool(&engine, 0), NO_MANA, "the mana is restricted");
    let contributions = engine.state.players[0].mana_pool.restricted_contributions();
    assert_eq!(contributions.len(), 1);
    let group = contributions[0].restriction_group_id;
    assert_eq!(contributions[0].amount.r, 2);

    let red = |count| ManaSpendSelection {
        restriction_group_id: group,
        r: count,
        ..Default::default()
    };
    // A nonland source and a spell cannot use it.
    let mut pump = activate_ability_for(&engine, hellhound, 0, vec![]);
    let Some(Cmd::ActivateAbility(command)) = pump.cmd.as_mut() else {
        unreachable!()
    };
    command.restricted_mana.push(red(1));
    assert!(engine.apply_scenario_command(0, &pump).is_err());
    let slot = engine.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == shock)
        .unwrap();
    let mut spell = cast_spell(slot, target_player(1));
    let Some(Cmd::CastSpell(command)) = spell.cmd.as_mut() else {
        unreachable!()
    };
    command.restricted_mana.push(red(1));
    assert!(engine.apply_scenario_command(0, &spell).is_err());

    // One mana pays a battlefield land's ability; the other pays part of a hand land's cycling.
    let mut filter = activate_ability_for(&engine, vista, 1, vec![]);
    let Some(Cmd::ActivateAbility(command)) = filter.cmd.as_mut() else {
        unreachable!()
    };
    command.restricted_mana.push(red(1));
    engine
        .apply_scenario_command(0, &filter)
        .expect("a land on the battlefield is a land source");
    assert_eq!(pool(&engine, 0), (0, 0, 0, 1, 0, 0), "the hellhound is red");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    let mut cycling = cycle(&engine, market);
    let Some(Cmd::ActivateAbility(command)) = cycling.cmd.as_mut() else {
        unreachable!()
    };
    command.restricted_mana.push(red(1));
    engine
        .apply_scenario_command(0, &cycling)
        .expect("a land card in hand is a land source");
    assert_eq!(engine.state.objects[&market].zone, Zone::Graveyard);
    assert!(engine.state.players[0]
        .mana_pool
        .restricted_contributions()
        .is_empty());
}

fn cycle(engine: &GameEngine, card: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: card,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: engine
                .state
                .zone_change_generation
                .get(&card)
                .copied()
                .unwrap_or(0),
            ability_index: 1,
            ..Default::default()
        })),
    }
}

#[test]
fn tarnation_vista_adds_each_color_among_monocolored_permanents_you_control() {
    let mut engine = engine(29_213_000);
    let one = ManaGift {
        c: 1,
        ..Default::default()
    };
    let vista = enter_land(&mut engine, 0, "tarnation_vista", BLUE);
    untap(&mut engine, vista);
    assert!(
        apply_ability(&mut engine, 0, vista, 1, vec![]).is_err(),
        "the {{1}} must be paid"
    );
    // Multicolored, colorless and opposing permanents do not count; duplicates count once.
    inject_creature_on_battlefield(&mut engine, 0, "songcrafter_mage");
    inject_creature_on_battlefield(&mut engine, 0, "memnite");
    inject_creature_on_battlefield(&mut engine, 1, "fiery_hellhound");
    give_mana(&mut engine, 0, one);
    apply_ability(&mut engine, 0, vista, 1, vec![]).expect("no color still activates");
    assert_eq!(pool(&engine, 0), NO_MANA);

    untap(&mut engine, vista);
    inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    inject_creature_on_battlefield(&mut engine, 0, "savannah_lions");
    give_mana(&mut engine, 0, one);
    let info = abilities(&mut engine, vista)[1].clone();
    assert!(info.is_mana_ability);
    assert_eq!(info.mana_produced, "WG");
    apply_ability(&mut engine, 0, vista, 1, vec![]).expect("filter the mana");
    assert_eq!(pool(&engine, 0), (1, 0, 0, 0, 1, 0));
    assert!(engine.state.stack.is_empty());
}

#[test]
fn night_market_cycles_for_three_without_entering() {
    let mut engine = engine(29_214_000);
    let market = inject_card_into_hand(&mut engine, 0, "night_market");
    let hand = engine.state.players[0].hand.len();
    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    assert!(engine
        .apply_scenario_command(0, &cycle(&engine, market))
        .is_err());
    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    let command = cycle(&engine, market);
    engine
        .apply_scenario_command(0, &command)
        .expect("cycle for {3}");
    assert_eq!(engine.state.objects[&market].zone, Zone::Graveyard);
    pass_priority_round(&mut engine);
    assert_eq!(engine.state.players[0].hand.len(), hand);

    let land = enter_land(&mut engine, 0, "night_market", BLUE);
    assert!(
        apply_ability(&mut engine, 0, land, 1, vec![]).is_err(),
        "cycling works only from hand"
    );
}

#[test]
fn valgavoths_lair_is_an_enchantment_land_with_hexproof() {
    let mut engine = engine(29_215_000);
    let lair = enter_land(&mut engine, 0, "valgavoths_lair", WHITE);
    let value = engine.characteristics(lair).unwrap();
    assert!(value.has_type("Enchantment") && value.has_type("Land"));
    end_active_turn(&mut engine, 0);
    advance_to_main1_from_game_start(&mut engine);
    inject_card_into_hand(&mut engine, 1, "naturalize");
    grant_pool(&mut engine, 1);
    let slot = hand_index_for_card(&engine, 1, "naturalize");
    assert!(engine
        .apply_scenario_command(1, &cast_spell(slot, target_object(lair)))
        .is_err());
    engine
        .apply_scenario_command(1, &pass())
        .expect("give its controller priority");
    inject_card_into_hand(&mut engine, 0, "naturalize");
    grant_pool(&mut engine, 0);
    let slot = hand_index_for_card(&engine, 0, "naturalize");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(lair)))
        .expect("its controller may target the enchantment");
}

#[test]
fn edgewall_inn_returns_only_your_adventure_card() {
    let mut engine = engine(29_216_000);
    let inn = enter_land(&mut engine, 0, "edgewall_inn", GREEN);
    let adventure = inject_graveyard_card(&mut engine, 0, "bonecrusher_giant_stomp");
    let plain = inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    let foreign = inject_graveyard_card(&mut engine, 1, "bonecrusher_giant_stomp");
    grant_pool(&mut engine, 0);
    assert!(
        apply_ability(&mut engine, 0, inn, 1, target_object(adventure)).is_err(),
        "a tapped land cannot pay {{T}}"
    );
    untap(&mut engine, inn);
    for illegal in [plain, foreign] {
        assert!(apply_ability(&mut engine, 0, inn, 1, target_object(illegal)).is_err());
        assert_eq!(engine.state.objects[&inn].zone, Zone::Battlefield);
    }
    apply_ability(&mut engine, 0, inn, 1, target_object(adventure)).expect("activate the Inn");
    assert_eq!(engine.state.objects[&inn].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&adventure].zone, Zone::Graveyard);
    pass_priority_round(&mut engine);
    assert_eq!(engine.state.objects[&adventure].zone, Zone::Hand);
}

/// CR 605 mana abilities stay undoable, including one that made no mana at all.
#[test]
fn restricted_and_empty_chosen_color_mana_can_be_undone() {
    let mut engine = engine(29_217_000);
    let citadel = enter_land(&mut engine, 0, "sunken_citadel", RED);
    untap(&mut engine, citadel);
    let colorless = inject_permanent_on_battlefield(&mut engine, 0, "sunken_citadel");
    for land in [citadel, colorless] {
        for ability in [0, 1] {
            apply_ability(&mut engine, 0, land, ability, vec![]).expect("tap for mana");
            assert!(engine.state.objects[&land].tapped);
            engine
                .apply_scenario_command(0, &undo_mana_ability())
                .expect("undo the mana ability");
            assert!(!engine.state.objects[&land].tapped);
            assert_eq!(pool(&engine, 0), NO_MANA);
            assert!(engine.state.players[0]
                .mana_pool
                .restricted_contributions()
                .is_empty());
        }
    }
}

fn affect(engine: &mut GameEngine, object: u32, kind: ContinuousEffectKind) {
    let timestamp = engine.state.command_index;
    engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Single(object),
        kind,
        condition: None,
        duration: EffectDuration::UntilEndOfTurn,
        timestamp,
    });
}

/// CR 305.7 and 613.1f: losing the abilities hides the choice; the permanent still remembers it.
#[test]
fn suppressed_abilities_come_back_with_the_same_color() {
    let mut engine = engine(29_218_000);
    let green = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let base = pt(&engine, green);
    let land = enter_land(&mut engine, 0, "uncharted_haven", BLUE);
    let banner = enter_banner(&mut engine, GREEN);
    untap(&mut engine, land);
    assert_eq!(pt(&engine, green).0, base.0 + 1);
    let effects = engine.state.continuous_effects.len();
    affect(
        &mut engine,
        land,
        ContinuousEffectKind::Layer4SetBasicLandType(BasicLandType::Mountain),
    );
    affect(
        &mut engine,
        banner,
        ContinuousEffectKind::Layer6RemoveAllAbilities,
    );
    assert_eq!(pt(&engine, green), base);
    for object in [land, banner] {
        assert!(!labels(&mut engine, object)
            .iter()
            .any(|label| label.starts_with("Chosen color")));
        assert!(!abilities(&mut engine, object)
            .iter()
            .any(|ability| ["U", "G"].contains(&ability.mana_produced.as_str())));
    }

    engine.state.continuous_effects.truncate(effects);
    assert_eq!(pt(&engine, green).0, base.0 + 1);
    assert!(labels(&mut engine, land).contains(&"Chosen color: blue".to_string()));
    apply_ability(&mut engine, 0, land, 0, vec![]).expect("tap for blue");
    assert_eq!(pool(&engine, 0), (0, 1, 0, 0, 0, 0));
}

#[test]
fn tarnation_vista_ignores_phased_out_permanents() {
    let mut engine = engine(29_219_000);
    let vista = enter_land(&mut engine, 0, "tarnation_vista", BLUE);
    inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let lions = inject_creature_on_battlefield(&mut engine, 0, "savannah_lions");
    assert_eq!(abilities(&mut engine, vista)[1].mana_produced, "WG");
    engine.state.objects.get_mut(&lions).unwrap().phase_status = Some(PhasedOutStatus {
        phase_out_under: 0,
        phase_in_due_after_departed_turn: false,
        phase_in_with: None,
        direct_attachment_snapshot: None,
    });
    assert_eq!(abilities(&mut engine, vista)[1].mana_produced, "G");
}

/// Activate Urza's Cave for `players[0]` and find `land`, stopping at its color prompt.
fn search_for_haven(engine: &mut GameEngine) -> u32 {
    let id = engine.state.players[0].id;
    let cave = inject_permanent_on_battlefield(engine, 0, "urzas_cave");
    let haven = inject_library_card(engine, 0, "uncharted_haven");
    grant_pool(engine, 0);
    let command = activate_ability_for(engine, cave, 1, vec![]);
    engine
        .apply_scenario_command(id, &command)
        .expect("activate Urza's Cave");
    pass_priority_round(engine);
    let batch = engine
        .apply_scenario_command(id, &submit_resolution_choice(vec![haven]))
        .expect("find the land");
    let prompt = find_resolution_choice(&batch).expect("the found land asks for its color");
    assert_eq!(prompt.source_object_id, haven);
    assert_eq!(prompt.choice_kind(), ChoiceKind::ResolutionBranch);
    haven
}

#[test]
fn a_land_found_by_a_search_chooses_its_color_as_it_enters() {
    let mut engine = engine(29_220_000);
    let haven = search_for_haven(&mut engine);
    engine
        .apply_scenario_command(0, &choose(RED))
        .expect("choose red");
    assert!(engine.state.pending_resolution.is_none());
    assert!(engine.state.stack.is_empty());
    assert!(engine.state.objects[&haven].tapped);
    assert!(labels(&mut engine, haven).contains(&"Chosen color: red".to_string()));

    let mut engine = engine_with(29_220_001, &[4, 9, 15]);
    let haven = search_for_haven(&mut engine);
    engine
        .apply_scenario_command(4, &concede())
        .expect("the chooser may concede");
    assert!(engine.state.pending_resolution.is_none());
    assert!(!engine.state.objects.contains_key(&haven));
    let actor = engine.state.priority_player_id();
    engine
        .apply_scenario_command(actor, &pass())
        .expect("the game goes on");
}

/// CR 800.4a: a land played from exile leaves with its owner while its color is being chosen.
#[test]
fn the_owners_concession_removes_a_borrowed_land_before_it_enters() {
    let mut engine = engine_with(29_221_000, &[4, 9, 15]);
    inject_card_into_hand(&mut engine, 0, "escape_to_the_wilds");
    grant_pool(&mut engine, 0);
    let slot = hand_index_for_card(&engine, 0, "escape_to_the_wilds");
    engine
        .apply_scenario_command(4, &cast_spell(slot, vec![]))
        .expect("cast Escape to the Wilds");
    pass_priority_round(&mut engine);
    let mut permission = engine.state.active_exile_play_permissions[0].clone();
    assert_eq!(permission.player_id, 4);
    let land = inject_card_into_hand(&mut engine, 1, "uncharted_haven");
    engine.state.players[1].hand.retain(|oid| *oid != land);
    engine.state.players[1].exile.push(land);
    engine.state.objects.get_mut(&land).unwrap().zone = Zone::Exile;
    permission.object_id = land;
    permission.zone_change_generation = engine
        .state
        .zone_change_generation
        .get(&land)
        .copied()
        .unwrap_or(0);
    let generation = permission.zone_change_generation;
    engine.state.active_exile_play_permissions.push(permission);
    let play = RuledCommand {
        cmd: Some(Cmd::PlayLand(PlayLand {
            source: Some(LandSource {
                location: Some(land_source::Location::ExileObjectId(land)),
                expected_zone_change_generation: Some(generation),
            }),
            ..Default::default()
        })),
    };
    let batch = engine
        .apply_scenario_command(4, &play)
        .expect("play the opponent's land from exile");
    let prompt = find_resolution_choice(&batch).expect("the would-be controller chooses");
    assert_eq!(prompt.deciding_player_id, 4);
    assert!(engine.apply_scenario_command(9, &choose(RED)).is_err());

    let concession = engine
        .apply_scenario_command(9, &concede())
        .expect("the owner may concede");
    assert!(find_resolution_choice(&concession).is_none());
    assert!(engine.state.pending_resolution.is_none());
    assert!(!engine.state.objects.contains_key(&land));
    engine
        .apply_scenario_command(4, &pass())
        .expect("the game goes on");
}

#[test]
fn a_token_copy_of_the_banner_chooses_its_own_color() {
    let mut engine = engine(29_222_000);
    let white = inject_creature_on_battlefield(&mut engine, 0, "savannah_lions");
    let base = pt(&engine, white);
    inject_permanent_on_battlefield(&mut engine, 0, "mirrorworks");
    let banner = enter_banner(&mut engine, GREEN);
    pass_priority_round(&mut engine);
    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &choose(0))
        .expect("choose to copy the banner");
    let paid = submit_mana_resolution_decision(&mut engine, 0, ResolutionChoiceDecision::PayMana)
        .expect("pay {2}");
    let prompt = find_resolution_choice(&paid).expect("the token asks for its color");
    assert_eq!(prompt.resolution_branches.len(), 5);
    engine
        .apply_scenario_command(0, &choose(WHITE))
        .expect("choose white for the token");
    let token = *engine.state.players[0]
        .battlefield
        .iter()
        .find(|oid| engine.state.objects[oid].token_origin.is_some())
        .expect("the token entered");
    assert!(labels(&mut engine, token).contains(&"Chosen color: white".to_string()));
    assert!(labels(&mut engine, banner).contains(&"Chosen color: green".to_string()));
    assert_eq!(pt(&engine, white), (base.0 + 1, base.1));
    apply_ability(&mut engine, 0, token, 0, vec![]).expect("tap the token");
    assert_eq!(pool(&engine, 0), (1, 0, 0, 0, 0, 0));
}
