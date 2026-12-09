//! Actual-card scenarios for mana whose kind is chosen while a spell or stack ability resolves:
//! Chromatic Sphere ("Add one mana of any color. Draw a card.") and Manamorphose ("Add two mana
//! in any combination of colors. Draw a card."), plus Traitorous Greed, whose "Add two mana of
//! any one color." follows a Threaten-style control change.
//!
//! CR 605.1a (November 6, 2026): Chromatic Sphere draws, so it is not a mana ability and uses
//! the stack, as its 2026-08-05 ruling confirms; CR 605.5b: Manamorphose is a spell. The color
//! choice is made on resolution (CR 608.2) before the draw, per Manamorphose's 2020-08-07 ruling.
//! Expectations are printed Oracle values; unused mana empties at the end of the step (CR 500.4).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{ruled_command::Cmd, ResolutionChoiceDecision};

type Pool = (u32, u32, u32, u32, u32, u32);

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("island", &[])]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn pool(e: &GameEngine) -> Pool {
    let p = &e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn select_branch(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(
            tricerules_proto::ruled::v1::SubmitResolutionChoice {
                decision: ResolutionChoiceDecision::SelectBranch as i32,
                selected_branch_index: index,
                ..Default::default()
            },
        )),
    }
}

/// The labeled offer, in branch-index order, shown to the deciding player.
fn offered_labels(batch: &RuledEventBatch) -> Vec<String> {
    let choice = find_resolution_choice(batch).expect("a resolution choice is published");
    assert_eq!(choice.deciding_player_id, 0, "the controller chooses");
    assert_eq!(
        choice.choice_kind,
        tricerules_proto::ruled::v1::ChoiceKind::ResolutionBranch as i32
    );
    choice
        .resolution_branches
        .iter()
        .enumerate()
        .map(|(index, branch)| {
            assert_eq!(branch.branch_index, index as u32);
            assert!(branch.selectable, "{}", branch.label);
            branch.label.clone()
        })
        .collect()
}

fn activate_sphere(e: &mut GameEngine) -> u32 {
    let sphere = inject_permanent_on_battlefield(e, 0, "chromatic_sphere");
    give_mana(
        e,
        0,
        ManaGift {
            c: 1,
            ..ManaGift::default()
        },
    );
    e.apply_scenario_command(0, &activate_ability_for(e, sphere, 0, vec![]))
        .expect("activate Chromatic Sphere");
    sphere
}

const ONE_OF_EACH: [(&str, Pool); 5] = [
    ("Add {W}.", (1, 0, 0, 0, 0, 0)),
    ("Add {U}.", (0, 1, 0, 0, 0, 0)),
    ("Add {B}.", (0, 0, 1, 0, 0, 0)),
    ("Add {R}.", (0, 0, 0, 1, 0, 0)),
    ("Add {G}.", (0, 0, 0, 0, 1, 0)),
];

#[test]
fn chromatic_sphere_uses_the_stack_then_adds_the_chosen_color_before_drawing() {
    for (index, (label, expected)) in ONE_OF_EACH.into_iter().enumerate() {
        let mut e = engine(52_200_000 + index as u64);
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();
        let sphere = activate_sphere(&mut e);
        assert_eq!(e.state.stack.len(), 1, "the ability uses the stack");
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{{1}} paid, no mana yet");
        assert_eq!(e.state.objects[&sphere].zone, Zone::Graveyard);

        let batch = pass_both_players_with_batch(&mut e);
        assert_eq!(
            offered_labels(&batch),
            ONE_OF_EACH.map(|(label, _)| label.to_string()),
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before,
            "the color is chosen before the draw"
        );
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "no mana before the choice");

        e.apply_scenario_command(0, &select_branch(index as u32))
            .unwrap_or_else(|error| panic!("{label}: {error:?}"));
        assert!(e.state.stack.is_empty(), "{label}");
        assert!(e.state.pending_resolution.is_none(), "{label}");
        assert_eq!(pool(&e), expected, "{label}");
        assert_eq!(e.state.players[0].hand.len(), hand_before + 1, "{label}");
        assert_eq!(
            e.state.players[0].library.len(),
            library_before - 1,
            "{label}"
        );
    }
}

#[test]
fn chromatic_sphere_rejects_a_non_chooser_or_unoffered_answer_without_changing_state() {
    let mut e = engine(52_201_000);
    activate_sphere(&mut e);
    let hand_before = e.state.players[0].hand.len();
    pass_both_players(&mut e);
    assert!(e.state.pending_resolution.is_some());

    e.apply_scenario_command(1, &select_branch(0))
        .expect_err("the opponent cannot choose the controller's color");
    e.apply_scenario_command(0, &select_branch(5))
        .expect_err("there are only five colors");
    e.apply_scenario_command(
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect_err("the color choice is not optional");
    assert!(e.state.pending_resolution.is_some(), "the offer stays open");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.players[0].hand.len(), hand_before);

    e.apply_scenario_command(0, &select_branch(4))
        .expect("the controller chooses green");
    assert_eq!(pool(&e), (0, 0, 0, 0, 1, 0));
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
}

#[test]
fn chromatic_sphere_mana_empties_at_the_end_of_the_step() {
    let mut e = engine(52_202_000);
    activate_sphere(&mut e);
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &select_branch(2))
        .expect("choose black");
    assert_eq!(pool(&e), (0, 0, 1, 0, 0, 0));
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "CR 500.4");
}

/// The fifteen unordered two-mana color combinations, in authored order.
fn manamorphose_offer() -> Vec<(String, Pool)> {
    let colors = ["W", "U", "B", "R", "G"];
    let mut offer = Vec::new();
    for first in 0..5 {
        for second in first..5 {
            let mut counts = [0u32; 6];
            counts[first] += 1;
            counts[second] += 1;
            offer.push((
                format!("Add {{{}}}{{{}}}.", colors[first], colors[second]),
                (
                    counts[0], counts[1], counts[2], counts[3], counts[4], counts[5],
                ),
            ));
        }
    }
    offer
}

fn cast_manamorphose(e: &mut GameEngine, hybrid: ManaGift) -> u32 {
    inject_card_into_hand(e, 0, "manamorphose");
    give_mana(e, 0, hybrid);
    let slot = hand_index_for_card(e, 0, "manamorphose");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Manamorphose");
    e.state.stack.last().expect("spell").id
}

#[test]
fn manamorphose_adds_the_chosen_combination_then_draws() {
    let offer = manamorphose_offer();
    for (index, (label, expected)) in offer.iter().enumerate() {
        let mut e = engine(52_203_000 + index as u64);
        // Alternate the hybrid {R/G} payment across cases.
        let hybrid = if index % 2 == 0 {
            ManaGift {
                r: 1,
                c: 1,
                ..ManaGift::default()
            }
        } else {
            ManaGift {
                g: 1,
                c: 1,
                ..ManaGift::default()
            }
        };
        let spell = cast_manamorphose(&mut e, hybrid);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{{1}}{{R/G}} paid");
        let hand_before = e.state.players[0].hand.len();

        let batch = pass_both_players_with_batch(&mut e);
        assert_eq!(
            offered_labels(&batch),
            offer
                .iter()
                .map(|(label, _)| label.clone())
                .collect::<Vec<_>>()
        );
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{label}");

        e.apply_scenario_command(0, &select_branch(index as u32))
            .unwrap_or_else(|error| panic!("{label}: {error:?}"));
        assert_eq!(pool(&e), *expected, "{label}");
        assert_eq!(e.state.players[0].hand.len(), hand_before + 1, "{label}");
        assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard, "{label}");
        assert!(e.state.stack.is_empty(), "{label}");
    }
}

#[test]
fn manamorphose_cannot_be_cast_without_red_or_green() {
    let mut e = engine(52_204_000);
    inject_card_into_hand(&mut e, 0, "manamorphose");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..ManaGift::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "manamorphose");
    let before = e.state.command_index;
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect_err("{U} cannot pay {R/G}");
    assert_eq!(e.state.command_index, before);
    assert_eq!(pool(&e), (0, 1, 0, 0, 0, 1));
    assert!(e.state.stack.is_empty());
}

// ── Traitorous Greed ────────────────────────────────────────────────────────

fn cast_greed(e: &mut GameEngine, target: u32) -> u32 {
    inject_card_into_hand(e, 0, "traitorous_greed");
    give_mana(
        e,
        0,
        ManaGift {
            r: 1,
            c: 3,
            ..ManaGift::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "traitorous_greed");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast Traitorous Greed");
    e.state.stack.last().expect("spell").id
}

#[test]
fn traitorous_greed_steals_untaps_and_hastes_then_adds_two_of_the_chosen_color() {
    let colors = ["W", "U", "B", "R", "G"];
    for (index, color) in colors.iter().enumerate() {
        let mut e = engine(52_205_000 + index as u64);
        let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        e.state.objects.get_mut(&bear).expect("bear").tapped = true;
        let spell = cast_greed(&mut e, bear);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{{3}}{{R}} paid");

        let batch = pass_both_players_with_batch(&mut e);
        assert_eq!(
            offered_labels(&batch),
            colors
                .iter()
                .map(|color| format!("Add {{{color}}}{{{color}}}."))
                .collect::<Vec<_>>()
        );
        // The earlier instructions have already happened when the color is chosen.
        assert_eq!(e.state.objects[&bear].controller, 0, "{color}");
        assert!(!e.state.objects[&bear].tapped, "{color}");
        assert!(e.effective_has_keyword(bear, tricerules_cards::Keyword::Haste));
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{color}");

        e.apply_scenario_command(0, &select_branch(index as u32))
            .unwrap_or_else(|error| panic!("{color}: {error:?}"));
        let mut expected = [0u32; 6];
        expected[index] = 2;
        assert_eq!(
            pool(&e),
            (
                expected[0],
                expected[1],
                expected[2],
                expected[3],
                expected[4],
                expected[5]
            ),
            "{color}"
        );
        assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard, "{color}");
        assert!(e.state.stack.is_empty(), "{color}");

        end_active_turn(&mut e, 0);
        assert_eq!(
            e.state.objects[&bear].controller, 1,
            "control ends with the turn"
        );
        assert!(!e.effective_has_keyword(bear, tricerules_cards::Keyword::Haste));
    }
}

#[test]
fn traitorous_greed_can_target_its_casters_own_untapped_creature() {
    let mut e = engine(52_206_000);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_greed(&mut e, bear);
    let batch = pass_both_players_with_batch(&mut e);
    assert_eq!(offered_labels(&batch).len(), 5);
    e.apply_scenario_command(0, &select_branch(3))
        .expect("choose red");
    assert_eq!(e.state.objects[&bear].controller, 0);
    assert!(e.effective_has_keyword(bear, tricerules_cards::Keyword::Haste));
    assert_eq!(pool(&e), (0, 0, 0, 2, 0, 0));
}

#[test]
fn traitorous_greed_adds_no_mana_when_its_target_becomes_illegal() {
    let mut e = engine(52_207_000);
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let spell = cast_greed(&mut e, bear);
    e.apply_scenario_command(0, &pass()).expect("p0 pass");
    inject_card_into_hand(&mut e, 1, "doom_blade");
    give_mana(
        &mut e,
        1,
        ManaGift {
            b: 1,
            c: 1,
            ..ManaGift::default()
        },
    );
    let slot = hand_index_for_card(&e, 1, "doom_blade");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(bear)))
        .expect("destroy the only target in response");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert!(e.state.pending_resolution.is_none(), "no color is offered");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "CR 608.2b: no mana");
}
