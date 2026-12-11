//! Actual-card scenarios for the queue-v127 three-family batch.
//!
//! * `q127-01-aura-remainder`: Hypervolt Grasp, Mire Blight, Mortal Wound, Encrust;
//! * `q127-02-regenerate-riders`: Child of Gaea, Darkling Stalker, Jungle Troll,
//!   Patchwork Gnomes, Slith Bloodletter, Tunneler Wurm;
//! * `q127-03-surveil-cohort`: Sinister Starfish, Sultai Ascendancy, Think Tank.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 113.7a/113.10a, 115.1, 118.3, 118.12, 120.4b, 121.1, 122.1, 302.6, 303.4a, 400.7, 502.3,
//! 503.1, 510.1-510.2, 514.2, 602.1/602.2, 603.2, 608.2b, 608.2c, 611.2a, 611.3, 613.4c,
//! 701.19a-b, 701.25, 702.19a-b, 704.5f and 704.5m.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ChoiceKind, ResolutionChoiceDecision, RuledCommand, SubmitResolutionChoice,
};

// ============================================================================
// Shared helpers
// ============================================================================

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("forest", opposing),
    ]);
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

fn gift(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn activate_with_costs_for(
    e: &GameEngine,
    permanent_id: u32,
    ability_index: u32,
    targets: Vec<rv1::TargetRef>,
    cost_selections: Vec<rv1::CostSelection>,
) -> RuledCommand {
    let mut command =
        activate_ability_with_costs(permanent_id, ability_index, targets, cost_selections);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.expected_zone_change_generation = e
        .state
        .zone_change_generation
        .get(&permanent_id)
        .copied()
        .unwrap_or(0);
    command
}

fn cast_aura(e: &mut GameEngine, card: &str, mana: ManaGift, target: u32) -> u32 {
    give_mana(e, 0, mana);
    inject_card_into_hand(e, 0, card);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    resolve_entire_stack_two_player(e);
    battlefield_object_for_card(e, 0, card)
}

fn cast_instant_no_resolve(e: &mut GameEngine, card: &str, mana: ManaGift, target: u32) {
    give_mana(e, 0, mana);
    inject_card_into_hand(e, 0, card);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
}

fn select_branch(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            resolution_prompt_id: 0,
            decision: ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: index,
            ..Default::default()
        })),
    }
}

fn advance_to_player_upkeep(e: &mut GameEngine, player: i32) {
    for _ in 0..120 {
        let (actor, command) = match e.state.cleanup_discard_player {
            Some(cleanup_player) => {
                let player_index = e.state.player_idx(cleanup_player).expect("cleanup player");
                let excess = e.state.players[player_index].hand.len().saturating_sub(7);
                (
                    cleanup_player,
                    discard_cleanup_batch((0..excess as u32).collect()),
                )
            }
            None => (e.state.priority_player_id(), pass()),
        };
        e.apply_scenario_command(actor, &command)
            .expect("pass through turn");
        if e.state.active_player_id() == player
            && e.state.turn_step == tricerules_core::TurnStep::Upkeep
        {
            answer_trigger_order_in_engine_order(e);
            return;
        }
    }
    panic!("game did not reach player {player}'s upkeep");
}

fn enter_combat(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass begin combat");
}

fn seat_on_top(e: &mut GameEngine, card_ids: &[&str]) -> Vec<u32> {
    let oids: Vec<u32> = card_ids
        .iter()
        .map(|card_id| inject_library_card(e, 0, card_id))
        .collect();
    e.state.players[0].library.retain(|oid| !oids.contains(oid));
    for &oid in oids.iter().rev() {
        e.state.players[0].library.push_front(oid);
    }
    oids
}

fn no_public_reveal(batch: &rv1::RuledEventBatch) -> bool {
    !batch
        .events
        .iter()
        .any(|event| matches!(&event.ev, Some(rv1::ruled_event::Ev::CardsRevealed(_))))
}

// ============================================================================
// q127-01-aura-remainder
// ============================================================================

#[test]
fn q127_aura_canary_mire_blight_destroys_a_damaged_host() {
    let mut e = engine(127_010_001, &["mire_blight", "shock"], &[]);
    let host = inject_creature_with_stats(&mut e, 0, "hill_giant", 3, 3);
    let aura = cast_aura(&mut e, "mire_blight", gift(0, 0, 1, 0, 0, 0), host);
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(host)),
        "the Aura is attached"
    );
    assert_eq!(
        (e.effective_power(host), e.effective_toughness(host)),
        (Some(3), Some(3)),
        "Mire Blight does not modify the body"
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the printed {{B}} cost was paid exactly"
    );

    cast_targeted_instant_and_resolve(
        &mut e,
        0,
        "shock",
        gift(0, 0, 0, 1, 0, 0),
        target_object(host),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&host].zone,
        Zone::Graveyard,
        "the damage trigger destroys the damaged host"
    );
    assert_eq!(
        e.state.objects[&aura].zone,
        Zone::Graveyard,
        "the Aura follows its host"
    );
}

#[test]
fn q127_aura_mire_blight_trigger_survives_the_aura_leaving() {
    let mut e = engine(127_010_002, &["mire_blight", "shock", "naturalize"], &[]);
    let host = inject_creature_with_stats(&mut e, 0, "hill_giant", 3, 3);
    let aura = cast_aura(&mut e, "mire_blight", gift(0, 0, 1, 0, 0, 0), host);

    cast_instant_no_resolve(&mut e, "shock", gift(0, 0, 0, 1, 0, 0), host);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&host].damage, 2,
        "Shock resolved and the damage trigger is on the stack"
    );

    cast_instant_no_resolve(&mut e, "naturalize", gift(0, 0, 0, 0, 1, 1), aura);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&aura].zone,
        Zone::Graveyard,
        "Naturalize destroys the Aura before the damage trigger resolves"
    );

    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&host].zone,
        Zone::Graveyard,
        "the pinned ruling destroys the creature enchanted at trigger time"
    );
}

#[test]
fn q127_aura_mortal_wound_pays_green_and_triggers_on_noncombat_damage() {
    let mut e = engine(127_011_001, &["mortal_wound", "shock"], &[]);
    let host = inject_creature_with_stats(&mut e, 0, "hill_giant", 3, 3);
    let aura = cast_aura(&mut e, "mortal_wound", gift(0, 0, 0, 0, 1, 0), host);
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(host))
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the printed {{G}} cost was paid exactly"
    );

    cast_targeted_instant_and_resolve(
        &mut e,
        0,
        "shock",
        gift(0, 0, 0, 1, 0, 0),
        target_object(host),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&host].zone,
        Zone::Graveyard,
        "noncombat damage also triggers the destruction"
    );
    assert_eq!(e.state.objects[&aura].zone, Zone::Graveyard);
}

#[test]
fn q127_aura_hypervolt_grasp_grants_ping_and_returns_to_hand() {
    let mut e = engine(
        127_012_001,
        &["hypervolt_grasp", "grizzly_bears"],
        &["grizzly_bears"],
    );
    let host = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let aura = cast_aura(&mut e, "hypervolt_grasp", gift(0, 0, 0, 2, 0, 1), host);
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(host))
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the printed {{2}}{{R}} cost was paid exactly"
    );

    e.apply_scenario_command(
        0,
        &activate_ability_for(&e, host, 1, target_object(opposing)),
    )
    .expect("the enchanted creature activates the granted ping");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the granted ability has only the tap cost"
    );
    assert!(
        e.state.objects[&host].tapped,
        "the granted cost taps the host"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&opposing].damage, 1, "one printed damage");

    give_mana(&mut e, 1, gift(0, 1, 0, 0, 0, 1));
    e.apply_scenario_command(0, &pass())
        .expect("pass priority to the noncontroller");
    let before = format!("{:?}", e.state);
    assert!(
        e.apply_scenario_command(1, &activate_ability_for(&e, aura, 0, Vec::new()))
            .is_err(),
        "only the Aura's controller may return it"
    );
    assert_eq!(
        format!("{:?}", e.state),
        before,
        "the noncontroller activation is rejected atomically"
    );
    assert_eq!(
        pool(&e, 1),
        (0, 1, 0, 0, 0, 1),
        "the noncontroller's {{1}}{{U}} is unspent"
    );
    e.apply_scenario_command(1, &pass())
        .expect("return priority to the Aura's controller");

    give_mana(&mut e, 0, gift(0, 1, 0, 0, 0, 1));
    apply_ability(&mut e, 0, aura, 0, Vec::new()).expect("activate the return ability");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the printed {{1}}{{U}} return cost was paid exactly"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&aura].zone,
        Zone::Hand,
        "the Aura returns to its owner's hand"
    );
    e.state.objects.get_mut(&host).expect("host").tapped = false;
    assert!(
        e.apply_scenario_command(
            0,
            &activate_ability_for(&e, host, 1, target_object(opposing))
        )
        .is_err(),
        "the granted ability is gone with the Aura"
    );
}

#[test]
fn q127_aura_encrust_locks_artifacts_and_creatures() {
    let mut e = engine(
        127_013_001,
        &["encrust", "palladium_myr", "mana_prism"],
        &[],
    );
    let myr = move_ready_to_battlefield(&mut e, 0, "palladium_myr");
    let prism = move_ready_to_battlefield(&mut e, 0, "mana_prism");
    let creature_aura = cast_aura(&mut e, "encrust", gift(0, 2, 0, 0, 0, 1), myr);
    assert_eq!(
        e.state.objects[&creature_aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(myr)),
        "an artifact creature is a legal target"
    );
    assert_eq!(
        (e.effective_power(myr), e.effective_toughness(myr)),
        (Some(2), Some(2)),
        "the static characteristics are unchanged"
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the first printed {{1}}{{U}}{{U}} cost was paid exactly"
    );

    cast_aura(&mut e, "encrust", gift(0, 2, 0, 0, 0, 1), prism);
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the second printed {{1}}{{U}}{{U}} cost was paid exactly"
    );
    let artifact_aura = e.state.players[0]
        .battlefield
        .iter()
        .copied()
        .find(|oid| {
            e.state.objects[oid].card_id == "encrust"
                && e.state.objects[oid].attached_to
                    == Some(tricerules_core::AttachmentRecipient::Object(prism))
        })
        .expect("the second Encrust is attached to the artifact");
    assert_eq!(
        e.state.objects[&artifact_aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(prism)),
        "a noncreature artifact is a legal target"
    );
    assert!(
        e.apply_scenario_command(0, &activate_ability_for(&e, prism, 0, Vec::new()))
            .is_err(),
        "the enchanted artifact's activated mana ability is prohibited"
    );

    e.state.objects.get_mut(&myr).expect("Myr").tapped = true;
    advance_to_player_upkeep(&mut e, 0);
    assert!(
        e.state.objects[&myr].tapped,
        "the enchanted permanent does not untap during its controller's untap step"
    );
    e.state.objects.get_mut(&myr).expect("Myr").tapped = false;
    let before = format!("{:?}", e.state);
    assert!(
        e.apply_scenario_command(0, &activate_ability_for(&e, myr, 0, Vec::new()))
            .is_err(),
        "the enchanted creature's activated mana ability is prohibited"
    );
    assert_eq!(
        format!("{:?}", e.state),
        before,
        "the prohibited activation is rejected atomically"
    );

    let mut triggered = engine(127_013_003, &["encrust", "anodet_lurker", "murder"], &[]);
    let lurker = move_ready_to_battlefield(&mut triggered, 0, "anodet_lurker");
    cast_aura(&mut triggered, "encrust", gift(0, 2, 0, 0, 0, 1), lurker);
    let life = triggered.state.players[0].life;
    cast_targeted_instant_and_resolve(
        &mut triggered,
        0,
        "murder",
        gift(0, 0, 2, 0, 0, 1),
        target_object(lurker),
    );
    resolve_entire_stack_two_player(&mut triggered);
    assert_eq!(triggered.state.objects[&lurker].zone, Zone::Graveyard);
    assert_eq!(
        triggered.state.players[0].life,
        life + 3,
        "the enchanted creature's triggered ability still resolves"
    );

    let mut rejected = engine(127_013_002, &["encrust"], &[]);
    let land = move_ready_to_battlefield(&mut rejected, 0, "forest");
    give_mana(&mut rejected, 0, gift(0, 2, 0, 0, 0, 1));
    inject_card_into_hand(&mut rejected, 0, "encrust");
    let slot = hand_index_for_card(&rejected, 0, "encrust");
    let before = format!("{:?}", rejected.state);
    assert!(
        rejected
            .apply_scenario_command(0, &cast_spell(slot, target_object(land)))
            .is_err(),
        "a land is not an artifact or creature"
    );
    assert_eq!(
        format!("{:?}", rejected.state),
        before,
        "the illegal target is rejected atomically"
    );
}

// ============================================================================
// q127-02-regenerate-riders
// ============================================================================

fn discard_cost_regeneration(card_id: &str, seed: u64, body: (u32, u32)) {
    let mut e = engine(seed, &[card_id], &[]);
    let creature = move_ready_to_battlefield(&mut e, 0, card_id);
    assert_eq!(
        (e.effective_power(creature), e.effective_toughness(creature)),
        (Some(body.0), Some(body.1)),
        "{card_id}: printed body"
    );
    let discarded_slot = hand_index_for_card(&e, 0, "forest");
    let discarded = e.state.players[0].hand[discarded_slot];
    e.apply_scenario_command(
        0,
        &activate_with_costs_for(
            &e,
            creature,
            0,
            Vec::new(),
            vec![hand_cost_selection(0, discarded_slot as u32)],
        ),
    )
    .unwrap_or_else(|error| panic!("{card_id}: discard regeneration: {error:?}"));
    assert_eq!(
        e.state.objects[&discarded].zone,
        Zone::Graveyard,
        "{card_id}: the discarded card is the printed cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&creature].regeneration_shields, 1,
        "{card_id}: one regeneration shield"
    );
    assert!(
        !e.state.objects[&creature].tapped,
        "{card_id}: placing a shield does not tap"
    );

    e.state.objects.get_mut(&creature).expect("creature").damage = body.1;
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&creature].zone,
        Zone::Battlefield,
        "{card_id}: the shield replaces lethal damage"
    );
    assert!(
        e.state.objects[&creature].tapped,
        "{card_id}: regenerated tapped"
    );
    assert_eq!(
        e.state.objects[&creature].damage, 0,
        "{card_id}: all damage is removed"
    );
    assert_eq!(
        e.state.objects[&creature].regeneration_shields, 0,
        "{card_id}: the shield is consumed"
    );

    let second_slot = hand_index_for_card(&e, 0, "forest");
    e.apply_scenario_command(
        0,
        &activate_with_costs_for(
            &e,
            creature,
            0,
            Vec::new(),
            vec![hand_cost_selection(0, second_slot as u32)],
        ),
    )
    .unwrap_or_else(|error| panic!("{card_id}: second discard regeneration: {error:?}"));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&creature].regeneration_shields, 1,
        "{card_id}: a tapped, undamaged creature can regenerate"
    );
    assert!(e.state.objects[&creature].tapped);
}

#[test]
fn q127_regen_canary_patchwork_gnomes_discards_and_regenerates() {
    discard_cost_regeneration("patchwork_gnomes", 127_020_001, (2, 1));
}

#[test]
fn q127_regen_tunneler_wurm_discards_and_regenerates() {
    discard_cost_regeneration("tunneler_wurm", 127_020_002, (6, 6));
}

#[test]
fn q127_regen_discard_cost_rejects_an_empty_hand_atomically() {
    let mut e = engine(127_020_003, &["patchwork_gnomes"], &[]);
    let creature = move_ready_to_battlefield(&mut e, 0, "patchwork_gnomes");
    e.state.players[0].hand.clear();
    let before = format!("{:?}", e.state);
    assert!(
        e.apply_scenario_command(
            0,
            &activate_with_costs_for(&e, creature, 0, Vec::new(), Vec::new())
        )
        .is_err(),
        "the discard cost cannot be paid with an empty hand"
    );
    assert_eq!(
        format!("{:?}", e.state),
        before,
        "the rejected activation is atomic"
    );
    assert_eq!(e.state.objects[&creature].regeneration_shields, 0);
}

#[test]
fn q127_regen_darkling_stalker_pumps_and_expires() {
    let mut e = engine(127_021_001, &["darkling_stalker"], &[]);
    let stalker = move_ready_to_battlefield(&mut e, 0, "darkling_stalker");
    assert_eq!(
        (e.effective_power(stalker), e.effective_toughness(stalker)),
        (Some(1), Some(1)),
        "printed 1/1 body"
    );

    give_mana(&mut e, 0, gift(0, 0, 1, 0, 0, 0));
    apply_ability(&mut e, 0, stalker, 0, Vec::new()).expect("activate regeneration");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the printed {{B}} regeneration cost was paid"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&stalker].regeneration_shields, 1);

    give_mana(&mut e, 0, gift(0, 0, 1, 0, 0, 0));
    apply_ability(&mut e, 0, stalker, 1, Vec::new()).expect("activate the pump");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the printed {{B}} pump cost was paid"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(stalker), e.effective_toughness(stalker)),
        (Some(2), Some(2)),
        "the +1/+1 pump applies"
    );

    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(stalker), e.effective_toughness(stalker)),
        (Some(1), Some(1)),
        "the pump expires at cleanup"
    );
}

#[test]
fn q127_regen_jungle_troll_uses_both_colored_costs() {
    let mut e = engine(127_022_001, &["jungle_troll"], &[]);
    let troll = move_ready_to_battlefield(&mut e, 0, "jungle_troll");
    give_mana(&mut e, 0, gift(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, troll, 0, Vec::new()).expect("activate the {R} regeneration");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the printed {{R}} cost was paid"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&troll].regeneration_shields, 1);

    give_mana(&mut e, 0, gift(0, 0, 0, 0, 1, 0));
    apply_ability(&mut e, 0, troll, 1, Vec::new()).expect("activate the {G} regeneration");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the printed {{G}} cost was paid"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&troll].regeneration_shields, 2,
        "the two regeneration abilities stack shields"
    );

    let mut wrong = engine(127_022_002, &["jungle_troll"], &[]);
    let troll = move_ready_to_battlefield(&mut wrong, 0, "jungle_troll");
    give_mana(&mut wrong, 0, gift(0, 0, 0, 1, 0, 0));
    let before = format!("{:?}", wrong.state);
    assert!(
        apply_ability(&mut wrong, 0, troll, 1, Vec::new()).is_err(),
        "red mana cannot pay the printed {{G}} ability"
    );
    assert_eq!(
        format!("{:?}", wrong.state),
        before,
        "the wrong-color activation is atomic"
    );
}

#[test]
fn q127_regen_child_of_gaea_pays_upkeep_or_is_sacrificed() {
    let mut e = engine(127_023_001, &["child_of_gaea"], &[]);
    let child = inject_permanent_on_battlefield(&mut e, 0, "child_of_gaea");
    assert!(
        e.effective_has_keyword(child, Keyword::Trample),
        "printed trample"
    );
    advance_to_player_upkeep(&mut e, 0);
    give_mana(&mut e, 0, gift(0, 0, 0, 0, 2, 0));
    let batch = pass_both_players_with_batch(&mut e);
    assert!(
        find_resolution_choice(&batch).is_some(),
        "the upkeep pay-or-sacrifice prompt"
    );
    e.apply_scenario_command(0, &select_branch(0))
        .expect("choose to pay {G}{G}");
    submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::PayMana)
        .expect("pay the printed upkeep cost");
    assert_eq!(
        e.state.objects[&child].zone,
        Zone::Battlefield,
        "paying the upkeep keeps Child of Gaea"
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the exact {{G}}{{G}} cost was paid"
    );

    give_mana(&mut e, 0, gift(0, 0, 0, 0, 1, 1));
    apply_ability(&mut e, 0, child, 0, Vec::new()).expect("activate {1}{G} regeneration");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the printed {{1}}{{G}} regeneration cost was paid"
    );

    let mut declined = engine(127_023_002, &["child_of_gaea"], &[]);
    let child = inject_permanent_on_battlefield(&mut declined, 0, "child_of_gaea");
    advance_to_player_upkeep(&mut declined, 0);
    let batch = pass_both_players_with_batch(&mut declined);
    assert!(
        find_resolution_choice(&batch).is_some(),
        "the upkeep pay-or-sacrifice prompt"
    );
    declined
        .apply_scenario_command(
            0,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline),
        )
        .expect("decline the upkeep payment");
    assert_eq!(
        declined.state.objects[&child].zone,
        Zone::Graveyard,
        "declining sacrifices Child of Gaea"
    );
}

#[test]
fn q127_regen_slith_bloodletter_connects_and_regenerates() {
    let mut e = engine(127_024_001, &["slith_bloodletter"], &[]);
    let slith = move_ready_to_battlefield(&mut e, 0, "slith_bloodletter");
    assert_eq!(
        (e.effective_power(slith), e.effective_toughness(slith)),
        (Some(1), Some(1)),
        "printed 1/1 body"
    );
    enter_combat(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![slith]))
        .expect("declare the unblocked Slith");
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.players[1].life, 19,
        "the unblocked Slith deals its printed one damage"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&slith]
            .counter_count(tricerules_cards::primitives::CounterKind::PlusOnePlusOne),
        1,
        "exactly one +1/+1 counter"
    );
    assert_eq!(
        (e.effective_power(slith), e.effective_toughness(slith)),
        (Some(2), Some(2)),
        "the counter pumps the body"
    );

    give_mana(&mut e, 0, gift(0, 0, 1, 0, 0, 1));
    apply_ability(&mut e, 0, slith, 0, Vec::new()).expect("activate the {1}{B} regeneration");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the printed {{1}}{{B}} regeneration cost was paid"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&slith].regeneration_shields, 1);
}

// ============================================================================
// q127-03-surveil-cohort
// ============================================================================

#[test]
fn q127_surveil_canary_sinister_starfish_surveils_one() {
    let mut e = engine(127_030_001, &["sinister_starfish"], &[]);
    let starfish = move_ready_to_battlefield(&mut e, 0, "sinister_starfish");
    let top = seat_on_top(&mut e, &["grizzly_bears", "forest"]);
    let opponent_library = e.state.players[1].library.len();
    e.apply_scenario_command(0, &activate_ability_for(&e, starfish, 0, Vec::new()))
        .expect("activate {T}: surveil 1");
    assert!(
        e.state.objects[&starfish].tapped,
        "the {{T}} cost tapped it"
    );
    let batch = pass_both_players_with_batch(&mut e);
    assert!(no_public_reveal(&batch), "surveil stays private");
    let choice = find_resolution_choice(&batch).expect("surveil choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!(choice.candidate_object_ids, vec![top[0]]);
    assert_eq!((choice.min, choice.max), (0, 1));
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("put the looked-at card into the graveyard");
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].library.front(), Some(&top[1]));
    assert_eq!(
        e.state.players[1].library.len(),
        opponent_library,
        "the opponent's library is unchanged"
    );

    let before = format!("{:?}", e.state);
    assert!(
        e.apply_scenario_command(0, &activate_ability_for(&e, starfish, 0, Vec::new()))
            .is_err(),
        "an already tapped creature cannot pay {{T}} again"
    );
    assert_eq!(
        format!("{:?}", e.state),
        before,
        "the rejected activation is atomic"
    );
}

#[test]
fn q127_surveil_upkeep_cards_surveil_their_printed_count() {
    for (index, (card_id, count)) in [("sultai_ascendancy", 2usize), ("think_tank", 1usize)]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(127_031_000 + index as u64, &[card_id], &[]);
        move_ready_to_battlefield(&mut e, 0, card_id);
        let top = seat_on_top(&mut e, &["grizzly_bears", "forest", "island", "mountain"]);
        advance_to_player_upkeep(&mut e, 0);
        let opponent_library = e.state.players[1].library.len();
        let batch = pass_both_players_with_batch(&mut e);
        assert!(no_public_reveal(&batch), "{card_id}: surveil is private");
        let choice = find_resolution_choice(&batch).expect("surveil choice");
        assert_eq!(
            choice.candidate_object_ids,
            top[..count],
            "{card_id}: printed surveil count"
        );
        assert_eq!(
            (choice.min, choice.max),
            (0, count as u32),
            "{card_id}: any number may go to the graveyard"
        );
        let to_graveyard = top[..count].to_vec();
        let after = e
            .apply_scenario_command(0, &submit_resolution_choice(to_graveyard.clone()))
            .expect("put the looked-at cards into the graveyard");
        for oid in &to_graveyard {
            assert_eq!(e.state.objects[oid].zone, Zone::Graveyard, "{card_id}");
        }
        assert!(
            find_resolution_choice(&after).is_none(),
            "{card_id}: no top order remains when every looked-at card went to the graveyard"
        );
        assert_eq!(
            e.state.players[0].library.front(),
            Some(&top[count]),
            "{card_id}: the next library card is unchanged"
        );
        assert_eq!(
            e.state.players[1].library.len(),
            opponent_library,
            "{card_id}: the opponent's library is unchanged"
        );
    }
}
