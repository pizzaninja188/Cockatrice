//! Issue #416: the Roads cycle's "This land enters tapped unless you control a Mount or Vehicle."
//! replacement condition (CR 614.1d), on the actual Country Roads. The rest of the cycle shares the
//! definition; the #422 registry test pins that.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{ContinuousEffectKind, EffectDuration, TypeLineAddition};
use tricerules_core::{AffectedScope, ContinuousEffect, Zone};
use tricerules_proto::ruled::v1::RuledEventBatch;

fn roads_engine(seed: u64) -> (GameEngine, u32) {
    let decks = Some(vec![deck_with("island", &[]), deck_with("forest", &[])]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("issue #416 scenario engine");
    advance_to_main1_from_game_start(&mut engine);
    let land = inject_card_into_hand(&mut engine, 0, "country_roads");
    (engine, land)
}

fn inject_mount(engine: &mut GameEngine, player: usize) -> u32 {
    let mount = inject_creature_on_battlefield(engine, player, "grizzly_bears");
    engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Single(mount),
        kind: ContinuousEffectKind::Layer4AddTypes(TypeLineAddition {
            land_types: Vec::new(),
            card_types: Vec::new(),
            creature_types: vec!["Mount".into()],
        }),
        condition: None,
        duration: EffectDuration::Indefinite,
        timestamp: engine.state.command_index,
    });
    mount
}

fn inject_vehicle(engine: &mut GameEngine, player: usize) -> u32 {
    inject_permanent_on_battlefield(engine, player, "skybox_ferry")
}

fn play_roads(engine: &mut GameEngine, land: u32) -> Vec<RuledEventBatch> {
    let index = engine.state.players[0]
        .hand
        .iter()
        .position(|object_id| *object_id == land)
        .expect("Country Roads is in hand");
    let batch = engine
        .apply_scenario_command(engine.state.players[0].id, &play_land(index))
        .expect("Country Roads play");
    assert_eq!(engine.state.objects[&land].zone, Zone::Battlefield);
    vec![batch]
}

fn add_third_player(engine: &mut GameEngine) {
    let mut third = engine.state.players[1].clone();
    third.id = 2;
    third.hand.clear();
    third.library.clear();
    third.battlefield.clear();
    third.graveyard.clear();
    engine.state.players.push(third);
}

#[test]
fn issue_416_roads_entry_condition_covers_every_mount_vehicle_combination() {
    for (mount, vehicle, expected_tapped) in [
        (false, false, true),
        (true, false, false),
        (false, true, false),
        (true, true, false),
    ] {
        let (mut engine, land) = roads_engine(416_000 + u64::from(mount) * 2 + u64::from(vehicle));
        if mount {
            inject_mount(&mut engine, 0);
        }
        if vehicle {
            inject_vehicle(&mut engine, 0);
        }
        play_roads(&mut engine, land);
        assert_eq!(
            engine.state.objects[&land].tapped, expected_tapped,
            "Mount={mount} Vehicle={vehicle}"
        );
    }
}

#[test]
fn issue_416_roads_entry_condition_ignores_other_players_permanents() {
    let (mut engine, land) = roads_engine(416_100);
    inject_mount(&mut engine, 1);
    inject_vehicle(&mut engine, 1);
    play_roads(&mut engine, land);
    assert!(
        engine.state.objects[&land].tapped,
        "an opponent's Mount and Vehicle do not satisfy the controller condition"
    );
}

#[test]
fn issue_416_roads_entry_condition_is_player_set_generic_in_multiplayer() {
    let (mut engine, land) = roads_engine(416_200);
    add_third_player(&mut engine);
    inject_mount(&mut engine, 2);
    inject_vehicle(&mut engine, 2);
    play_roads(&mut engine, land);
    assert!(
        engine.state.objects[&land].tapped,
        "a third player's Mount and Vehicle do not satisfy the controller condition"
    );

    let (mut engine, land) = roads_engine(416_201);
    add_third_player(&mut engine);
    inject_mount(&mut engine, 0);
    inject_vehicle(&mut engine, 2);
    play_roads(&mut engine, land);
    assert!(
        !engine.state.objects[&land].tapped,
        "the controller's own Mount plus a third player's Vehicle satisfy the condition"
    );
}

#[test]
fn issue_416_roads_entry_commands_replay_identically() {
    fn run() -> (Vec<RuledEventBatch>, bool) {
        let (mut engine, land) = roads_engine(416_300);
        inject_mount(&mut engine, 0);
        let batches = play_roads(&mut engine, land);
        (batches, engine.state.objects[&land].tapped)
    }

    let (first, tapped) = run();
    let (second, replay_tapped) = run();
    assert_eq!(first, second);
    assert_eq!(tapped, replay_tapped);
    assert!(!tapped, "the controller's Mount keeps the land untapped");
}
