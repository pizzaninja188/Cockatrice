//! Actual-card scenarios for the queue-v190 three-family batch.
//!
//! * `q190-01-graveyard-bottom-cycle`: Junktroller, Reito Lantern, Reito Sentinel.
//! * `q190-02-artifact-self-sacrifice`: Elixir of Vitality, Potion of Healing, Springjaw Trap,
//!   Sarcomite Myr.
//! * `q190-03-self-keyword-grant-creatures`: Mantis Engine, Wall of Tanglecord, Searchlight
//!   Geist, Obscura Initiate.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{Color, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{ChooseTriggerTarget, RuledCommand, TargetRef, TargetRefKind};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[]), deck_with("forest", &[])]);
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

fn underfunded(mut m: ManaGift) -> ManaGift {
    if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else if m.g > 0 {
        m.g -= 1;
    } else {
        m.c -= 1;
    }
    m
}

fn graveyard_target(oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: oid,
        kind: TargetRefKind::Graveyard as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn choose_trigger_target(targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

fn cast_card_to_battlefield(e: &mut GameEngine, card: &str, payment: ManaGift) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Battlefield,
        "{card}: resolved onto the battlefield"
    );
    card_oid
}

fn cast_to_parked_etb(e: &mut GameEngine, card: &str, payment: ManaGift) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    pass_both_players(e);
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Battlefield,
        "{card}: resolved onto the battlefield"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "{card}: entry trigger parked"
    );
    card_oid
}

fn seat_on_top(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let object_ids: Vec<u32> = card_ids
        .iter()
        .map(|card_id| inject_library_card(e, player, card_id))
        .collect();
    e.state.players[player]
        .library
        .retain(|object_id| !object_ids.contains(object_id));
    for object_id in object_ids.iter().rev() {
        e.state.players[player].library.push_front(*object_id);
    }
    object_ids
}

// ============================================================================
// Family 01: graveyard card to the bottom of its owner's library
// ============================================================================

#[test]
fn q190_canary_bottom_simplest_reito_lantern() {
    // Exact printed cast as a colorless {2} Artifact with no creature body.
    let mut e = engine(190_010_001);
    let lantern = cast_card_to_battlefield(&mut e, "reito_lantern", mana(0, 0, 0, 0, 0, 2));
    let characteristics = e.characteristics(lantern).expect("lantern characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(!characteristics.has_type("Creature"));
    assert!(characteristics.colors.is_empty());
    assert_eq!(
        (e.effective_power(lantern), e.effective_toughness(lantern)),
        (None, None)
    );
    assert!(e
        .characteristics(lantern)
        .expect("lantern")
        .keywords
        .is_empty());

    // {3}: put a target card from any graveyard on the bottom of its owner's library.
    let own = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opposing = inject_graveyard_card(&mut e, 1, "storm_crow");
    let opp_library_before = e.state.players[1].library.len();
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 3));
    apply_ability(&mut e, 0, lantern, 0, graveyard_target(opposing))
        .expect("activate Reito Lantern on the opponent's graveyard card");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{3}} cost");
    assert!(!e.state.objects[&lantern].tapped, "no tap cost");
    assert_eq!(e.state.stack.len(), 1);
    assert_eq!(
        e.state.objects[&opposing].zone,
        Zone::Graveyard,
        "the target moves only on resolution"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&opposing].zone, Zone::Library);
    assert_eq!(
        e.state.players[1].library.back().copied(),
        Some(opposing),
        "the opponent's card goes to its owner's library bottom"
    );
    assert_eq!(
        e.state.players[1].library.len(),
        opp_library_before + 1,
        "exactly one card entered the library"
    );
    assert_eq!(e.state.objects[&own].zone, Zone::Graveyard);

    // The same ability moves the controller's own graveyard card to their own bottom.
    let own_library_before = e.state.players[0].library.len();
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 3));
    apply_ability(&mut e, 0, lantern, 0, graveyard_target(own))
        .expect("activate Reito Lantern on the controller's graveyard card");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own].zone, Zone::Library);
    assert_eq!(e.state.players[0].library.back().copied(), Some(own));
    assert_eq!(e.state.players[0].library.len(), own_library_before + 1);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q190_canary_bottom_hardest_reito_sentinel() {
    // Cast for the exact {3}: a colorless 3/3 Artifact Creature — Construct with Defender.
    let mut e = engine(190_011_001);
    let top = seat_on_top(
        &mut e,
        1,
        &["storm_crow", "grizzly_bears", "hill_giant", "forest"],
    );
    let hand0 = e.state.players[0].hand.len();
    let hand1 = e.state.players[1].hand.len();
    let lib0 = e.state.players[0].library.len();
    let lib1 = e.state.players[1].library.len();
    let grave0 = e.state.players[0].graveyard.len();
    let grave1 = e.state.players[1].graveyard.len();
    let sentinel = cast_to_parked_etb(&mut e, "reito_sentinel", mana(0, 0, 0, 0, 0, 3));
    assert_eq!(
        (e.effective_power(sentinel), e.effective_toughness(sentinel)),
        (Some(3), Some(3)),
        "printed 3/3 body"
    );
    assert!(e.effective_has_keyword(sentinel, Keyword::Defender));
    let characteristics = e
        .characteristics(sentinel)
        .expect("sentinel characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(characteristics.has_type("Creature"));
    assert!(characteristics.has_type("Construct"));
    assert!(characteristics.colors.is_empty());

    // The entry trigger targets a player and mills three cards on resolution.
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(target_player(99)))
            .is_err(),
        "a nonexistent player is not a legal mill target"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(target_player(1)))
        .expect("target the opponent");
    resolve_entire_stack_two_player(&mut e);
    for object in &top[..3] {
        assert_eq!(
            e.state.objects[object].zone,
            Zone::Graveyard,
            "the top three cards of the chosen player's library are milled"
        );
        assert!(e.state.players[1].graveyard.contains(object));
    }
    assert_eq!(
        e.state.players[1].library.front().copied(),
        Some(top[3]),
        "the fourth card remains on top"
    );
    assert_eq!(e.state.objects[&top[3]].zone, Zone::Library);
    assert_eq!(e.state.players[1].library.len(), lib1 - 3);
    assert_eq!(e.state.players[1].graveyard.len(), grave1 + 3);
    assert_eq!(e.state.players[0].library.len(), lib0);
    assert_eq!(e.state.players[0].graveyard.len(), grave0);
    assert_eq!(e.state.players[0].hand.len(), hand0);
    assert_eq!(e.state.players[1].hand.len(), hand1);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert_eq!(e.state.objects[&sentinel].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());

    // {3}: put one of the milled cards on the bottom of the opponent's library.
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 3));
    apply_ability(&mut e, 0, sentinel, 0, graveyard_target(top[0]))
        .expect("activate Reito Sentinel on a graveyard card");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{3}} cost");
    assert!(!e.state.objects[&sentinel].tapped, "no tap cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Library);
    assert_eq!(e.state.players[1].library.back().copied(), Some(top[0]));
    assert_eq!(e.state.players[1].library.len(), lib1 - 2);
    assert_eq!(e.state.players[1].graveyard.len(), grave1 + 2);
}

#[test]
fn q190_bottom_cycle_junktroller_taps_and_any_graveyard_card_moves() {
    let mut e = engine(190_012_001);
    let junktroller = cast_card_to_battlefield(&mut e, "junktroller", mana(0, 0, 0, 0, 0, 4));
    e.state
        .objects
        .get_mut(&junktroller)
        .unwrap()
        .summoning_sick = false;
    assert_eq!(
        (
            e.effective_power(junktroller),
            e.effective_toughness(junktroller)
        ),
        (Some(0), Some(6))
    );
    assert!(e.effective_has_keyword(junktroller, Keyword::Defender));
    let characteristics = e
        .characteristics(junktroller)
        .expect("Junktroller characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(characteristics.has_type("Creature"));
    assert!(characteristics.has_type("Golem"));
    assert!(characteristics.colors.is_empty());

    let opposing = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    let own = inject_graveyard_card(&mut e, 0, "storm_crow");
    let opp_library_before = e.state.players[1].library.len();
    apply_ability(&mut e, 0, junktroller, 0, graveyard_target(opposing))
        .expect("activate Junktroller");
    assert!(
        e.state.objects[&junktroller].tapped,
        "the {{T}} cost is paid at activation"
    );
    assert_eq!(
        e.state.stack.len(),
        1,
        "the tap cost does not resolve the effect immediately"
    );
    // A second activation while tapped is rejected atomically.
    let command_before = e.state.command_index;
    assert!(
        apply_ability(&mut e, 0, junktroller, 0, graveyard_target(own)).is_err(),
        "a tapped Junktroller cannot pay the tap cost again"
    );
    assert_eq!(e.state.command_index, command_before);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&opposing].zone, Zone::Library);
    assert_eq!(e.state.players[1].library.back().copied(), Some(opposing));
    assert_eq!(e.state.players[1].library.len(), opp_library_before + 1);
    assert_eq!(e.state.objects[&own].zone, Zone::Graveyard);

    // Untapping permits a later activation on the controller's own graveyard card.
    e.state.objects.get_mut(&junktroller).unwrap().tapped = false;
    let own_library_before = e.state.players[0].library.len();
    apply_ability(&mut e, 0, junktroller, 0, graveyard_target(own))
        .expect("activate Junktroller after untapping");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own].zone, Zone::Library);
    assert_eq!(e.state.players[0].library.back().copied(), Some(own));
    assert_eq!(e.state.players[0].library.len(), own_library_before + 1);
    assert!(e.state.stack.is_empty());
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
}

#[test]
fn q190_bottom_cycle_rejects_illegal_targets_and_fizzles_a_stale_target() {
    // Missing and non-graveyard targets are rejected without paying costs; neither source pays
    // its tap or mana on rejection.
    let mut e = engine(190_013_001);
    let lantern = inject_permanent_on_battlefield(&mut e, 0, "reito_lantern");
    let junktroller = inject_permanent_on_battlefield(&mut e, 0, "junktroller");
    let opposing = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    let battlefield_card = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 3));
    for targets in [
        vec![],
        vec![TargetRef {
            object_id: battlefield_card,
            kind: TargetRefKind::Permanent as i32,
            group_index: 0,
            ..Default::default()
        }],
    ] {
        assert!(
            apply_ability(&mut e, 0, lantern, 0, targets).is_err(),
            "Reito Lantern rejects a missing target or a battlefield permanent"
        );
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 3));
        assert_eq!(e.state.objects[&opposing].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&lantern].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
    }
    for targets in [
        vec![],
        vec![TargetRef {
            object_id: battlefield_card,
            kind: TargetRefKind::Permanent as i32,
            group_index: 0,
            ..Default::default()
        }],
    ] {
        assert!(
            apply_ability(&mut e, 0, junktroller, 0, targets).is_err(),
            "Junktroller rejects a missing target or a battlefield permanent"
        );
        assert!(
            !e.state.objects[&junktroller].tapped,
            "the tap cost is not paid on an illegal target"
        );
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 3));
        assert_eq!(e.state.objects[&opposing].zone, Zone::Graveyard);
        assert!(e.state.stack.is_empty());
    }

    // Another player holding priority with ample mana cannot activate the controller's
    // artifacts; the attempted costs and target are completely preserved.
    let mut foreign = engine(190_013_010);
    let lantern = inject_permanent_on_battlefield(&mut foreign, 0, "reito_lantern");
    let sentinel = inject_permanent_on_battlefield(&mut foreign, 0, "reito_sentinel");
    let opposing = inject_graveyard_card(&mut foreign, 1, "grizzly_bears");
    give_mana(&mut foreign, 1, mana(0, 0, 0, 0, 0, 6));
    foreign
        .apply_scenario_command(0, &pass())
        .expect("P0 passes priority");
    assert_eq!(foreign.state.priority_player_id(), 1);
    for (source, ability) in [(lantern, 0_u32), (sentinel, 0_u32)] {
        assert!(
            apply_ability(&mut foreign, 1, source, ability, graveyard_target(opposing)).is_err(),
            "only the controller may activate the graveyard-bottom ability"
        );
        assert_eq!(pool(&foreign, 1), (0, 0, 0, 0, 0, 6));
        assert_eq!(foreign.state.objects[&opposing].zone, Zone::Graveyard);
        assert_eq!(foreign.state.objects[&source].zone, Zone::Battlefield);
        assert!(!foreign.state.objects[&source].tapped);
        assert!(foreign.state.stack.is_empty());
    }

    // Underfunded {3} activations of Reito Lantern and Reito Sentinel are rejected atomically.
    let mut under = engine(190_013_011);
    let lantern = inject_permanent_on_battlefield(&mut under, 0, "reito_lantern");
    let sentinel = inject_permanent_on_battlefield(&mut under, 0, "reito_sentinel");
    let target = inject_graveyard_card(&mut under, 1, "grizzly_bears");
    give_mana(&mut under, 0, mana(0, 0, 0, 0, 0, 2));
    for (source, ability) in [(lantern, 0_u32), (sentinel, 0_u32)] {
        assert!(
            apply_ability(&mut under, 0, source, ability, graveyard_target(target)).is_err(),
            "two mana cannot pay the printed {{3}} activation"
        );
        assert_eq!(pool(&under, 0), (0, 0, 0, 0, 0, 2));
        assert_eq!(under.state.objects[&target].zone, Zone::Graveyard);
        assert_eq!(under.state.objects[&source].zone, Zone::Battlefield);
        assert!(!under.state.objects[&source].tapped);
        assert!(under.state.stack.is_empty());
    }

    // Two activations targeting the same card: the top activation resolves first and moves the
    // card once; the other activation fizzles on its now-stale graveyard target.
    let library_before = e.state.players[1].library.len();
    let bottom_before = e.state.players[1].library.back().copied();
    apply_ability(&mut e, 0, lantern, 0, graveyard_target(opposing))
        .expect("first activation on the shared graveyard card");
    apply_ability(&mut e, 0, junktroller, 0, graveyard_target(opposing))
        .expect("second activation on the same graveyard card");
    assert_eq!(e.state.stack.len(), 2);
    assert!(e.state.objects[&junktroller].tapped);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&opposing].zone, Zone::Library);
    assert_eq!(e.state.players[1].library.back().copied(), Some(opposing));
    assert_eq!(
        e.state.players[1].library.len(),
        library_before + 1,
        "the shared card moved exactly once"
    );
    assert_ne!(
        e.state.players[1].library.back().copied(),
        bottom_before,
        "the moved card is the new bottom"
    );
    assert!(e.state.stack.is_empty());
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));

    // Reito Sentinel's mill handles a short library by milling all available cards.
    let mut e = engine(190_013_002);
    e.state.players[1].library.clear();
    let top = seat_on_top(&mut e, 1, &["storm_crow", "grizzly_bears"]);
    let sentinel = cast_to_parked_etb(&mut e, "reito_sentinel", mana(0, 0, 0, 0, 0, 3));
    e.apply_scenario_command(0, &choose_trigger_target(target_player(1)))
        .expect("target the opponent");
    resolve_entire_stack_two_player(&mut e);
    for object in &top {
        assert_eq!(e.state.objects[object].zone, Zone::Graveyard);
        assert!(e.state.players[1].graveyard.contains(object));
    }
    assert!(e.state.players[1].library.is_empty());
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert_eq!(e.state.objects[&sentinel].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
}

// ============================================================================
// Family 02: artifact self-sacrifice activations
// ============================================================================

#[test]
fn q190_canary_sacrifice_simplest_elixir_of_vitality() {
    // Cast for the exact {4}: an enters-tapped colorless Artifact with no body.
    let mut e = engine(190_020_001);
    let elixir = cast_card_to_battlefield(&mut e, "elixir_of_vitality", mana(0, 0, 0, 0, 0, 4));
    assert!(e.state.objects[&elixir].tapped, "enters tapped");
    let characteristics = e.characteristics(elixir).expect("elixir characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(!characteristics.has_type("Creature"));
    assert!(characteristics.colors.is_empty());
    assert_eq!(
        (e.effective_power(elixir), e.effective_toughness(elixir)),
        (None, None)
    );

    // While tapped, the {T}, sacrifice {4}-life activation is rejected atomically.
    let command_before = e.state.command_index;
    assert!(
        apply_ability(&mut e, 0, elixir, 0, vec![]).is_err(),
        "a tapped Elixir cannot pay the tap cost"
    );
    assert_eq!(e.state.command_index, command_before);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert_eq!(e.state.objects[&elixir].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());

    // {T}, Sacrifice: gain 4 life.
    e.state.objects.get_mut(&elixir).unwrap().tapped = false;
    apply_ability(&mut e, 0, elixir, 0, vec![]).expect("activate for 4 life");
    assert_eq!(
        e.state.objects[&elixir].zone,
        Zone::Graveyard,
        "the source is sacrificed as the activation cost"
    );
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (24, 20));
    assert!(e.state.stack.is_empty());

    // {8}, {T}, Sacrifice: gain 8 life, with the exact printed {8} mana cost.
    let mut e = engine(190_020_002);
    let elixir = inject_permanent_on_battlefield(&mut e, 0, "elixir_of_vitality");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 8));
    apply_ability(&mut e, 0, elixir, 1, vec![]).expect("activate for 8 life");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{8}} cost");
    assert_eq!(e.state.objects[&elixir].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (28, 20));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q190_canary_sacrifice_hardest_sarcomite_myr() {
    // Exact cast for {2}{U}: a blue 2/1 artifact creature (pinned 2007-05-01 ruling).
    let mut e = engine(190_021_001);
    let myr = cast_card_to_battlefield(&mut e, "sarcomite_myr", mana(0, 1, 0, 0, 0, 2));
    assert_eq!(
        (e.effective_power(myr), e.effective_toughness(myr)),
        (Some(2), Some(1))
    );
    let characteristics = e.characteristics(myr).expect("myr characteristics");
    assert_eq!(characteristics.colors, vec![Color::Blue]);
    assert!(characteristics.has_type("Artifact"));
    assert!(characteristics.has_type("Creature"));
    assert!(characteristics.has_type("Phyrexian"));
    assert!(characteristics.has_type("Myr"));
    assert!(!e.effective_has_keyword(myr, Keyword::Flying));

    // {2}: gains flying until end of turn, without tapping and only on itself.
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    apply_ability(&mut e, 0, myr, 0, vec![]).expect("activate flying");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}} cost");
    assert!(!e.state.objects[&myr].tapped, "no tap cost");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(myr, Keyword::Flying));
    assert!(!e.effective_has_keyword(other, Keyword::Flying));
    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(myr, Keyword::Flying),
        "the flying grant expires during cleanup"
    );

    // {2}, Sacrifice: draw one card, with the source sacrificed as a cost.
    let mut e = engine(190_021_002);
    let myr = inject_permanent_on_battlefield(&mut e, 0, "sarcomite_myr");
    let top = seat_on_top(&mut e, 0, &["forest"]);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    apply_ability(&mut e, 0, myr, 1, vec![]).expect("sacrifice to draw");
    assert_eq!(
        e.state.objects[&myr].zone,
        Zone::Graveyard,
        "the source is sacrificed as the activation cost"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&top[0]));
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q190_artifact_sacrifice_potion_and_springjaw_effects() {
    // Potion of Healing: {1}{W} artifact, entry draw and {W}, {T}, sacrifice for 3 life.
    let mut e = engine(190_022_001);
    let top = seat_on_top(&mut e, 0, &["forest"]);
    let hand_before_cast = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let potion = cast_card_to_battlefield(&mut e, "potion_of_healing", mana(1, 0, 0, 0, 0, 1));
    assert_eq!(
        e.state.objects[&top[0]].zone,
        Zone::Hand,
        "the entry trigger draws the top card"
    );
    assert_eq!(e.state.players[0].hand.len(), hand_before_cast + 1);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    let characteristics = e.characteristics(potion).expect("potion characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(!characteristics.has_type("Creature"));
    assert_eq!(characteristics.colors, vec![Color::White]);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    apply_ability(&mut e, 0, potion, 0, vec![]).expect("sacrifice for 3 life");
    assert_eq!(e.state.objects[&potion].zone, Zone::Graveyard);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{W}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (23, 20));
    assert!(e.state.stack.is_empty());

    // Springjaw Trap: Flash permits casting during the opponent's main phase.
    let mut e = engine(190_022_002);
    end_active_turn(&mut e, 0);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), 1);
    e.apply_scenario_command(1, &pass()).expect("active pass");
    assert_eq!(e.state.priority_player_id(), 0);
    let trap = inject_card_into_hand(&mut e, 0, "springjaw_trap");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "springjaw_trap");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{1}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&trap].zone, Zone::Battlefield);
    assert!(e.effective_has_keyword(trap, Keyword::Flash));
    let characteristics = e.characteristics(trap).expect("trap characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(!characteristics.has_type("Creature"));
    assert!(characteristics.colors.is_empty());

    // The opponent is active after the spell resolves; pass priority back to the trap's
    // controller, who may activate it at instant timing.
    e.apply_scenario_command(1, &pass())
        .expect("opponent passes priority");
    assert_eq!(e.state.priority_player_id(), 0);

    // {4}, {T}, Sacrifice: 3 damage to the opponent.
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 4));
    apply_ability(&mut e, 0, trap, 0, target_player(1)).expect("aim at the opponent");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{4}} cost");
    assert_eq!(e.state.objects[&trap].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 17));
    assert!(e.state.stack.is_empty());

    // The same ability deals 3 damage to a target creature.
    let mut e = engine(190_022_003);
    let trap = inject_permanent_on_battlefield(&mut e, 0, "springjaw_trap");
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 4));
    apply_ability(&mut e, 0, trap, 0, target_object(victim)).expect("aim at a creature");
    assert_eq!(e.state.objects[&trap].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&victim].zone,
        Zone::Graveyard,
        "3 damage destroys the 2/2 creature"
    );
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
}

#[test]
fn q190_artifact_sacrifice_cards_reject_wrong_costs_and_illegal_targets() {
    // Elixir of Vitality: {8} activation with only seven mana is rejected atomically.
    let mut e = engine(190_023_001);
    let elixir = inject_permanent_on_battlefield(&mut e, 0, "elixir_of_vitality");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 7));
    let before = pool(&e, 0);
    assert!(apply_ability(&mut e, 0, elixir, 1, vec![]).is_err());
    assert_eq!(pool(&e, 0), before);
    assert_eq!(e.state.objects[&elixir].zone, Zone::Battlefield);
    assert!(!e.state.objects[&elixir].tapped);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert!(e.state.stack.is_empty());

    // Potion of Healing: colorless mana cannot pay the printed {W} activation.
    let mut e = engine(190_023_002);
    let potion = inject_permanent_on_battlefield(&mut e, 0, "potion_of_healing");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    assert!(apply_ability(&mut e, 0, potion, 0, vec![]).is_err());
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 1));
    assert_eq!(e.state.objects[&potion].zone, Zone::Battlefield);
    assert!(!e.state.objects[&potion].tapped);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert!(e.state.stack.is_empty());

    // Springjaw Trap: underfunded, missing and non-any-target choices are rejected atomically
    // while preserving both players' zones and life totals.
    let mut e = engine(190_023_003);
    let trap = inject_permanent_on_battlefield(&mut e, 0, "springjaw_trap");
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let hand_before = (e.state.players[0].hand.len(), e.state.players[1].hand.len());
    let library_before = (
        e.state.players[0].library.len(),
        e.state.players[1].library.len(),
    );
    let graveyard_before = (
        e.state.players[0].graveyard.len(),
        e.state.players[1].graveyard.len(),
    );
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 3));
    assert!(
        apply_ability(&mut e, 0, trap, 0, target_player(1)).is_err(),
        "three mana cannot pay {{4}}"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 3));
    assert_eq!(e.state.objects[&trap].zone, Zone::Battlefield);
    assert!(!e.state.objects[&trap].tapped);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert_eq!(
        (e.state.players[0].hand.len(), e.state.players[1].hand.len()),
        hand_before
    );
    assert_eq!(
        (
            e.state.players[0].library.len(),
            e.state.players[1].library.len()
        ),
        library_before
    );
    assert_eq!(
        (
            e.state.players[0].graveyard.len(),
            e.state.players[1].graveyard.len()
        ),
        graveyard_before
    );
    assert!(e.state.stack.is_empty());
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    for targets in [vec![], target_object(artifact)] {
        assert!(
            apply_ability(&mut e, 0, trap, 0, targets).is_err(),
            "a missing target or noncreature artifact is not any target"
        );
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 4));
        assert_eq!(e.state.objects[&trap].zone, Zone::Battlefield);
        assert!(!e.state.objects[&trap].tapped);
        assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
        assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
        assert_eq!(
            (e.state.players[0].hand.len(), e.state.players[1].hand.len()),
            hand_before
        );
        assert_eq!(
            (
                e.state.players[0].library.len(),
                e.state.players[1].library.len()
            ),
            library_before
        );
        assert_eq!(
            (
                e.state.players[0].graveyard.len(),
                e.state.players[1].graveyard.len()
            ),
            graveyard_before
        );
        assert!(e.state.stack.is_empty());
    }

    // Sarcomite Myr: underfunded {2} abilities fail without tapping, sacrificing or drawing.
    let mut e = engine(190_023_004);
    let myr = inject_permanent_on_battlefield(&mut e, 0, "sarcomite_myr");
    let hand_before_cast = (e.state.players[0].hand.len(), e.state.players[1].hand.len());
    let library_before_cast = (
        e.state.players[0].library.len(),
        e.state.players[1].library.len(),
    );
    let graveyard_before_cast = (
        e.state.players[0].graveyard.len(),
        e.state.players[1].graveyard.len(),
    );
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    for ability in 0..2 {
        assert!(apply_ability(&mut e, 0, myr, ability, vec![]).is_err());
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 1));
        assert_eq!(e.state.objects[&myr].zone, Zone::Battlefield);
        assert!(!e.state.objects[&myr].tapped);
        assert!(!e.effective_has_keyword(myr, Keyword::Flying));
        assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
        assert_eq!(
            (e.state.players[0].hand.len(), e.state.players[1].hand.len()),
            hand_before_cast
        );
        assert_eq!(
            (
                e.state.players[0].library.len(),
                e.state.players[1].library.len()
            ),
            library_before_cast
        );
        assert_eq!(
            (
                e.state.players[0].graveyard.len(),
                e.state.players[1].graveyard.len()
            ),
            graveyard_before_cast
        );
        assert!(e.state.stack.is_empty());
    }

    // A noncontroller holding priority with enough mana cannot activate any family-02 card,
    // and every rejected attempt leaves pools, zones, life totals and the stack untouched.
    let mut e = engine(190_023_010);
    let elixir = inject_permanent_on_battlefield(&mut e, 0, "elixir_of_vitality");
    let potion = inject_permanent_on_battlefield(&mut e, 0, "potion_of_healing");
    let trap = inject_permanent_on_battlefield(&mut e, 0, "springjaw_trap");
    let myr = inject_permanent_on_battlefield(&mut e, 0, "sarcomite_myr");
    let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let hand_before = (e.state.players[0].hand.len(), e.state.players[1].hand.len());
    let library_before = (
        e.state.players[0].library.len(),
        e.state.players[1].library.len(),
    );
    let graveyard_before = (
        e.state.players[0].graveyard.len(),
        e.state.players[1].graveyard.len(),
    );
    give_mana(&mut e, 1, mana(1, 0, 0, 0, 0, 8));
    e.apply_scenario_command(0, &pass())
        .expect("P0 passes priority");
    assert_eq!(e.state.priority_player_id(), 1);
    let foreign_pool = pool(&e, 1);
    let attempts = [
        (elixir, 0_u32, vec![]),
        (elixir, 1_u32, vec![]),
        (potion, 0_u32, vec![]),
        (trap, 0_u32, target_player(0)),
        (myr, 0_u32, vec![]),
        (myr, 1_u32, vec![]),
    ];
    for (source, ability, targets) in attempts {
        assert!(
            apply_ability(&mut e, 1, source, ability, targets).is_err(),
            "only the controller may activate the artifact"
        );
        assert_eq!(pool(&e, 1), foreign_pool);
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert!(!e.state.objects[&source].tapped);
        assert!(!e.effective_has_keyword(myr, Keyword::Flying));
        assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
        assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
        assert_eq!(
            (e.state.players[0].hand.len(), e.state.players[1].hand.len()),
            hand_before
        );
        assert_eq!(
            (
                e.state.players[0].library.len(),
                e.state.players[1].library.len()
            ),
            library_before
        );
        assert_eq!(
            (
                e.state.players[0].graveyard.len(),
                e.state.players[1].graveyard.len()
            ),
            graveyard_before
        );
        assert!(e.state.stack.is_empty());
    }
}

// ============================================================================
// Family 03: self keyword grants until end of turn
// ============================================================================

#[test]
fn q190_canary_grant_simplest_wall_of_tanglecord() {
    // Cast for the exact {2}: colorless 0/6 Artifact Creature — Wall with Defender.
    let mut e = engine(190_030_001);
    let wall = cast_card_to_battlefield(&mut e, "wall_of_tanglecord", mana(0, 0, 0, 0, 0, 2));
    assert_eq!(
        (e.effective_power(wall), e.effective_toughness(wall)),
        (Some(0), Some(6))
    );
    assert!(e.effective_has_keyword(wall, Keyword::Defender));
    assert!(!e.effective_has_keyword(wall, Keyword::Reach));
    let characteristics = e.characteristics(wall).expect("wall characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(characteristics.has_type("Creature"));
    assert!(characteristics.has_type("Wall"));
    assert!(characteristics.colors.is_empty());

    // {G}: this creature gains reach until end of turn, only on itself.
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 0));
    apply_ability(&mut e, 0, wall, 0, vec![]).expect("activate reach");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{G}} cost");
    assert!(!e.state.objects[&wall].tapped, "no tap cost");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(wall, Keyword::Reach));
    assert!(!e.effective_has_keyword(other, Keyword::Reach));
    assert!(e.effective_has_keyword(wall, Keyword::Defender));
    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(wall, Keyword::Reach),
        "the reach grant expires during cleanup"
    );
    assert!(e.effective_has_keyword(wall, Keyword::Defender));

    // White mana cannot pay {G}; rejection leaves the source untapped and preserves the pool.
    let mut e = engine(190_030_002);
    let wall = inject_creature_on_battlefield(&mut e, 0, "wall_of_tanglecord");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    assert!(apply_ability(&mut e, 0, wall, 0, vec![]).is_err());
    assert_eq!(pool(&e, 0), (1, 0, 0, 0, 0, 0));
    assert!(!e.effective_has_keyword(wall, Keyword::Reach));
    assert!(!e.state.objects[&wall].tapped);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q190_canary_grant_hardest_obscura_initiate() {
    // Exact cast for {2}{U}: a blue 2/2 Bird Citizen with printed Flying.
    let mut e = engine(190_031_001);
    let initiate = cast_card_to_battlefield(&mut e, "obscura_initiate", mana(0, 1, 0, 0, 0, 2));
    assert_eq!(
        (e.effective_power(initiate), e.effective_toughness(initiate)),
        (Some(2), Some(2))
    );
    assert!(e.effective_has_keyword(initiate, Keyword::Flying));
    assert!(!e.effective_has_keyword(initiate, Keyword::Lifelink));
    let characteristics = e
        .characteristics(initiate)
        .expect("initiate characteristics");
    assert_eq!(characteristics.colors, vec![Color::Blue]);
    assert!(characteristics.has_type("Creature"));
    assert!(characteristics.has_type("Bird"));
    assert!(characteristics.has_type("Citizen"));

    // {1}{W/B}: hybrid can be paid with white plus generic, granting lifelink only to itself.
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 1));
    apply_ability(&mut e, 0, initiate, 0, vec![]).expect("pay hybrid with white");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{1}}{{W/B}} cost");
    assert!(!e.state.objects[&initiate].tapped, "no tap cost");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(initiate, Keyword::Lifelink));
    assert!(!e.effective_has_keyword(other, Keyword::Lifelink));
    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(initiate, Keyword::Lifelink),
        "the lifelink grant expires during cleanup"
    );

    // The other half of the hybrid symbol (black) also pays the printed cost.
    let mut e = engine(190_031_002);
    let initiate = inject_creature_on_battlefield(&mut e, 0, "obscura_initiate");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 1));
    apply_ability(&mut e, 0, initiate, 0, vec![]).expect("pay hybrid with black");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{1}}{{W/B}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(initiate, Keyword::Lifelink));

    // Two colorless mana cannot pay the hybrid symbol; blue plus generic also fails.
    for (index, payment) in [mana(0, 0, 0, 0, 0, 2), mana(0, 1, 0, 0, 0, 1)]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(190_031_003 + index as u64);
        let initiate = inject_creature_on_battlefield(&mut e, 0, "obscura_initiate");
        give_mana(&mut e, 0, payment);
        let before = pool(&e, 0);
        assert!(apply_ability(&mut e, 0, initiate, 0, vec![]).is_err());
        assert_eq!(pool(&e, 0), before);
        assert!(!e.effective_has_keyword(initiate, Keyword::Lifelink));
        assert!(!e.state.objects[&initiate].tapped);
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q190_self_keyword_grant_mantis_engine_and_searchlight_geist() {
    // Mantis Engine: {5} colorless 3/3 Artifact Creature — Insect with two {2} grants.
    let mut e = engine(190_032_001);
    let engine_card = cast_card_to_battlefield(&mut e, "mantis_engine", mana(0, 0, 0, 0, 0, 5));
    assert_eq!(
        (
            e.effective_power(engine_card),
            e.effective_toughness(engine_card)
        ),
        (Some(3), Some(3))
    );
    let characteristics = e
        .characteristics(engine_card)
        .expect("mantis characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(characteristics.has_type("Creature"));
    assert!(characteristics.has_type("Insect"));
    assert!(characteristics.colors.is_empty());
    assert!(!e.effective_has_keyword(engine_card, Keyword::Flying));
    assert!(!e.effective_has_keyword(engine_card, Keyword::FirstStrike));

    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    apply_ability(&mut e, 0, engine_card, 0, vec![]).expect("grant flying");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}} cost");
    assert!(!e.state.objects[&engine_card].tapped, "no tap cost");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(engine_card, Keyword::Flying));
    assert!(!e.effective_has_keyword(engine_card, Keyword::FirstStrike));
    assert!(!e.effective_has_keyword(other, Keyword::Flying));

    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    apply_ability(&mut e, 0, engine_card, 1, vec![]).expect("grant first strike");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(engine_card, Keyword::FirstStrike));
    assert!(!e.effective_has_keyword(other, Keyword::FirstStrike));
    end_active_turn(&mut e, 0);
    assert!(!e.effective_has_keyword(engine_card, Keyword::Flying));
    assert!(!e.effective_has_keyword(engine_card, Keyword::FirstStrike));

    // Searchlight Geist: {2}{B} black 2/1 Spirit with Flying and {3}{B} deathtouch grant.
    let mut e = engine(190_032_002);
    let geist = cast_card_to_battlefield(&mut e, "searchlight_geist", mana(0, 0, 1, 0, 0, 2));
    assert_eq!(
        (e.effective_power(geist), e.effective_toughness(geist)),
        (Some(2), Some(1))
    );
    assert!(e.effective_has_keyword(geist, Keyword::Flying));
    assert!(!e.effective_has_keyword(geist, Keyword::Deathtouch));
    let characteristics = e.characteristics(geist).expect("geist characteristics");
    assert_eq!(characteristics.colors, vec![Color::Black]);
    assert!(characteristics.has_type("Creature"));
    assert!(characteristics.has_type("Spirit"));
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 3));
    apply_ability(&mut e, 0, geist, 0, vec![]).expect("grant deathtouch");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{3}}{{B}} cost");
    assert!(!e.state.objects[&geist].tapped, "no tap cost");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(geist, Keyword::Deathtouch));
    assert!(!e.effective_has_keyword(other, Keyword::Deathtouch));
    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(geist, Keyword::Deathtouch),
        "the deathtouch grant expires during cleanup"
    );
    assert!(e.effective_has_keyword(geist, Keyword::Flying));
}

#[test]
fn q190_self_keyword_grant_cards_reject_wrong_costs_and_foreign_control() {
    // Each activated grant rejects an unpayable cost without changing keywords or mana.
    let cases = [
        ("mantis_engine", 0, mana(0, 0, 0, 0, 0, 1), Keyword::Flying),
        (
            "mantis_engine",
            1,
            mana(0, 0, 0, 0, 0, 1),
            Keyword::FirstStrike,
        ),
        (
            "wall_of_tanglecord",
            0,
            mana(0, 0, 0, 0, 0, 1),
            Keyword::Reach,
        ),
        (
            "searchlight_geist",
            0,
            mana(0, 0, 0, 0, 0, 3),
            Keyword::Deathtouch,
        ),
        (
            "obscura_initiate",
            0,
            mana(0, 0, 0, 0, 0, 2),
            Keyword::Lifelink,
        ),
        (
            "obscura_initiate",
            0,
            mana(0, 1, 0, 0, 0, 1),
            Keyword::Lifelink,
        ),
    ];
    for (index, (card, ability, payment, keyword)) in cases.into_iter().enumerate() {
        let mut e = engine(190_033_000 + index as u64);
        let source = inject_creature_on_battlefield(&mut e, 0, card);
        give_mana(&mut e, 0, payment);
        let before = pool(&e, 0);
        assert!(
            apply_ability(&mut e, 0, source, ability, vec![]).is_err(),
            "{card}: ability {ability} rejects an unpayable cost"
        );
        assert_eq!(pool(&e, 0), before, "{card}: mana untouched");
        assert!(
            !e.effective_has_keyword(source, keyword),
            "{card}: no keyword granted"
        );
        assert!(!e.state.objects[&source].tapped, "{card}: no tap cost paid");
        assert!(e.state.stack.is_empty(), "{card}: stack stays empty");
    }

    // The controller-only activation rejects another player even with ample priority and mana.
    let mut e = engine(190_033_020);
    let wall = inject_creature_on_battlefield(&mut e, 0, "wall_of_tanglecord");
    give_mana(&mut e, 1, mana(0, 0, 0, 0, 1, 0));
    e.apply_scenario_command(0, &pass())
        .expect("controller passes priority");
    assert!(apply_ability(&mut e, 1, wall, 0, vec![]).is_err());
    assert_eq!(pool(&e, 1), (0, 0, 0, 0, 1, 0));
    assert!(!e.effective_has_keyword(wall, Keyword::Reach));
    assert!(e.state.stack.is_empty());
}

// ============================================================================
// Shared underfunded-cast rejection across all eleven cards
// ============================================================================

#[test]
fn q190_all_cards_reject_underfunded_casts_atomically() {
    struct CastCase {
        id: &'static str,
        cost: ManaGift,
    }
    let cases = [
        CastCase {
            id: "junktroller",
            cost: mana(0, 0, 0, 0, 0, 4),
        },
        CastCase {
            id: "reito_lantern",
            cost: mana(0, 0, 0, 0, 0, 2),
        },
        CastCase {
            id: "reito_sentinel",
            cost: mana(0, 0, 0, 0, 0, 3),
        },
        CastCase {
            id: "elixir_of_vitality",
            cost: mana(0, 0, 0, 0, 0, 4),
        },
        CastCase {
            id: "potion_of_healing",
            cost: mana(1, 0, 0, 0, 0, 1),
        },
        CastCase {
            id: "springjaw_trap",
            cost: mana(0, 0, 0, 0, 0, 1),
        },
        CastCase {
            id: "sarcomite_myr",
            cost: mana(0, 1, 0, 0, 0, 2),
        },
        CastCase {
            id: "mantis_engine",
            cost: mana(0, 0, 0, 0, 0, 5),
        },
        CastCase {
            id: "wall_of_tanglecord",
            cost: mana(0, 0, 0, 0, 0, 2),
        },
        CastCase {
            id: "searchlight_geist",
            cost: mana(0, 0, 1, 0, 0, 2),
        },
        CastCase {
            id: "obscura_initiate",
            cost: mana(0, 1, 0, 0, 0, 2),
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(190_040_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, underfunded(case.cost));
        let before = pool(&e, 0);
        let hand_before = e.state.players[0].hand.len();
        let lib0 = e.state.players[0].library.len();
        let lib1 = e.state.players[1].library.len();
        let grave0 = e.state.players[0].graveyard.len();
        let grave1 = e.state.players[1].graveyard.len();
        let slot = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{}: underfunded cast rejected",
            case.id
        );
        assert_eq!(pool(&e, 0), before, "{}: no mana spent", case.id);
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Hand,
            "{}: card stays in hand",
            case.id
        );
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{}", case.id);
        assert_eq!(e.state.players[0].library.len(), lib0, "{}", case.id);
        assert_eq!(e.state.players[1].library.len(), lib1, "{}", case.id);
        assert_eq!(e.state.players[0].graveyard.len(), grave0, "{}", case.id);
        assert_eq!(e.state.players[1].graveyard.len(), grave1, "{}", case.id);
        assert_eq!(
            (e.state.players[0].life, e.state.players[1].life),
            (20, 20),
            "{}",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}
