//! Actual-card scenarios for the queue-v185 three-family batch.
//!
//! * `q185-01-mass-sweeps`: Blazing Volley, Creeping Corrosion, Damnation, Final Judgment,
//!   Guan Yu's 1,000-Li March, Morningtide, Ritual of Soot.
//! * `q185-02-etb-modal-creatures`: Aven Surveyor, Federation Probe, Inquisitor Exarch,
//!   Pollenbright Druid, Trusty Retriever.
//! * `q185-03-modal-one-or-both`: Applied Biomancy, Fortuitous Find, Remember the Fallen,
//!   Soul Manipulation, Vandalize.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ChoiceKind, ChooseTriggerTarget, ResolutionChoiceDecision, RuledCommand,
    SelectedSpellMode, SubmitResolutionChoice, TargetRef, TargetRefKind, TriggerNeedsTarget,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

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

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn choose_trigger_mode(mode_index: u32, targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: vec![SelectedSpellMode {
                mode_index,
                targets,
            }],
            targets: Vec::new(),
        })),
    }
}

fn player_target(player_index: usize) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: player_index as u32,
        kind: TargetRefKind::Player as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn graveyard_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Graveyard as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn stack_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Stack as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn cast_and_wait_for_etb_trigger(
    e: &mut GameEngine,
    card_id: &str,
    cost: ManaGift,
) -> (u32, TriggerNeedsTarget) {
    let slot = inject_card_into_hand(e, 0, card_id);
    give_mana(e, 0, cost);
    let hand_slot = hand_index_for_card(e, 0, card_id);
    semantic::accepted(e, 0, &cast_spell(hand_slot, vec![]));
    assert_eq!(
        pool(e, 0),
        (0, 0, 0, 0, 0, 0),
        "{card_id}: exact printed cost"
    );
    let mut batch = pass_both_players_with_batch(e);
    for _ in 0..4 {
        if e.state.objects[&slot].zone == Zone::Battlefield
            && batch
                .events
                .iter()
                .any(|event| matches!(&event.ev, Some(Ev::TriggerNeedsTarget(_))))
        {
            break;
        }
        if e.state.stack.is_empty() {
            break;
        }
        batch = pass_both_players_with_batch(e);
    }
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Battlefield,
        "{card_id}: resolves onto the battlefield"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "{card_id}: printed entry trigger waits for its mode"
    );
    let prompt = batch
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::TriggerNeedsTarget(prompt)) => Some(prompt.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{card_id}: entry trigger publishes its mode offer"));
    (slot, prompt)
}

fn choose_proliferate_objects(objects: Vec<u32>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            chosen_object_ids: objects,
            decision: ResolutionChoiceDecision::Unspecified as i32,
            ..Default::default()
        })),
    }
}

// ============================================================================
// Canaries
// ============================================================================

#[test]
fn q185_canary_mass_sweeps_simplest_blazing_volley() {
    let mut e = engine(185_010_001);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opp_a = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let opp_b = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    inject_card_into_hand(&mut e, 0, "blazing_volley");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "blazing_volley");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&own].damage, 0,
        "own creature is not damaged"
    );
    assert_eq!(
        e.state.objects[&opp_a].damage, 1,
        "exactly 1 damage is marked"
    );
    assert_eq!(
        e.state.objects[&opp_b].damage, 1,
        "exactly 1 damage is marked"
    );
    assert_eq!(e.state.objects[&opp_a].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&opp_b].zone, Zone::Battlefield);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q185_canary_mass_sweeps_hardest_ritual_of_soot() {
    let mut e = engine(185_010_002);
    let mv0 = inject_creature_with_stats(&mut e, 1, "ornithopter", 0, 2);
    let mv2 = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let own_mv2 = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let mv4 = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    inject_card_into_hand(&mut e, 0, "ritual_of_soot");
    give_mana(&mut e, 0, mana(0, 0, 2, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "ritual_of_soot");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&mv0].zone,
        Zone::Graveyard,
        "mana value 0 dies"
    );
    assert_eq!(
        e.state.objects[&mv2].zone,
        Zone::Graveyard,
        "mana value 2 dies"
    );
    assert_eq!(
        e.state.objects[&own_mv2].zone,
        Zone::Graveyard,
        "own creature dies"
    );
    assert_eq!(
        e.state.objects[&mv4].zone,
        Zone::Battlefield,
        "mana value 4 survives"
    );
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q185_canary_etb_modal_simplest_inquisitor_exarch() {
    let mut gain = engine(185_020_001);
    let exarch =
        cast_and_wait_for_etb_trigger(&mut gain, "inquisitor_exarch", mana(2, 0, 0, 0, 0, 0)).0;
    semantic::accepted(&mut gain, 0, &choose_trigger_mode(0, vec![]));
    resolve_entire_stack_two_player(&mut gain);
    assert_eq!(gain.state.players[0].life, 22);
    assert_eq!(gain.state.players[1].life, 20);
    assert_eq!(gain.effective_power(exarch), Some(2));
    assert_eq!(gain.effective_toughness(exarch), Some(2));

    let mut drain = engine(185_020_002);
    let _exarch =
        cast_and_wait_for_etb_trigger(&mut drain, "inquisitor_exarch", mana(2, 0, 0, 0, 0, 0)).0;
    semantic::accepted(&mut drain, 0, &choose_trigger_mode(1, player_target(1)));
    resolve_entire_stack_two_player(&mut drain);
    assert_eq!(drain.state.players[0].life, 20);
    assert_eq!(drain.state.players[1].life, 18);
}

#[test]
fn q185_canary_etb_modal_hardest_pollenbright_druid() {
    let mut counter = engine(185_020_003);
    let (druid, _offer) =
        cast_and_wait_for_etb_trigger(&mut counter, "pollenbright_druid", mana(0, 0, 0, 0, 1, 1));
    semantic::accepted(
        &mut counter,
        0,
        &choose_trigger_mode(0, target_object(druid)),
    );
    resolve_entire_stack_two_player(&mut counter);
    assert_eq!(
        counter.state.objects[&druid].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "the Druid may target itself per the 2019-05-03 ruling"
    );
    assert_eq!(counter.effective_power(druid), Some(2));
    assert_eq!(counter.effective_toughness(druid), Some(2));

    let mut proliferate = engine(185_020_004);
    let bearer = inject_creature_with_stats(&mut proliferate, 0, "grizzly_bears", 2, 2);
    proliferate
        .state
        .objects
        .get_mut(&bearer)
        .expect("bearer")
        .counters
        .insert(CounterKind::PlusOnePlusOne, 1);
    let (_druid, _offer) = cast_and_wait_for_etb_trigger(
        &mut proliferate,
        "pollenbright_druid",
        mana(0, 0, 0, 0, 1, 1),
    );
    semantic::accepted(&mut proliferate, 0, &choose_trigger_mode(1, vec![]));
    let resolving = pass_both_players_with_batch(&mut proliferate);
    let choice = find_resolution_choice(&resolving).expect("proliferate choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::Proliferate);
    proliferate
        .apply_scenario_command(0, &choose_proliferate_objects(vec![bearer]))
        .expect("proliferate the chosen creature");
    assert_eq!(
        proliferate.state.objects[&bearer].counter_count(CounterKind::PlusOnePlusOne),
        2,
        "proliferate adds one more counter of each existing kind"
    );
}

#[test]
fn q185_canary_modal_one_or_both_simplest_vandalize() {
    let mut e = engine(185_030_001);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let other_land = inject_permanent_on_battlefield(&mut e, 1, "island");
    inject_card_into_hand(&mut e, 0, "vandalize");
    give_mana(&mut e, 0, mana(0, 0, 0, 4, 0, 1));
    let slot = hand_index_for_card(&e, 0, "vandalize");
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(
            slot,
            vec![(0, target_object(artifact)), (1, target_object(land))],
        ),
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&land].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&other_land].zone, Zone::Battlefield);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q185_canary_modal_one_or_both_hardest_soul_manipulation() {
    let mut e = engine(185_030_002);
    let grave_card = inject_graveyard_card(&mut e, 0, "llanowar_elves");
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 1, 1, 0, 1, 2));
    let bear_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    semantic::accepted(&mut e, 0, &cast_spell(bear_slot, vec![]));
    let creature_spell = e.state.stack.last().expect("creature spell").id;
    inject_card_into_hand(&mut e, 0, "soul_manipulation");
    let soul_slot = hand_index_for_card(&e, 0, "soul_manipulation");
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(
            soul_slot,
            vec![
                (0, stack_target(creature_spell)),
                (1, graveyard_target(grave_card)),
            ],
        ),
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&creature_spell].zone,
        Zone::Graveyard,
        "the targeted creature spell is countered"
    );
    assert_eq!(
        e.state.objects[&grave_card].zone,
        Zone::Hand,
        "the targeted creature card is returned to its owner's hand"
    );
    assert!(e.state.players[0].hand.contains(&grave_card));
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
}

// ============================================================================
// Shared setup/assertion helpers
// ============================================================================

fn zone_counts(e: &GameEngine, player: usize) -> (usize, usize, usize) {
    let p = &e.state.players[player];
    (p.hand.len(), p.library.len(), p.graveyard.len())
}

fn engine_three(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", &[]),
        deck_with("island", &[]),
        deck_with("mountain", &[]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1, 2],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn resolve_entire_stack_all(e: &mut GameEngine) {
    loop {
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        if e.state.stack.is_empty() {
            break;
        }
        pass_priority_round(e);
    }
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

fn move_graveyard_card_to_exile(e: &mut GameEngine, player: usize, object_id: u32) {
    e.state.players[player]
        .graveyard
        .retain(|id| *id != object_id);
    e.state.players[player].exile.push(object_id);
    e.state
        .objects
        .get_mut(&object_id)
        .expect("graveyard card")
        .zone = Zone::Exile;
    *e.state.zone_change_generation.entry(object_id).or_default() += 1;
}

fn cast_spell_card(e: &mut GameEngine, card: &str, payment: ManaGift) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    resolve_entire_stack_two_player(e);
    card_oid
}

fn cast_modal_card(
    e: &mut GameEngine,
    card: &str,
    payment: ManaGift,
    modes: Vec<(u32, Vec<TargetRef>)>,
) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_modal_spell(slot, modes));
    assert_eq!(pool(e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    resolve_entire_stack_two_player(e);
    card_oid
}

fn choose_proliferate_objects_and_players(objects: Vec<u32>, players: Vec<i32>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            chosen_object_ids: objects,
            chosen_player_ids: players,
            decision: ResolutionChoiceDecision::Unspecified as i32,
            ..Default::default()
        })),
    }
}

fn underfunded(mut m: ManaGift) -> ManaGift {
    if m.c > 0 {
        m.c -= 1;
    } else if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else {
        m.g -= 1;
    }
    m
}

// ============================================================================
// Family 1: mass sweeps
// ============================================================================

#[test]
fn q185_mass_sweeps_apply_printed_battlefield_sweeps() {
    // Blazing Volley: only opponent-controlled creatures take exactly 1 damage.
    let mut e = engine(185_040_001);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opp_a = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let opp_b = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let opp_land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let spell = cast_spell_card(&mut e, "blazing_volley", mana(0, 0, 0, 1, 0, 0));
    assert_eq!(e.state.objects[&own].damage, 0);
    assert_eq!(e.state.objects[&opp_a].damage, 1);
    assert_eq!(e.state.objects[&opp_b].damage, 1);
    assert_eq!(e.state.objects[&opp_a].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&opp_b].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&opp_land].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);

    // Creeping Corrosion: all artifacts are destroyed on both sides; nonartifacts survive.
    let mut e = engine(185_040_002);
    let own_sword = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    let opp_ornithopter = inject_permanent_on_battlefield(&mut e, 1, "ornithopter");
    let opp_indestructible = inject_permanent_on_battlefield(&mut e, 1, "darksteel_myr");
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opp_land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let opp_enchantment = inject_permanent_on_battlefield(&mut e, 1, "fervor");
    let spell = cast_spell_card(&mut e, "creeping_corrosion", mana(0, 0, 0, 0, 2, 2));
    assert_eq!(e.state.objects[&own_sword].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_ornithopter].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&opp_indestructible].zone,
        Zone::Battlefield,
        "indestructible artifact is not destroyed"
    );
    assert_eq!(e.state.objects[&own_bear].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&opp_land].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&opp_enchantment].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);

    // Damnation: destroys all creatures on both sides, bypasses regeneration and spare
    // indestructible; noncreatures survive.
    let mut e = engine(185_040_003);
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opp_bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let shielded = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.state
        .objects
        .get_mut(&shielded)
        .expect("shielded")
        .regeneration_shields = 1;
    let opp_myr = inject_permanent_on_battlefield(&mut e, 1, "darksteel_myr");
    let sword = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let spell = cast_spell_card(&mut e, "damnation", mana(0, 0, 2, 0, 0, 2));
    assert_eq!(e.state.objects[&own_bear].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_bear].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&shielded].zone,
        Zone::Graveyard,
        "can't be regenerated bypasses the shield"
    );
    assert_eq!(e.state.objects[&opp_myr].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&sword].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);

    // Final Judgment: exiles every creature on both sides (including indestructible), not
    // destroying; noncreatures survive and each card reaches its owner's exile.
    let mut e = engine(185_040_004);
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opp_bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let opp_myr = inject_permanent_on_battlefield(&mut e, 1, "darksteel_myr");
    let sword = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let spell = cast_spell_card(&mut e, "final_judgment", mana(2, 0, 0, 0, 0, 4));
    assert_eq!(e.state.objects[&own_bear].zone, Zone::Exile);
    assert_eq!(e.state.objects[&opp_bear].zone, Zone::Exile);
    assert_eq!(e.state.objects[&opp_myr].zone, Zone::Exile);
    assert!(e.state.players[0].exile.contains(&own_bear));
    assert!(e.state.players[1].exile.contains(&opp_bear));
    assert!(e.state.players[1].exile.contains(&opp_myr));
    assert!(!e.state.players[0].graveyard.contains(&own_bear));
    assert!(!e.state.players[1].graveyard.contains(&opp_bear));
    assert_eq!(e.state.objects[&sword].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);

    // Guan Yu's 1,000-Li March: only tapped creatures are destroyed, on both sides; tapped
    // noncreatures and untapped creatures survive.
    let mut e = engine(185_040_005);
    let own_tapped = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opp_tapped = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let opp_untapped = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
    let tapped_land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    e.state.objects.get_mut(&own_tapped).expect("tapped").tapped = true;
    e.state.objects.get_mut(&opp_tapped).expect("tapped").tapped = true;
    e.state.objects.get_mut(&tapped_land).expect("land").tapped = true;
    let spell = cast_spell_card(&mut e, "guan_yus_1,000-li_march", mana(2, 0, 0, 0, 0, 4));
    assert_eq!(e.state.objects[&own_tapped].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_tapped].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_untapped].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&tapped_land].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);

    // Ritual of Soot: mana value <= 3 boundary including mana value 0 kills; 4 survives.
    let mut e = engine(185_040_006);
    let mv0 = inject_creature_with_stats(&mut e, 1, "ornithopter", 0, 2);
    let mv2 = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let mv3 = inject_creature_with_stats(&mut e, 1, "centaur_courser", 3, 3);
    let own_mv3 = inject_creature_with_stats(&mut e, 0, "gray_ogre", 2, 2);
    let mv4 = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let spell = cast_spell_card(&mut e, "ritual_of_soot", mana(0, 0, 2, 0, 0, 2));
    assert_eq!(e.state.objects[&mv0].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&mv2].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&mv3].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&own_mv3].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&mv4].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q185_mass_sweeps_morningtide_exiles_all_graveyards_and_preserves_other_zones() {
    let mut e = engine_three(185_041_001);
    let p0_a = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let p0_b = inject_graveyard_card(&mut e, 0, "short_sword");
    let p1_a = inject_graveyard_card(&mut e, 1, "ornithopter");
    let p1_b = inject_graveyard_card(&mut e, 1, "llanowar_elves");
    let p2_a = inject_graveyard_card(&mut e, 2, "divination");
    let p2_b = inject_graveyard_card(&mut e, 2, "forest");
    let p0_hand_card = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let p1_hand_card = inject_card_into_hand(&mut e, 1, "forest");
    let p1_battlefield = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    let p0_library = e.state.players[0].library.len();
    let p1_library = e.state.players[1].library.len();
    let p2_library = e.state.players[2].library.len();
    let p0_hand = e.state.players[0].hand.len();
    let p1_hand = e.state.players[1].hand.len();
    let p2_hand = e.state.players[2].hand.len();

    let spell = inject_card_into_hand(&mut e, 0, "morningtide");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "morningtide");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_all(&mut e);

    for (label, player, card) in [
        ("p0_a", 0usize, p0_a),
        ("p0_b", 0, p0_b),
        ("p1_a", 1, p1_a),
        ("p1_b", 1, p1_b),
        ("p2_a", 2, p2_a),
        ("p2_b", 2, p2_b),
    ] {
        assert_eq!(e.state.objects[&card].zone, Zone::Exile, "{label}: exiled");
        assert!(
            e.state.players[player].exile.contains(&card),
            "{label}: owner exile"
        );
        assert!(
            !e.state.players[player].graveyard.contains(&card),
            "{label}: left graveyard"
        );
    }
    assert_eq!(e.state.players[1].graveyard.len(), 0);
    assert_eq!(e.state.players[2].graveyard.len(), 0);
    assert_eq!(
        e.state.players[0].graveyard,
        vec![spell],
        "only the resolving Morningtide spell remains in its owner's graveyard"
    );
    assert!(e.state.players[0].hand.contains(&p0_hand_card));
    assert!(e.state.players[1].hand.contains(&p1_hand_card));
    assert_eq!(e.state.players[0].library.len(), p0_library);
    assert_eq!(e.state.players[1].library.len(), p1_library);
    assert_eq!(e.state.players[2].library.len(), p2_library);
    assert_eq!(e.state.players[0].hand.len(), p0_hand + 1 - 1);
    assert_eq!(e.state.players[1].hand.len(), p1_hand);
    assert_eq!(e.state.players[2].hand.len(), p2_hand);
    assert_eq!(e.state.objects[&p1_battlefield].zone, Zone::Battlefield);
    for player in 0..3 {
        assert_eq!(e.state.players[player].life, 20);
    }
}

#[test]
fn q185_mass_sweeps_use_controller_relative_opponent_scope() {
    let mut e = engine_three(185_042_001);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opp_one = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let opp_two = inject_creature_with_stats(&mut e, 2, "grizzly_bears", 2, 2);
    let spell = cast_spell_card(&mut e, "blazing_volley", mana(0, 0, 0, 1, 0, 0));
    assert_eq!(e.state.objects[&own].damage, 0);
    assert_eq!(e.state.objects[&opp_one].damage, 1);
    assert_eq!(e.state.objects[&opp_two].damage, 1);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    for player in 0..3 {
        assert_eq!(e.state.players[player].life, 20);
    }
}

// ============================================================================
// Family 2: ETB modal creatures
// ============================================================================

struct EtbModalCase {
    id: &'static str,
    cost: ManaGift,
    body: (u32, u32),
    flying: bool,
    mode0_targets_self: bool,
}

fn etb_modal_cases() -> [EtbModalCase; 5] {
    [
        EtbModalCase {
            id: "aven_surveyor",
            cost: mana(0, 2, 0, 0, 0, 3),
            body: (2, 2),
            flying: true,
            mode0_targets_self: false,
        },
        EtbModalCase {
            id: "federation_probe",
            cost: mana(0, 1, 0, 0, 0, 0),
            body: (1, 1),
            flying: true,
            mode0_targets_self: true,
        },
        EtbModalCase {
            id: "inquisitor_exarch",
            cost: mana(2, 0, 0, 0, 0, 0),
            body: (2, 2),
            flying: false,
            mode0_targets_self: false,
        },
        EtbModalCase {
            id: "pollenbright_druid",
            cost: mana(0, 0, 0, 0, 1, 1),
            body: (1, 1),
            flying: false,
            mode0_targets_self: true,
        },
        EtbModalCase {
            id: "trusty_retriever",
            cost: mana(1, 0, 0, 0, 0, 3),
            body: (2, 3),
            flying: false,
            mode0_targets_self: false,
        },
    ]
}

#[test]
fn q185_etb_modal_creatures_cast_at_exact_costs_and_print_printed_bodies() {
    for (index, case) in etb_modal_cases().into_iter().enumerate() {
        let mut e = engine(185_043_000 + index as u64);
        let _own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opponent_zones = zone_counts(&e, 1);
        let (source, offer) = cast_and_wait_for_etb_trigger(&mut e, case.id, case.cost);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body before mode resolution",
            case.id
        );
        assert_eq!(
            e.effective_has_keyword(source, Keyword::Flying),
            case.flying,
            "{}: printed flying presence",
            case.id
        );
        assert_eq!(offer.modes.len(), 2, "{}: two printed modes", case.id);
        assert!(
            offer.modes[0].selectable,
            "{}: first mode selectable",
            case.id
        );
        if case.id == "trusty_retriever" {
            assert!(
                !offer.modes[1].selectable,
                "empty graveyard makes the artifact/enchantment mode unavailable"
            );
        }
        let targets = if case.mode0_targets_self {
            target_object(source)
        } else {
            vec![]
        };
        semantic::accepted(&mut e, 0, &choose_trigger_mode(0, targets));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert_eq!(
            zone_counts(&e, 1),
            opponent_zones,
            "{}: opponent zones",
            case.id
        );
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
    }
}

#[test]
fn q185_aven_surveyor_modes_and_fixed_choice_policies() {
    // Mode 0: self +1/+1 counter.
    let mut e = engine(185_044_001);
    let (aven, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "aven_surveyor", mana(0, 2, 0, 0, 0, 3));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(0, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&aven].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        (e.effective_power(aven), e.effective_toughness(aven)),
        (Some(3), Some(3))
    );

    // Mode 1: one creature target; land and player are rejected.
    let mut e = engine(185_044_002);
    let opp_bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let opp_land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let (aven, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "aven_surveyor", mana(0, 2, 0, 0, 0, 3));
    assert!(e
        .apply_scenario_command(0, &choose_trigger_mode(1, target_object(opp_land)))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &choose_trigger_mode(1, player_target(1)))
        .is_err());
    assert_eq!(e.state.pending_triggers.len(), 1);
    semantic::accepted(&mut e, 0, &choose_trigger_mode(1, target_object(opp_bear)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&opp_bear].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&opp_bear));
    assert_eq!(e.state.objects[&aven].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&opp_land].zone, Zone::Battlefield);

    // Mode 1 may target the Surveyor itself.
    let mut e = engine(185_044_003);
    let (aven, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "aven_surveyor", mana(0, 2, 0, 0, 0, 3));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(1, target_object(aven)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&aven].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&aven));

    // Pinned 2014-11-24: mode is fixed once on the stack and still resolves if the source leaves.
    let mut e = engine(185_044_004);
    let opp_bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let (aven, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "aven_surveyor", mana(0, 2, 0, 0, 0, 3));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(1, target_object(opp_bear)));
    assert!(e
        .apply_scenario_command(0, &choose_trigger_mode(0, vec![]))
        .is_err());
    move_permanent_to_graveyard(&mut e, 0, aven);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&aven].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_bear].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&opp_bear));
}

#[test]
fn q185_federation_probe_pumps_or_surveils_with_private_choice() {
    // Pump mode on own creature, then expiry at cleanup.
    let mut e = engine(185_045_001);
    let own_target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opp_bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let (probe, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "federation_probe", mana(0, 1, 0, 0, 0, 0));
    semantic::accepted(
        &mut e,
        0,
        &choose_trigger_mode(0, target_object(own_target)),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (
            e.effective_power(own_target),
            e.effective_toughness(own_target)
        ),
        (Some(3), Some(3))
    );
    assert_eq!(
        (e.effective_power(opp_bear), e.effective_toughness(opp_bear)),
        (Some(2), Some(2))
    );
    assert_eq!(
        (e.effective_power(probe), e.effective_toughness(probe)),
        (Some(1), Some(1))
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (
            e.effective_power(own_target),
            e.effective_toughness(own_target)
        ),
        (Some(2), Some(2)),
        "the +1/+1 expires at cleanup"
    );
    assert_eq!(
        (e.effective_power(probe), e.effective_toughness(probe)),
        (Some(1), Some(1))
    );

    // Pump mode may target an opponent's creature (target creature, not controlled creature).
    let mut e = engine(185_045_002);
    let opp_target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let (_probe, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "federation_probe", mana(0, 1, 0, 0, 0, 0));
    semantic::accepted(
        &mut e,
        0,
        &choose_trigger_mode(0, target_object(opp_target)),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (
            e.effective_power(opp_target),
            e.effective_toughness(opp_target)
        ),
        (Some(3), Some(3))
    );

    // Surveil 1: private library look with top-card graveyard choice.
    let mut e = engine(185_045_003);
    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears"]);
    let library_before = e.state.players[0].library.len();
    let (_probe, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "federation_probe", mana(0, 1, 0, 0, 0, 0));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(1, vec![]));
    let resolving = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&resolving).expect("surveil choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 1));
    assert_eq!(choice.candidate_object_ids, vec![top[0]]);
    assert!(choice.public_reveal.is_none(), "surveil is private");
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![top[0]]));
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.players[0].library.front().copied(), Some(top[1]));
    assert!(e.state.pending_resolution.is_none());

    // Surveil 1 may keep the top card on top.
    let mut e = engine(185_045_004);
    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears"]);
    let library_before = e.state.players[0].library.len();
    let (_probe, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "federation_probe", mana(0, 1, 0, 0, 0, 0));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(1, vec![]));
    let resolving = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&resolving).expect("surveil choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![]));
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Library);
    assert_eq!(e.state.players[0].library.len(), library_before);
    assert_eq!(e.state.players[0].library.front().copied(), Some(top[0]));
}

#[test]
fn q185_inquisitor_exarch_scopes_printed_life_modes() {
    let mut e = engine(185_046_001);
    let (_exarch, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "inquisitor_exarch", mana(2, 0, 0, 0, 0, 0));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(0, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 22);
    assert_eq!(e.state.players[1].life, 20);

    let mut e = engine(185_046_002);
    let opp_creature = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let (_exarch, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "inquisitor_exarch", mana(2, 0, 0, 0, 0, 0));
    assert!(e
        .apply_scenario_command(0, &choose_trigger_mode(1, player_target(0)))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &choose_trigger_mode(1, target_object(opp_creature)))
        .is_err());
    semantic::accepted(&mut e, 0, &choose_trigger_mode(1, player_target(1)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 18);
    assert_eq!(e.state.objects[&opp_creature].zone, Zone::Battlefield);
}

#[test]
fn q185_pollenbright_druid_counter_and_proliferate_rulings() {
    // Counter mode targets any creature and rejects a noncreature.
    let mut e = engine(185_047_001);
    let opp_bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let own_land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let (druid, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "pollenbright_druid", mana(0, 0, 0, 0, 1, 1));
    assert!(e
        .apply_scenario_command(0, &choose_trigger_mode(0, target_object(own_land)))
        .is_err());
    semantic::accepted(&mut e, 0, &choose_trigger_mode(0, target_object(opp_bear)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&opp_bear].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        (e.effective_power(opp_bear), e.effective_toughness(opp_bear)),
        (Some(3), Some(3))
    );
    assert_eq!(
        e.state.objects[&druid].counter_count(CounterKind::PlusOnePlusOne),
        0
    );

    // Proliferate adds one of every existing counter kind to any chosen permanent/player,
    // including opponents, while unchosen recipients are untouched.
    let mut e = engine(185_047_002);
    let own_bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opp_crow = inject_creature_with_stats(&mut e, 1, "storm_crow", 1, 2);
    let multi_kind = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    for (object, counters) in [
        (&own_bear, vec![(CounterKind::PlusOnePlusOne, 1)]),
        (&opp_crow, vec![(CounterKind::PlusOnePlusOne, 1)]),
        (
            &multi_kind,
            vec![(CounterKind::PlusOnePlusOne, 1), (CounterKind::Charge, 1)],
        ),
    ] {
        let obj = e.state.objects.get_mut(object).expect("counter bearer");
        for (kind, count) in counters {
            obj.counters.insert(kind, count);
        }
    }
    let grave_bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    e.state
        .objects
        .get_mut(&grave_bear)
        .expect("graveyard counter bearer")
        .counters
        .insert(CounterKind::PlusOnePlusOne, 1);
    let p0 = e.state.player_idx(0).expect("p0");
    let p1 = e.state.player_idx(1).expect("p1");
    let poisoned = CounterKind::Poison;
    e.state.players[p0].counters.insert(poisoned, 1);
    e.state.players[p1].counters.insert(poisoned, 1);
    let (druid, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "pollenbright_druid", mana(0, 0, 0, 0, 1, 1));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(1, vec![]));
    let resolving = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&resolving).expect("proliferate choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::Proliferate);
    assert_eq!(choice.deciding_player_id, 0);
    assert!(
        !choice.candidate_object_ids.contains(&grave_bear),
        "a counter-bearing card in a graveyard is not a Proliferate candidate (2023-02-04 ruling)"
    );
    assert!(
        e.apply_scenario_command(
            0,
            &choose_proliferate_objects_and_players(vec![grave_bear], vec![]),
        )
        .is_err(),
        "submitting a nonbattlefield card as a Proliferate recipient is rejected"
    );
    assert!(
        e.state.pending_resolution.is_some(),
        "the rejected submission leaves the Proliferate prompt pending"
    );
    assert_eq!(
        e.state.objects[&grave_bear].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    semantic::accepted(
        &mut e,
        0,
        &choose_proliferate_objects_and_players(vec![opp_crow, multi_kind], vec![1]),
    );
    assert_eq!(
        e.state.objects[&opp_crow].counter_count(CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(
        e.state.objects[&multi_kind].counter_count(CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(
        e.state.objects[&multi_kind].counter_count(CounterKind::Charge),
        2
    );
    assert_eq!(
        e.state.objects[&own_bear].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(e.state.players[p0].counters.get(&poisoned), Some(&1));
    assert_eq!(e.state.players[p1].counters.get(&poisoned), Some(&2));
    assert_eq!(e.state.objects[&druid].zone, Zone::Battlefield);

    // Choosing zero recipients is legal and changes no counters.
    let mut e = engine(185_047_003);
    let bearer = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    e.state
        .objects
        .get_mut(&bearer)
        .expect("bearer")
        .counters
        .insert(CounterKind::PlusOnePlusOne, 1);
    let (_druid, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "pollenbright_druid", mana(0, 0, 0, 0, 1, 1));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(1, vec![]));
    let resolving = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&resolving).expect("proliferate choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::Proliferate);
    semantic::accepted(
        &mut e,
        0,
        &choose_proliferate_objects_and_players(vec![], vec![]),
    );
    assert_eq!(
        e.state.objects[&bearer].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q185_trusty_retriever_graveyard_targets_and_mode_availability() {
    let mut e = engine(185_048_001);
    let own_artifact = inject_graveyard_card(&mut e, 0, "short_sword");
    let own_creature = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let own_enchantment = inject_graveyard_card(&mut e, 0, "fervor");
    let opp_artifact = inject_graveyard_card(&mut e, 1, "short_sword");
    let (retriever, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "trusty_retriever", mana(1, 0, 0, 0, 0, 3));
    assert!(e
        .apply_scenario_command(0, &choose_trigger_mode(1, graveyard_target(own_creature)))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &choose_trigger_mode(1, graveyard_target(opp_artifact)))
        .is_err());
    semantic::accepted(
        &mut e,
        0,
        &choose_trigger_mode(1, graveyard_target(own_artifact)),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own_artifact].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&own_artifact));
    assert_eq!(e.state.objects[&own_creature].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&own_enchantment].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&retriever].zone, Zone::Battlefield);

    let mut e = engine(185_048_002);
    let own_enchantment = inject_graveyard_card(&mut e, 0, "fervor");
    let (_retriever, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "trusty_retriever", mana(1, 0, 0, 0, 0, 3));
    semantic::accepted(
        &mut e,
        0,
        &choose_trigger_mode(1, graveyard_target(own_enchantment)),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own_enchantment].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&own_enchantment));

    let mut e = engine(185_048_003);
    let own_creature = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let (retriever, offer) =
        cast_and_wait_for_etb_trigger(&mut e, "trusty_retriever", mana(1, 0, 0, 0, 0, 3));
    let selectable: Vec<(u32, bool)> = offer
        .modes
        .iter()
        .map(|mode| (mode.mode_index, mode.selectable))
        .collect();
    assert_eq!(selectable, vec![(0, true), (1, false)]);
    assert!(e
        .apply_scenario_command(0, &choose_trigger_mode(1, vec![]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &choose_trigger_mode(1, graveyard_target(own_creature)))
        .is_err());
    semantic::accepted(&mut e, 0, &choose_trigger_mode(0, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&retriever].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        (
            e.effective_power(retriever),
            e.effective_toughness(retriever)
        ),
        (Some(3), Some(4))
    );
}

// ============================================================================
// Family 3: "choose one or both" modal spells
// ============================================================================

#[test]
fn q185_applied_biomancy_applies_printed_pump_and_bounce_modes() {
    let mut e = engine(185_050_001);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opp = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let spell = cast_modal_card(
        &mut e,
        "applied_biomancy",
        mana(0, 1, 0, 0, 1, 0),
        vec![(0, target_object(opp))],
    );
    assert_eq!(
        (e.effective_power(opp), e.effective_toughness(opp)),
        (Some(3), Some(3))
    );
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(2))
    );
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(opp), e.effective_toughness(opp)),
        (Some(2), Some(2)),
        "the +1/+1 lasts only until end of turn"
    );

    let mut e = engine(185_050_002);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opp = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let _spell = cast_modal_card(
        &mut e,
        "applied_biomancy",
        mana(0, 1, 0, 0, 1, 0),
        vec![(1, target_object(opp))],
    );
    assert_eq!(e.state.objects[&opp].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&opp));
    assert_eq!(e.state.objects[&own].zone, Zone::Battlefield);

    let mut e = engine(185_050_003);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opp = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let _spell = cast_modal_card(
        &mut e,
        "applied_biomancy",
        mana(0, 1, 0, 0, 1, 0),
        vec![(0, target_object(own)), (1, target_object(opp))],
    );
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(3), Some(3))
    );
    assert_eq!(e.state.objects[&opp].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&opp));

    let mut e = engine(185_050_004);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let _spell = cast_modal_card(
        &mut e,
        "applied_biomancy",
        mana(0, 1, 0, 0, 1, 0),
        vec![(0, target_object(own)), (1, target_object(own))],
    );
    assert_eq!(e.state.objects[&own].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&own));

    let mut e = engine(185_050_005);
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let spell_oid = inject_card_into_hand(&mut e, 0, "applied_biomancy");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 1, 0));
    let slot = hand_index_for_card(&e, 0, "applied_biomancy");
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, target_object(land))]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, target_object(land))]))
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(
                slot,
                vec![(0, target_object(land)), (1, target_object(land))]
            ),
        )
        .is_err());
    assert_eq!(e.state.objects[&spell_oid].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q185_vandalize_destroys_printed_targets_and_rejects_illegal_types() {
    let mut e = engine(185_051_001);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let spell = cast_modal_card(
        &mut e,
        "vandalize",
        mana(0, 0, 0, 1, 0, 4),
        vec![(0, target_object(artifact))],
    );
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);

    let mut e = engine(185_051_002);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let spell = cast_modal_card(
        &mut e,
        "vandalize",
        mana(0, 0, 0, 1, 0, 4),
        vec![(1, target_object(land))],
    );
    assert_eq!(e.state.objects[&land].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);

    let mut e = engine(185_051_003);
    let artifact_land = inject_permanent_on_battlefield(&mut e, 1, "seat_of_the_synod");
    let _spell = cast_modal_card(
        &mut e,
        "vandalize",
        mana(0, 0, 0, 1, 0, 4),
        vec![
            (0, target_object(artifact_land)),
            (1, target_object(artifact_land)),
        ],
    );
    assert_eq!(e.state.objects[&artifact_land].zone, Zone::Graveyard);

    let mut e = engine(185_051_004);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let spell_oid = inject_card_into_hand(&mut e, 0, "vandalize");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 4));
    let slot = hand_index_for_card(&e, 0, "vandalize");
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, target_object(land))]))
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(1, target_object(artifact))])
        )
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, vec![])]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, vec![])]))
        .is_err());
    assert_eq!(e.state.objects[&spell_oid].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);
}

#[test]
fn q185_fortuitous_find_and_remember_the_fallen_return_printed_graveyard_filters() {
    // Fortuitous Find artifact mode rejects a creature card and an opponent's graveyard.
    let mut e = engine(185_052_001);
    let artifact_gy = inject_graveyard_card(&mut e, 0, "short_sword");
    let creature_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opp_artifact_gy = inject_graveyard_card(&mut e, 1, "short_sword");
    let spell_oid = inject_card_into_hand(&mut e, 0, "fortuitous_find");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "fortuitous_find");
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(0, graveyard_target(creature_gy))]),
        )
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(1, graveyard_target(artifact_gy))]),
        )
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(0, graveyard_target(opp_artifact_gy))]),
        )
        .is_err());
    assert_eq!(e.state.objects[&spell_oid].zone, Zone::Hand);
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(slot, vec![(0, graveyard_target(artifact_gy))]),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&artifact_gy].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&artifact_gy));
    assert_eq!(e.state.objects[&creature_gy].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_artifact_gy].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&spell_oid].zone, Zone::Graveyard);

    // Creature mode returns only the creature card; both modes return both.
    let mut e = engine(185_052_002);
    let artifact_gy = inject_graveyard_card(&mut e, 0, "short_sword");
    let creature_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let _spell = cast_modal_card(
        &mut e,
        "fortuitous_find",
        mana(0, 0, 1, 0, 0, 2),
        vec![(1, graveyard_target(creature_gy))],
    );
    assert_eq!(e.state.objects[&creature_gy].zone, Zone::Hand);
    assert_eq!(e.state.objects[&artifact_gy].zone, Zone::Graveyard);

    let mut e = engine(185_052_003);
    let artifact_gy = inject_graveyard_card(&mut e, 0, "short_sword");
    let creature_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let _spell = cast_modal_card(
        &mut e,
        "fortuitous_find",
        mana(0, 0, 1, 0, 0, 2),
        vec![
            (0, graveyard_target(artifact_gy)),
            (1, graveyard_target(creature_gy)),
        ],
    );
    assert_eq!(e.state.objects[&artifact_gy].zone, Zone::Hand);
    assert_eq!(e.state.objects[&creature_gy].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&artifact_gy));
    assert!(e.state.players[0].hand.contains(&creature_gy));

    // Remember the Fallen returns both printed card types in printed mode order.
    let mut e = engine(185_052_004);
    let artifact_gy = inject_graveyard_card(&mut e, 0, "short_sword");
    let creature_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opp_creature_gy = inject_graveyard_card(&mut e, 1, "llanowar_elves");
    let spell_oid = inject_card_into_hand(&mut e, 0, "remember_the_fallen");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "remember_the_fallen");
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(0, graveyard_target(artifact_gy))]),
        )
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(1, graveyard_target(creature_gy))]),
        )
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(0, graveyard_target(opp_creature_gy))]),
        )
        .is_err());
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(
            slot,
            vec![
                (0, graveyard_target(creature_gy)),
                (1, graveyard_target(artifact_gy)),
            ],
        ),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&creature_gy].zone, Zone::Hand);
    assert_eq!(e.state.objects[&artifact_gy].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&creature_gy));
    assert!(e.state.players[0].hand.contains(&artifact_gy));
    assert_eq!(e.state.objects[&opp_creature_gy].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&spell_oid].zone, Zone::Graveyard);

    // Pinned 2011-06-01 ruling: both modes chosen, only one target still legal at resolution.
    let mut e = engine(185_052_005);
    let artifact_gy = inject_graveyard_card(&mut e, 0, "short_sword");
    let creature_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "remember_the_fallen");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "remember_the_fallen");
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(
            slot,
            vec![
                (0, graveyard_target(creature_gy)),
                (1, graveyard_target(artifact_gy)),
            ],
        ),
    );
    move_graveyard_card_to_exile(&mut e, 0, creature_gy);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&artifact_gy].zone,
        Zone::Hand,
        "the still-legal artifact mode returns its card"
    );
    assert_eq!(
        e.state.objects[&creature_gy].zone,
        Zone::Exile,
        "the stale creature mode does nothing"
    );
    assert!(!e.state.players[0].hand.contains(&creature_gy));

    // Each mode alone is legal and returns only its printed card type; the committed cast
    // fixes the single chosen mode on the stack (2011-06-01 ruling).
    let mut e = engine(185_052_006);
    let artifact_gy = inject_graveyard_card(&mut e, 0, "short_sword");
    let creature_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opp_creature_gy = inject_graveyard_card(&mut e, 1, "llanowar_elves");
    inject_card_into_hand(&mut e, 0, "remember_the_fallen");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "remember_the_fallen");
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(slot, vec![(0, graveyard_target(creature_gy))]),
    );
    let stack = e
        .state
        .stack
        .last()
        .expect("Remember the Fallen on the stack");
    assert_eq!(
        stack.chosen_modes.len(),
        1,
        "only the announced mode is committed on the stack"
    );
    assert_eq!(stack.chosen_modes[0].mode_id.as_str(), "return_creature");
    assert_eq!(stack.chosen_modes[0].targets.len(), 1);
    assert_eq!(stack.chosen_modes[0].targets[0].object_id, creature_gy);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&creature_gy].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&creature_gy));
    assert_eq!(e.state.objects[&artifact_gy].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_creature_gy].zone, Zone::Graveyard);
    assert!(!e.state.players[0].hand.contains(&artifact_gy));

    let mut e = engine(185_052_007);
    let artifact_gy = inject_graveyard_card(&mut e, 0, "short_sword");
    let creature_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opp_artifact_gy = inject_graveyard_card(&mut e, 1, "short_sword");
    let _spell = cast_modal_card(
        &mut e,
        "remember_the_fallen",
        mana(1, 0, 0, 0, 0, 2),
        vec![(1, graveyard_target(artifact_gy))],
    );
    assert_eq!(e.state.objects[&artifact_gy].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&artifact_gy));
    assert_eq!(e.state.objects[&creature_gy].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_artifact_gy].zone, Zone::Graveyard);
}

#[test]
fn q185_soul_manipulation_counters_only_creature_spells_and_chooses_targets_simultaneously() {
    // Mode 0 alone counters a targeted creature spell.
    let mut e = engine(185_053_001);
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 1, 1, 0, 1, 2));
    let bear_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    semantic::accepted(&mut e, 0, &cast_spell(bear_slot, vec![]));
    let creature_spell = e.state.stack.last().expect("creature spell").id;
    inject_card_into_hand(&mut e, 0, "soul_manipulation");
    let soul_slot = hand_index_for_card(&e, 0, "soul_manipulation");
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(soul_slot, vec![(0, stack_target(creature_spell))]),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&creature_spell].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
    assert!(e.state.players[0].graveyard.contains(&creature_spell));

    // Mode 0 rejects a noncreature spell target atomically.
    let mut e = engine(185_053_002);
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, mana(0, 1, 1, 1, 0, 2));
    let bolt_slot = hand_index_for_card(&e, 0, "lightning_bolt");
    semantic::accepted(&mut e, 0, &cast_spell(bolt_slot, target_player(1)));
    let bolt_spell = e.state.stack.last().expect("bolt spell").id;
    let soul_oid = inject_card_into_hand(&mut e, 0, "soul_manipulation");
    let soul_slot = hand_index_for_card(&e, 0, "soul_manipulation");
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(soul_slot, vec![(0, stack_target(bolt_spell))]),
        )
        .is_err());
    assert_eq!(e.state.objects[&soul_oid].zone, Zone::Hand);
    assert_eq!(e.state.stack.len(), 1);
    assert_eq!(e.state.stack.last().expect("bolt remains").id, bolt_spell);

    // Mode 1 alone returns an own-graveyard creature card; wrong types/owners are rejected.
    let mut e = engine(185_053_003);
    let own_creature_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let own_artifact_gy = inject_graveyard_card(&mut e, 0, "short_sword");
    let opp_creature_gy = inject_graveyard_card(&mut e, 1, "llanowar_elves");
    let spell_oid = inject_card_into_hand(&mut e, 0, "soul_manipulation");
    give_mana(&mut e, 0, mana(0, 1, 1, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "soul_manipulation");
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![]))
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(1, graveyard_target(own_artifact_gy))]),
        )
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(1, graveyard_target(opp_creature_gy))]),
        )
        .is_err());
    assert_eq!(e.state.objects[&spell_oid].zone, Zone::Hand);
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(slot, vec![(1, graveyard_target(own_creature_gy))]),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&own_creature_gy].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&own_creature_gy));
    assert_eq!(e.state.objects[&own_artifact_gy].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_creature_gy].zone, Zone::Graveyard);

    // Both modes: targets are chosen simultaneously, so the countered creature card is not
    // the graveyard target; the other graveyard creature card is returned.
    let mut e = engine(185_053_004);
    let own_gy = inject_graveyard_card(&mut e, 0, "llanowar_elves");
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 1, 1, 0, 1, 2));
    let bear_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    semantic::accepted(&mut e, 0, &cast_spell(bear_slot, vec![]));
    let creature_spell = e.state.stack.last().expect("creature spell").id;
    inject_card_into_hand(&mut e, 0, "soul_manipulation");
    let soul_slot = hand_index_for_card(&e, 0, "soul_manipulation");
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(
                soul_slot,
                vec![
                    (0, stack_target(creature_spell)),
                    (1, graveyard_target(creature_spell)),
                ],
            ),
        )
        .is_err());
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(
            soul_slot,
            vec![
                (0, stack_target(creature_spell)),
                (1, graveyard_target(own_gy)),
            ],
        ),
    );
    assert_eq!(e.state.stack.len(), 2);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&creature_spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&own_gy].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&own_gy));
    assert!(!e.state.players[0].hand.iter().any(|id| e
        .state
        .objects
        .get(id)
        .is_some_and(|obj| obj.card_id == "grizzly_bears")));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q185_modal_one_or_both_stale_targets_keep_the_other_mode() {
    // Applied Biomancy: stale pump target leaves; bounce mode still returns its creature.
    let mut e = engine(185_054_001);
    let pump_target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bounce_target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "applied_biomancy");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 1, 0));
    let slot = hand_index_for_card(&e, 0, "applied_biomancy");
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(
            slot,
            vec![
                (0, target_object(pump_target)),
                (1, target_object(bounce_target)),
            ],
        ),
    );
    move_permanent_to_graveyard(&mut e, 0, pump_target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bounce_target].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&bounce_target));
    assert_eq!(e.state.objects[&pump_target].zone, Zone::Graveyard);

    // Applied Biomancy: stale bounce target leaves; pump mode still applies.
    let mut e = engine(185_054_002);
    let pump_target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bounce_target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "applied_biomancy");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 1, 0));
    let slot = hand_index_for_card(&e, 0, "applied_biomancy");
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(
            slot,
            vec![
                (0, target_object(pump_target)),
                (1, target_object(bounce_target)),
            ],
        ),
    );
    move_permanent_to_graveyard(&mut e, 1, bounce_target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (
            e.effective_power(pump_target),
            e.effective_toughness(pump_target)
        ),
        (Some(3), Some(3))
    );
    assert_eq!(e.state.objects[&bounce_target].zone, Zone::Graveyard);

    // Vandalize: stale land target leaves; artifact mode still destroys its artifact.
    let mut e = engine(185_054_003);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let bystander_land = inject_permanent_on_battlefield(&mut e, 1, "island");
    inject_card_into_hand(&mut e, 0, "vandalize");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 4));
    let slot = hand_index_for_card(&e, 0, "vandalize");
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(
            slot,
            vec![(0, target_object(artifact)), (1, target_object(land))],
        ),
    );
    move_permanent_to_graveyard(&mut e, 1, land);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&land].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&bystander_land].zone, Zone::Battlefield);

    // Fortuitous Find: stale artifact graveyard target leaves; creature mode still returns.
    let mut e = engine(185_054_004);
    let artifact_gy = inject_graveyard_card(&mut e, 0, "short_sword");
    let creature_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "fortuitous_find");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "fortuitous_find");
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(
            slot,
            vec![
                (0, graveyard_target(artifact_gy)),
                (1, graveyard_target(creature_gy)),
            ],
        ),
    );
    move_graveyard_card_to_exile(&mut e, 0, artifact_gy);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&creature_gy].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&creature_gy));
    assert_eq!(e.state.objects[&artifact_gy].zone, Zone::Exile);

    // Soul Manipulation: stale graveyard return target leaves; creature spell still countered.
    let mut e = engine(185_054_005);
    let own_gy = inject_graveyard_card(&mut e, 0, "llanowar_elves");
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 1, 1, 0, 1, 2));
    let bear_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    semantic::accepted(&mut e, 0, &cast_spell(bear_slot, vec![]));
    let creature_spell = e.state.stack.last().expect("creature spell").id;
    inject_card_into_hand(&mut e, 0, "soul_manipulation");
    let soul_slot = hand_index_for_card(&e, 0, "soul_manipulation");
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(
            soul_slot,
            vec![
                (0, stack_target(creature_spell)),
                (1, graveyard_target(own_gy)),
            ],
        ),
    );
    move_graveyard_card_to_exile(&mut e, 0, own_gy);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&creature_spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&own_gy].zone, Zone::Exile);
    assert!(!e.state.players[0].hand.contains(&own_gy));
}

// ============================================================================
// Shared exact-cost rejection across all 17 admitted cards
// ============================================================================

#[test]
fn q185_all_cards_reject_underfunded_casts_atomically() {
    let non_modal_cards = [
        ("blazing_volley", mana(0, 0, 0, 1, 0, 0)),
        ("creeping_corrosion", mana(0, 0, 0, 0, 2, 2)),
        ("damnation", mana(0, 0, 2, 0, 0, 2)),
        ("final_judgment", mana(2, 0, 0, 0, 0, 4)),
        ("guan_yus_1,000-li_march", mana(2, 0, 0, 0, 0, 4)),
        ("morningtide", mana(1, 0, 0, 0, 0, 1)),
        ("ritual_of_soot", mana(0, 0, 2, 0, 0, 2)),
        ("aven_surveyor", mana(0, 2, 0, 0, 0, 3)),
        ("federation_probe", mana(0, 1, 0, 0, 0, 0)),
        ("inquisitor_exarch", mana(2, 0, 0, 0, 0, 0)),
        ("pollenbright_druid", mana(0, 0, 0, 0, 1, 1)),
        ("trusty_retriever", mana(1, 0, 0, 0, 0, 3)),
    ];
    for (index, (card, payment)) in non_modal_cards.into_iter().enumerate() {
        let mut e = engine(185_060_000 + index as u64);
        let card_oid = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, 0, underfunded(payment));
        let before = pool(&e, 0);
        let slot = hand_index_for_card(&e, 0, card);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{card}: underfunded cast rejected"
        );
        assert_eq!(pool(&e, 0), before, "{card}: no mana spent");
        assert_eq!(e.state.objects[&card_oid].zone, Zone::Hand, "{card}");
        assert!(e.state.stack.is_empty(), "{card}");
        assert_eq!(e.state.players[0].life, 20, "{card}");
        assert_eq!(e.state.players[1].life, 20, "{card}");
        assert!(
            !e.state.players[0].battlefield.iter().any(|oid| e
                .state
                .objects
                .get(oid)
                .is_some_and(|obj| obj.card_id == card)),
            "{card}: not on battlefield"
        );
    }

    let modal_cards = [
        ("applied_biomancy", mana(0, 1, 0, 0, 1, 0)),
        ("fortuitous_find", mana(0, 0, 1, 0, 0, 2)),
        ("remember_the_fallen", mana(1, 0, 0, 0, 0, 2)),
        ("soul_manipulation", mana(0, 1, 1, 0, 0, 1)),
        ("vandalize", mana(0, 0, 0, 1, 0, 4)),
    ];
    for (index, (card, payment)) in modal_cards.into_iter().enumerate() {
        let mut e = engine(185_061_000 + index as u64);
        let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let graveyard_card = inject_graveyard_card(&mut e, 0, "grizzly_bears");
        let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
        let modes = match card {
            "applied_biomancy" => vec![(0, target_object(creature))],
            "fortuitous_find" => vec![(1, graveyard_target(graveyard_card))],
            "remember_the_fallen" => vec![(0, graveyard_target(graveyard_card))],
            "soul_manipulation" => vec![(1, graveyard_target(graveyard_card))],
            "vandalize" => vec![(0, target_object(artifact))],
            _ => unreachable!(),
        };
        let card_oid = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, 0, underfunded(payment));
        let before = pool(&e, 0);
        let slot = hand_index_for_card(&e, 0, card);
        assert!(
            e.apply_scenario_command(0, &cast_modal_spell(slot, modes))
                .is_err(),
            "{card}: underfunded modal cast rejected"
        );
        assert_eq!(pool(&e, 0), before, "{card}: no mana spent");
        assert_eq!(e.state.objects[&card_oid].zone, Zone::Hand, "{card}");
        assert!(e.state.stack.is_empty(), "{card}");
        assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield, "{card}");
        assert_eq!(
            e.state.objects[&graveyard_card].zone,
            Zone::Graveyard,
            "{card}"
        );
        assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield, "{card}");
        assert_eq!(e.state.players[0].life, 20, "{card}");
        assert_eq!(e.state.players[1].life, 20, "{card}");
    }
}
