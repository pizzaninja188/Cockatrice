//! Issue #488: Claim Jumper's two optional searches are followed by one shuffle, "if you search your
//! library this way". They count as a single search (CR 701.23h).
//! `card_rows/issue_488_claim_jumper.ron` covers which cards are found and when each is offered.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_proto::ruled::v1::ResolutionChoiceDecision;

/// Resolve Claim Jumper three lands behind an opponent with Wan Shi Tong, answering each of its two
/// search offers. Returns the shuffles and the library-search triggers on the stack.
fn resolve(searches: [bool; 2], empty_library: bool) -> (usize, usize) {
    let mut engine = engine_at_main1(
        488,
        Some([
            deck_with("island", &["claim_jumper"]),
            deck_with("forest", &[]),
        ]),
    );
    inject_creature_on_battlefield(&mut engine, 1, "wan_shi_tong,_librarian");
    for _ in 0..3 {
        inject_permanent_on_battlefield(&mut engine, 1, "forest");
    }
    let mana = ManaGift {
        w: 1,
        c: 2,
        ..Default::default()
    };
    let mut events = cast_instant_and_resolve(&mut engine, 0, "claim_jumper", mana).events;
    if empty_library {
        engine.state.players[0].library.clear();
    }
    events.extend(pass_both_players_with_batch(&mut engine).events);
    for searches in searches {
        let decision = if searches {
            ResolutionChoiceDecision::SelectBranch
        } else {
            ResolutionChoiceDecision::Decline
        };
        let answer = submit_resolution_decision(decision);
        events.extend(engine.apply_scenario_command(0, &answer).unwrap().events);
        if searches && !empty_library {
            let plains = inject_library_card(&mut engine, 0, "plains");
            // The offer was made before this Plains card existed, so this search finds nothing.
            let stale = submit_resolution_choice(vec![plains]);
            assert!(engine.apply_scenario_command(0, &stale).is_err());
            let none = submit_resolution_choice(vec![]);
            events.extend(engine.apply_scenario_command(0, &none).unwrap().events);
        }
    }
    assert!(engine.state.pending_resolution.is_none(), "no third offer");
    let shuffles = events
        .iter()
        .filter(|event| {
            matches!(&event.ev, Some(Ev::Log(log)) if log.text == "P0 shuffles their library.")
        })
        .count();
    (shuffles, engine.state.stack.len())
}

#[test]
fn repeated_searches_shuffle_once_and_only_if_the_library_was_searched() {
    for (searches, expected) in [
        ([true, true], 1),
        ([true, false], 1),
        ([false, true], 1),
        ([false, false], 0),
    ] {
        for empty_library in [false, true] {
            assert_eq!(
                resolve(searches, empty_library),
                (expected, expected),
                "searches {searches:?}, empty library {empty_library}"
            );
        }
    }
}
