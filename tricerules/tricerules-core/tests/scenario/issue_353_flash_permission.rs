//! Issue #353: casting spells as though they had flash (CR 601.3b, 601.3d, 609.4).
//!
//! Expected values come from the cards' Oracle text, rulings and the Comprehensive Rules. Every
//! check compares what the engine offers with what it accepts.
use super::helpers::*;
use super::issue_320_plot::{advance_to_player_main1, cast_plotted, exile_cast_action, plot};
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::{CardRegistry, Keyword};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{ruled_command::Cmd, CastMethod, HandActionKind};

const TRICKSTER: &str = "high_fae_trickster";
const CAPTAIN: &str = "captain_mar-vell,_space-born";
const SERPENT: &str = "serpent_of_the_pass";

fn game(seed: u64) -> GameEngine {
    let deck = deck_with("forest", &[]);
    engine_at_main1(seed, Some([deck.clone(), deck]))
}

/// Player 0 passes in their own main phase, so player 1 has priority on an opponent's turn.
fn give_priority_to_opponent(e: &mut GameEngine) {
    e.apply_scenario_command(0, &pass()).expect("pass");
    assert_eq!(e.state.priority_player_id(), 1);
}

fn hand_cast(e: &GameEngine, player: usize, card: u32, method: CastMethod) -> RuledCommand {
    let slot = e.state.players[player]
        .hand
        .iter()
        .position(|&other| other == card)
        .expect("in hand");
    let mut command = cast_spell(slot, vec![]);
    if let Some(Cmd::CastSpell(cast)) = &mut command.cmd {
        cast.cast_method = method as i32;
    }
    command
}

fn offered(e: &mut GameEngine, player: usize, card: u32, method: CastMethod) -> bool {
    let slot = e.state.players[player]
        .hand
        .iter()
        .position(|&other| other == card)
        .expect("in hand") as u32;
    e.initial_response_batch().legal_by_player[&(player as i32)]
        .hand_actions
        .iter()
        .any(|action| {
            action.hand_index == slot
                && action.kind == HandActionKind::HandActionCastSpell as i32
                && action.cast_method == method as i32
        })
}

fn assert_castable(e: &mut GameEngine, player: usize, card: u32, method: CastMethod) {
    grant_pool(e, player);
    assert!(offered(e, player, card, method), "offered");
    let command = hand_cast(e, player, card, method);
    e.apply_scenario_command(player as i32, &command)
        .expect("cast");
    assert_eq!(e.state.objects[&card].zone, Zone::Stack);
}

fn assert_not_castable(e: &mut GameEngine, player: usize, card: u32, method: CastMethod) {
    grant_pool(e, player);
    assert!(!offered(e, player, card, method), "not offered");
    let command = hand_cast(e, player, card, method);
    reject_unchanged(e, player as i32, &command);
}

const NORMAL: CastMethod = CastMethod::Normal;

#[test]
fn trickster_lets_only_its_controller_cast_any_spell_whenever_they_have_priority() {
    let mut e = game(353_001);
    let trickster = inject_permanent_on_battlefield(&mut e, 1, TRICKSTER);
    let sorcery = inject_card_into_hand(&mut e, 1, "divination");
    let creature = inject_card_into_hand(&mut e, 1, "grizzly_bears");
    let late = inject_card_into_hand(&mut e, 1, "grizzly_bears");
    let face_down = inject_card_into_hand(&mut e, 1, "bubble_smuggler");
    let land = inject_card_into_hand(&mut e, 1, "forest");
    let theirs = inject_card_into_hand(&mut e, 0, "divination");
    let their_creature = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_priority_to_opponent(&mut e);

    // Any spell, with the stack empty or not, including one cast face down (CR 702.168b).
    assert_castable(&mut e, 1, sorcery, NORMAL);
    assert_castable(&mut e, 1, creature, NORMAL);
    assert_castable(&mut e, 1, face_down, CastMethod::Disguise);
    // The spell doesn't gain flash, and playing a land isn't casting a spell.
    assert!(!e.effective_has_keyword(creature, Keyword::Flash));
    let land_slot = e.state.players[1].hand.iter().position(|&c| c == land);
    assert!(!e.initial_response_batch().legal_by_player[&1]
        .hand_actions
        .iter()
        .any(|action| Some(action.hand_index as usize) == land_slot));

    // Its controller's opponent keeps ordinary timing while the stack isn't empty.
    e.apply_scenario_command(1, &pass()).expect("pass");
    assert_not_castable(&mut e, 0, theirs, NORMAL);
    assert_not_castable(&mut e, 0, their_creature, NORMAL);
    e.apply_scenario_command(0, &pass()).expect("pass");
    resolve_entire_stack_two_player(&mut e);

    // The permission ends with the Trickster.
    give_priority_to_opponent(&mut e);
    assert!(offered(&mut e, 1, late, NORMAL));
    e.state.players[1].battlefield.retain(|&c| c != trickster);
    e.state.players[1].graveyard.push(trickster);
    e.state.objects.get_mut(&trickster).unwrap().zone = Zone::Graveyard;
    assert_not_castable(&mut e, 1, late, NORMAL);
}

/// CR 101.2: "can't" beats the permission. CR 702.170d: a plotted card keeps its own timing.
#[test]
fn a_prohibition_and_plot_timing_still_apply() {
    let mut e = game(353_002);
    inject_permanent_on_battlefield(&mut e, 1, TRICKSTER);
    let sorcery = inject_card_into_hand(&mut e, 1, "divination");
    give_priority_to_opponent(&mut e);
    assert!(offered(&mut e, 1, sorcery, NORMAL));
    inject_permanent_on_battlefield(&mut e, 0, "voice_of_victory");
    assert_not_castable(&mut e, 1, sorcery, NORMAL);

    let mut e = game(353_003);
    inject_permanent_on_battlefield(&mut e, 0, TRICKSTER);
    let plotted = inject_card_into_hand(&mut e, 0, "brimstone_roundup");
    grant_pool(&mut e, 0);
    plot(&mut e, plotted).expect("plot");
    advance_to_player_main1(&mut e, 0);
    assert!(exile_cast_action(&mut e, 0, plotted).is_some());
    let bears = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let more_bears = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    assert_castable(&mut e, 0, bears, NORMAL);
    assert!(offered(&mut e, 0, more_bears, NORMAL));
    assert!(exile_cast_action(&mut e, 0, plotted).is_none());
    resolve_entire_stack_two_player(&mut e);
    cast_plotted(&mut e, plotted, vec![]);
}

#[test]
fn captain_mar_vell_needs_a_spell_an_opponent_cast_this_turn() {
    let play = || {
        let mut e = game(353_004);
        append_third_player(&mut e);
        inject_permanent_on_battlefield(&mut e, 0, CAPTAIN);
        let own_opt = inject_card_into_hand(&mut e, 0, "opt");
        let creature = inject_card_into_hand(&mut e, 0, "grizzly_bears");
        let opponent_opt = inject_card_into_hand(&mut e, 2, "opt");
        let opponent_creature = inject_card_into_hand(&mut e, 2, "grizzly_bears");

        // Your own spell doesn't count.
        assert_castable(&mut e, 0, own_opt, NORMAL);
        assert_not_castable(&mut e, 0, creature, NORMAL);
        e.apply_scenario_command(0, &pass()).expect("pass");
        e.apply_scenario_command(1, &pass()).expect("pass");
        // Any opponent's does, as soon as it is cast, and only for the Captain's controller.
        assert_castable(&mut e, 2, opponent_opt, NORMAL);
        assert_not_castable(&mut e, 2, opponent_creature, NORMAL);
        e.apply_scenario_command(2, &pass()).expect("pass");
        assert_castable(&mut e, 0, creature, NORMAL);
        e.diagnostic_snapshot().unwrap()
    };
    // The same commands give the same game.
    assert_eq!(play(), play());
}

#[test]
fn captain_mar_vell_forgets_the_spell_next_turn_and_sees_one_from_before_it_entered() {
    let mut e = game(353_005);
    let spell = inject_card_into_hand(&mut e, 0, "divination");
    let creature = inject_card_into_hand(&mut e, 1, "grizzly_bears");
    assert_castable(&mut e, 0, spell, NORMAL);
    resolve_entire_stack_two_player(&mut e);
    inject_permanent_on_battlefield(&mut e, 1, CAPTAIN);
    give_priority_to_opponent(&mut e);
    grant_pool(&mut e, 1);
    assert!(offered(&mut e, 1, creature, NORMAL));

    advance_to_player_main1(&mut e, 0);
    give_priority_to_opponent(&mut e);
    let creature = inject_card_into_hand(&mut e, 1, "grizzly_bears");
    assert_not_castable(&mut e, 1, creature, NORMAL);
}

#[test]
fn serpent_of_the_pass_needs_three_lessons_in_its_owners_graveyard() {
    let mut e = game(353_006);
    let serpent = inject_card_into_hand(&mut e, 1, SERPENT);
    let other = inject_card_into_hand(&mut e, 1, "grizzly_bears");
    for card in ["true_ancestry", "octopus_form", "divination"] {
        inject_graveyard_card(&mut e, 1, card);
    }
    inject_graveyard_card(&mut e, 0, "true_ancestry");
    give_priority_to_opponent(&mut e);
    assert_not_castable(&mut e, 1, serpent, NORMAL);

    inject_graveyard_card(&mut e, 1, "sokkas_haiku");
    assert_not_castable(&mut e, 1, other, NORMAL);
    assert_castable(&mut e, 1, serpent, NORMAL);
}

/// CR 113.6e: the Serpent's permission also works from the top of the library.
#[test]
fn serpent_of_the_pass_keeps_its_permission_in_other_zones() {
    let mut e = game(353_007);
    inject_permanent_on_battlefield(&mut e, 1, "vizier_of_the_menagerie");
    let serpent = inject_library_card(&mut e, 1, SERPENT);
    e.state.players[1].library.retain(|&card| card != serpent);
    e.state.players[1].library.push_front(serpent);
    give_priority_to_opponent(&mut e);
    grant_pool(&mut e, 1);
    assert!(exile_cast_action(&mut e, 1, serpent).is_none());
    for card in ["true_ancestry", "octopus_form", "sokkas_haiku"] {
        inject_graveyard_card(&mut e, 1, card);
    }
    let offer = exile_cast_action(&mut e, 1, serpent).expect("offered from the library");
    let mut command = cast_spell(0, vec![]);
    if let Some(Cmd::CastSpell(cast)) = &mut command.cmd {
        cast.source = Some(tricerules_proto::ruled::v1::CastSource {
            location: Some(
                tricerules_proto::ruled::v1::cast_source::Location::LibraryObjectId(serpent),
            ),
            expected_zone_change_generation: Some(offer.zone_change_generation),
        });
        cast.casting_permission_id = offer.casting_permission_id;
    }
    e.apply_scenario_command(1, &command).expect("cast");
    assert_eq!(e.state.objects[&serpent].zone, Zone::Stack);
}

/// "You may cast artifact spells as though they had flash" (Shimmer Myr).
#[test]
fn a_type_filter_limits_the_permission() {
    let myr = r#"(id: "fixture_myr", name: "Fixture Myr", face_id: "fixture_myr",
        mana_cost: "{3}", types: ["Artifact", "Creature", "Myr"], power: 2, toughness: 2,
        static_abilities: [(ability_id: "static_01", presentation: Fallback,
            definition: ControllerMayCastSpellsAsThoughFlash(spell_type: Some(Artifact)))])"#;
    let bears = r#"(id: "fixture_bears", name: "Fixture Bears", face_id: "fixture_bears",
        mana_cost: "{1}{G}", types: ["Creature", "Bear"], power: 2, toughness: 2)"#;
    let forest = include_str!("../../../tricerules-cards/data/forest.ron");
    let registry = CardRegistry::from_chunks_and_tokens(&[myr, bears, forest], &[]).unwrap();
    let deck = || vec!["forest".to_string(); 40];
    let mut e = GameEngine::new(
        Box::leak(Box::new(registry)),
        353_008,
        &[0, 1],
        20,
        Some(vec![deck(), deck()]),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.turn_step, TurnStep::Main1);
    let first = inject_card_into_hand(&mut e, 0, "fixture_myr");
    let second = inject_card_into_hand(&mut e, 0, "fixture_myr");
    let third = inject_card_into_hand(&mut e, 0, "fixture_myr");
    let bears = inject_card_into_hand(&mut e, 0, "fixture_bears");
    assert_castable(&mut e, 0, first, NORMAL);
    assert_not_castable(&mut e, 0, second, NORMAL);
    resolve_entire_stack_two_player(&mut e);
    assert_castable(&mut e, 0, second, NORMAL);
    assert_castable(&mut e, 0, third, NORMAL);
    assert_not_castable(&mut e, 0, bears, NORMAL);
}
