//! Issue #388: Wickerfolk Thresher looks at a card, may put a land onto the battlefield, and puts
//! any other card into its controller's hand. What the card was stays private unless it enters
//! (CR 701.20e). `card_rows/issue_388_wickerfolk_thresher.ron` covers the results.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::Zone;

/// Attack with Delirium active and resolve the trigger up to the look.
fn looking_at(card: &str) -> (GameEngine, u32) {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        388,
        &[0, 1],
        20,
        Some(vec![deck_with("forest", &[]), deck_with("forest", &[])]),
        true,
    )
    .unwrap();
    let thresher = inject_creature_on_battlefield(&mut engine, 0, "wickerfolk_thresher");
    for card in ["grizzly_bears", "shock", "preordain", "swamp"] {
        inject_graveyard_card(&mut engine, 0, card);
    }
    let top = inject_library_card(&mut engine, 0, card);
    engine.state.players[0].library.retain(|id| *id != top);
    engine.state.players[0].library.push_front(top);
    advance_to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![thresher]))
        .expect("attack");
    assert_eq!(engine.state.stack.len(), 1, "Delirium trigger");
    pass_priority_round(&mut engine);
    (engine, top)
}

#[test]
fn issue_388_card_put_into_hand_is_hidden_from_opponents_and_not_drawn() {
    let mut public_logs = Vec::new();
    for card in ["mountain", "divination"] {
        let (mut engine, top) = looking_at(card);
        let batch = engine
            .apply_scenario_command(0, &submit_resolution_choice(vec![]))
            .unwrap();
        assert_eq!(engine.state.objects[&top].zone, Zone::Hand);
        assert!(!batch
            .events
            .iter()
            .any(|event| matches!(&event.ev, Some(Ev::CardsRevealed(_)))));
        assert_eq!(engine.state.turn_history.current.player(0).cards_drawn, 0);
        let mut public = Vec::new();
        for event in &batch.events {
            if let Some(Ev::Log(log)) = &event.ev {
                match log.visible_to_player_id {
                    None => public.push(log.text.clone()),
                    player => assert_eq!(player, Some(0)),
                }
            }
        }
        public_logs.push(public);
    }
    assert!(!public_logs[0].is_empty(), "the move itself is public");
    assert_eq!(
        public_logs[0], public_logs[1],
        "a declined land looks like a nonland card"
    );
}

#[test]
fn issue_388_logged_choice_replays_identically() {
    for accept in [false, true] {
        let [first, second] = [(), ()].map(|()| {
            let (mut engine, top) = looking_at("mountain");
            let chosen = if accept { vec![top] } else { vec![] };
            let batch = engine
                .apply_scenario_command(0, &submit_resolution_choice(chosen))
                .unwrap();
            (batch, engine.diagnostic_snapshot().unwrap())
        });
        assert_eq!(first, second);
    }
}
