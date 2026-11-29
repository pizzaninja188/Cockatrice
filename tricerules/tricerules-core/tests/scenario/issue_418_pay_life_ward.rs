//! Issue #418 — Ward—Pay N life through the shared resolution-cost payment service.
//!
//! CR 702.21a: ward triggers when the permanent becomes the target of a spell or ability an
//! opponent controls and counters it unless that player pays the ward cost. CR 118.12 governs
//! "unless" costs, and CR 119.4 lets a player pay life only if their life total is at least the
//! amount (paying down to exactly 0 is allowed). The fixtures below isolate the ward cost from
//! any printed card's other abilities; actual-card coverage lives with each admitted card.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::ResolutionChoiceDecision;

const PAY_LIFE_WARD: &str = r#"(
  id: "pay_life_ward_fixture",
  name: "Pay Life Ward Fixture",
  face_id: "pay_life_ward_fixture",
  mana_cost: "{1}{B}",
  types: ["Creature", "Zombie"],
  power: 2,
  toughness: 2,
  triggered_abilities: [(
    ability_id: "ward",
    presentation: Fallback,
    trigger: WheneverSelfBecomesTarget(source: SpellOrAbility, source_controller: Opponent),
    program: Some((body: (steps: [
      (id: "ward", kind: Perform(CounterTriggeringStackObjectUnlessPays(cost: PayLife(amount: 2)))),
    ]))),
  )],
)"#;

const GRANTED_PAY_LIFE_WARD: &str = r#"(
  id: "granted_pay_life_ward_fixture",
  name: "Granted Pay Life Ward Fixture",
  face_id: "granted_pay_life_ward_fixture",
  mana_cost: "{1}{R}",
  types: ["Creature", "Goblin"],
  power: 2,
  toughness: 2,
  static_abilities: [(
    ability_id: "grant",
    presentation: Fallback,
    definition: GrantTriggeredAbilityToPermanents(
      filter: (kind: Creature, controller: You),
      triggered_abilities: [(
        ability_id: "granted_ward",
        presentation: Fallback,
        trigger: WheneverSelfBecomesTarget(source: SpellOrAbility, source_controller: Opponent),
        program: Some((body: (steps: [
          (id: "ward", kind: Perform(CounterTriggeringStackObjectUnlessPays(cost: PayLife(amount: 2)))),
        ]))),
      )],
    ),
  )],
)"#;

fn engine(seed: u64, players: &[i32]) -> GameEngine {
    let registry = Box::leak(Box::new(
        tricerules_card_model::CardRegistry::from_chunks_and_tokens(
            &[
                PAY_LIFE_WARD,
                GRANTED_PAY_LIFE_WARD,
                include_str!("../../../tricerules-cards/data/island.ron"),
                include_str!("../../../tricerules-cards/data/swamp.ron"),
                include_str!("../../../tricerules-cards/data/unsummon.ron"),
                include_str!("../../../tricerules-cards/data/grizzly_bears.ron"),
            ],
            &[],
        )
        .expect("pay-life Ward fixture registry validates"),
    ));
    let decks = Some(
        players
            .iter()
            .map(|_| vec!["island".to_string(); 30])
            .collect::<Vec<_>>(),
    );
    let mut engine =
        GameEngine::new(registry, seed, players, 20, decks, true).expect("fixture engine");
    advance_to_main1_from_game_start(&mut engine);
    for index in 0..players.len() {
        grant_pool(&mut engine, index);
    }
    engine
}

/// P0 casts Unsummon at P1's warded creature and both players pass to Ward's payment prompt.
fn unsummon_into_ward(engine: &mut GameEngine, target: u32) -> (u32, RuledEventBatch) {
    inject_card_into_hand(engine, 0, "unsummon");
    grant_pool(engine, 0);
    let slot = hand_index_for_card(engine, 0, "unsummon");
    let spell_id = engine.state.players[0].hand[slot];
    semantic::accepted(engine, 0, &cast_spell(slot, target_object(target)));
    assert_eq!(engine.state.stack.len(), 2, "Ward triggers above Unsummon");
    let batch = pass_both_players_with_batch(engine);
    (spell_id, batch)
}

fn ward_prompt(batch: &RuledEventBatch) -> rv1::ResolutionChoiceRequired {
    batch
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(prompt)) => Some(prompt.clone()),
            _ => None,
        })
        .expect("Ward publishes its payment prompt")
}

/// Put a fixture card onto the battlefield through the engine's ordinary entry, so its static
/// grant is registered (direct object injection bypasses continuous-effect setup).
fn enter_battlefield(engine: &mut GameEngine, player: usize, card_id: &str, name: &str) -> u32 {
    use tricerules_proto::ruled::v1::{dev_command, DevCommand, DevMoveCard, DevZone};
    let object_id = inject_library_card(engine, player, card_id);
    let player_id = engine.state.players[player].id;
    engine.enable_dev_commands();
    engine
        .apply_scenario_command(
            player_id,
            &RuledCommand {
                cmd: Some(Cmd::DevCommand(DevCommand {
                    target_player_id: player_id,
                    dev: Some(dev_command::Dev::MoveCard(DevMoveCard {
                        card_name: name.into(),
                        zone: DevZone::Battlefield as i32,
                        ready: true,
                    })),
                })),
            },
        )
        .expect("move the fixture onto the battlefield");
    assert_eq!(engine.state.objects[&object_id].zone, Zone::Battlefield);
    object_id
}

fn on_stack(engine: &GameEngine, object_id: u32) -> bool {
    engine.state.stack.iter().any(|item| item.id == object_id)
}

#[test]
fn issue_418_paying_life_preserves_the_targeting_spell() {
    let mut engine = engine(418_001, &[0, 1]);
    let warded = inject_creature_on_battlefield(&mut engine, 1, "pay_life_ward_fixture");
    let (spell_id, batch) = unsummon_into_ward(&mut engine, warded);

    let pending = engine
        .state
        .pending_resolution
        .as_ref()
        .expect("Ward offer");
    assert_eq!(
        pending.deciding_player, 0,
        "the targeting player pays (CR 702.21a)"
    );
    assert_eq!(
        pending.presentation.choice_kind,
        ChoiceKind::ResolutionBranch
    );
    let prompt = ward_prompt(&batch);
    assert_eq!(prompt.deciding_player_id, 0);
    assert_eq!(prompt.resolution_branches.len(), 1);
    assert_eq!(prompt.resolution_branches[0].label, "Pay 2 life");
    assert!(prompt.resolution_branches[0].selectable);

    semantic::accepted(
        &mut engine,
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::SelectBranch),
    );
    assert_eq!(engine.state.players[0].life, 18, "exactly 2 life is paid");
    assert_eq!(engine.state.players[1].life, 20);
    assert_eq!(
        engine.state.turn_history.current.player(0).life_lost,
        2,
        "paying life is life lost this turn for history-dependent cards"
    );
    assert!(engine.state.pending_resolution.is_none());
    assert!(
        on_stack(&engine, spell_id),
        "paying Ward preserves Unsummon"
    );
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&warded].zone, Zone::Hand);
}

#[test]
fn issue_418_declining_counters_and_keeps_life() {
    let mut engine = engine(418_002, &[0, 1]);
    let warded = inject_creature_on_battlefield(&mut engine, 1, "pay_life_ward_fixture");
    let (spell_id, _) = unsummon_into_ward(&mut engine, warded);
    semantic::accepted(
        &mut engine,
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    );
    assert_eq!(engine.state.players[0].life, 20);
    assert!(!on_stack(&engine, spell_id));
    assert_eq!(engine.state.objects[&spell_id].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&warded].zone, Zone::Battlefield);
}

#[test]
fn issue_418_too_little_life_counters_without_a_prompt() {
    let mut engine = engine(418_003, &[0, 1]);
    let warded = inject_creature_on_battlefield(&mut engine, 1, "pay_life_ward_fixture");
    engine.state.players[0].life = 1;
    let (spell_id, batch) = unsummon_into_ward(&mut engine, warded);
    assert!(
        engine.state.pending_resolution.is_none(),
        "no offer at 1 life"
    );
    assert!(!batch.events.iter().any(|event| matches!(
        event.ev,
        Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(_))
    )));
    assert!(!on_stack(&engine, spell_id));
    assert_eq!(engine.state.objects[&spell_id].zone, Zone::Graveyard);
    assert_eq!(engine.state.players[0].life, 1);
}

#[test]
fn issue_418_life_equal_to_the_cost_is_payable() {
    let mut engine = engine(418_004, &[0, 1]);
    let warded = inject_creature_on_battlefield(&mut engine, 1, "pay_life_ward_fixture");
    engine.state.players[0].life = 2;
    let (_, batch) = unsummon_into_ward(&mut engine, warded);
    assert!(
        engine.state.pending_resolution.is_some(),
        "CR 119.4: a player at exactly 2 life may pay 2 life"
    );
    assert!(ward_prompt(&batch).resolution_branches[0].selectable);
}

#[test]
fn issue_418_invalid_answers_leave_the_offer_unchanged() {
    let mut engine = engine(418_005, &[0, 1]);
    let warded = inject_creature_on_battlefield(&mut engine, 1, "pay_life_ward_fixture");
    let (spell_id, _) = unsummon_into_ward(&mut engine, warded);
    let bears = inject_card_into_hand(&mut engine, 0, "grizzly_bears");

    // An object choice and a mana payment are not answers to a life payment.
    assert!(engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![bears]))
        .is_err());
    assert!(engine
        .apply_scenario_command(
            0,
            &submit_resolution_decision(ResolutionChoiceDecision::PayMana)
        )
        .is_err());
    // Only the targeting player may answer.
    assert!(engine
        .apply_scenario_command(
            1,
            &submit_resolution_decision(ResolutionChoiceDecision::SelectBranch)
        )
        .is_err());
    assert_eq!(engine.state.players[0].life, 20);
    assert!(engine.state.pending_resolution.is_some());
    assert!(on_stack(&engine, spell_id));

    semantic::accepted(
        &mut engine,
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::SelectBranch),
    );
    assert_eq!(engine.state.players[0].life, 18);
}

#[test]
fn issue_418_ward_ignores_its_controllers_own_spell() {
    let mut engine = engine(418_006, &[0, 1]);
    let warded = inject_creature_on_battlefield(&mut engine, 0, "pay_life_ward_fixture");
    inject_card_into_hand(&mut engine, 0, "unsummon");
    grant_pool(&mut engine, 0);
    let slot = hand_index_for_card(&engine, 0, "unsummon");
    semantic::accepted(&mut engine, 0, &cast_spell(slot, target_object(warded)));
    assert_eq!(
        engine.state.stack.len(),
        1,
        "no Ward trigger for its controller"
    );
}

#[test]
fn issue_418_only_the_targeting_opponent_pays_in_multiplayer() {
    let mut engine = engine(418_007, &[0, 1, 2]);
    let warded = inject_creature_on_battlefield(&mut engine, 1, "pay_life_ward_fixture");
    inject_card_into_hand(&mut engine, 0, "unsummon");
    grant_pool(&mut engine, 0);
    let slot = hand_index_for_card(&engine, 0, "unsummon");
    let spell_id = engine.state.players[0].hand[slot];
    semantic::accepted(&mut engine, 0, &cast_spell(slot, target_object(warded)));
    assert_eq!(engine.state.stack.len(), 2);
    for _ in 0..3 {
        let player = engine.state.priority_player_id();
        engine
            .apply_scenario_command(player, &pass())
            .expect("each player passes priority");
    }
    let pending = engine
        .state
        .pending_resolution
        .as_ref()
        .expect("Ward offer");
    assert_eq!(pending.deciding_player, 0);
    assert!(engine
        .apply_scenario_command(
            2,
            &submit_resolution_decision(ResolutionChoiceDecision::SelectBranch)
        )
        .is_err());
    semantic::accepted(
        &mut engine,
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::SelectBranch),
    );
    assert_eq!(engine.state.players[0].life, 18);
    assert_eq!(engine.state.players[1].life, 20);
    assert_eq!(engine.state.players[2].life, 20);
    assert!(on_stack(&engine, spell_id));
}

#[test]
fn issue_418_granted_pay_life_ward_protects_the_cohort() {
    let mut engine = engine(418_008, &[0, 1]);
    enter_battlefield(
        &mut engine,
        1,
        "granted_pay_life_ward_fixture",
        "Granted Pay Life Ward Fixture",
    );
    let bears = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let (spell_id, batch) = unsummon_into_ward(&mut engine, bears);
    assert_eq!(
        ward_prompt(&batch).resolution_branches[0].label,
        "Pay 2 life"
    );
    semantic::accepted(
        &mut engine,
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    );
    assert!(!on_stack(&engine, spell_id));
    assert_eq!(engine.state.objects[&bears].zone, Zone::Battlefield);
}

#[test]
fn issue_418_replayed_offer_is_deterministic() {
    let run = || {
        let mut engine = engine(418_009, &[0, 1]);
        let warded = inject_creature_on_battlefield(&mut engine, 1, "pay_life_ward_fixture");
        let (_, batch) = unsummon_into_ward(&mut engine, warded);
        let prompt = ward_prompt(&batch);
        semantic::accepted(
            &mut engine,
            0,
            &submit_resolution_decision(ResolutionChoiceDecision::SelectBranch),
        );
        pass_both_players(&mut engine);
        (
            format!("{prompt:?}"),
            engine.state.players[0].life,
            engine.state.objects[&warded].zone,
        )
    };
    assert_eq!(run(), run());
}

// ---- Actual cards ----------------------------------------------------------------------------
// Hexing Squelcher (96c2d71e-0fc9-42aa-bc6b-6d0ae3f66f8b) and Purging Stormbrood // Absorb
// Essence (5e8086d5-ea48-4555-b65a-a33d08ba4afd), checked 2026-11-29 against the pinned
// Scryfall snapshot and rulings.

fn card_engine(seed: u64, p0: &[&str], p1: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("island", p0), deck_with("swamp", p1)]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut engine);
    grant_pool(&mut engine, 0);
    grant_pool(&mut engine, 1);
    engine
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    use tricerules_proto::ruled::v1::{ChooseTriggerTarget, TargetRefKind};
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: vec![TargetRef {
                object_id,
                group_index: 0,
                kind: TargetRefKind::Permanent as i32,
                ..Default::default()
            }],
        })),
    }
}

fn hand_slot(engine: &GameEngine, player: usize, object_id: u32) -> usize {
    engine.state.players[player]
        .hand
        .iter()
        .position(|card| *card == object_id)
        .expect("card in hand")
}

fn unsummon_target(engine: &mut GameEngine, target: u32) -> u32 {
    let unsummon = relocate_to_hand(engine, 0, "unsummon");
    grant_pool(engine, 0);
    let slot = hand_slot(engine, 0, unsummon);
    semantic::accepted(engine, 0, &cast_spell(slot, target_object(target)));
    unsummon
}

#[test]
fn issue_418_hexing_squelcher_wards_itself_and_other_creatures() {
    let mut engine = card_engine(
        418_101,
        &["unsummon", "unsummon"],
        &["hexing_squelcher", "grizzly_bears"],
    );
    let squelcher = move_ready_to_battlefield(&mut engine, 1, "hexing_squelcher");
    let bears = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");

    // The granted Ward protects another creature the Squelcher's controller controls.
    let spell_id = unsummon_target(&mut engine, bears);
    assert_eq!(
        engine.state.stack.len(),
        2,
        "granted Ward triggers above Unsummon"
    );
    pass_both_players(&mut engine);
    assert_eq!(
        engine
            .state
            .pending_resolution
            .as_ref()
            .expect("Ward")
            .deciding_player,
        0
    );
    semantic::accepted(
        &mut engine,
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    );
    assert!(!on_stack(&engine, spell_id));
    assert_eq!(engine.state.objects[&bears].zone, Zone::Battlefield);

    // The Squelcher's own Ward triggers exactly once; the grant excludes the Squelcher.
    let spell_id = unsummon_target(&mut engine, squelcher);
    assert_eq!(
        engine.state.stack.len(),
        2,
        "one Ward for the Squelcher itself"
    );
    pass_both_players(&mut engine);
    semantic::accepted(
        &mut engine,
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::SelectBranch),
    );
    assert_eq!(engine.state.players[0].life, 18);
    assert!(on_stack(&engine, spell_id));
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&squelcher].zone, Zone::Hand);
}

/// The active player P0 casts a spell; P1 answers with a spell from hand targeting `target`.
fn opponent_responds(engine: &mut GameEngine, card_id: &str, target: u32) -> u32 {
    let response = relocate_to_hand(engine, 1, card_id);
    let priority = engine.state.priority_player_id();
    assert_eq!(priority, 0, "the caster holds priority after casting");
    engine
        .apply_scenario_command(0, &pass())
        .expect("P0 passes priority to P1");
    grant_pool(engine, 1);
    let slot = hand_slot(engine, 1, response);
    semantic::accepted(engine, 1, &cast_spell(slot, target_object(target)));
    response
}

#[test]
fn issue_418_hexing_squelcher_and_its_controllers_spells_cannot_be_countered() {
    let mut engine = card_engine(
        418_102,
        &["hexing_squelcher", "grizzly_bears"],
        &["counterspell", "counterspell"],
    );
    let squelcher = relocate_to_hand(&mut engine, 0, "hexing_squelcher");
    let bears = relocate_to_hand(&mut engine, 0, "grizzly_bears");
    grant_pool(&mut engine, 0);
    let slot = hand_slot(&engine, 0, squelcher);
    semantic::accepted(&mut engine, 0, &cast_spell(slot, Vec::new()));
    opponent_responds(&mut engine, "counterspell", squelcher);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&squelcher].zone,
        Zone::Battlefield,
        "This spell can't be countered"
    );

    // With the Squelcher out, its controller's later spells can't be countered either.
    grant_pool(&mut engine, 0);
    let slot = hand_slot(&engine, 0, bears);
    semantic::accepted(&mut engine, 0, &cast_spell(slot, Vec::new()));
    opponent_responds(&mut engine, "counterspell", bears);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&bears].zone,
        Zone::Battlefield,
        "Spells you control can't be countered"
    );
}

#[test]
fn issue_418_purging_stormbrood_ward_and_entry_counter_removal() {
    use tricerules_cards::CounterKind;
    let mut engine = card_engine(
        418_103,
        &["purging_stormbrood_absorb_essence"],
        &["grizzly_bears", "unsummon"],
    );
    let bears = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    {
        let object = engine.state.objects.get_mut(&bears).expect("bears");
        object.counters.insert(CounterKind::PlusOnePlusOne, 2);
        object.counters.insert(CounterKind::Charge, 1);
    }
    let stormbrood = relocate_to_hand(&mut engine, 0, "purging_stormbrood_absorb_essence");
    grant_pool(&mut engine, 0);
    let slot = hand_slot(&engine, 0, stormbrood);
    semantic::accepted(&mut engine, 0, &cast_spell_face(slot, Vec::new(), 0));
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&stormbrood].zone, Zone::Battlefield);
    semantic::accepted(&mut engine, 0, &choose_trigger_target(bears));
    resolve_entire_stack_two_player(&mut engine);
    assert!(
        engine.state.objects[&bears]
            .counters
            .values()
            .all(|count| *count == 0),
        "every counter is removed from the target"
    );

    // Ward—Pay 2 life on the creature face: the opposing Unsummon is countered on decline.
    let unsummon = relocate_to_hand(&mut engine, 1, "unsummon");
    engine
        .apply_scenario_command(0, &pass())
        .expect("P0 passes priority to P1");
    grant_pool(&mut engine, 1);
    let slot = hand_slot(&engine, 1, unsummon);
    semantic::accepted(&mut engine, 1, &cast_spell(slot, target_object(stormbrood)));
    assert_eq!(engine.state.stack.len(), 2, "Ward triggers above Unsummon");
    pass_both_players(&mut engine);
    assert_eq!(
        engine
            .state
            .pending_resolution
            .as_ref()
            .expect("Ward")
            .deciding_player,
        1
    );
    semantic::accepted(
        &mut engine,
        1,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    );
    assert!(!on_stack(&engine, unsummon));
    assert_eq!(engine.state.objects[&stormbrood].zone, Zone::Battlefield);
    assert_eq!(engine.state.players[1].life, 20);
}

#[test]
fn issue_418_absorb_essence_pumps_and_grants_lifelink_and_hexproof() {
    use tricerules_cards::Keyword;
    let mut engine = card_engine(
        418_104,
        &["purging_stormbrood_absorb_essence", "grizzly_bears"],
        &[],
    );
    let bears = move_ready_to_battlefield(&mut engine, 0, "grizzly_bears");
    let omen = relocate_to_hand(&mut engine, 0, "purging_stormbrood_absorb_essence");
    let library_before = engine.state.players[0].library.len();
    grant_pool(&mut engine, 0);
    let slot = hand_slot(&engine, 0, omen);
    semantic::accepted(
        &mut engine,
        0,
        &cast_spell_face(slot, target_object(bears), 1),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(bears), Some(4));
    assert!(engine.effective_has_keyword(bears, Keyword::Lifelink));
    assert!(engine.effective_has_keyword(bears, Keyword::Hexproof));
    assert_eq!(
        engine.state.objects[&omen].zone,
        Zone::Library,
        "the Omen is shuffled into its owner's library"
    );
    assert_eq!(engine.state.players[0].library.len(), library_before + 1);
}
