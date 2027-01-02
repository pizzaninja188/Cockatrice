//! "When you discard a nonland card this way" (#574), for what rows can't say: harmonize, and
//! discards with no card type to read. Expected results come from the Oracle texts and rulings of
//! Glacial Dragonhunt and Fiery Encore and from CR 603.12, 701.9c and 702.180.
//! `card_rows/issue_574_discard_type_gates.ron` covers the plain casts and storm.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1 as rv1;

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("island", &[]), deck_with("forest", &[])]),
    )
}

fn choose_trigger_target(e: &mut GameEngine, target: u32) {
    let command = rv1::RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(rv1::ChooseTriggerTarget {
            targets: target_object(target),
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &command)
        .expect("choose the reflexive ability's target");
}

fn cast_fiery_encore(e: &mut GameEngine) {
    inject_card_into_hand(e, 0, "fiery_encore");
    grant_pool(e, 0);
    let slot = hand_index_for_card(e, 0, "fiery_encore");
    e.apply_scenario_command(0, &cast_spell(slot, Vec::new()))
        .expect("cast Fiery Encore");
}

/// CR 701.9c: a card discarded to a hidden zone unrevealed has no defined characteristics, so it
/// isn't known to be a nonland card.
#[test]
fn a_card_discarded_to_the_library_is_not_a_nonland_card() {
    for (destination, zone, triggers) in [(0, Zone::Graveyard, true), (1, Zone::Library, false)] {
        let mut e = engine(574_001);
        inject_permanent_on_battlefield(&mut e, 0, "library_of_leng");
        inject_creature_on_battlefield(&mut e, 1, "craw_wurm");
        cast_fiery_encore(&mut e);
        // Library of Leng replaces only a discard to the graveyard, and the card is drawn next.
        let giant = inject_card_into_hand(&mut e, 0, "hill_giant");
        // Storm triggers even as the turn's first spell, and makes no copies.
        pass_both_players(&mut e);
        pass_both_players(&mut e);
        e.apply_scenario_command(0, &submit_resolution_choice(vec![giant]))
            .expect("discard");
        e.apply_scenario_command(0, &submit_resolution_choice(vec![destination]))
            .expect("choose where the discarded card goes");
        if zone == Zone::Graveyard {
            assert_eq!(e.state.objects[&giant].zone, zone);
        } else {
            assert_eq!(e.state.objects[&giant].zone, Zone::Hand, "drawn again");
        }
        assert_eq!(!e.state.pending_triggers.is_empty(), triggers);
        assert!(e.state.stack.is_empty());
    }
}

/// Ruling: with no cards in hand you discard nothing, still draw, and no damage is dealt.
#[test]
fn fiery_encore_with_an_empty_hand_only_draws() {
    let mut e = engine(574_002);
    inject_creature_on_battlefield(&mut e, 1, "craw_wurm");
    cast_fiery_encore(&mut e);
    let hand = std::mem::take(&mut e.state.players[0].hand);
    for card in hand {
        e.state.objects.remove(&card);
    }
    let library = e.state.players[0].library.len();
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].hand.len(), 1);
    assert_eq!(library - e.state.players[0].library.len(), 1);
    assert!(e.state.pending_triggers.is_empty() && e.state.stack.is_empty());
}

/// The harmonized spell is exiled before its reflexive ability resolves, and the ability still
/// deals the damage (CR 603.7d, 702.180a).
#[test]
fn harmonized_glacial_dragonhunt_is_exiled_and_still_deals_damage() {
    let mut e = engine(574_003);
    let spell = inject_graveyard_card(&mut e, 0, "glacial_dragonhunt");
    let giant = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let ring = inject_card_into_hand(&mut e, 0, "sol_ring");
    let helper = inject_creature_with_stats(&mut e, 0, "craw_wurm", 6, 4);
    let generation = |e: &GameEngine, object: u32| {
        let generations = &e.state.zone_change_generation;
        generations.get(&object).copied().unwrap_or(0)
    };
    // Craw Wurm's 6 power pays all of {4}, and never the colored mana.
    let harmonize = rv1::RuledCommand {
        cmd: Some(Cmd::CastSpell(rv1::CastSpell {
            source: Some(graveyard_cast_source(spell, generation(&e, spell))),
            cast_method: rv1::CastMethod::Harmonize as i32,
            cast_cost_group_selections: vec![rv1::CastCostGroupSelection {
                selected_object: Some(rv1::cast_cost_group_selection::SelectedObject::PermanentId(
                    helper,
                )),
                expected_zone_change_generation: generation(&e, helper),
                ..Default::default()
            }],
            ..Default::default()
        })),
    };
    e.state.players[0].mana_pool.ordinary_mut().blue = 1;
    e.apply_scenario_command(0, &harmonize)
        .expect_err("the red mana is still owed");
    e.state.players[0].mana_pool.ordinary_mut().red = 1;
    e.apply_scenario_command(0, &harmonize).expect("harmonize");
    assert!(e.state.objects[&helper].tapped);
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![ring]))
        .expect("discard Sol Ring");
    assert_eq!(e.state.objects[&spell].zone, Zone::Exile);
    choose_trigger_target(&mut e, giant);
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&giant].zone, Zone::Graveyard);
}
