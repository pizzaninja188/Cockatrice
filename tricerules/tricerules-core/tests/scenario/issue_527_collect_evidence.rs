//! Issue #527: what the card rows cannot say about collect evidence — the published total and its
//! contributions, rejected answers that change nothing, evidence 0, and whose observers see it.
use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_event::Ev, CastCostGroupSelection, ChoiceKind, ObjectContributionKind,
    ResolutionChoiceRequired,
};

fn clues(e: &GameEngine, player: usize) -> usize {
    e.state.players[player]
        .battlefield
        .iter()
        .filter(|oid| e.state.objects[oid].card_id == "clue")
        .count()
}

fn prompt(batch: &RuledEventBatch) -> ResolutionChoiceRequired {
    batch
        .events
        .iter()
        .rev()
        .find_map(|event| match &event.ev {
            Some(Ev::ResolutionChoiceRequired(choice)) => Some(choice.clone()),
            _ => None,
        })
        .expect("a published resolution choice")
}

#[test]
fn issue_527_the_prompt_publishes_the_total_and_only_the_collector_investigates() {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        527_001,
        &[10, 20, 30],
        20,
        Some(vec![
            forest_only_deck(),
            forest_only_deck(),
            forest_only_deck(),
        ]),
        true,
    )
    .expect("a three-player game");
    advance_to_main1_from_game_start(&mut e);
    for player in 0..3 {
        put_ready(&mut e, player, "evidence_examiner");
    }
    let bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let giant = inject_graveyard_card(&mut e, 0, "hill_giant");
    inject_graveyard_card(&mut e, 2, "hill_giant");
    pass_priority_round(&mut e); // to combat
    assert_eq!(e.state.stack.len(), 1, "only the active player's trigger");
    pass_priority_round(&mut e);
    let batch = semantic::accepted(&mut e, 10, &select_resolution_branch(0));

    let choice = prompt(&batch);
    assert_eq!(choice.deciding_player_id, 10);
    assert_eq!(choice.choice_kind(), ChoiceKind::GraveyardCards);
    assert_eq!((choice.min, choice.max), (0, 3));
    assert_eq!(choice.candidate_object_ids, [bear, bolt, giant]);
    assert_eq!(choice.candidate_contributions, [2, 1, 4]);
    assert_eq!(choice.candidate_source_zones.len(), 3);
    let total = choice.aggregate_minimum.expect("a total, not a count");
    assert_eq!(total.minimum, 4);
    assert_eq!(total.contribution_kind(), ObjectContributionKind::ManaValue);

    // Too small a total, a repeated card and a card that isn't there all leave the prompt standing.
    for cards in [vec![bear, bolt], vec![bear, bear], vec![giant, 999_999]] {
        reject_unchanged(&mut e, 10, &submit_resolution_choice(cards));
    }
    semantic::accepted(&mut e, 10, &submit_resolution_choice(vec![giant]));
    assert_eq!(e.state.objects[&giant].zone, Zone::Exile);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(e.state.stack.len(), 1, "one observer, the collector's own");
    pass_priority_round(&mut e);
    assert_eq!([0, 1, 2].map(|player| clues(&e, player)), [1, 0, 0]);
}

/// CR 701.59a: exiling no cards has total mana value 0, so evidence 0 is still collected.
#[test]
fn issue_527_evidence_zero_is_collected_without_a_card() {
    let mut e = semantic::main_phase(527_002);
    put_ready(&mut e, 0, "evidence_examiner");
    inject_card_into_hand(&mut e, 0, "urgent_necropsy");
    grant_pool(&mut e, 0);
    let command = cast_spell_with_cast_cost_groups(
        hand_index_for_card(&e, 0, "urgent_necropsy"),
        vec![],
        vec![CastCostGroupSelection {
            graveyard_objects: Some(Default::default()),
            ..Default::default()
        }],
    );
    semantic::accepted(&mut e, 0, &command);
    assert_eq!(e.state.stack.len(), 2, "the spell and the observer");
    pass_priority_round(&mut e);
    assert_eq!(clues(&e, 0), 1);
}
