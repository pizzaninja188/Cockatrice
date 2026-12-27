//! Nature's Rhythm and Zenith Festival (#565): an announced X bounds a library search and counts
//! exiled cards, whether the spell is cast normally or with harmonize. Expected results come from
//! the Oracle text, the 2025-04-04 harmonize rulings and CR 107.3a, 202.3e, 701.23 and 702.180.
//! `card_rows/issue_565_announced_x.ron` covers the plain casts from hand.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::{EngineError, GameEngine, Zone};
use tricerules_proto::ruled::v1 as rv1;

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("forest", &[]), deck_with("island", &[])]),
    )
}

fn generation(engine: &GameEngine, object: u32) -> u64 {
    let generations = &engine.state.zone_change_generation;
    generations.get(&object).copied().unwrap_or(0)
}

/// Harmonize `spell` from player 0's graveyard for X = `x`, tapping `tap` for its power.
fn harmonize(
    engine: &mut GameEngine,
    spell: u32,
    x: u32,
    tap: Option<u32>,
) -> Result<rv1::RuledEventBatch, EngineError> {
    let command = rv1::RuledCommand {
        cmd: Some(Cmd::CastSpell(rv1::CastSpell {
            source: Some(graveyard_cast_source(spell, generation(engine, spell))),
            cast_method: rv1::CastMethod::Harmonize as i32,
            x_value: x,
            cast_cost_group_selections: tap
                .map(|creature| rv1::CastCostGroupSelection {
                    selected_object: Some(
                        rv1::cast_cost_group_selection::SelectedObject::PermanentId(creature),
                    ),
                    expected_zone_change_generation: generation(engine, creature),
                    ..Default::default()
                })
                .into_iter()
                .collect(),
            ..Default::default()
        })),
    };
    engine.apply_scenario_command(0, &command)
}

/// Both players pass; the resolving search asks player 0 for a card.
fn resolve_into_search(engine: &mut GameEngine) -> rv1::ResolutionChoiceRequired {
    engine.apply_scenario_command(0, &pass()).unwrap();
    let batch = engine.apply_scenario_command(1, &pass()).unwrap();
    find_resolution_choice(&batch).expect("a library search")
}

fn sorted(mut objects: Vec<u32>) -> Vec<u32> {
    objects.sort_unstable();
    objects
}

#[test]
fn issue_565_natures_rhythm_offers_only_creature_cards_within_x() {
    for x in [0, 2] {
        let mut engine = engine(565_001);
        let spell = inject_card_into_hand(&mut engine, 0, "natures_rhythm");
        // Endless One's own {X} is 0 in a library, and lands are not creature cards.
        let zero = put_on_library_top(&mut engine, 0, "endless_one");
        let two = put_on_library_top(&mut engine, 0, "grizzly_bears");
        put_on_library_top(&mut engine, 0, "hill_giant");
        put_on_library_top(&mut engine, 1, "grizzly_bears");
        let slot = engine.state.players[0].hand.iter();
        let slot = slot.clone().position(|id| *id == spell).unwrap();
        let mana = ManaGift {
            g: 2 + x,
            ..Default::default()
        };
        give_mana(&mut engine, 0, mana);
        engine
            .apply_scenario_command(0, &cast_spell_x(slot, vec![], x))
            .unwrap();
        let choice = resolve_into_search(&mut engine);
        assert_eq!(choice.choice_kind(), rv1::ChoiceKind::LibrarySearch);
        let expected = if x == 0 { vec![zero] } else { vec![zero, two] };
        assert_eq!(sorted(choice.candidate_object_ids), expected, "X = {x}");
    }
}

#[test]
fn issue_565_natures_rhythm_harmonize_reduces_x_but_not_colored_mana_and_keeps_the_bound() {
    let mut engine = engine(565_002);
    let spell = inject_graveyard_card(&mut engine, 0, "natures_rhythm");
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let four = put_on_library_top(&mut engine, 0, "hill_giant");
    let six = put_on_library_top(&mut engine, 0, "craw_wurm");

    // {4}{G}{G}{G}{G} less the Bears' power of 2 is six mana.
    let five = ManaGift {
        g: 5,
        ..Default::default()
    };
    give_mana(&mut engine, 0, five);
    assert!(harmonize(&mut engine, spell, 4, Some(bear)).is_err());
    assert!(!engine.state.objects[&bear].tapped);
    let one = ManaGift {
        c: 1,
        ..Default::default()
    };
    give_mana(&mut engine, 0, one);
    harmonize(&mut engine, spell, 4, Some(bear)).expect("pay six mana");
    assert!(engine.state.objects[&bear].tapped);
    assert_eq!(engine.state.players[0].mana_pool.ordinary_mut().total(), 0);

    let choice = resolve_into_search(&mut engine);
    assert_eq!(choice.candidate_object_ids, [four]);
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![four]))
        .unwrap();
    assert_eq!(engine.state.objects[&four].zone, Zone::Battlefield);
    assert_eq!(engine.state.objects[&six].zone, Zone::Library);
    assert_eq!(engine.state.objects[&spell].zone, Zone::Exile);
}

#[test]
fn issue_565_harmonize_with_a_small_x_still_costs_every_colored_mana() {
    let mut engine = engine(565_003);
    let spell = inject_graveyard_card(&mut engine, 0, "natures_rhythm");
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let mana = |g| ManaGift {
        g,
        ..Default::default()
    };
    give_mana(&mut engine, 0, mana(3));
    assert!(harmonize(&mut engine, spell, 1, Some(bear)).is_err());
    give_mana(&mut engine, 0, mana(1));
    harmonize(&mut engine, spell, 1, Some(bear)).expect("pay {G}{G}{G}{G}");
}

#[test]
fn issue_565_zenith_festival_harmonize_exiles_x_cards_playable_through_the_next_turn() {
    let mut engine = engine(565_004);
    let spell = inject_graveyard_card(&mut engine, 0, "zenith_festival");
    let third = put_on_library_top(&mut engine, 0, "hill_giant");
    let land = put_on_library_top(&mut engine, 0, "mountain");
    let bear = put_on_library_top(&mut engine, 0, "grizzly_bears");
    let mana = ManaGift {
        r: 4,
        ..Default::default()
    };
    give_mana(&mut engine, 0, mana);
    harmonize(&mut engine, spell, 2, None).expect("pay {2}{R}{R}");
    resolve_entire_stack_two_player(&mut engine);

    assert_eq!(engine.state.objects[&spell].zone, Zone::Exile);
    assert_eq!(engine.state.objects[&third].zone, Zone::Library);
    let playable = |engine: &GameEngine| {
        let permissions = engine.state.active_exile_play_permissions.iter();
        sorted(
            permissions
                .filter(|permission| permission.player_id == 0)
                .map(|permission| permission.object_id)
                .collect(),
        )
    };
    let both = sorted(vec![land, bear]);
    assert_eq!(playable(&engine), both, "not the spell itself");

    let play_land = rv1::RuledCommand {
        cmd: Some(Cmd::PlayLand(rv1::PlayLand {
            source: Some(rv1::LandSource {
                location: Some(rv1::land_source::Location::ExileObjectId(land)),
                expected_zone_change_generation: Some(generation(&engine, land)),
            }),
            ..Default::default()
        })),
    };
    engine
        .apply_scenario_command(0, &play_land)
        .expect("play the exiled land");
    assert_eq!(engine.state.objects[&land].zone, Zone::Battlefield);

    // The unused card stays playable during the opponent's turn and the controller's next one.
    let cast_turn = engine.state.turn_instance;
    for (turn, expected) in [(1, vec![bear]), (2, vec![bear]), (3, vec![])] {
        while engine.state.turn_instance < cast_turn + turn {
            resolve_cleanup_discards_if_any(&mut engine);
            let priority = engine.state.priority_player_id();
            engine.apply_scenario_command(priority, &pass()).unwrap();
        }
        assert_eq!(playable(&engine), expected, "{turn} turns later");
    }
    assert_eq!(engine.state.objects[&bear].zone, Zone::Exile);
}
