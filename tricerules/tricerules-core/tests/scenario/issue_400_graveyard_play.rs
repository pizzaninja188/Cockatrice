//! Issue #400: Hades, Sorcerer of Eld and playing cards from your graveyard (CR 305.1, 601.3b).
//!
//! Expected values come from the Oracle text and the 2025-06-06 rulings on Emet-Selch, Unsundered,
//! and the 2020-09-25 rulings on modal double-faced cards.
use super::helpers::*;
use super::issue_320_plot::{advance_to_player_main1, engine};
use crate::helpers::ScenarioCommandExt;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    self as rv1, land_source::Location, ruled_command::Cmd, CastMethod, LegalZoneCastAction,
};

const EMET: &str = "emet-selch,_unsundered_hades,_sorcerer_of_eld";

/// Transforms Emet-Selch with fourteen cards in the graveyard. Player 0's first main phase follows.
fn hades(seed: u64) -> (GameEngine, u32) {
    let mut e = engine(seed);
    let hades = inject_permanent_on_battlefield(&mut e, 0, EMET);
    for _ in 0..14 {
        inject_graveyard_card(&mut e, 0, "memnite");
    }
    advance_to_player_main1(&mut e, 1);
    while e.state.pending_resolution.is_none() {
        if let Some(player) = e.state.cleanup_discard_player {
            e.apply_scenario_command(player, &discard_cleanup_batch(vec![0]))
                .unwrap();
        } else {
            pass_priority_round(&mut e);
        }
    }
    e.apply_scenario_command(0, &select_resolution_branch(0))
        .expect("transform Emet-Selch");
    while e.state.turn_step != TurnStep::Main1 {
        pass_priority_round(&mut e);
    }
    assert_eq!(e.state.active_player_id(), 0);
    assert_eq!(e.effective_power(hades), Some(6));
    (e, hades)
}

fn offers(e: &mut GameEngine, player: i32, card: u32) -> Vec<LegalZoneCastAction> {
    e.initial_response_batch().legal_by_player[&player]
        .zone_cast_actions
        .iter()
        .filter(|action| action.object_id == card)
        .cloned()
        .collect()
}

fn land_faces(e: &mut GameEngine, player: i32, card: u32) -> Vec<u32> {
    e.initial_response_batch().legal_by_player[&player]
        .zone_land_actions
        .iter()
        .filter(|action| action.object_id == card)
        .map(|action| action.face_index)
        .collect()
}

fn generation(e: &GameEngine, card: u32) -> u64 {
    e.state
        .zone_change_generation
        .get(&card)
        .copied()
        .unwrap_or(0)
}

fn cast(
    e: &GameEngine,
    card: u32,
    method: CastMethod,
    prototyped: bool,
    targets: Vec<TargetRef>,
) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            source: Some(graveyard_cast_source(card, generation(e, card))),
            cast_method: method as i32,
            prototyped,
            targets,
            ..Default::default()
        })),
    }
}

fn play_land_face(e: &GameEngine, card: u32, face_index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::PlayLand(rv1::PlayLand {
            resolution_prompt_id: 0,
            source: Some(rv1::LandSource {
                location: Some(Location::GraveyardObjectId(card)),
                expected_zone_change_generation: Some(generation(e, card)),
            }),
            face_index,
        })),
    }
}

fn rejected(e: &mut GameEngine, player: i32, command: &RuledCommand) {
    let before = e.diagnostic_snapshot().unwrap();
    assert!(e.apply_scenario_command(player, command).is_err());
    assert_eq!(e.diagnostic_snapshot().unwrap(), before);
}

fn mana(e: &mut GameEngine, player: i32) {
    let gift = ManaGift {
        w: 5,
        u: 5,
        b: 5,
        r: 5,
        g: 5,
        c: 5,
    };
    give_mana(e, player, gift);
}

fn zone(e: &GameEngine, card: u32) -> Zone {
    e.state.objects[&card].zone
}

#[test]
fn hades_plays_every_kind_of_card_from_its_controllers_graveyard() {
    let (mut e, _) = hades(400_001);
    let bears = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let forest = inject_graveyard_card(&mut e, 0, "forest");
    let second = inject_graveyard_card(&mut e, 0, "forest");
    let theirs = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    let their_forest = inject_graveyard_card(&mut e, 1, "forest");

    let [offer] = offers(&mut e, 0, bears).try_into().expect("one offer");
    assert_eq!(offer.cast_method, CastMethod::Normal as i32);
    assert_eq!(offer.cost, "{1}{G}", "its ordinary cost");
    let bears_cast = cast(&e, bears, CastMethod::Normal, false, vec![]);
    rejected(&mut e, 0, &bears_cast);
    mana(&mut e, 0);
    for command in [
        cast(&e, theirs, CastMethod::Normal, false, vec![]),
        play_land_face(&e, their_forest, 0),
        cast(&e, bears, CastMethod::Flashback, false, vec![]),
    ] {
        rejected(&mut e, 0, &command);
    }

    // A creature spell keeps sorcery timing; an instant can be cast with it on the stack.
    let cast_bolt = cast(&e, bolt, CastMethod::Normal, false, target_player(1));
    e.apply_scenario_command(0, &cast_bolt).expect("cast Bolt");
    assert!(offers(&mut e, 0, bears).is_empty());
    rejected(&mut e, 0, &bears_cast);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17);
    assert_eq!(zone(&e, bolt), Zone::Exile, "it would go to your graveyard");
    e.apply_scenario_command(0, &bears_cast)
        .expect("cast Bears");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(zone(&e, bears), Zone::Battlefield);

    // The land is this turn's one land play.
    e.apply_scenario_command(0, &play_land_face(&e, forest, 0))
        .expect("play Forest");
    assert_eq!(zone(&e, forest), Zone::Battlefield);
    assert!(land_faces(&mut e, 0, second).is_empty());
    let again = play_land_face(&e, second, 0);
    rejected(&mut e, 0, &again);
}

#[test]
fn hades_gives_nothing_on_another_players_turn_and_exiles_all_the_time() {
    let (mut e, source) = hades(400_002);
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    assert_eq!(offers(&mut e, 0, bolt).len(), 1);
    advance_to_player_main1(&mut e, 1);
    e.apply_scenario_command(1, &pass()).unwrap();
    assert_eq!(e.state.priority_player_id(), 0);
    assert!(offers(&mut e, 0, bolt).is_empty());
    mana(&mut e, 0);
    let command = cast(&e, bolt, CastMethod::Normal, false, target_player(1));
    rejected(&mut e, 0, &command);

    // Spells from the stack, milled cards, a token and a creature.
    for (card, targets) in [
        ("raise_the_alarm", vec![]),
        ("tome_scour", target_player(0)),
    ] {
        advance_to_player_main1(&mut e, 0);
        let top = e.state.players[0].library[0];
        let spell = inject_card_into_hand(&mut e, 0, card);
        mana(&mut e, 0);
        let slot = hand_index_for_card(&e, 0, card);
        e.apply_scenario_command(0, &cast_spell(slot, targets))
            .unwrap();
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(zone(&e, spell), Zone::Exile);
        if card == "tome_scour" {
            assert_eq!(zone(&e, top), Zone::Exile, "milled");
        }
    }
    let token = battlefield_token_oids(&e, 0, "soldier_w_1_1")[0];
    let bears = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let their_bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    for target in [token, bears, their_bears] {
        inject_card_into_hand(&mut e, 0, "lightning_bolt");
        mana(&mut e, 0);
        let slot = hand_index_for_card(&e, 0, "lightning_bolt");
        e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
            .unwrap();
        resolve_entire_stack_two_player(&mut e);
    }
    assert!(
        !e.state.players[0].graveyard.contains(&token),
        "the token never reaches the graveyard"
    );
    assert_eq!(zone(&e, bears), Zone::Exile);
    assert_eq!(zone(&e, their_bears), Zone::Graveyard, "their graveyard");

    // The ruling: Hades is exiled, and then the spell that destroyed it is put into the graveyard.
    let murder = inject_card_into_hand(&mut e, 0, "murder");
    mana(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "murder");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(source)))
        .unwrap();
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(zone(&e, source), Zone::Exile);
    assert_eq!(zone(&e, murder), Zone::Graveyard);
    assert!(offers(&mut e, 0, bolt).is_empty(), "Hades is gone");
}

#[test]
fn hades_offers_each_way_to_play_one_card() {
    let (mut e, _) = hades(400_003);
    inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    mana(&mut e, 0);

    // A modal double-faced card is a spell or a land, by the face chosen.
    let ambush = inject_graveyard_card(&mut e, 0, "khalni_ambush_khalni_territory");
    let [spell] = offers(&mut e, 0, ambush).try_into().expect("the front");
    assert_eq!((spell.face_index, spell.cost.as_str()), (0, "{2}{G}"));
    assert_eq!(land_faces(&mut e, 0, ambush), [1]);

    // Only a transforming card's front face can be cast.
    let emet = inject_graveyard_card(&mut e, 0, EMET);
    let [front] = offers(&mut e, 0, emet).try_into().expect("the front");
    assert_eq!(front.face_index, 0);

    // CR 702.160a: a prototype card may be cast either way.
    let thresher = inject_graveyard_card(&mut e, 0, "combat_thresher");
    let prototyped: Vec<_> = offers(&mut e, 0, thresher)
        .iter()
        .map(|offer| offer.prototyped)
        .collect();
    assert_eq!(prototyped, [false, true]);

    // CR 702.168a: a disguise card may be cast face down, even a land.
    let branch = inject_graveyard_card(&mut e, 0, "branch_of_vitu-ghazi");
    let [face_down] = offers(&mut e, 0, branch).try_into().expect("face down");
    assert_eq!(face_down.cast_method, CastMethod::Disguise as i32);
    assert_eq!(face_down.cost, "{3}");
    assert_eq!(land_faces(&mut e, 0, branch), [0]);
    e.apply_scenario_command(0, &cast(&e, branch, CastMethod::Disguise, false, vec![]))
        .expect("cast face down");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&branch].face_down);
    assert_eq!(e.effective_power(branch), Some(2));

    e.apply_scenario_command(0, &cast(&e, thresher, CastMethod::Normal, true, vec![]))
        .expect("cast prototyped");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(zone(&e, thresher), Zone::Battlefield);

    e.apply_scenario_command(0, &play_land_face(&e, ambush, 1))
        .expect("play the land face");
    assert_eq!(zone(&e, ambush), Zone::Battlefield);
    assert!(e.state.objects[&ambush].tapped);
}

/// "You may play lands from your graveyard" covers a land back face, and no spell.
#[test]
fn crucible_plays_a_land_back_face_but_casts_nothing() {
    let mut e = engine(400_004);
    inject_permanent_on_battlefield(&mut e, 0, "crucible_of_worlds");
    inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    let ambush = inject_graveyard_card(&mut e, 0, "khalni_ambush_khalni_territory");
    mana(&mut e, 0);
    assert!(offers(&mut e, 0, ambush).is_empty());
    let spell = cast(&e, ambush, CastMethod::Normal, false, target_object(bears));
    rejected(&mut e, 0, &spell);
    let front = play_land_face(&e, ambush, 0);
    rejected(&mut e, 0, &front);
    assert_eq!(land_faces(&mut e, 0, ambush), [1]);
    e.apply_scenario_command(0, &play_land_face(&e, ambush, 1))
        .expect("play the land face");
    assert_eq!(zone(&e, ambush), Zone::Battlefield);
}
