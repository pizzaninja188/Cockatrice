//! Actual-card scenarios for the queue-v166 cohorts.
//!
//! * `q166-01-land-mana-permanents`: Guildless Commons, Savage Lands, Joiner Adept.
//! * `q166-02-tap-utility-creatures`: Cathartic Adept, Samite Archer, Sigardian Priest,
//!   Magus of the Arena, Magus of the Disk.
//! * `q166-03-single-target-removal`: Despark, Eliminate, Multiply by Zero, Scar.
//!
//! Every expected value comes from the pinned printed Oracle text or the Comprehensive Rules.
use super::helpers::{first_player_mana, mana_gift};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::CounterKind;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::RuledCommand;

fn game(seed: u64, p0_land: &str, p1_land: &str) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with(p0_land, &[]), deck_with(p1_land, &[])]),
    )
}

fn cast_from_hand(
    engine: &mut GameEngine,
    player: i32,
    card_id: &str,
    gift: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(engine, player as usize, card_id);
    give_mana(engine, player, gift);
    let slot = hand_index_for_card(engine, player as usize, card_id);
    engine
        .apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    card
}

fn cast_targeted_resolve(
    engine: &mut GameEngine,
    card_id: &str,
    gift: ManaGift,
    target: TargetRef,
) {
    cast_from_hand(engine, 0, card_id, gift, vec![target]);
    resolve_entire_stack_two_player(engine);
}

fn play_land_from_hand(engine: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let land = inject_card_into_hand(engine, player, card_id);
    let slot = hand_index_for_card(engine, player, card_id);
    engine
        .apply_scenario_command(player as i32, &play_land(slot))
        .unwrap_or_else(|error| panic!("play {card_id}: {error:?}"));
    land
}

fn advance_to_controller_next_main1(engine: &mut GameEngine) {
    end_active_turn(engine, 0);
    advance_to_main1_from_game_start(engine);
    assert_eq!(engine.state.active_player_id(), 1);
    end_active_turn(engine, 1);
    advance_to_main1_from_game_start(engine);
    assert_eq!(engine.state.active_player_id(), 0);
}

fn mana_command(engine: &GameEngine, source: u32, ability_index: u32, option: u32) -> RuledCommand {
    let mut command = activate_ability_for(engine, source, ability_index, vec![]);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.mana_option_index = option;
    command
}

// ---------------------------------------------------------------------------
// Simplest canaries of each family.

#[test]
fn q166_canary_simplest_savage_lands_enters_tapped_and_taps_for_each_printed_color() {
    for (option, expected) in [
        (0u32, (0u32, 0u32, 1u32, 0u32, 0u32, 0u32)),
        (1, (0, 0, 0, 1, 0, 0)),
        (2, (0, 0, 0, 0, 1, 0)),
    ] {
        let mut engine = game(166_001_000 + option as u64, "forest", "island");
        let land = play_land_from_hand(&mut engine, 0, "savage_lands");
        assert_eq!(engine.state.objects[&land].zone, Zone::Battlefield);
        assert!(
            engine.state.objects[&land].tapped,
            "Savage Lands enters tapped"
        );
        assert!(
            engine.state.stack.is_empty(),
            "entering tapped is a replacement with no trigger"
        );
        assert!(
            engine
                .apply_scenario_command(0, &mana_command(&engine, land, 0, option))
                .is_err(),
            "a tapped land cannot pay its tap cost"
        );
        assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0));
        assert!(
            engine.state.objects[&land].tapped,
            "a rejected mana activation leaves it tapped"
        );

        advance_to_controller_next_main1(&mut engine);
        assert!(
            !engine.state.objects[&land].tapped,
            "the next untap step untaps the land"
        );
        engine
            .apply_scenario_command(0, &mana_command(&engine, land, 0, option))
            .expect("tap for printed color");
        assert_eq!(
            first_player_mana(&engine),
            expected,
            "exact printed mana option"
        );
        assert!(engine.state.objects[&land].tapped);
        assert!(
            engine.state.stack.is_empty(),
            "CR 605.3b: the mana ability resolves without using the stack"
        );
    }
}

#[test]
fn q166_canary_simplest_cathartic_adept_mills_one_card_from_target_player() {
    let mut engine = game(166_002_000, "island", "forest");
    let adept = inject_creature_with_stats(&mut engine, 0, "cathartic_adept", 1, 1);
    let opponent = engine.state.players[1].id;
    let milled = *engine.state.players[1]
        .library
        .front()
        .expect("opponent library is nonempty");
    let opponent_library = engine.state.players[1].library.len();
    let opponent_graveyard = engine.state.players[1].graveyard.len();
    let own_library = engine.state.players[0].library.len();

    apply_ability(&mut engine, 0, adept, 0, target_player(opponent))
        .expect("activate Cathartic Adept targeting the opponent");
    assert!(engine.state.objects[&adept].tapped, "the tap cost is paid");
    assert_eq!(engine.state.stack.len(), 1, "the ability uses the stack");

    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[1].library.len(), opponent_library - 1);
    assert_eq!(
        engine.state.players[1].graveyard.len(),
        opponent_graveyard + 1
    );
    assert_eq!(engine.state.objects[&milled].zone, Zone::Graveyard);
    assert!(engine.state.players[1].graveyard.contains(&milled));
    assert_eq!(
        engine.state.players[0].library.len(),
        own_library,
        "only the targeted player's library is milled"
    );
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "the cost is only {{T}}"
    );
}

#[test]
fn q166_canary_simplest_scar_puts_minus_one_minus_one_counter_with_hybrid_mana() {
    let mut engine = game(166_003_000, "swamp", "forest");
    let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    let card = cast_from_hand(
        &mut engine,
        0,
        "scar",
        mana_gift(0, 0, 1, 0, 0, 0),
        target_object(bear),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "paid the black half"
    );
    assert_eq!(engine.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(
        engine.state.objects[&bear].counter_count(CounterKind::MinusOneMinusOne),
        1,
        "exactly one -1/-1 counter"
    );
    assert_eq!(
        (
            engine.effective_power(bear),
            engine.effective_toughness(bear)
        ),
        (Some(1), Some(1)),
        "the 2/2 becomes a 1/1"
    );
    assert_eq!(engine.state.objects[&bear].zone, Zone::Battlefield);
}

// ---------------------------------------------------------------------------
// Hardest canaries of each family.

fn resolve_one_priority_round(engine: &mut GameEngine) -> rv1::RuledEventBatch {
    let mut batch = rv1::RuledEventBatch::default();
    for _ in 0..engine.state.players.len() {
        let actor = engine.state.priority_player_id();
        batch = engine
            .apply_scenario_command(actor, &pass())
            .expect("pass priority");
    }
    batch
}

fn choose_bounced_land(engine: &mut GameEngine, object_id: u32) {
    let batch = resolve_one_priority_round(engine);
    let Some(choice) = find_resolution_choice(&batch) else {
        resolve_entire_stack_two_player(engine);
        return;
    };
    assert!(
        choice.candidate_object_ids.contains(&object_id),
        "the chosen land is offered"
    );
    let deciding_player = engine
        .state
        .pending_resolution
        .as_ref()
        .expect("pending choice")
        .deciding_player;
    engine
        .apply_scenario_command(deciding_player, &submit_resolution_choice(vec![object_id]))
        .expect("choose the land during resolution");
    resolve_entire_stack_two_player(engine);
}

fn bounce_candidates(engine: &mut GameEngine) -> Vec<u32> {
    let batch = resolve_one_priority_round(engine);
    let choice = find_resolution_choice(&batch).expect("choose-land resolution choice");
    choice.candidate_object_ids.clone()
}

#[test]
fn q166_canary_hardest_guildless_commons_bounces_a_land_then_taps_for_two_colorless() {
    let mut engine = game(166_004_000, "forest", "island");
    let own_basic = inject_permanent_on_battlefield(&mut engine, 0, "forest");
    let opposing_basic = inject_permanent_on_battlefield(&mut engine, 1, "island");
    let commons = play_land_from_hand(&mut engine, 0, "guildless_commons");
    assert!(
        engine.state.objects[&commons].tapped,
        "Guildless Commons enters tapped"
    );
    assert!(
        !engine.state.stack.is_empty(),
        "the mandatory enter trigger is on the stack"
    );
    let candidates = bounce_candidates(&mut engine);
    assert!(candidates.contains(&own_basic), "an owned land is offered");
    assert!(
        candidates.contains(&commons),
        "Guildless Commons itself is a legal choice (2020-11-10 ruling)"
    );
    assert!(
        !candidates.contains(&opposing_basic),
        "an opponent's land is never offered"
    );
    let deciding_player = engine
        .state
        .pending_resolution
        .as_ref()
        .expect("pending choice")
        .deciding_player;
    engine
        .apply_scenario_command(deciding_player, &submit_resolution_choice(vec![own_basic]))
        .expect("return the chosen owned land");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&own_basic].zone,
        Zone::Hand,
        "the chosen land returns to its owner's hand"
    );
    assert!(engine.state.players[0].hand.contains(&own_basic));
    assert_eq!(
        engine.state.objects[&commons].zone,
        Zone::Battlefield,
        "Guildless Commons stays on the battlefield"
    );
    assert!(engine.state.objects[&commons].tapped);

    advance_to_controller_next_main1(&mut engine);
    assert!(!engine.state.objects[&commons].tapped);
    engine
        .apply_scenario_command(0, &mana_command(&engine, commons, 0, 0))
        .expect("tap Guildless Commons for {C}{C}");
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 2),
        "exact {{C}}{{C}} output"
    );
    assert!(engine.state.objects[&commons].tapped);
    assert!(engine.state.stack.is_empty());

    let mut alone = game(166_004_001, "forest", "island");
    let only_land = play_land_from_hand(&mut alone, 0, "guildless_commons");
    choose_bounced_land(&mut alone, only_land);
    assert_eq!(
        alone.state.objects[&only_land].zone,
        Zone::Hand,
        "with no other land it must return itself (2020-11-10 ruling)"
    );
    assert!(alone.state.players[0].hand.contains(&only_land));
}

// ── Magus of the Arena staged activation helpers ──────────────────────────

fn arena_fixture(seed: u64, own_card: &str) -> (GameEngine, u32, u32, u32) {
    let mut engine = engine_at_main1(
        seed,
        Some([
            deck_with("mountain", &["magus_of_the_arena", own_card]),
            deck_with("mountain", &["hill_giant"]),
        ]),
    );
    let source = move_ready_to_battlefield(&mut engine, 0, "magus_of_the_arena");
    let own = move_ready_to_battlefield(&mut engine, 0, own_card);
    let opponent = move_ready_to_battlefield(&mut engine, 1, "hill_giant");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 3,
            ..Default::default()
        },
    );
    (engine, source, own, opponent)
}

fn arena_begin(engine: &GameEngine, source: u32, own: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::BeginAbilityActivation(rv1::BeginAbilityActivation {
            source_object_id: source,
            expected_zone_change_generation: engine.state.zone_change_generation[&source],
            ability_index: 0,
            source_zone: rv1::AbilitySourceZone::Battlefield as i32,
            own_target: Some(rv1::AbilityActivationTarget {
                kind: rv1::TargetRefKind::Permanent as i32,
                object_id: own,
                zone_change_generation: engine.state.zone_change_generation[&own],
                group_index: 0,
            }),
            ..Default::default()
        })),
    }
}

fn arena_answer(engine: &GameEngine, opponent: u32) -> RuledCommand {
    let pending = engine
        .state
        .pending_ability_activation
        .as_ref()
        .expect("opponent choice pending");
    RuledCommand {
        cmd: Some(Cmd::SubmitAbilityActivationChoice(
            rv1::SubmitAbilityActivationChoice {
                targets: Vec::new(),
                transaction_id: pending.transaction_id,
                expected_revision: pending.revision,
                target: Some(rv1::AbilityActivationTarget {
                    kind: rv1::TargetRefKind::Permanent as i32,
                    object_id: opponent,
                    zone_change_generation: engine.state.zone_change_generation[&opponent],
                    group_index: 1,
                }),
                ..Default::default()
            },
        )),
    }
}

fn arena_commit(engine: &GameEngine) -> RuledCommand {
    let pending = engine
        .state
        .pending_ability_activation
        .as_ref()
        .expect("activation pending");
    RuledCommand {
        cmd: Some(Cmd::CommitAbilityActivation(rv1::CommitAbilityActivation {
            transaction_id: pending.transaction_id,
            expected_revision: pending.revision,
            ..Default::default()
        })),
    }
}

fn arena_pay_activation(engine: &mut GameEngine, source: u32, own: u32, opponent: u32) {
    engine
        .apply_scenario_command(0, &arena_begin(engine, source, own))
        .expect("begin activation with own target");
    assert!(engine.state.stack.is_empty());
    assert!(!engine.state.objects[&source].tapped);
    assert_eq!(
        engine.state.players[0].mana_pool.unrestricted().colorless,
        3
    );
    engine
        .apply_scenario_command(1, &arena_answer(engine, opponent))
        .expect("opponent chooses their creature");
    let mut command = arena_commit(engine);
    authoring_actions::pay(engine, 0, &mut command).expect("pay {3}");
    engine
        .apply_scenario_command(0, &command)
        .expect("commit activation");
    assert!(engine.state.pending_ability_activation.is_none());
    assert!(engine.state.objects[&source].tapped);
    assert_eq!(
        engine.state.players[0].mana_pool.unrestricted().colorless,
        0
    );
    assert_eq!(engine.state.stack.len(), 1);
    assert_eq!(engine.state.stack[0].targets.len(), 2);
}

fn arena_pay_and_resolve(engine: &mut GameEngine, source: u32, own: u32, opponent: u32) {
    arena_pay_activation(engine, source, own, opponent);
    resolve_entire_stack_two_player(engine);
}

#[test]
fn q166_canary_hardest_magus_of_the_arena_opponent_chooses_and_creatures_fight() {
    let (mut engine, source, own, opponent) = arena_fixture(166_005_000, "grizzly_bears");
    arena_pay_and_resolve(&mut engine, source, own, opponent);
    assert_eq!(
        engine.state.objects[&own].zone,
        Zone::Graveyard,
        "the 2/2 takes 3 damage from the 3/3 and dies"
    );
    assert_eq!(
        engine.state.objects[&opponent].zone,
        Zone::Battlefield,
        "the 3/3 survives"
    );
    assert_eq!(
        engine.state.objects[&opponent].damage, 2,
        "the 2/2 deals its 2 power to the 3/3"
    );
    assert!(
        engine.state.objects[&opponent].tapped,
        "the opponent's chosen creature is tapped before the fight"
    );
    assert!(engine.state.objects[&source].tapped);
    assert_eq!(engine.state.objects[&source].damage, 0);
}

#[test]
fn q166_canary_hardest_eliminate_destroys_low_mana_creature_and_planeswalker() {
    let mut engine = game(166_006_000, "swamp", "island");
    let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    cast_targeted_resolve(
        &mut engine,
        "eliminate",
        mana_gift(0, 0, 1, 0, 0, 1),
        target_object(bear).remove(0),
    );
    assert_eq!(
        engine.state.objects[&bear].zone,
        Zone::Graveyard,
        "mana value 2 creature is destroyed"
    );

    let mut engine = game(166_006_001, "swamp", "island");
    let jace = inject_permanent_on_battlefield(&mut engine, 1, "jace_beleren");
    engine
        .state
        .objects
        .get_mut(&jace)
        .expect("Jace")
        .set_counter(CounterKind::Loyalty, 3);
    cast_targeted_resolve(
        &mut engine,
        "eliminate",
        mana_gift(0, 0, 1, 0, 0, 1),
        target_object(jace).remove(0),
    );
    assert_eq!(
        engine.state.objects[&jace].zone,
        Zone::Graveyard,
        "mana value 3 planeswalker is destroyed"
    );

    let mut engine = game(166_006_002, "swamp", "island");
    let hill = inject_creature_with_stats(&mut engine, 1, "hill_giant", 3, 3);
    let card = inject_card_into_hand(&mut engine, 0, "eliminate");
    give_mana(&mut engine, 0, mana_gift(0, 0, 1, 0, 0, 1));
    let slot = hand_index_for_card(&engine, 0, "eliminate");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(hill)))
            .is_err(),
        "a mana value 4 creature is not a legal target"
    );
    assert_eq!(engine.state.objects[&card].zone, Zone::Hand);
    assert_eq!(first_player_mana(&engine), (0, 0, 1, 0, 0, 1));
}

fn cast_in_response(
    engine: &mut GameEngine,
    responder: i32,
    card_id: &str,
    gift: ManaGift,
    target: TargetRef,
) {
    for _ in 0..2 {
        if engine.state.priority_player_id() == responder {
            break;
        }
        let actor = engine.state.priority_player_id();
        engine
            .apply_scenario_command(actor, &pass())
            .expect("pass priority to responder");
    }
    assert_eq!(engine.state.priority_player_id(), responder);
    inject_card_into_hand(engine, responder as usize, card_id);
    give_mana(engine, responder, gift);
    let slot = hand_index_for_card(engine, responder as usize, card_id);
    engine
        .apply_scenario_command(responder, &cast_spell(slot, vec![target]))
        .unwrap_or_else(|error| panic!("cast response {card_id}: {error:?}"));
}

// ---------------------------------------------------------------------------
// Remaining cards and clause / illegal-path coverage.

fn catalog(engine: &mut GameEngine, source: u32) -> Vec<rv1::AbilityInfo> {
    engine
        .initial_response_batch()
        .events
        .into_iter()
        .find_map(|event| match event.ev {
            Some(Ev::ZoneView(view)) => view
                .per_player
                .into_iter()
                .flat_map(|player| player.battlefield_objects)
                .find(|object| object.object_id == source)
                .map(|object| object.activated_abilities),
            _ => None,
        })
        .expect("public recipient catalog")
}

fn granted_slot(engine: &mut GameEngine, source: u32, card_id: &str) -> u32 {
    catalog(engine, source)
        .into_iter()
        .find(|info| {
            info.presentation
                .as_ref()
                .is_some_and(|presentation| presentation.card_id == card_id)
        })
        .expect("definition-backed granted ability")
        .ability_index
}

// ── q166-01 Joiner Adept ──────────────────────────────────────────────────

#[test]
fn q166_joiner_adept_grants_each_controlled_land_all_five_mana_options() {
    let mut engine = game(166_010_000, "forest", "island");
    let joiner = cast_from_hand(
        &mut engine,
        0,
        "joiner_adept",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact {{1}}{{G}}"
    );
    assert_eq!(engine.state.objects[&joiner].zone, Zone::Battlefield);
    assert_eq!(
        (
            engine.effective_power(joiner),
            engine.effective_toughness(joiner)
        ),
        (Some(2), Some(1)),
        "printed 2/1 body"
    );

    let forest = inject_permanent_on_battlefield(&mut engine, 0, "forest");
    let own_island = inject_permanent_on_battlefield(&mut engine, 0, "island");
    let opposing_island = inject_permanent_on_battlefield(&mut engine, 1, "island");
    let artifact = inject_permanent_on_battlefield(&mut engine, 0, "sol_ring");
    let forest_slot = granted_slot(&mut engine, forest, "joiner_adept");
    let island_slot = granted_slot(&mut engine, own_island, "joiner_adept");
    assert_eq!(catalog(&mut engine, forest).len(), 2, "native plus granted");
    assert_eq!(
        catalog(&mut engine, opposing_island).len(),
        1,
        "the opponent's land gets only its own ability"
    );
    assert_eq!(
        catalog(&mut engine, artifact).len(),
        1,
        "a nonland artifact is outside the grant"
    );

    for option in 0..5u32 {
        let expected = match option {
            0 => (1, 0, 0, 0, 0, 0),
            1 => (0, 1, 0, 0, 0, 0),
            2 => (0, 0, 1, 0, 0, 0),
            3 => (0, 0, 0, 1, 0, 0),
            4 => (0, 0, 0, 0, 1, 0),
            _ => unreachable!(),
        };
        engine
            .apply_scenario_command(0, &mana_command(&engine, forest, forest_slot, option))
            .expect("activate granted option");
        assert_eq!(
            first_player_mana(&engine),
            expected,
            "option {option} exact color"
        );
        assert!(engine.state.objects[&forest].tapped);
        assert!(engine.state.stack.is_empty());
        engine
            .apply_scenario_command(0, &undo_mana_ability())
            .expect("undo granted mana ability");
        assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0));
        assert!(!engine.state.objects[&forest].tapped);
    }

    engine
        .apply_scenario_command(0, &mana_command(&engine, forest, 0, 0))
        .expect("the land keeps its native forest mana ability");
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 1, 0));
    engine
        .apply_scenario_command(0, &undo_mana_ability())
        .unwrap();

    engine
        .apply_scenario_command(0, &mana_command(&engine, own_island, island_slot, 1))
        .expect("nonbasic/other land recipient works for the controller");
    assert_eq!(first_player_mana(&engine), (0, 1, 0, 0, 0, 0));
    engine
        .apply_scenario_command(0, &undo_mana_ability())
        .unwrap();

    assert!(
        engine
            .apply_scenario_command(1, &mana_command(&engine, opposing_island, forest_slot, 0))
            .is_err(),
        "the opponent controls no granted ability slot"
    );

    move_permanent_to_graveyard(&mut engine, 0, joiner);
    engine.initial_response_batch();
    assert_eq!(
        catalog(&mut engine, forest).len(),
        1,
        "the grant ends when Joiner Adept leaves"
    );
    assert!(
        engine
            .apply_scenario_command(0, &mana_command(&engine, forest, forest_slot, 0))
            .is_err(),
        "the stale granted slot is rejected"
    );
}

// ── q166-02 Samite Archer ─────────────────────────────────────────────────

fn archer_ready(seed: u64) -> (GameEngine, u32) {
    let mut engine = game(seed, "plains", "mountain");
    let archer = inject_creature_with_stats(&mut engine, 0, "samite_archer", 1, 1);
    (engine, archer)
}

#[test]
fn q166_samite_archer_cast_cost_prevention_and_cleanup_expiry() {
    let mut engine = game(166_011_000, "plains", "mountain");
    let card = cast_from_hand(
        &mut engine,
        0,
        "samite_archer",
        mana_gift(1, 1, 0, 0, 0, 1),
        vec![],
    );
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact {{1}}{{W}}{{U}}"
    );
    resolve_entire_stack_two_player(&mut engine);
    let archer = battlefield_object_for_card(&engine, 0, "samite_archer");
    assert_eq!(archer, card);
    assert_eq!(
        (
            engine.effective_power(archer),
            engine.effective_toughness(archer)
        ),
        (Some(1), Some(1)),
        "printed 1/1 body"
    );
    assert!(engine.state.objects[&archer].summoning_sick);
    assert!(
        apply_ability(&mut engine, 0, archer, 0, target_player(1)).is_err(),
        "a summoning-sick creature cannot pay {{T}}"
    );
    assert!(!engine.state.objects[&archer].tapped);

    advance_to_controller_next_main1(&mut engine);
    assert!(!engine.state.objects[&archer].summoning_sick);
    apply_ability(&mut engine, 0, archer, 0, target_player(1))
        .expect("activate the prevention ability on the opponent");
    assert!(engine.state.objects[&archer].tapped);
    assert_eq!(engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut engine);
    let opponent = engine.state.players[1].id as u32;
    assert_eq!(
        engine.state.remaining_damage_prevention(opponent),
        1,
        "exactly one point of prevention on the player"
    );
    cast_targeted_resolve(
        &mut engine,
        "shock",
        mana_gift(0, 0, 0, 1, 0, 0),
        target_player(1).remove(0),
    );
    assert_eq!(
        engine.state.players[1].life, 19,
        "Shock's 2 damage is reduced to 1"
    );
    assert_eq!(
        engine.state.remaining_damage_prevention(opponent),
        0,
        "the one-point shield is consumed"
    );

    let (mut cleanup, source) = archer_ready(166_011_001);
    apply_ability(&mut cleanup, 0, source, 0, target_player(1)).expect("activate prevention");
    resolve_entire_stack_two_player(&mut cleanup);
    let opponent = cleanup.state.players[1].id as u32;
    assert_eq!(cleanup.state.remaining_damage_prevention(opponent), 1);
    end_active_turn(&mut cleanup, 0);
    assert_eq!(
        cleanup.state.remaining_damage_prevention(opponent),
        0,
        "the shield expires at cleanup (CR 514.2)"
    );
}

#[test]
fn q166_samite_archer_deals_one_damage_and_rejects_illegal_or_stale_targets() {
    let (mut engine, archer) = archer_ready(166_012_000);
    apply_ability(&mut engine, 0, archer, 1, target_player(1)).expect("damage the opponent");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[1].life, 19, "exactly one damage");
    assert!(engine.state.objects[&archer].tapped);
    assert!(
        apply_ability(&mut engine, 0, archer, 0, target_player(1)).is_err(),
        "the shared {{T}} cost prevents a second activation"
    );

    let (mut engine, archer) = archer_ready(166_012_001);
    let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    apply_ability(&mut engine, 0, archer, 1, target_object(bear)).expect("damage the creature");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&bear].damage, 1,
        "exactly one damage to the 2/2"
    );
    assert_eq!(engine.state.objects[&bear].zone, Zone::Battlefield);

    let (mut engine, archer) = archer_ready(166_012_002);
    assert!(
        apply_ability(&mut engine, 0, archer, 1, vec![]).is_err(),
        "an any-target ability needs a target"
    );
    assert!(!engine.state.objects[&archer].tapped);
    let land = inject_permanent_on_battlefield(&mut engine, 1, "forest");
    assert!(
        apply_ability(&mut engine, 0, archer, 1, target_object(land)).is_err(),
        "a land is not an any-target recipient"
    );
    assert!(!engine.state.objects[&archer].tapped);
    assert!(engine.state.stack.is_empty());
    assert!(
        apply_ability(&mut engine, 1, archer, 1, target_player(0)).is_err(),
        "another player cannot activate the ability"
    );
    assert!(!engine.state.objects[&archer].tapped);

    // Stale damage target.
    let (mut engine, archer) = archer_ready(166_012_003);
    let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut engine, 1, "hill_giant", 3, 3);
    apply_ability(&mut engine, 0, archer, 1, target_object(bear)).expect("activate damage");
    cast_in_response(
        &mut engine,
        1,
        "shock",
        mana_gift(0, 0, 0, 1, 0, 0),
        target_object(bear).remove(0),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(
        engine.state.objects[&bystander].damage, 0,
        "the stale ability deals no damage, and nothing else is hit"
    );
    assert_eq!(engine.state.objects[&bystander].zone, Zone::Battlefield);
    assert!(engine.state.objects[&archer].tapped);

    // Stale prevention target.
    let (mut engine, archer) = archer_ready(166_012_004);
    let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    apply_ability(&mut engine, 0, archer, 0, target_object(bear)).expect("activate prevention");
    cast_in_response(
        &mut engine,
        1,
        "shock",
        mana_gift(0, 0, 0, 1, 0, 0),
        target_object(bear).remove(0),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(
        engine.state.remaining_damage_prevention(bear),
        0,
        "a stale target places no prevention shield"
    );
}

// ── q166-02 Sigardian Priest ──────────────────────────────────────────────

#[test]
fn q166_sigardian_priest_taps_only_non_human_creatures_for_one_mana_and_tap() {
    let mut engine = game(166_013_000, "plains", "forest");
    let card = cast_from_hand(
        &mut engine,
        0,
        "sigardian_priest",
        mana_gift(1, 0, 0, 0, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    let priest = battlefield_object_for_card(&engine, 0, "sigardian_priest");
    assert_eq!(priest, card);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact {{1}}{{W}}"
    );
    assert_eq!(
        (
            engine.effective_power(priest),
            engine.effective_toughness(priest)
        ),
        (Some(1), Some(2)),
        "printed 1/2 body"
    );
    let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 0, 1));
    assert!(
        apply_ability(&mut engine, 0, priest, 0, target_object(bear)).is_err(),
        "summoning sickness prevents paying {{T}}"
    );
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 1));

    advance_to_controller_next_main1(&mut engine);
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 0, 1));
    apply_ability(&mut engine, 0, priest, 0, target_object(bear)).expect("tap the non-Human");
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact {{1}} and tap"
    );
    assert!(engine.state.objects[&priest].tapped);
    assert_eq!(engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut engine);
    assert!(
        engine.state.objects[&bear].tapped,
        "the target becomes tapped"
    );

    let mut engine = game(166_013_001, "plains", "forest");
    let priest = inject_creature_with_stats(&mut engine, 0, "sigardian_priest", 1, 2);
    let human_cleric = inject_creature_with_stats(&mut engine, 1, "avacynian_priest", 1, 2);
    let human_soldier = inject_creature_with_stats(&mut engine, 1, "benalish_veteran", 2, 2);
    let land = inject_permanent_on_battlefield(&mut engine, 1, "forest");
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 0, 1));
    for illegal in [human_cleric, human_soldier, land] {
        assert!(
            apply_ability(&mut engine, 0, priest, 0, target_object(illegal)).is_err(),
            "a Human creature (even with another subtype) or a land is not legal"
        );
        assert!(!engine.state.objects[&priest].tapped);
        assert_eq!(
            first_player_mana(&engine),
            (0, 0, 0, 0, 0, 1),
            "rejected activation pays nothing"
        );
        assert!(engine.state.stack.is_empty());
    }
    let opponent_bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    give_mana(&mut engine, 1, mana_gift(0, 0, 0, 0, 0, 1));
    engine
        .apply_scenario_command(0, &pass())
        .expect("player 0 passes priority");
    assert_eq!(
        engine.state.priority_player_id(),
        1,
        "player 1 holds priority for the wrong-actor attempt"
    );
    let error = apply_ability(&mut engine, 1, priest, 0, target_object(opponent_bear))
        .expect_err("another player cannot activate the Priest even with priority and mana");
    assert!(
        matches!(
            error,
            tricerules_core::EngineError::Illegal(message)
                if message == "ability source is not in its authored zone"
        ),
        "the rejection reaches the controller/zone check, not the priority gate: {error:?}"
    );
    assert!(!engine.state.objects[&priest].tapped);
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 1));
    assert_eq!(
        engine.state.players[1].mana_pool.unrestricted().colorless,
        1
    );
    assert!(engine.state.stack.is_empty());

    let mut engine = game(166_013_002, "plains", "forest");
    let priest = inject_creature_with_stats(&mut engine, 0, "sigardian_priest", 1, 2);
    let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    assert!(
        apply_ability(&mut engine, 0, priest, 0, target_object(bear)).is_err(),
        "the {{1}} activation cost is required"
    );
    assert!(!engine.state.objects[&priest].tapped);
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 0, 1));
    apply_ability(&mut engine, 0, priest, 0, target_object(bear)).expect("activate");
    cast_in_response(
        &mut engine,
        1,
        "shock",
        mana_gift(0, 0, 0, 1, 0, 0),
        target_object(bear).remove(0),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&bear].zone,
        Zone::Graveyard,
        "the stale target is already gone"
    );
    assert!(engine.state.objects[&priest].tapped);
}

// ── q166-02 Magus of the Arena extra ruling coverage ──────────────────────

#[test]
fn q166_magus_of_the_arena_partial_illegality_and_tapped_targets() {
    for all_illegal in [false, true] {
        let (mut engine, source, own, opponent) =
            arena_fixture(166_014_000 + u64::from(all_illegal), "grizzly_bears");
        arena_pay_activation(&mut engine, source, own, opponent);
        engine
            .state
            .zone_change_generation
            .entry(own)
            .and_modify(|generation| *generation += 1);
        if all_illegal {
            engine
                .state
                .zone_change_generation
                .entry(opponent)
                .and_modify(|generation| *generation += 1);
        }
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(engine.state.objects[&own].zone, Zone::Battlefield);
        assert_eq!(engine.state.objects[&opponent].zone, Zone::Battlefield);
        assert!(!engine.state.objects[&own].tapped);
        assert_eq!(
            engine.state.objects[&opponent].tapped, !all_illegal,
            "the remaining legal target is tapped; with both illegal nothing resolves"
        );
        assert_eq!(engine.state.objects[&own].damage, 0);
        assert_eq!(engine.state.objects[&opponent].damage, 0);
        assert!(engine.state.objects[&source].tapped);
    }

    let (mut engine, source, own, opponent) = arena_fixture(166_014_002, "grizzly_bears");
    engine.state.objects.get_mut(&own).unwrap().tapped = true;
    engine.state.objects.get_mut(&opponent).unwrap().tapped = true;
    arena_pay_and_resolve(&mut engine, source, own, opponent);
    assert_eq!(engine.state.objects[&own].zone, Zone::Graveyard);
    assert_eq!(
        engine.state.objects[&opponent].damage, 2,
        "already-tapped creatures can be targeted and still fight"
    );
    assert!(engine.state.objects[&opponent].tapped);
    assert!(engine.state.objects[&source].tapped);
}

#[test]
fn q166_magus_of_the_arena_fight_uses_current_power_after_announcement() {
    let (mut engine, source, own, opponent) = arena_fixture(166_014_020, "grizzly_bears");
    arena_pay_activation(&mut engine, source, own, opponent);
    assert_eq!(engine.state.stack.len(), 1, "Magus ability is on the stack");
    cast_in_response(
        &mut engine,
        0,
        "battlegrowth",
        mana_gift(0, 0, 0, 0, 1, 0),
        target_object(own).remove(0),
    );
    pass_both_players(&mut engine);
    assert_eq!(
        engine.state.objects[&own].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "the +1/+1 counter resolves before the fight"
    );
    assert_eq!(engine.effective_power(own), Some(3));
    assert_eq!(engine.state.stack.len(), 1, "the fight ability remains");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&own].zone,
        Zone::Graveyard,
        "the 3/3 deals 3 and takes 3"
    );
    assert_eq!(
        engine.state.objects[&opponent].zone,
        Zone::Graveyard,
        "current power, not printed 2, is lethal to the 3/3 Hill Giant"
    );
}

#[test]
fn q166_magus_of_the_arena_rejects_an_unaffordable_payment_without_paying_costs() {
    let (mut engine, source, own, opponent) = arena_fixture(166_014_010, "grizzly_bears");
    engine
        .apply_scenario_command(0, &arena_begin(&engine, source, own))
        .expect("begin activation");
    engine
        .apply_scenario_command(1, &arena_answer(&engine, opponent))
        .expect("opponent choice");
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 2;
    let snapshot = format!("{:?}", engine.state);
    engine
        .apply_scenario_command(0, &arena_commit(&engine))
        .expect_err("two mana cannot pay {{3}}");
    assert_eq!(format!("{:?}", engine.state), snapshot);
    assert!(!engine.state.objects[&source].tapped);
    assert!(engine.state.stack.is_empty());
}

// ── q166-02 Magus of the Disk ─────────────────────────────────────────────

#[test]
fn q166_magus_of_the_disk_enters_tapped_and_sweeps_the_printed_permanent_types() {
    let mut engine = game(166_015_000, "plains", "island");
    let card = cast_from_hand(
        &mut engine,
        0,
        "magus_of_the_disk",
        mana_gift(2, 0, 0, 0, 0, 2),
        vec![],
    );
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact {{2}}{{W}}{{W}}"
    );
    resolve_entire_stack_two_player(&mut engine);
    let magus = battlefield_object_for_card(&engine, 0, "magus_of_the_disk");
    assert_eq!(magus, card);
    assert!(engine.state.objects[&magus].tapped, "enters tapped");
    assert_eq!(
        (
            engine.effective_power(magus),
            engine.effective_toughness(magus)
        ),
        (Some(2), Some(4)),
        "printed 2/4 body"
    );
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 0, 1));
    assert!(
        apply_ability(&mut engine, 0, magus, 0, vec![]).is_err(),
        "a tapped Magus cannot pay its tap cost"
    );
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 1));
    assert!(engine.state.stack.is_empty());

    advance_to_controller_next_main1(&mut engine);
    assert!(!engine.state.objects[&magus].tapped);
    assert!(!engine.state.objects[&magus].summoning_sick);
    let own_artifact = inject_permanent_on_battlefield(&mut engine, 0, "bonesplitter");
    let own_creature = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 2, 2);
    let opposing_enchantment = inject_permanent_on_battlefield(&mut engine, 1, "bad_moon");
    let indestructible_creature = inject_creature_with_stats(&mut engine, 1, "darksteel_myr", 0, 1);
    let own_land = inject_permanent_on_battlefield(&mut engine, 0, "forest");
    let opposing_planeswalker = inject_permanent_on_battlefield(&mut engine, 1, "jace_beleren");
    engine
        .state
        .objects
        .get_mut(&opposing_planeswalker)
        .expect("Jace")
        .set_counter(CounterKind::Loyalty, 3);

    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 0, 1));
    engine
        .apply_scenario_command(0, &activate_ability_for(&engine, magus, 0, vec![]))
        .expect("activate the sweep");
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0));
    assert!(engine.state.objects[&magus].tapped);
    assert_eq!(engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut engine);
    for object in [magus, own_artifact, own_creature, opposing_enchantment] {
        assert_eq!(
            engine.state.objects[&object].zone,
            Zone::Graveyard,
            "the printed artifact/creature/enchantment union is destroyed"
        );
    }
    assert_eq!(
        engine.state.objects[&indestructible_creature].zone,
        Zone::Battlefield,
        "indestructible survives destruction"
    );
    assert_eq!(
        engine.state.objects[&own_land].zone,
        Zone::Battlefield,
        "a land is outside the sweep"
    );
    assert_eq!(
        engine.state.objects[&opposing_planeswalker].zone,
        Zone::Battlefield,
        "a planeswalker is outside the sweep"
    );
}

#[test]
fn q166_magus_of_the_disk_survives_its_own_sweep_when_indestructible_or_regenerated() {
    let mut engine = game(166_015_010, "plains", "island");
    let magus = inject_creature_with_stats(&mut engine, 0, "magus_of_the_disk", 2, 4);
    cast_from_hand(
        &mut engine,
        0,
        "indestructibility",
        mana_gift(1, 0, 0, 0, 0, 3),
        target_object(magus),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.effective_has_keyword(magus, Keyword::Indestructible));
    let other = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 0, 1));
    engine
        .apply_scenario_command(0, &activate_ability_for(&engine, magus, 0, vec![]))
        .expect("activate");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&magus].zone,
        Zone::Battlefield,
        "indestructible Magus survives its own ability (2013-07-01 ruling)"
    );
    assert_eq!(engine.state.objects[&other].zone, Zone::Graveyard);

    let mut engine = game(166_015_011, "plains", "island");
    let magus = inject_creature_with_stats(&mut engine, 0, "magus_of_the_disk", 2, 4);
    cast_from_hand(
        &mut engine,
        0,
        "regenerate",
        mana_gift(0, 0, 0, 0, 1, 1),
        target_object(magus),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&magus].regeneration_shields, 1,
        "Regenerate installs one shield"
    );
    let other = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 0, 1));
    engine
        .apply_scenario_command(0, &activate_ability_for(&engine, magus, 0, vec![]))
        .expect("activate");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&magus].zone,
        Zone::Battlefield,
        "the regeneration shield replaces the destruction (2013-07-01 ruling)"
    );
    assert_eq!(engine.state.objects[&magus].regeneration_shields, 0);
    assert_eq!(engine.state.objects[&other].zone, Zone::Graveyard);
}

// ── q166-03 Despark ───────────────────────────────────────────────────────

#[test]
fn q166_despark_exiles_permanents_with_mana_value_four_or_greater() {
    for (offset, (player, card_id)) in
        [(0usize, (1usize, "hedron_archive")), (1, (0, "hill_giant"))].into_iter()
    {
        let mut engine = game(166_016_000 + offset as u64, "plains", "swamp");
        let target = if card_id == "hill_giant" {
            inject_creature_with_stats(&mut engine, player, card_id, 3, 3)
        } else {
            inject_permanent_on_battlefield(&mut engine, player, card_id)
        };
        let spell = cast_from_hand(
            &mut engine,
            0,
            "despark",
            mana_gift(1, 0, 1, 0, 0, 0),
            target_object(target),
        );
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            first_player_mana(&engine),
            (0, 0, 0, 0, 0, 0),
            "exact {{W}}{{B}}"
        );
        assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);
        assert_eq!(
            engine.state.objects[&target].zone,
            Zone::Exile,
            "{card_id} has mana value 4 and is exiled"
        );
    }

    let mut engine = game(166_016_002, "plains", "swamp");
    let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    let ring = inject_permanent_on_battlefield(&mut engine, 1, "sol_ring");
    let forest = inject_permanent_on_battlefield(&mut engine, 1, "forest");
    let card = inject_card_into_hand(&mut engine, 0, "despark");
    give_mana(&mut engine, 0, mana_gift(1, 0, 1, 0, 0, 0));
    for illegal in [bear, ring, forest] {
        let slot = hand_index_for_card(&engine, 0, "despark");
        assert!(
            engine
                .apply_scenario_command(0, &cast_spell(slot, target_object(illegal)))
                .is_err(),
            "a permanent with mana value below 4 is not a legal target"
        );
        assert_eq!(engine.state.objects[&card].zone, Zone::Hand);
        assert_eq!(first_player_mana(&engine), (1, 0, 1, 0, 0, 0));
        assert!(engine.state.stack.is_empty());
    }
}

#[test]
fn q166_despark_rejects_an_x_cost_permanent_and_fizzles_a_stale_target() {
    let mut engine = game(166_016_010, "plains", "swamp");
    let endless = inject_card_into_hand(&mut engine, 0, "endless_one");
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 0, 4));
    let slot = hand_index_for_card(&engine, 0, "endless_one");
    engine
        .apply_scenario_command(0, &cast_spell_x(slot, vec![], 4))
        .expect("cast Endless One with X=4");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        endless,
        battlefield_object_for_card(&engine, 0, "endless_one")
    );
    assert_eq!(
        engine.state.objects[&endless].counter_count(CounterKind::PlusOnePlusOne),
        4
    );
    assert_eq!(
        (
            engine.effective_power(endless),
            engine.effective_toughness(endless)
        ),
        (Some(4), Some(4))
    );
    let card = inject_card_into_hand(&mut engine, 0, "despark");
    give_mana(&mut engine, 0, mana_gift(1, 0, 1, 0, 0, 0));
    let slot = hand_index_for_card(&engine, 0, "despark");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(endless)))
            .is_err(),
        "X in a mana cost is considered 0 (2019-05-03 ruling)"
    );
    assert_eq!(engine.state.objects[&card].zone, Zone::Hand);
    assert_eq!(first_player_mana(&engine), (1, 0, 1, 0, 0, 0));

    let mut engine = game(166_016_011, "plains", "swamp");
    let archive = inject_permanent_on_battlefield(&mut engine, 1, "hedron_archive");
    let spell = cast_from_hand(
        &mut engine,
        0,
        "despark",
        mana_gift(1, 0, 1, 0, 0, 0),
        target_object(archive),
    );
    cast_in_response(
        &mut engine,
        1,
        "shatter",
        mana_gift(0, 0, 0, 1, 0, 1),
        target_object(archive).remove(0),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&archive].zone,
        Zone::Graveyard,
        "Shatter destroys the target before Despark resolves"
    );
    assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);
    assert!(engine.state.stack.is_empty());
}

// ── q166-03 Multiply by Zero ──────────────────────────────────────────────

#[test]
fn q166_multiply_by_zero_sets_base_zero_zero_with_counters_and_expires() {
    let mut engine = game(166_017_000, "swamp", "forest");
    let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    cast_targeted_resolve(
        &mut engine,
        "battlegrowth",
        mana_gift(0, 0, 0, 0, 1, 0),
        target_object(bear).remove(0),
    );
    assert_eq!(
        engine.state.objects[&bear].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        (
            engine.effective_power(bear),
            engine.effective_toughness(bear)
        ),
        (Some(3), Some(3))
    );
    let spell = cast_from_hand(
        &mut engine,
        0,
        "multiply_by_zero",
        mana_gift(0, 0, 1, 0, 0, 1),
        target_object(bear),
    );
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact {{1}}{{B}}"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(
        engine.state.objects[&bear].zone,
        Zone::Battlefield,
        "the +1/+1 counter keeps toughness above zero"
    );
    assert_eq!(
        (
            engine.effective_power(bear),
            engine.effective_toughness(bear)
        ),
        (Some(1), Some(1)),
        "base 0/0 plus one +1/+1 counter (2026-08-21 ruling)"
    );
    end_active_turn(&mut engine, 0);
    assert_eq!(
        (
            engine.effective_power(bear),
            engine.effective_toughness(bear)
        ),
        (Some(3), Some(3)),
        "base 2/2 returns at cleanup while the counter remains"
    );
    assert_eq!(engine.state.objects[&bear].zone, Zone::Battlefield);
}

#[test]
fn q166_multiply_by_zero_kills_at_zero_overrides_cda_and_fizzles_stale_target() {
    let mut engine = game(166_017_010, "swamp", "forest");
    let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    cast_targeted_resolve(
        &mut engine,
        "multiply_by_zero",
        mana_gift(0, 0, 1, 0, 0, 1),
        target_object(bear).remove(0),
    );
    assert_eq!(
        engine.state.objects[&bear].zone,
        Zone::Graveyard,
        "a 2/2 without counters becomes a 0/0 and dies (CR 704.5f)"
    );

    let mut engine = game(166_017_011, "swamp", "forest");
    let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    cast_targeted_resolve(
        &mut engine,
        "diminish",
        mana_gift(0, 1, 0, 0, 0, 0),
        target_object(bear).remove(0),
    );
    assert_eq!(
        (
            engine.effective_power(bear),
            engine.effective_toughness(bear)
        ),
        (Some(1), Some(1))
    );
    cast_targeted_resolve(
        &mut engine,
        "multiply_by_zero",
        mana_gift(0, 0, 1, 0, 0, 1),
        target_object(bear).remove(0),
    );
    assert_eq!(
        engine.state.objects[&bear].zone,
        Zone::Graveyard,
        "the later base-P/T setter overwrites Diminish (2026-08-21 ruling)"
    );

    let mut engine = game(166_017_012, "swamp", "forest");
    let crawler = inject_permanent_on_battlefield(&mut engine, 1, "psychosis_crawler");
    inject_card_into_hand(&mut engine, 1, "grizzly_bears");
    let hand_count = engine.state.players[1].hand.len() as u32;
    assert!(hand_count > 0);
    assert_eq!(
        (
            engine.effective_power(crawler),
            engine.effective_toughness(crawler)
        ),
        (Some(hand_count), Some(hand_count)),
        "Psychosis Crawler's CDA sets its base P/T before the spell"
    );
    cast_targeted_resolve(
        &mut engine,
        "multiply_by_zero",
        mana_gift(0, 0, 1, 0, 0, 1),
        target_object(crawler).remove(0),
    );
    assert_eq!(
        engine.state.objects[&crawler].zone,
        Zone::Graveyard,
        "Multiply by Zero overrides a characteristic-defining P/T ability"
    );

    let mut engine = game(166_017_013, "swamp", "forest");
    let land = inject_permanent_on_battlefield(&mut engine, 1, "forest");
    let card = inject_card_into_hand(&mut engine, 0, "multiply_by_zero");
    give_mana(&mut engine, 0, mana_gift(0, 0, 1, 0, 0, 1));
    let slot = hand_index_for_card(&engine, 0, "multiply_by_zero");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(land)))
            .is_err(),
        "a land is not a legal creature target"
    );
    assert_eq!(engine.state.objects[&card].zone, Zone::Hand);
    assert_eq!(first_player_mana(&engine), (0, 0, 1, 0, 0, 1));

    let mut engine = game(166_017_014, "swamp", "forest");
    let target = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut engine, 1, "hill_giant", 3, 3);
    let spell = cast_from_hand(
        &mut engine,
        0,
        "multiply_by_zero",
        mana_gift(0, 0, 1, 0, 0, 1),
        target_object(target),
    );
    cast_in_response(
        &mut engine,
        1,
        "shock",
        mana_gift(0, 0, 0, 1, 0, 0),
        target_object(target).remove(0),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&target].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&bystander].zone, Zone::Battlefield);
    assert_eq!(
        (
            engine.effective_power(bystander),
            engine.effective_toughness(bystander)
        ),
        (Some(3), Some(3)),
        "the stale spell affects nothing"
    );
    assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);
}

// ── q166-03 Scar extra paths ──────────────────────────────────────────────

#[test]
fn q166_scar_uses_either_hybrid_color_and_annihilates_counters() {
    let mut engine = game(166_018_000, "swamp", "mountain");
    let bear = inject_creature_with_stats(&mut engine, 1, "hill_giant", 3, 3);
    cast_targeted_resolve(
        &mut engine,
        "battlegrowth",
        mana_gift(0, 0, 0, 0, 1, 0),
        target_object(bear).remove(0),
    );
    assert_eq!(
        engine.state.objects[&bear].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        (
            engine.effective_power(bear),
            engine.effective_toughness(bear)
        ),
        (Some(4), Some(4))
    );
    cast_targeted_resolve(
        &mut engine,
        "scar",
        mana_gift(0, 0, 0, 1, 0, 0),
        target_object(bear).remove(0),
    );
    assert_eq!(
        engine.state.objects[&bear].counter_count(CounterKind::PlusOnePlusOne),
        0,
        "+1/+1 and -1/-1 counters annihilate (CR 122.3)"
    );
    assert_eq!(
        engine.state.objects[&bear].counter_count(CounterKind::MinusOneMinusOne),
        0
    );
    assert_eq!(
        (
            engine.effective_power(bear),
            engine.effective_toughness(bear)
        ),
        (Some(3), Some(3)),
        "red paid the hybrid cost"
    );

    cast_targeted_resolve(
        &mut engine,
        "scar",
        mana_gift(0, 0, 1, 0, 0, 0),
        target_object(bear).remove(0),
    );
    assert_eq!(
        engine.state.objects[&bear].counter_count(CounterKind::MinusOneMinusOne),
        1
    );
    assert_eq!(
        (
            engine.effective_power(bear),
            engine.effective_toughness(bear)
        ),
        (Some(2), Some(2)),
        "black paid the hybrid cost"
    );
    cast_targeted_resolve(
        &mut engine,
        "scar",
        mana_gift(0, 0, 1, 0, 0, 0),
        target_object(bear).remove(0),
    );
    assert_eq!(
        engine.state.objects[&bear].counter_count(CounterKind::MinusOneMinusOne),
        2,
        "counters accumulate"
    );
    assert_eq!(
        (
            engine.effective_power(bear),
            engine.effective_toughness(bear)
        ),
        (Some(1), Some(1))
    );
    cast_targeted_resolve(
        &mut engine,
        "scar",
        mana_gift(0, 0, 1, 0, 0, 0),
        target_object(bear).remove(0),
    );
    assert_eq!(
        engine.state.objects[&bear].zone,
        Zone::Graveyard,
        "a 0/0 dies to state-based actions"
    );

    let mut engine = game(166_018_001, "swamp", "mountain");
    let land = inject_permanent_on_battlefield(&mut engine, 1, "forest");
    let card = inject_card_into_hand(&mut engine, 0, "scar");
    give_mana(&mut engine, 0, mana_gift(0, 0, 1, 0, 0, 0));
    let slot = hand_index_for_card(&engine, 0, "scar");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(land)))
            .is_err(),
        "Scar requires a creature target"
    );
    assert_eq!(engine.state.objects[&card].zone, Zone::Hand);
    assert_eq!(first_player_mana(&engine), (0, 0, 1, 0, 0, 0));
    let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut engine, 1, "hill_giant", 3, 3);
    let slot = hand_index_for_card(&engine, 0, "scar");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(bear)))
        .expect("cast the Scar already in hand with the retained mana");
    cast_in_response(
        &mut engine,
        1,
        "shock",
        mana_gift(0, 0, 0, 1, 0, 0),
        target_object(bear).remove(0),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(
        engine.state.objects[&bystander].counter_count(CounterKind::MinusOneMinusOne),
        0,
        "the stale targeted creature gets no counter"
    );
    assert_eq!(engine.state.objects[&card].zone, Zone::Graveyard);
}

// ── q166-03 Eliminate extra paths ─────────────────────────────────────────

#[test]
fn q166_eliminate_handles_tokens_x_costs_indestructible_and_illegal_targets() {
    let mut engine = game(166_019_000, "swamp", "forest");
    let endless = inject_card_into_hand(&mut engine, 0, "endless_one");
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 0, 4));
    let slot = hand_index_for_card(&engine, 0, "endless_one");
    engine
        .apply_scenario_command(0, &cast_spell_x(slot, vec![], 4))
        .expect("cast Endless One with X=4");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        endless,
        battlefield_object_for_card(&engine, 0, "endless_one")
    );
    assert_eq!(
        engine.state.objects[&endless].counter_count(CounterKind::PlusOnePlusOne),
        4
    );
    cast_targeted_resolve(
        &mut engine,
        "eliminate",
        mana_gift(0, 0, 1, 0, 0, 1),
        target_object(endless).remove(0),
    );
    assert_eq!(
        engine.state.objects[&endless].zone,
        Zone::Graveyard,
        "X in the mana cost is 0 (2020-06-23 ruling), so the 4/4 is a legal target"
    );

    let mut engine = game(166_019_002, "swamp", "forest");
    cast_from_hand(
        &mut engine,
        0,
        "dragon_fodder",
        mana_gift(0, 0, 0, 1, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    let tokens = battlefield_token_oids(&engine, 0, "goblin_r_1_1");
    assert_eq!(tokens.len(), 2, "Dragon Fodder created two Goblin tokens");
    let token = tokens[0];
    let other = tokens[1];
    cast_targeted_resolve(
        &mut engine,
        "eliminate",
        mana_gift(0, 0, 1, 0, 0, 1),
        target_object(token).remove(0),
    );
    assert!(
        !engine.state.players[0].battlefield.contains(&token),
        "the token has mana value 0 (2020-06-23 ruling) and is destroyed"
    );
    assert!(engine.state.players[0].battlefield.contains(&other));
    assert_eq!(battlefield_token_oids(&engine, 0, "goblin_r_1_1").len(), 1);

    let mut engine = game(166_019_003, "swamp", "forest");
    let myr = inject_creature_with_stats(&mut engine, 1, "darksteel_myr", 0, 1);
    cast_targeted_resolve(
        &mut engine,
        "eliminate",
        mana_gift(0, 0, 1, 0, 0, 1),
        target_object(myr).remove(0),
    );
    assert_eq!(
        engine.state.objects[&myr].zone,
        Zone::Battlefield,
        "an indestructible creature survives Destroy"
    );
    assert!(engine.effective_has_keyword(myr, Keyword::Indestructible));

    let mut engine = game(166_019_004, "swamp", "forest");
    let ring = inject_permanent_on_battlefield(&mut engine, 1, "sol_ring");
    let land = inject_permanent_on_battlefield(&mut engine, 1, "forest");
    let high = inject_creature_with_stats(&mut engine, 1, "hill_giant", 3, 3);
    let card = inject_card_into_hand(&mut engine, 0, "eliminate");
    give_mana(&mut engine, 0, mana_gift(0, 0, 1, 0, 0, 1));
    for illegal in [ring, land, high] {
        let slot = hand_index_for_card(&engine, 0, "eliminate");
        assert!(
            engine
                .apply_scenario_command(0, &cast_spell(slot, target_object(illegal)))
                .is_err(),
            "noncreature/nonplaneswalker or mana value above three is rejected"
        );
        assert_eq!(engine.state.objects[&card].zone, Zone::Hand);
        assert_eq!(first_player_mana(&engine), (0, 0, 1, 0, 0, 1));
        assert!(engine.state.stack.is_empty());
    }
}

#[test]
fn q166_eliminate_fizzles_a_stale_target() {
    let mut engine = game(166_019_010, "swamp", "forest");
    let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    let spell = cast_from_hand(
        &mut engine,
        0,
        "eliminate",
        mana_gift(0, 0, 1, 0, 0, 1),
        target_object(bear),
    );
    cast_in_response(
        &mut engine,
        1,
        "shock",
        mana_gift(0, 0, 0, 1, 0, 0),
        target_object(bear).remove(0),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);
    assert!(engine.state.stack.is_empty());
}

// ── q166-02 Cathartic Adept extra paths ───────────────────────────────────

#[test]
fn q166_cathartic_adept_mills_self_or_opponent_and_requires_tap_target_and_control() {
    let mut engine = game(166_020_000, "island", "forest");
    let card = cast_from_hand(
        &mut engine,
        0,
        "cathartic_adept",
        mana_gift(0, 1, 0, 0, 0, 0),
        vec![],
    );
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact {{U}}"
    );
    resolve_entire_stack_two_player(&mut engine);
    let adept = battlefield_object_for_card(&engine, 0, "cathartic_adept");
    assert_eq!(adept, card);
    assert!(engine.state.objects[&adept].summoning_sick);
    let opponent = engine.state.players[1].id;
    assert!(
        apply_ability(&mut engine, 0, adept, 0, target_player(opponent)).is_err(),
        "summoning sickness prevents paying {{T}}"
    );
    assert!(!engine.state.objects[&adept].tapped);

    advance_to_controller_next_main1(&mut engine);
    let own_top = *engine.state.players[0]
        .library
        .front()
        .expect("own library nonempty");
    let own_library = engine.state.players[0].library.len();
    let own_graveyard = engine.state.players[0].graveyard.len();
    let opponent_library = engine.state.players[1].library.len();
    apply_ability(&mut engine, 0, adept, 0, target_player(0)).expect("mill self");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[0].library.len(), own_library - 1);
    assert_eq!(engine.state.players[0].graveyard.len(), own_graveyard + 1);
    assert_eq!(engine.state.objects[&own_top].zone, Zone::Graveyard);
    assert_eq!(
        engine.state.players[1].library.len(),
        opponent_library,
        "the opponent's library is untouched"
    );
    assert!(engine.state.objects[&adept].tapped);

    let mut engine = game(166_020_001, "island", "forest");
    let adept = inject_creature_with_stats(&mut engine, 0, "cathartic_adept", 1, 1);
    assert!(
        apply_ability(&mut engine, 0, adept, 0, vec![]).is_err(),
        "a target player is required"
    );
    assert!(
        apply_ability(&mut engine, 1, adept, 0, target_player(0)).is_err(),
        "another player cannot activate the Adept"
    );
    assert!(!engine.state.objects[&adept].tapped);
    let opponent = engine.state.players[1].id;
    apply_ability(&mut engine, 0, adept, 0, target_player(opponent)).expect("first activation");
    resolve_entire_stack_two_player(&mut engine);
    assert!(
        apply_ability(&mut engine, 0, adept, 0, target_player(opponent)).is_err(),
        "an already-tapped Adept cannot pay {{T}} again"
    );
}
