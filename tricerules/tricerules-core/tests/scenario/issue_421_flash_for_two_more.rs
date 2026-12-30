//! Issue #421: "You may cast this spell as though it had flash if you pay {2} more to cast it"
//! (CR 601.3c). What each card does is in card_rows/flash_for_two_more.ron.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{CastCostGroupSelection, LegalCastCostGroup};

const HARBINGER: &str = "harbinger_of_the_tides";

/// Player 0's main phase, with a Harbinger in the hand of `holder`.
fn game(seed: u64, holder: usize) -> (GameEngine, u32) {
    let deck = deck_with("forest", &[]);
    let mut e = engine_at_main1(seed, Some([deck.clone(), deck]));
    append_third_player(&mut e);
    for player in &mut e.state.players {
        player.hand.clear();
    }
    let harbinger = inject_card_into_hand(&mut e, holder, HARBINGER);
    (e, harbinger)
}

fn cast(two_more: bool) -> RuledCommand {
    let selections = two_more.then(CastCostGroupSelection::default);
    cast_spell_with_cast_cost_groups(0, vec![], selections.into_iter().collect())
}

/// The offered "{2} more" choice for the only card in hand, or `None` if it can't be cast.
fn offer(e: &mut GameEngine, player: i32) -> Option<LegalCastCostGroup> {
    let legal = &e.initial_response_batch().legal_by_player[&player];
    let action = legal.hand_actions.first()?;
    let groups = &action.cost_choices.as_ref().unwrap().cast_cost_groups;
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].options.len(), 1);
    assert_eq!(groups[0].options[0].additional_mana_cost, "{2}");
    assert!(groups[0].options[0].selectable);
    Some(groups[0].clone())
}

fn affordable(e: &mut GameEngine, player: i32) -> bool {
    e.initial_response_batch().legal_by_player[&player]
        .affordable_hand_indices
        .contains(&0)
}

fn give_mana(e: &mut GameEngine, player: usize, blue: u32, colorless: u32) {
    let pool = e.state.players[player].mana_pool.ordinary_mut();
    pool.blue = blue;
    pool.colorless = colorless;
}

#[test]
fn two_more_is_optional_at_sorcery_timing() {
    let (mut e, harbinger) = game(421_001, 0);
    let group = offer(&mut e, 0).expect("castable");
    assert_eq!((group.min, group.max), (0, 1));
    give_mana(&mut e, 0, 2, 0);
    e.apply_scenario_command(0, &cast(false)).expect("cast");
    assert_eq!(e.state.objects[&harbinger].zone, Zone::Stack);

    // Paying it anyway is allowed.
    let (mut e, harbinger) = game(421_002, 0);
    give_mana(&mut e, 0, 2, 2);
    e.apply_scenario_command(0, &cast(true)).expect("cast");
    assert_eq!(e.state.objects[&harbinger].zone, Zone::Stack);
    assert_eq!(e.state.players[0].mana_pool.unrestricted().colorless, 0);
}

/// Each other player may cast it when they get priority on another player's turn, only with the
/// {2}, and the offer says so.
#[test]
fn two_more_is_required_on_another_players_turn() {
    let play = |holder: usize| {
        let (mut e, harbinger) = game(421_003, holder);
        assert!(offer(&mut e, holder as i32).is_none(), "no priority yet");
        for player in 0..holder {
            e.apply_scenario_command(player as i32, &pass())
                .expect("pass");
        }
        let group = offer(&mut e, holder as i32).expect("castable for {2} more");
        assert_eq!((group.min, group.max), (1, 1));

        give_mana(&mut e, holder, 2, 1);
        assert!(!affordable(&mut e, holder as i32));
        reject_unchanged(&mut e, holder as i32, &cast(false));
        give_mana(&mut e, holder, 2, 2);
        assert!(affordable(&mut e, holder as i32));
        reject_unchanged(&mut e, holder as i32, &cast(false));
        e.apply_scenario_command(holder as i32, &cast(true))
            .expect("cast");
        assert_eq!(e.state.objects[&harbinger].zone, Zone::Stack);
        let pool = e.state.players[holder].mana_pool.unrestricted();
        assert_eq!((pool.blue, pool.colorless), (0, 0));
        e.diagnostic_snapshot().unwrap()
    };
    // The same commands give the same game.
    assert_eq!(play(1), play(1));
    play(2);
}

/// Another permission to cast it now makes the {2} optional again.
#[test]
fn two_more_is_optional_with_another_flash_permission() {
    let (mut e, harbinger) = game(421_004, 1);
    inject_permanent_on_battlefield(&mut e, 1, "high_fae_trickster");
    e.apply_scenario_command(0, &pass()).expect("pass");
    assert_eq!(offer(&mut e, 1).expect("castable").min, 0);
    give_mana(&mut e, 1, 2, 0);
    e.apply_scenario_command(1, &cast(false)).expect("cast");
    assert_eq!(e.state.objects[&harbinger].zone, Zone::Stack);
}

/// CR 601.2f: a generic reduction has nothing to reduce in {U}{U}, but does reduce the {2}. CR
/// 101.2: a prohibition still stops the cast.
#[test]
fn reductions_apply_to_the_two_more_and_prohibitions_beat_it() {
    let (mut e, harbinger) = game(421_005, 1);
    inject_permanent_on_battlefield(&mut e, 1, "sapphire_medallion");
    e.apply_scenario_command(0, &pass()).expect("pass");
    give_mana(&mut e, 1, 2, 0);
    reject_unchanged(&mut e, 1, &cast(true));
    give_mana(&mut e, 1, 2, 1);
    let voice = inject_permanent_on_battlefield(&mut e, 0, "voice_of_victory");
    assert!(offer(&mut e, 1).is_none());
    reject_unchanged(&mut e, 1, &cast(true));
    e.state.players[0].battlefield.retain(|&card| card != voice);
    e.state.players[0].graveyard.push(voice);
    e.state.objects.get_mut(&voice).unwrap().zone = Zone::Graveyard;
    e.apply_scenario_command(1, &cast(true)).expect("cast");
    assert_eq!(e.state.objects[&harbinger].zone, Zone::Stack);
    assert_eq!(e.state.players[1].mana_pool.unrestricted().colorless, 0);
}
