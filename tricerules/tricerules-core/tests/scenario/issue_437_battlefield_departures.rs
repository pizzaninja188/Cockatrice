//! Permanents that left the battlefield this turn (#437) when a player leaves the game, which
//! moves nothing and fires no zone events. Ordinary departures are in
//! card_rows/issue_437_creatures_that_left.ron.
//!
//! CR 603.6c (a phased-in permanent leaves the battlefield when its owner leaves the game), 800.4a.
use super::helpers::*;

/// `player` controls the permanent as it leaves with its owner or is exiled after its controller.
fn give_control(engine: &mut GameEngine, permanent: u32, player: i32) {
    let object = engine.state.objects.get_mut(&permanent).unwrap();
    object.base_controller = player;
    object.controller = player;
    for seat in &mut engine.state.players {
        seat.battlefield.retain(|id| *id != permanent);
    }
    let seat = engine.state.player_idx(player).unwrap();
    engine.state.players[seat].battlefield.push(permanent);
}

#[test]
fn permanents_that_leave_with_a_player_left_under_their_last_controller() {
    let mut engine = three_player_main1(437_001);
    let kept = inject_permanent_on_battlefield(&mut engine, 0, "grizzly_bears");
    let borrowed = inject_permanent_on_battlefield(&mut engine, 2, "grizzly_bears");
    give_control(&mut engine, borrowed, 0);
    let lent = inject_permanent_on_battlefield(&mut engine, 1, "serra_angel");
    give_control(&mut engine, lent, 2);

    engine
        .apply_scenario_command(2, &concede())
        .expect("player 2 leaves");

    let left = engine
        .state
        .turn_history
        .current
        .permanents_left_battlefield
        .iter()
        .map(|permanent| (permanent.object_id, permanent.controller))
        .collect::<Vec<_>>();
    assert_eq!(left, [(borrowed, 0), (lent, 2)]);
    assert!(engine.state.players[0].battlefield.contains(&kept));
}
