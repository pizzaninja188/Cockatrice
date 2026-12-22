//! Actual-card scenarios for the queue-v200 three-family batch.
//!
//! * `q200-01-flashback-riders`: Strangling Soot, Gnaw to the Bone, Chill of Foreboding,
//!   Volcanic Spray, Howling Gale.
//! * `q200-02-etb-destroy-cohort`: Angel of Despair, Dakmor Lancer, Indrik Stomphowler,
//!   Ravenous Chupacabra.
//! * `q200-03-spell-cost-reduction`: Dragonspeaker Shaman, Stinkdrinker Daredevil,
//!   Kinjalli's Caller, Knight of the Stampede, Starnheim Aspirant.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules consequence,
//! never a value read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    CastMethod, CastSpell, ChooseTriggerTarget, RuledCommand, TargetRef, TargetRefKind,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn pid(e: &GameEngine, player: usize) -> i32 {
    e.state.players[player].id
}

fn engine(seed: u64) -> GameEngine {
    engine_with_decks(
        seed,
        vec![deck_with("island", &[]), deck_with("forest", &[])],
    )
}

fn engine_with_decks(seed: u64, decks: Vec<Vec<String>>) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(decks),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn permanent_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Permanent as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn player_target(player_id: i32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: player_id as u32,
        kind: TargetRefKind::Player as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn choose_trigger_target_refs(targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    choose_trigger_target_refs(permanent_target(object_id))
}

fn decline_trigger_target() -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: true,
            selected_modes: Vec::new(),
            targets: Vec::new(),
        })),
    }
}

fn flashback_cast(e: &GameEngine, object_id: u32, targets: Vec<TargetRef>) -> RuledCommand {
    let generation = e
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0);
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(object_id, generation)),
            targets,
            ..Default::default()
        })),
    }
}

fn cast_from_hand(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player, card_id);
    give_mana(e, pid(e, player), payment);
    let slot = hand_index_for_card(e, player, card_id);
    e.apply_scenario_command(pid(e, player), &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    card
}

fn cast_etb_creature(e: &mut GameEngine, card_id: &str, payment: ManaGift) -> u32 {
    let card = cast_from_hand(e, 0, card_id, payment, vec![]);
    assert_eq!(
        pool(e, 0),
        (0, 0, 0, 0, 0, 0),
        "{card_id}: exact printed cast cost"
    );
    pass_both_players(e);
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "{card_id}: entry trigger waits for its target"
    );
    card
}

fn exile_permanent(e: &mut GameEngine, player: usize, object: u32) {
    e.state.players[player]
        .battlefield
        .retain(|candidate| *candidate != object);
    e.state.players[player].exile.push(object);
    e.state.objects.get_mut(&object).expect("object").zone = Zone::Exile;
    *e.state.zone_change_generation.entry(object).or_default() += 1;
}

fn hand_action_reduction(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let hand_index = hand_index_for_card(e, player, card_id) as u32;
    let batch = e.initial_response_batch();
    batch.legal_by_player[&(player as i32)]
        .hand_actions
        .iter()
        .find(|action| action.hand_index == hand_index)
        .unwrap_or_else(|| panic!("{card_id}: missing hand cast action"))
        .generic_cost_reduction
}

// ============================================================================
// Family 01: flashback riders
// ============================================================================

#[test]
fn q200_canary_flashback_simplest_chill_of_foreboding_mills_each_player_and_flashbacks() {
    let mut e = engine(200_001_001);
    let before_libraries = (
        e.state.players[0].library.len(),
        e.state.players[1].library.len(),
    );
    let before_graveyards = (
        e.state.players[0].graveyard.len(),
        e.state.players[1].graveyard.len(),
    );
    let card = cast_from_hand(
        &mut e,
        0,
        "chill_of_foreboding",
        mana(0, 1, 0, 0, 0, 2),
        vec![],
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{U}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].library.len(),
        before_libraries.0 - 5,
        "every player mills exactly five cards"
    );
    assert_eq!(
        e.state.players[1].library.len(),
        before_libraries.1 - 5,
        "the opponent also mills five cards"
    );
    assert_eq!(
        e.state.players[0].graveyard.len(),
        before_graveyards.0 + 6,
        "the spell itself plus five milled cards are in the graveyard"
    );
    assert_eq!(e.state.players[1].graveyard.len(), before_graveyards.1 + 5);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);

    let graveyard_after_first = (
        e.state.players[0].graveyard.len(),
        e.state.players[1].graveyard.len(),
    );
    let libraries_after_first = (
        e.state.players[0].library.len(),
        e.state.players[1].library.len(),
    );
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 7));
    e.apply_scenario_command(0, &flashback_cast(&e, card, vec![]))
        .expect("flashback Chill of Foreboding");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed flashback {{7}}{{U}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].library.len(),
        libraries_after_first.0 - 5
    );
    assert_eq!(
        e.state.players[1].library.len(),
        libraries_after_first.1 - 5
    );
    assert_eq!(
        e.state.players[0].graveyard.len(),
        graveyard_after_first.0 - 1 + 5,
        "the spell left the graveyard and five cards were milled"
    );
    assert_eq!(
        e.state.players[1].graveyard.len(),
        graveyard_after_first.1 + 5
    );
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Exile,
        "flashback exiles the spell after resolving"
    );
    assert!(
        e.apply_scenario_command(0, &flashback_cast(&e, card, vec![]))
            .is_err(),
        "an exiled flashback card cannot be cast again"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q200_canary_flashback_hardest_volcanic_spray_damages_nonfliers_and_each_player_and_flashbacks() {
    let mut e = engine(200_002_001);
    let dying_nonflier = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 1, 1);
    let surviving_nonflier = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 3);
    let own_flier = inject_creature_on_battlefield(&mut e, 0, "serra_angel");
    let opponent_flier = inject_creature_on_battlefield(&mut e, 1, "serra_angel");
    let card = cast_from_hand(&mut e, 0, "volcanic_spray", mana(0, 0, 0, 1, 0, 1), vec![]);
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{1}}{{R}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&dying_nonflier].zone,
        Zone::Graveyard,
        "a 1/1 nonflier dies to the one damage"
    );
    assert_eq!(e.state.objects[&surviving_nonflier].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&surviving_nonflier].damage, 1);
    assert_eq!(
        e.state.objects[&own_flier].damage, 0,
        "a flying creature without the printed exclusion is untouched"
    );
    assert_eq!(e.state.objects[&opponent_flier].damage, 0);
    assert_eq!(
        e.state.players[0].life, 19,
        "each player is dealt one damage"
    );
    assert_eq!(e.state.players[1].life, 19);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    let second_dying_nonflier = inject_creature_with_stats(&mut e, 1, "hill_giant", 1, 1);
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 1));
    e.apply_scenario_command(0, &flashback_cast(&e, card, vec![]))
        .expect("flashback Volcanic Spray");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed flashback {{1}}{{R}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&second_dying_nonflier].zone,
        Zone::Graveyard
    );
    assert_eq!(e.state.objects[&surviving_nonflier].damage, 2);
    assert_eq!(e.state.objects[&own_flier].damage, 0);
    assert_eq!(e.state.objects[&opponent_flier].damage, 0);
    assert_eq!(e.state.players[0].life, 18);
    assert_eq!(e.state.players[1].life, 18);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q200_flashback_strangling_soot_kills_toughness_three_or_less_and_rechecks_the_filter() {
    let mut e = engine(200_003_001);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 3);
    let large = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 4);
    let card = cast_from_hand(
        &mut e,
        0,
        "strangling_soot",
        mana(0, 0, 1, 0, 0, 2),
        permanent_target(target),
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{B}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
    assert!(e.state.players[1].graveyard.contains(&target));
    assert_eq!(e.state.objects[&large].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // CR 601.2c: a creature with toughness 4 is not a legal target at cast time.
    let hand_soot = inject_card_into_hand(&mut e, 0, "strangling_soot");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 2));
    let before = pool(&e, 0);
    let slot = hand_index_for_card(&e, 0, "strangling_soot");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, permanent_target(large)))
            .is_err(),
        "toughness 4 is not a target for toughness 3 or less"
    );
    assert_eq!(pool(&e, 0), before, "rejected cast spends no mana");
    assert_eq!(e.state.objects[&hand_soot].zone, Zone::Hand);
    assert_eq!(e.state.objects[&large].zone, Zone::Battlefield);

    // A noncreature permanent or a player is not a creature target.
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let hand_soot = inject_card_into_hand(&mut e, 0, "strangling_soot");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "strangling_soot");
    assert!(e
        .apply_scenario_command(0, &cast_spell(slot, permanent_target(land)))
        .is_err());
    assert_eq!(e.state.objects[&hand_soot].zone, Zone::Hand);
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 2));
    assert!(e
        .apply_scenario_command(0, &cast_spell(slot, player_target(pid(&e, 1))))
        .is_err());
    assert_eq!(e.state.objects[&hand_soot].zone, Zone::Hand);

    // CR 608.2b: the toughness filter is rechecked on resolution.
    let mut e = engine(200_003_002);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 3);
    let card = cast_from_hand(
        &mut e,
        0,
        "strangling_soot",
        mana(0, 0, 1, 0, 0, 2),
        permanent_target(target),
    );
    e.state.objects.get_mut(&target).expect("target").toughness = Some(4);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());

    // Flashback repeats the effect for {5}{R}, then exiles; a stale target fizzles into exile.
    let mut e = engine(200_003_003);
    let first = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_from_hand(
        &mut e,
        0,
        "strangling_soot",
        mana(0, 0, 1, 0, 0, 2),
        permanent_target(first),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&first].zone, Zone::Graveyard);
    let second = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 3);
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 5));
    e.apply_scenario_command(0, &flashback_cast(&e, card, permanent_target(second)))
        .expect("flashback Strangling Soot");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed flashback {{5}}{{R}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&second].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);

    let mut e = engine(200_003_004);
    let stale = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = inject_graveyard_card(&mut e, 0, "strangling_soot");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 5));
    e.apply_scenario_command(0, &flashback_cast(&e, card, permanent_target(stale)))
        .expect("flashback at the departing creature");
    move_permanent_to_graveyard(&mut e, 1, stale);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&stale].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&bystander].zone,
        Zone::Battlefield,
        "a fizzled spell leaves the bystander untouched"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q200_flashback_gnaw_to_the_bone_counts_only_your_creature_cards_and_flashbacks() {
    let mut e = engine(200_004_001);
    for card in ["grizzly_bears", "serra_angel", "hill_giant"] {
        inject_graveyard_card(&mut e, 0, card);
    }
    inject_graveyard_card(&mut e, 0, "lightning_bolt");
    inject_graveyard_card(&mut e, 0, "shock");
    for _ in 0..4 {
        inject_graveyard_card(&mut e, 1, "grizzly_bears");
    }
    let card = cast_from_hand(
        &mut e,
        0,
        "gnaw_to_the_bone",
        mana(0, 0, 0, 0, 1, 2),
        vec![],
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{G}} cost"
    );
    assert_eq!(e.state.players[0].life, 20);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life, 26,
        "two life for each of the three creature cards in your own graveyard"
    );
    assert_eq!(
        e.state.players[1].life, 20,
        "opponent creature cards and opponent life are untouched"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 2));
    e.apply_scenario_command(0, &flashback_cast(&e, card, vec![]))
        .expect("flashback Gnaw to the Bone");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed flashback {{2}}{{G}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 32);
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q200_flashback_howling_gale_damages_only_fliers_and_each_player_and_flashbacks() {
    let mut e = engine(200_005_001);
    let dying_flier = inject_creature_with_stats(&mut e, 0, "serra_angel", 1, 1);
    let surviving_flier = inject_creature_with_stats(&mut e, 1, "serra_angel", 3, 3);
    let own_ground = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opponent_ground = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_from_hand(&mut e, 0, "howling_gale", mana(0, 0, 0, 0, 1, 1), vec![]);
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{1}}{{G}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&dying_flier].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&surviving_flier].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&surviving_flier].damage, 1);
    assert_eq!(
        e.state.objects[&own_ground].damage, 0,
        "a creature without flying is untouched"
    );
    assert_eq!(e.state.objects[&opponent_ground].damage, 0);
    assert_eq!(e.state.players[0].life, 19);
    assert_eq!(e.state.players[1].life, 19);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    let second_dying_flier = inject_creature_with_stats(&mut e, 0, "serra_angel", 1, 1);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 1));
    e.apply_scenario_command(0, &flashback_cast(&e, card, vec![]))
        .expect("flashback Howling Gale");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed flashback {{1}}{{G}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&second_dying_flier].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&surviving_flier].damage, 2);
    assert_eq!(e.state.objects[&own_ground].damage, 0);
    assert_eq!(e.state.objects[&opponent_ground].damage, 0);
    assert_eq!(e.state.players[0].life, 18);
    assert_eq!(e.state.players[1].life, 18);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q200_flashback_shared_underfunded_wrong_zone_and_timing_paths() {
    let cases = [
        ("strangling_soot", true),
        ("gnaw_to_the_bone", false),
        ("chill_of_foreboding", false),
        ("volcanic_spray", false),
        ("howling_gale", false),
    ];
    for (index, (card_id, needs_target)) in cases.into_iter().enumerate() {
        let mut e = engine(200_006_000 + index as u64);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let card = inject_card_into_hand(&mut e, 0, card_id);
        let slot = hand_index_for_card(&e, 0, card_id);
        let targets = if needs_target {
            permanent_target(target)
        } else {
            vec![]
        };
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, targets))
                .is_err(),
            "{card_id}: underfunded normal cast is rejected"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
        assert!(e.state.stack.is_empty());

        let mut e = engine(200_006_100 + index as u64);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let card = inject_graveyard_card(&mut e, 0, card_id);
        let targets = if needs_target {
            permanent_target(target)
        } else {
            vec![]
        };
        assert!(
            e.apply_scenario_command(0, &flashback_cast(&e, card, targets))
                .is_err(),
            "{card_id}: underfunded flashback cast is rejected"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
        assert!(e.state.stack.is_empty());
    }

    // Flashback requires the graveyard zone and the Flashback cast method.
    let mut e = engine(200_006_200);
    let hand_card = inject_card_into_hand(&mut e, 0, "gnaw_to_the_bone");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 2));
    let slot = hand_index_for_card(&e, 0, "gnaw_to_the_bone");
    let mut from_hand = cast_spell(slot, vec![]);
    let Some(Cmd::CastSpell(cast)) = from_hand.cmd.as_mut() else {
        panic!("cast command");
    };
    cast.cast_method = CastMethod::Flashback as i32;
    assert!(
        e.apply_scenario_command(0, &from_hand).is_err(),
        "flashback cannot be cast from the hand"
    );
    assert_eq!(e.state.objects[&hand_card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 1, 2));

    let mut e = engine(200_006_201);
    let grave_card = inject_graveyard_card(&mut e, 0, "gnaw_to_the_bone");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 2));
    let generation = e
        .state
        .zone_change_generation
        .get(&grave_card)
        .copied()
        .unwrap_or(0);
    let normal_from_grave = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(graveyard_cast_source(grave_card, generation)),
            ..Default::default()
        })),
    };
    assert!(
        e.apply_scenario_command(0, &normal_from_grave).is_err(),
        "an ordinary normal cast cannot originate in the graveyard"
    );
    assert_eq!(e.state.objects[&grave_card].zone, Zone::Graveyard);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 1, 2));

    // A sorcery must obey sorcery timing even with flashback.
    let mut e = engine(200_006_202);
    let card = cast_from_hand(
        &mut e,
        0,
        "chill_of_foreboding",
        mana(0, 1, 0, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    end_active_turn(&mut e, 0);
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.priority_player_id(),
        e.state.players[1].id,
        "the opponent's turn"
    );
    e.apply_scenario_command(e.state.players[1].id, &pass())
        .expect("opponent passes priority");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 7));
    assert!(
        e.apply_scenario_command(0, &flashback_cast(&e, card, vec![]))
            .is_err(),
        "a sorcery cannot be flashback-cast during the opponent's turn"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // An instant can be flashback-cast during the opponent's turn.
    let mut e = engine(200_006_203);
    let card = cast_from_hand(&mut e, 0, "howling_gale", mana(0, 0, 0, 0, 1, 1), vec![]);
    resolve_entire_stack_two_player(&mut e);
    end_active_turn(&mut e, 0);
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.priority_player_id(),
        e.state.players[1].id,
        "the opponent's turn"
    );
    e.apply_scenario_command(e.state.players[1].id, &pass())
        .expect("opponent passes priority");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 1));
    e.apply_scenario_command(0, &flashback_cast(&e, card, vec![]))
        .expect("an instant can be flashback-cast on the opponent's turn");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert_eq!(e.state.players[0].life, 18);
    assert_eq!(e.state.players[1].life, 18);
}

#[test]
fn q200_flashback_countered_spell_is_still_exiled() {
    let decks = Some(vec![
        deck_with("island", &["chill_of_foreboding", "grizzly_bears"]),
        deck_with("island", &["counterspell"]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        200_006_204,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    let card = take_oid_from_library_or_hand(&mut e, 0, "chill_of_foreboding");
    e.state.players[0].graveyard.push(card);
    e.state.objects.get_mut(&card).expect("card").zone = Zone::Graveyard;
    relocate_to_hand(&mut e, 1, "counterspell");
    let libraries = (
        e.state.players[0].library.len(),
        e.state.players[1].library.len(),
    );
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 7));
    give_mana(&mut e, 1, mana(0, 2, 0, 0, 0, 0));
    e.apply_scenario_command(0, &flashback_cast(&e, card, vec![]))
        .expect("cast Chill of Foreboding with flashback");
    e.apply_scenario_command(0, &pass())
        .expect("pass priority to the opponent");
    let counter_slot = hand_index_for_card(&e, 1, "counterspell");
    e.apply_scenario_command(1, &cast_spell(counter_slot, target_object(card)))
        .expect("counter the flashback spell");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Exile,
        "a countered flashback spell is still exiled"
    );
    assert_eq!(
        (
            e.state.players[0].library.len(),
            e.state.players[1].library.len()
        ),
        libraries,
        "the countered spell never resolves its mill"
    );
    assert!(e.state.stack.is_empty());
}

// ============================================================================
// Family 02: enters-the-battlefield destroy cohort
// ============================================================================

#[test]
fn q200_canary_etb_destroy_simplest_ravenous_chupacabra_kills_an_opponent_creature() {
    let mut e = engine(200_007_001);
    let opponent_creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let own_creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let card = cast_etb_creature(&mut e, "ravenous_chupacabra", mana(0, 0, 2, 0, 0, 2));
    assert_eq!(e.effective_power(card), Some(2));
    assert_eq!(e.effective_toughness(card), Some(2));
    e.apply_scenario_command(0, &choose_trigger_target(opponent_creature))
        .expect("choose the opponent's creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&opponent_creature].zone, Zone::Graveyard);
    assert!(e.state.players[1].graveyard.contains(&opponent_creature));
    assert_eq!(e.state.objects[&own_creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());

    let mut e = engine(200_007_002);
    let own_creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opponent_creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_etb_creature(&mut e, "ravenous_chupacabra", mana(0, 0, 2, 0, 0, 2));
    assert!(
        e.apply_scenario_command(0, &decline_trigger_target())
            .is_err(),
        "the mandatory creature target cannot be declined"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(own_creature))
            .is_err(),
        "a creature you control is not an opponent's creature"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert_eq!(e.state.objects[&own_creature].zone, Zone::Battlefield);
    e.apply_scenario_command(0, &choose_trigger_target(opponent_creature))
        .expect("the opponent's creature is the legal target");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&opponent_creature].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&own_creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
}

#[test]
fn q200_canary_etb_destroy_hardest_angel_of_despair_destroys_any_permanent_and_flies() {
    let mut e = engine(200_008_001);
    let opponent_land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let own_artifact = inject_permanent_on_battlefield(&mut e, 0, "bonesplitter");
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_etb_creature(&mut e, "angel_of_despair", mana(2, 0, 2, 0, 0, 3));
    assert_eq!(e.effective_power(card), Some(5));
    assert_eq!(e.effective_toughness(card), Some(5));
    assert!(e.effective_has_keyword(card, Keyword::Flying));
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target_refs(player_target(pid(&e, 1))))
            .is_err(),
        "a player is not a legal permanent target"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert_eq!(e.state.objects[&opponent_land].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&own_artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
    e.apply_scenario_command(0, &choose_trigger_target(opponent_land))
        .expect("choose the opponent's land");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&opponent_land].zone, Zone::Graveyard);
    assert!(e.state.players[1].graveyard.contains(&opponent_land));
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&own_artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);

    // "target permanent" has no controller restriction, so the controller's own permanent is legal.
    let mut e = engine(200_008_002);
    let own_artifact = inject_permanent_on_battlefield(&mut e, 0, "bonesplitter");
    let opponent_creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_etb_creature(&mut e, "angel_of_despair", mana(2, 0, 2, 0, 0, 3));
    e.apply_scenario_command(0, &choose_trigger_target(own_artifact))
        .expect("a permanent you control is a legal target");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own_artifact].zone, Zone::Graveyard);
    assert!(e.state.players[0].graveyard.contains(&own_artifact));
    assert_eq!(e.state.objects[&opponent_creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
}

#[test]
fn q200_etb_destroy_dakmor_lancer_destroys_only_a_nonblack_creature() {
    let mut e = engine(200_009_001);
    let black_creature = inject_creature_with_stats(&mut e, 1, "child_of_night", 2, 2);
    let nonblack_creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let card = cast_etb_creature(&mut e, "dakmor_lancer", mana(0, 0, 2, 0, 0, 4));
    assert_eq!(e.effective_power(card), Some(3));
    assert_eq!(e.effective_toughness(card), Some(3));
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(black_creature))
            .is_err(),
        "a black creature is excluded by the printed nonblack filter"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(artifact))
            .is_err(),
        "an artifact is not a creature target"
    );
    e.apply_scenario_command(0, &choose_trigger_target(nonblack_creature))
        .expect("a nonblack creature is legal");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&nonblack_creature].zone, Zone::Graveyard);
    assert!(e.state.players[1].graveyard.contains(&nonblack_creature));
    assert_eq!(e.state.objects[&black_creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);

    // The filter has no controller restriction: the Lancer may destroy your own nonblack creature.
    let mut e = engine(200_009_002);
    let own_creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let card = cast_etb_creature(&mut e, "dakmor_lancer", mana(0, 0, 2, 0, 0, 4));
    e.apply_scenario_command(0, &choose_trigger_target(own_creature))
        .expect("your own nonblack creature is a legal target");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own_creature].zone, Zone::Graveyard);
    assert!(e.state.players[0].graveyard.contains(&own_creature));
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
}

#[test]
fn q200_etb_destroy_indrik_stomphowler_destroys_only_artifact_or_enchantment() {
    let mut e = engine(200_010_001);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "crusade");
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let card = cast_etb_creature(&mut e, "indrik_stomphowler", mana(0, 0, 0, 0, 1, 4));
    assert_eq!(e.effective_power(card), Some(4));
    assert_eq!(e.effective_toughness(card), Some(4));
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(creature))
            .is_err(),
        "a nonartifact creature is not a legal target"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(land))
            .is_err(),
        "a land is not an artifact or enchantment"
    );
    e.apply_scenario_command(0, &choose_trigger_target(artifact))
        .expect("the artifact is a legal target");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert!(e.state.players[1].graveyard.contains(&artifact));
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);

    let mut e = engine(200_010_002);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "crusade");
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let card = cast_etb_creature(&mut e, "indrik_stomphowler", mana(0, 0, 0, 0, 1, 4));
    e.apply_scenario_command(0, &choose_trigger_target(enchantment))
        .expect("the enchantment is a legal target");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Graveyard);
    assert!(e.state.players[1].graveyard.contains(&enchantment));
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
}

#[test]
fn q200_etb_destroy_cohort_fizzles_stale_targets_and_leaves_bystanders() {
    let cases = [
        (
            "angel_of_despair",
            mana(2, 0, 2, 0, 0, 3),
            "bonesplitter",
            false,
        ),
        (
            "dakmor_lancer",
            mana(0, 0, 2, 0, 0, 4),
            "grizzly_bears",
            true,
        ),
        (
            "indrik_stomphowler",
            mana(0, 0, 0, 0, 1, 4),
            "bonesplitter",
            false,
        ),
        (
            "ravenous_chupacabra",
            mana(0, 0, 2, 0, 0, 2),
            "grizzly_bears",
            true,
        ),
    ];
    for (index, (card_id, payment, target_id, is_creature)) in cases.into_iter().enumerate() {
        let mut e = engine(200_011_000 + index as u64);
        let target = if is_creature {
            inject_creature_with_stats(&mut e, 1, target_id, 2, 2)
        } else {
            inject_permanent_on_battlefield(&mut e, 1, target_id)
        };
        let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let card = cast_etb_creature(&mut e, card_id, payment);
        e.apply_scenario_command(0, &choose_trigger_target(target))
            .expect("choose the target");
        exile_permanent(&mut e, 1, target);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Exile,
            "{card_id}: a stale target is not destroyed"
        );
        assert_eq!(
            e.state.objects[&bystander].zone,
            Zone::Battlefield,
            "{card_id}: a bystander is untouched"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q200_etb_destroy_cohort_without_a_legal_target_leaves_no_trigger() {
    // No artifacts/enchantments exist: Indrik Stomphowler's mandatory target is unavailable.
    let mut e = engine(200_012_001);
    let card = inject_card_into_hand(&mut e, 0, "indrik_stomphowler");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 4));
    let slot = hand_index_for_card(&e, 0, "indrik_stomphowler");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Indrik Stomphowler");
    pass_both_players(&mut e);
    assert!(
        e.state.pending_triggers.is_empty(),
        "no enter trigger without a legal artifact or enchantment"
    );
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);

    // No opponent creatures exist: Ravenous Chupacabra has no legal target.
    let mut e = engine(200_012_002);
    let own_creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let card = inject_card_into_hand(&mut e, 0, "ravenous_chupacabra");
    give_mana(&mut e, 0, mana(0, 0, 2, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "ravenous_chupacabra");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Ravenous Chupacabra");
    pass_both_players(&mut e);
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&own_creature].zone, Zone::Battlefield);

    // Only a black creature exists: Dakmor Lancer has no legal nonblack target.
    let mut e = engine(200_012_003);
    let black = inject_creature_with_stats(&mut e, 1, "child_of_night", 2, 2);
    let card = inject_card_into_hand(&mut e, 0, "dakmor_lancer");
    give_mana(&mut e, 0, mana(0, 0, 2, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "dakmor_lancer");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Dakmor Lancer");
    pass_both_players(&mut e);
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&black].zone, Zone::Battlefield);
}

// ============================================================================
// Family 03: spell-cost-reduction statics
// ============================================================================

#[test]
fn q200_canary_cost_reduction_simplest_kinjallis_caller_reduces_dinosaurs_by_one() {
    let mut e = engine(200_013_001);
    let caller = cast_from_hand(
        &mut e,
        0,
        "kinjallis_caller",
        mana(1, 0, 0, 0, 0, 0),
        vec![],
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{W}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&caller].zone, Zone::Battlefield);
    assert_eq!(e.effective_power(caller), Some(0));
    assert_eq!(e.effective_toughness(caller), Some(3));
    let dreadmaw = inject_card_into_hand(&mut e, 0, "colossal_dreadmaw");
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    assert_eq!(
        hand_action_reduction(&mut e, 0, "colossal_dreadmaw"),
        1,
        "Kinjalli's Caller reduces a Dinosaur spell by one"
    );
    assert_eq!(
        hand_action_reduction(&mut e, 0, "grizzly_bears"),
        0,
        "a non-Dinosaur spell is not reduced"
    );
    assert_eq!(
        tricerules_cards::registry::global()
            .get("colossal_dreadmaw")
            .expect("Colossal Dreadmaw")
            .primary_face()
            .mana_cost
            .mana_value(),
        6,
        "the reduced spell keeps its printed mana value"
    );
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 2, 2));
    let slot = hand_index_for_card(&e, 0, "colossal_dreadmaw");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "one generic mana short of the reduced {{3}}{{G}}{{G}} cost is rejected"
    );
    assert_eq!(e.state.objects[&dreadmaw].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 2, 2));
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Colossal Dreadmaw for {3}{G}{G} after the one-generic reduction");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "colored pips are preserved and only one generic is removed"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&dreadmaw].zone, Zone::Battlefield);
    assert_eq!(e.effective_power(dreadmaw), Some(6));
    assert_eq!(e.effective_toughness(dreadmaw), Some(6));
}

#[test]
fn q200_canary_cost_reduction_hardest_starnheim_aspirant_reduces_angel_generic_only_by_two() {
    let mut e = engine(200_014_001);
    let aspirant = cast_from_hand(
        &mut e,
        0,
        "starnheim_aspirant",
        mana(1, 0, 0, 0, 0, 2),
        vec![],
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{W}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&aspirant].zone, Zone::Battlefield);
    assert_eq!(e.effective_power(aspirant), Some(2));
    assert_eq!(e.effective_toughness(aspirant), Some(2));
    let angel = inject_card_into_hand(&mut e, 0, "serra_angel");
    inject_card_into_hand(&mut e, 0, "angelic_edict");
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    assert_eq!(
        hand_action_reduction(&mut e, 0, "serra_angel"),
        2,
        "Angel spells cost two less"
    );
    assert_eq!(
        hand_action_reduction(&mut e, 0, "angelic_edict"),
        0,
        "a Sorcery with Angel in its text is not an Angel spell"
    );
    assert_eq!(
        hand_action_reduction(&mut e, 0, "grizzly_bears"),
        0,
        "a non-Angel creature spell is not reduced"
    );

    // Serra Angel {3}{W}{W} becomes {1}{W}{W}; only generic mana is reduced.
    give_mana(&mut e, 0, mana(2, 0, 0, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "serra_angel");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Serra Angel for {1}{W}{W}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&angel].zone, Zone::Battlefield);

    // Emancipation Angel {1}{W}{W} floors at {W}{W}.
    let emancipation = inject_card_into_hand(&mut e, 0, "emancipation_angel");
    give_mana(&mut e, 0, mana(2, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "emancipation_angel");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("the two-generic reduction floors at zero generic mana");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&emancipation].zone, Zone::Battlefield);

    // Colored pips cannot be replaced by generic mana or skipped by the reduction.
    let uncastable = inject_card_into_hand(&mut e, 0, "serra_angel");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 3));
    let slot = hand_index_for_card(&e, 0, "serra_angel");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "generic mana cannot replace the printed {{W}}{{W}}"
    );
    assert_eq!(e.state.objects[&uncastable].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 3));
}

#[test]
fn q200_cost_reduction_dragonspeaker_shaman_and_stinkdrinker_daredevil_match_their_subtypes() {
    let mut e = engine(200_015_001);
    let shaman = cast_from_hand(
        &mut e,
        0,
        "dragonspeaker_shaman",
        mana(0, 0, 0, 2, 0, 1),
        vec![],
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{1}}{{R}}{{R}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&shaman].zone, Zone::Battlefield);
    assert_eq!(e.effective_power(shaman), Some(2));
    assert_eq!(e.effective_toughness(shaman), Some(2));
    let dragon = inject_card_into_hand(&mut e, 0, "adult_gold_dragon");
    inject_card_into_hand(&mut e, 0, "hill_giant");
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    assert_eq!(
        hand_action_reduction(&mut e, 0, "adult_gold_dragon"),
        2,
        "Dragon spells cost two less"
    );
    assert_eq!(
        hand_action_reduction(&mut e, 0, "hill_giant"),
        0,
        "a Giant spell is not a Dragon spell"
    );
    assert_eq!(hand_action_reduction(&mut e, 0, "grizzly_bears"), 0);
    give_mana(&mut e, 0, mana(1, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "adult_gold_dragon");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Adult Gold Dragon for {1}{R}{W}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&dragon].zone, Zone::Battlefield);

    let mut e = engine(200_015_002);
    let daredevil = cast_from_hand(
        &mut e,
        0,
        "stinkdrinker_daredevil",
        mana(0, 0, 0, 1, 0, 2),
        vec![],
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{R}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&daredevil].zone, Zone::Battlefield);
    assert_eq!(e.effective_power(daredevil), Some(1));
    assert_eq!(e.effective_toughness(daredevil), Some(3));
    let giant = inject_card_into_hand(&mut e, 0, "hill_giant");
    inject_card_into_hand(&mut e, 0, "adult_gold_dragon");
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    assert_eq!(
        hand_action_reduction(&mut e, 0, "hill_giant"),
        2,
        "Giant spells cost two less"
    );
    assert_eq!(
        hand_action_reduction(&mut e, 0, "adult_gold_dragon"),
        0,
        "a Dragon spell is not a Giant spell"
    );
    assert_eq!(hand_action_reduction(&mut e, 0, "grizzly_bears"), 0);
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "hill_giant");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Hill Giant for {1}{R}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&giant].zone, Zone::Battlefield);
}

#[test]
fn q200_cost_reduction_dinosaur_reducers_stack_and_preserve_colored_pips() {
    let mut e = engine(200_016_001);
    let caller = cast_from_hand(
        &mut e,
        0,
        "kinjallis_caller",
        mana(1, 0, 0, 0, 0, 0),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&caller].zone, Zone::Battlefield);
    let knight = cast_from_hand(
        &mut e,
        0,
        "knight_of_the_stampede",
        mana(0, 0, 0, 0, 1, 3),
        vec![],
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "Kinjalli's Caller does not reduce a Knight spell"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&knight].zone, Zone::Battlefield);
    assert_eq!(e.effective_power(knight), Some(2));
    assert_eq!(e.effective_toughness(knight), Some(4));
    let dreadmaw = inject_card_into_hand(&mut e, 0, "colossal_dreadmaw");
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    assert_eq!(
        hand_action_reduction(&mut e, 0, "colossal_dreadmaw"),
        3,
        "one + two generic reductions stack on a Dinosaur spell"
    );
    assert_eq!(hand_action_reduction(&mut e, 0, "grizzly_bears"), 0);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 2, 1));
    let slot = hand_index_for_card(&e, 0, "colossal_dreadmaw");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Colossal Dreadmaw for {1}{G}{G}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&dreadmaw].zone, Zone::Battlefield);
}

#[test]
fn q200_cost_reduction_statics_apply_only_to_their_controller() {
    let mut e = engine(200_017_001);
    let caller = cast_from_hand(
        &mut e,
        0,
        "kinjallis_caller",
        mana(1, 0, 0, 0, 0, 0),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&caller].zone, Zone::Battlefield);
    let opponent_dreadmaw = inject_card_into_hand(&mut e, 1, "colossal_dreadmaw");
    end_active_turn(&mut e, 0);
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.priority_player_id(),
        e.state.players[1].id,
        "opponent's main phase"
    );
    assert_eq!(
        hand_action_reduction(&mut e, 1, "colossal_dreadmaw"),
        0,
        "the controller-only static does not reduce an opponent's Dinosaur spell"
    );
    give_mana(&mut e, 1, mana(0, 0, 0, 0, 2, 4));
    let slot = hand_index_for_card(&e, 1, "colossal_dreadmaw");
    e.apply_scenario_command(1, &cast_spell(slot, vec![]))
        .expect("opponent pays the full printed cost");
    assert_eq!(
        pool(&e, 1),
        (0, 0, 0, 0, 0, 0),
        "opponent's cost is not reduced"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&opponent_dreadmaw].zone, Zone::Battlefield);
}
