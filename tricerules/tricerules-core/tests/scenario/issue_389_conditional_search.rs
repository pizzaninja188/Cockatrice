//! Issue #389: Demonic Counsel's Delirium replaces one search with another. Either way its
//! controller searches and shuffles once, and only the Demon card is revealed (ruling 2024-09-20).
//! `card_rows/issue_389_demonic_counsel.ron` covers which cards each search finds.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::Zone;

/// Resolve Demonic Counsel and choose the Demon card, against an opponent's Wan Shi Tong, which
/// triggers once for each library search.
fn search(
    delirium: bool,
) -> (
    Vec<tricerules_proto::ruled::v1::RuledEvent>,
    GameEngine,
    u32,
) {
    let mut engine = engine_at_main1(
        389,
        Some([
            deck_with("swamp", &["demonic_counsel"]),
            deck_with("forest", &[]),
        ]),
    );
    ensure_card_in_hand(&mut engine, 0, "demonic_counsel");
    inject_creature_on_battlefield(&mut engine, 1, "wan_shi_tong,_librarian");
    let demon = inject_library_card(&mut engine, 0, "pestilence_demon");
    let mut graveyard = vec!["grizzly_bears", "shock", "swamp"];
    if delirium {
        graveyard.push("preordain");
    }
    for card in graveyard {
        inject_graveyard_card(&mut engine, 0, card);
    }
    let mut events = cast_instant_and_resolve(
        &mut engine,
        0,
        "demonic_counsel",
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    )
    .events;
    let library = engine.state.players[0].library.len();
    let offer = events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ResolutionChoiceRequired(choice)) => Some(choice),
            _ => None,
        })
        .expect("one search offer");
    assert_eq!(offer.deciding_player_id, 0);
    assert_eq!(offer.choice_kind(), ChoiceKind::LibrarySearch);
    assert_eq!(
        offer.candidate_object_ids.len(),
        if delirium { library } else { 1 }
    );
    events.extend(
        engine
            .apply_scenario_command(0, &submit_resolution_choice(vec![demon]))
            .expect("complete the search")
            .events,
    );
    (events, engine, demon)
}

#[test]
fn issue_389_replaced_search_happens_once_and_reveals_only_the_demon_search() {
    for delirium in [false, true] {
        let (events, engine, demon) = search(delirium);
        assert_eq!(engine.state.objects[&demon].zone, Zone::Hand);
        assert!(
            engine.state.pending_resolution.is_none(),
            "no second search"
        );
        assert_eq!(engine.state.stack.len(), 1, "one library-search trigger");
        let shuffles = events
            .iter()
            .filter(|event| {
                matches!(&event.ev, Some(Ev::Log(log)) if log.text == "P0 shuffles their library.")
            })
            .count();
        assert_eq!(shuffles, 1);
        let revealed: Vec<u32> = events
            .iter()
            .filter_map(|event| match &event.ev {
                Some(Ev::CardsRevealed(reveal)) => Some(&reveal.cards),
                _ => None,
            })
            .flatten()
            .map(|card| card.object_id)
            .collect();
        assert_eq!(revealed, if delirium { vec![] } else { vec![demon] });
    }
}
