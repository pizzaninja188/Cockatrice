//! Issue #436 — targeting a card in exile, and a card "with warp" (Blade of the Swarm). CR 400.7,
//! 406.3a, 608.2b and 702.185, and the 2025 ruling that the card need not have been exiled by its
//! own warp trigger. Which zones and cards are legal is in card_rows/issue_436_exiled_card_targets.ron.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::{TurnStep, Zone};

fn engine() -> GameEngine {
    let lands = || deck_with("forest", &[]);
    engine_at_main1(436, Some([lands(), lands()]))
}

/// Cast Blade of the Swarm and stop where its controller chooses the trigger's mode.
fn blade_enters(e: &mut GameEngine) {
    inject_card_into_hand(e, 0, "blade_of_the_swarm");
    grant_pool(e, 0);
    let slot = hand_index_for_card(e, 0, "blade_of_the_swarm");
    e.apply_scenario_command(0, &cast_spell(slot, Vec::new()))
        .expect("cast Blade of the Swarm");
    pass_both_players(e);
}

fn choose_exiled(e: &GameEngine, card: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            selected_modes: vec![SelectedSpellMode {
                mode_index: 1,
                targets: vec![TargetRef {
                    object_id: card,
                    kind: TargetRefKind::Exile as i32,
                    expected_zone_change_generation: Some(e.state.zone_change_generation[&card]),
                    ..Default::default()
                }],
            }],
            ..Default::default()
        })),
    }
}

#[test]
fn issue_436_a_warped_card_goes_to_the_bottom_of_its_owners_library_and_cannot_be_recast() {
    let mut e = engine();
    let knight = inject_card_into_hand(&mut e, 0, "knight_luminary");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "knight_luminary");
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(CastSpell {
                source: Some(hand_cast_source(slot)),
                cast_method: CastMethod::Warp as i32,
                ..Default::default()
            })),
        },
    )
    .expect("cast for its warp cost");
    resolve_entire_stack_two_player(&mut e);
    e.state.turn_step = TurnStep::Main2;
    pass_both_players(&mut e);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&knight].zone, Zone::Exile);
    assert_eq!(e.state.active_exile_play_permissions.len(), 1);

    advance_to_next_own_main1(&mut e);
    blade_enters(&mut e);
    let command = choose_exiled(&e, knight);
    e.apply_scenario_command(0, &command)
        .expect("target the warped card");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&knight].zone, Zone::Library);
    assert_eq!(e.state.players[0].library.back(), Some(&knight));
    assert!(e.state.active_exile_play_permissions.is_empty());
}

#[test]
fn issue_436_a_face_down_or_returned_exiled_card_is_not_the_target() {
    let mut e = engine();
    let hidden = inject_exiled_card(&mut e, 1, "mechanozoa");
    e.state.objects.get_mut(&hidden).unwrap().face_down = true;
    let target = inject_exiled_card(&mut e, 1, "mechanozoa");
    blade_enters(&mut e);
    let command = choose_exiled(&e, hidden);
    assert!(
        e.apply_scenario_command(0, &command).is_err(),
        "a face-down card has no characteristics"
    );
    let command = choose_exiled(&e, target);
    e.apply_scenario_command(0, &command)
        .expect("a card with warp that nothing warped");

    // It left exile and came back while the ability waited, so it is a new object.
    *e.state.zone_change_generation.get_mut(&target).unwrap() += 2;
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Exile);
}
