//! Issue #566: abilities read an as-enters choice through the shared filters.
//!
//! Patchwork Banner reads a chosen creature type in an ordinary P/T anthem and Diamond Mare reads
//! a chosen color in an ordinary cast trigger. Expectations are the printed Oracle text, CR 607.2d
//! (the pair is linked), CR 607.5a (an undefined choice does nothing), CR 400.7 (a new object
//! chooses again) and CR 613.4c (the anthem follows current creature types).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{ContinuousEffectKind, EffectDuration};
use tricerules_cards::{CardRegistry, Keyword};
use tricerules_core::{AffectedScope, ContinuousEffect, Zone};

const WHITE: u32 = 0;
const BLUE: u32 = 1;
const RED: u32 = 3;
const GREEN: u32 = 4;

fn engine_with(seed: u64, players: &[i32]) -> GameEngine {
    let decks = players.iter().map(|_| deck_with("forest", &[])).collect();
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        players,
        20,
        Some(decks),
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

/// Cast `card` for `player` (an index equal to its id) with a full pool, leaving it on the stack.
fn cast(engine: &mut GameEngine, player: usize, card: &str, targets: Vec<TargetRef>) -> u32 {
    let object = inject_card_into_hand(engine, player, card);
    grant_pool(engine, player);
    let slot = engine.state.players[player]
        .hand
        .iter()
        .position(|oid| *oid == object)
        .unwrap();
    let id = engine.state.players[player].id;
    engine
        .apply_scenario_command(id, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    *engine.state.players[player].mana_pool.ordinary_mut() = Default::default();
    object
}

/// Put simultaneous triggers on the stack in the order offered.
fn order_triggers(engine: &mut GameEngine) {
    while let Some(order) = engine.state.pending_trigger_order.as_ref() {
        let player = order.deciding_player;
        let first = order.candidates[0].object_id;
        engine
            .apply_scenario_command(player, &submit_trigger_order(first))
            .expect("order the triggers");
    }
}

/// Both players pass until the stack is empty or something must be chosen.
fn settle(engine: &mut GameEngine) -> RuledEventBatch {
    order_triggers(engine);
    let mut last = RuledEventBatch::default();
    while !engine.state.stack.is_empty() && engine.state.pending_resolution.is_none() {
        let actor = engine.state.priority_player_id();
        last = engine
            .apply_scenario_command(actor, &pass())
            .expect("pass priority");
    }
    last
}

fn answer_type(engine: &mut GameEngine, batch: &RuledEventBatch, name: &str) {
    let prompt = find_resolution_choice(batch).expect("a creature type prompt");
    assert_eq!(
        prompt.prompt_text,
        "Choose a creature type as this permanent enters."
    );
    let branch = prompt
        .resolution_branches
        .iter()
        .find(|branch| branch.label == name)
        .unwrap_or_else(|| panic!("{name} is a creature type"));
    assert!(!prompt
        .resolution_branches
        .iter()
        .any(|branch| branch.label == "Artifact"));
    engine
        .apply_scenario_command(prompt.deciding_player_id, &choose(branch.branch_index))
        .expect("choose the type");
}

fn enter_banner(engine: &mut GameEngine, name: &str) -> u32 {
    let banner = cast(engine, 0, "patchwork_banner", vec![]);
    let batch = settle(engine);
    answer_type(engine, &batch, name);
    banner
}

fn enter_mare(engine: &mut GameEngine, color: u32) -> u32 {
    let mare = cast(engine, 0, "diamond_mare", vec![]);
    let batch = settle(engine);
    let prompt = find_resolution_choice(&batch).expect("a color prompt");
    assert_eq!(
        prompt.prompt_text,
        "Choose a color as this permanent enters."
    );
    engine
        .apply_scenario_command(0, &choose(color))
        .expect("choose the color");
    mare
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

/// Life gained by player 0 while `card` is cast by `player` and everything resolves.
fn gain_from(engine: &mut GameEngine, player: usize, card: &str, targets: Vec<TargetRef>) -> i32 {
    let before = engine.state.players[0].life;
    cast(engine, player, card, targets);
    settle(engine);
    engine.state.players[0].life - before
}

#[test]
fn patchwork_banner_pumps_its_controllers_creatures_of_the_chosen_type() {
    let mut engine = engine(56_600_000);
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let changeling = inject_creature_on_battlefield(&mut engine, 0, "woodland_changeling");
    let cat = inject_creature_on_battlefield(&mut engine, 0, "savannah_lions");
    let foreign = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let base = [bear, changeling, cat, foreign].map(|oid| pt(&engine, oid));
    let banner = enter_banner(&mut engine, "Bear");
    assert!(labels(&mut engine, banner).contains(&"Chosen creature type: Bear".to_string()));
    let up = |(power, toughness)| (power + 1, toughness + 1);
    assert_eq!(pt(&engine, bear), up(base[0]));
    assert_eq!(
        pt(&engine, changeling),
        up(base[1]),
        "every creature type includes Bear"
    );
    assert_eq!(pt(&engine, cat), base[2]);
    assert_eq!(pt(&engine, foreign), base[3]);
    let late = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    assert_eq!(pt(&engine, late), up(base[0]));

    // The mana ability is any color, whatever was chosen.
    let mut tap = activate_ability_for(&engine, banner, 0, vec![]);
    let Some(Cmd::ActivateAbility(command)) = tap.cmd.as_mut() else {
        unreachable!()
    };
    command.mana_option_index = BLUE;
    engine
        .apply_scenario_command(0, &tap)
        .expect("tap for blue");
    assert_eq!(engine.state.players[0].mana_pool.unrestricted().blue, 1);
}

/// CR 611.3a: the anthem follows the creature's current types.
#[test]
fn the_type_anthem_follows_a_gained_and_a_lost_type() {
    let mut engine = engine(56_601_000);
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let cat = inject_creature_on_battlefield(&mut engine, 0, "savannah_lions");
    let (bear_pt, cat_pt) = (pt(&engine, bear), pt(&engine, cat));
    enter_banner(&mut engine, "Bear");
    let pumped = (bear_pt.0 + 1, bear_pt.1 + 1);
    let effects = engine.state.continuous_effects.len();
    affect(
        &mut engine,
        cat,
        ContinuousEffectKind::Layer4SetCreatureTypes(vec!["Bear".into()]),
    );
    affect(
        &mut engine,
        bear,
        ContinuousEffectKind::Layer4SetCreatureTypes(vec!["Frog".into()]),
    );
    assert_eq!(pt(&engine, cat), (cat_pt.0 + 1, cat_pt.1 + 1));
    assert_eq!(pt(&engine, bear), bear_pt);
    engine.state.continuous_effects.truncate(effects);
    assert_eq!(pt(&engine, cat), cat_pt);
    assert_eq!(pt(&engine, bear), pumped);
}

#[test]
fn diamond_mare_gains_life_only_for_its_controllers_spells_of_the_color() {
    let mut engine = engine(56_602_000);
    enter_mare(&mut engine, RED);
    assert_eq!(
        engine.state.players[0].life, 20,
        "the mare does not see its own cast"
    );
    let face = |player| target_player(player);
    assert_eq!(gain_from(&mut engine, 0, "shock", face(1)), 1);
    assert_eq!(
        gain_from(&mut engine, 0, "boros_recruit", vec![]),
        1,
        "a red and white spell is red"
    );
    assert_eq!(gain_from(&mut engine, 0, "savannah_lions", vec![]), 0);
    assert_eq!(
        gain_from(&mut engine, 0, "ornithopter", vec![]),
        0,
        "a colorless spell has no color to match"
    );

    // The trigger goes on the stack above the spell and resolves first.
    cast(&mut engine, 0, "shock", target_player(1));
    assert_eq!(engine.state.stack.len(), 2);
    settle(&mut engine);

    end_active_turn(&mut engine, 0);
    advance_to_main1_from_game_start(&mut engine);
    assert_eq!(engine.state.active_player_id(), 1);
    assert_eq!(
        gain_from(&mut engine, 1, "boros_recruit", vec![]),
        0,
        "an opponent's red spell"
    );
}

#[test]
fn two_copies_of_one_card_keep_their_own_choices() {
    let mut engine = engine(56_603_000);
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let cat = inject_creature_on_battlefield(&mut engine, 0, "savannah_lions");
    let changeling = inject_creature_on_battlefield(&mut engine, 0, "woodland_changeling");
    let base = [bear, cat, changeling].map(|oid| pt(&engine, oid));
    enter_banner(&mut engine, "Bear");
    enter_banner(&mut engine, "Cat");
    assert_eq!(pt(&engine, bear), (base[0].0 + 1, base[0].1 + 1));
    assert_eq!(pt(&engine, cat), (base[1].0 + 1, base[1].1 + 1));
    assert_eq!(pt(&engine, changeling), (base[2].0 + 2, base[2].1 + 2));

    enter_mare(&mut engine, RED);
    let white = enter_mare(&mut engine, WHITE);
    assert!(labels(&mut engine, white).contains(&"Chosen color: white".to_string()));
    assert_eq!(gain_from(&mut engine, 0, "shock", target_player(1)), 1);
    assert_eq!(gain_from(&mut engine, 0, "savannah_lions", vec![]), 1);
    assert_eq!(gain_from(&mut engine, 0, "boros_recruit", vec![]), 2);
}

/// CR 607.5a: an undefined choice matches nothing, never everything.
#[test]
fn a_reader_with_no_recorded_choice_does_nothing() {
    let mut engine = engine(56_604_000);
    let creatures = ["grizzly_bears", "woodland_changeling", "memnite"]
        .map(|card| inject_creature_on_battlefield(&mut engine, 0, card));
    let base = creatures.map(|oid| pt(&engine, oid));
    let banner = inject_permanent_on_battlefield(&mut engine, 0, "patchwork_banner");
    let mare = inject_permanent_on_battlefield(&mut engine, 0, "diamond_mare");
    assert_eq!(creatures.map(|oid| pt(&engine, oid)), base);
    for card in ["savannah_lions", "boros_recruit", "ornithopter"] {
        assert_eq!(gain_from(&mut engine, 0, card, vec![]), 0, "{card}");
    }
    for object in [banner, mare] {
        assert!(!labels(&mut engine, object)
            .iter()
            .any(|label| label.starts_with("Chosen")));
    }
}

/// CR 400.7: the returned card is a new object with a new choice, and the old one is gone.
#[test]
fn a_returned_mare_chooses_again() {
    let mut engine = engine(56_605_000);
    let mare = enter_mare(&mut engine, RED);
    cast(&mut engine, 0, "unsummon", target_object(mare));
    settle(&mut engine);
    assert_eq!(engine.state.objects[&mare].zone, Zone::Hand);
    grant_pool(&mut engine, 0);
    let slot = engine.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == mare)
        .unwrap();
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast the mare again");
    settle(&mut engine);
    engine
        .apply_scenario_command(0, &choose(GREEN))
        .expect("choose green");
    assert_eq!(gain_from(&mut engine, 0, "shock", target_player(1)), 0);
    assert_eq!(gain_from(&mut engine, 0, "grizzly_bears", vec![]), 1);
}

/// CR 607.2d and 613.1b: the choice belongs to the permanent; "you" is its current controller.
/// Losing and regaining the ability neither forgets the choice nor leaves it working meanwhile.
#[test]
fn the_choice_survives_a_control_change_and_lost_abilities() {
    let mut engine = engine(56_606_000);
    let mare = enter_mare(&mut engine, RED);
    let effects = engine.state.continuous_effects.len();
    affect(
        &mut engine,
        mare,
        ContinuousEffectKind::Layer6RemoveAllAbilities,
    );
    assert_eq!(gain_from(&mut engine, 0, "shock", target_player(1)), 0);
    engine.state.continuous_effects.truncate(effects);
    assert_eq!(gain_from(&mut engine, 0, "shock", target_player(1)), 1);

    end_active_turn(&mut engine, 0);
    advance_to_main1_from_game_start(&mut engine);
    cast(&mut engine, 1, "confiscate", target_object(mare));
    settle(&mut engine);
    assert_eq!(engine.state.objects[&mare].controller, 1);
    let life = engine.state.players[1].life;
    assert_eq!(gain_from(&mut engine, 1, "boros_recruit", vec![]), 0);
    assert_eq!(engine.state.players[1].life, life + 1);
}

/// CR 707.2 and 607.5a: a copy has the abilities but makes its own choice.
#[test]
fn a_copied_banner_chooses_its_own_type() {
    let mut engine = engine(56_607_000);
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let cat = inject_creature_on_battlefield(&mut engine, 0, "savannah_lions");
    let base = [bear, cat].map(|oid| pt(&engine, oid));
    let banner = enter_banner(&mut engine, "Bear");
    let copy = cast(&mut engine, 0, "sculpting_steel", vec![]);
    settle(&mut engine);
    let batch = engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![banner]))
        .expect("copy the banner");
    answer_type(&mut engine, &batch, "Cat");
    assert!(labels(&mut engine, copy).contains(&"Chosen creature type: Cat".to_string()));
    assert_eq!(pt(&engine, bear), (base[0].0 + 1, base[0].1 + 1));
    assert_eq!(pt(&engine, cat), (base[1].0 + 1, base[1].1 + 1));
}

/// A linked choice commutes with every other entry replacement, so none of them asks for an order.
#[test]
fn a_type_choice_needs_no_replacement_ordering_prompt() {
    let mut engine = engine(56_608_000);
    inject_permanent_on_battlefield(&mut engine, 1, "orb_of_dreams");
    let banner = enter_banner(&mut engine, "Bear");
    assert!(engine.state.pending_resolution.is_none());
    assert!(engine.state.objects[&banner].tapped);
}

#[test]
fn concessions_reoffer_or_abandon_a_pending_type_choice() {
    let mut reoffered = engine_with(56_609_000, &[0, 1, 2]);
    let banner = cast(&mut reoffered, 0, "patchwork_banner", vec![]);
    settle(&mut reoffered);
    let batch = reoffered
        .apply_scenario_command(1, &concede())
        .expect("an opponent may concede");
    answer_type(&mut reoffered, &batch, "Bear");
    assert!(reoffered.state.players[0].battlefield.contains(&banner));

    let mut abandoned = engine_with(56_609_001, &[0, 1, 2]);
    let banner = cast(&mut abandoned, 0, "patchwork_banner", vec![]);
    settle(&mut abandoned);
    let batch = abandoned
        .apply_scenario_command(0, &concede())
        .expect("the chooser may concede");
    assert!(find_resolution_choice(&batch).is_none());
    assert!(abandoned.state.pending_resolution.is_none());
    assert!(!abandoned.state.objects.contains_key(&banner));
}

/// Two readers of one choice: a keyword anthem and a cast trigger, the shape of Chronicle of
/// Victory. The cast trigger also has a branch that does not read the choice.
const TWO_READERS: &str = r#"(
  id: "test_chronicle", name: "Test Chronicle", face_id: "test_chronicle", mana_cost: "{0}",
  types: ["Artifact"],
  static_abilities: [
    (ability_id: "choice", presentation: Fallback,
      definition: AsEntersChoose(quality: CreatureType, link_id: "type")),
    (ability_id: "anthem", presentation: Fallback, definition: AnthemKeyword(
      filter: (matching: (kind: Creature, source_chosen_quality: Some("type"))),
      keyword: Trample)),
  ],
  triggered_abilities: [(ability_id: "cast", presentation: Fallback,
    trigger: WheneverPlayerCastsSpell(filter: (any_of: Some([
      (source_chosen_quality: Some("type")), (card_type: Some(Instant)),
    ]))),
    effect: [GainLife(amount: 1)])],
)"#;

#[test]
fn a_keyword_anthem_and_a_cast_trigger_read_one_chosen_type() {
    let registry = Box::leak(Box::new(
        CardRegistry::from_chunks_and_tokens(
            &[
                TWO_READERS,
                include_str!("../../../tricerules-cards/data/forest.ron"),
                include_str!("../../../tricerules-cards/data/grizzly_bears.ron"),
                include_str!("../../../tricerules-cards/data/savannah_lions.ron"),
                include_str!("../../../tricerules-cards/data/woodland_changeling.ron"),
                include_str!("../../../tricerules-cards/data/shock.ron"),
            ],
            &[],
        )
        .expect("one choice may have two readers"),
    ));
    let decks = vec![deck_with("forest", &[]), deck_with("forest", &[])];
    let mut engine = GameEngine::new(registry, 56_610_000, &[0, 1], 20, Some(decks), true).unwrap();
    advance_to_main1_from_game_start(&mut engine);
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let cat = inject_creature_on_battlefield(&mut engine, 0, "savannah_lions");
    // With no recorded choice only the branch that needs none matches.
    let silent = inject_permanent_on_battlefield(&mut engine, 0, "test_chronicle");
    assert_eq!(gain_from(&mut engine, 0, "grizzly_bears", vec![]), 0);
    assert_eq!(gain_from(&mut engine, 0, "shock", target_player(1)), 1);
    let tramples = |engine: &GameEngine, oid| {
        engine
            .characteristics(oid)
            .unwrap()
            .keywords
            .contains(&Keyword::Trample)
    };
    assert!(!tramples(&engine, bear));
    affect(
        &mut engine,
        silent,
        ContinuousEffectKind::Layer6RemoveAllAbilities,
    );

    cast(&mut engine, 0, "test_chronicle", vec![]);
    let batch = settle(&mut engine);
    answer_type(&mut engine, &batch, "Bear");
    assert!(tramples(&engine, bear));
    assert!(!tramples(&engine, cat));
    assert_eq!(gain_from(&mut engine, 0, "grizzly_bears", vec![]), 1);
    assert_eq!(
        gain_from(&mut engine, 0, "woodland_changeling", vec![]),
        1,
        "a changeling spell is every creature type"
    );
    assert_eq!(gain_from(&mut engine, 0, "savannah_lions", vec![]), 0);
    assert_eq!(gain_from(&mut engine, 0, "shock", target_player(1)), 1);
}
