//! Actual-card scenarios for the queue-v125 three-family batch.
//!
//! * `q125-01-payload-cantrips`: Cunning Strike, Disrupt, Electrolyze, Shake the Foundations;
//! * `q125-02-landcycling-permanents`: Ash Barrens, Free Borg Revolutionaries,
//!   Undulating Witness;
//! * `q125-03-madness-remainder`: Biting Rain, Broken Concentration, Chilling Grasp,
//!   Hell Mongrel, Markov Baron, Murderous Compulsion, Psychotic Haze, Revolutionist,
//!   Terminal Agony.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 109.5, 115.1a/115.3, 118.12/118.12a, 119.3/119.4, 120.2/120.3/120.3a, 121.1, 400.7,
//! 406.3, 502.3, 514.2, 601.2c/601.2d, 603.6a, 604.2, 605.1a/605.3b, 608.2b/608.2c,
//! 611.2a/611.2c/611.3b, 613.4c, 701.6, 701.8, 701.23a-b, 701.24, 701.26, 702.9a,
//! 702.15a-b, 702.29a-b, 702.35a-d and 702.51a-c.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    AbilitySourceZone, ActivateAbility, CastMethod, CastSpell, ResolutionChoiceDecision,
    RuledCommand, SubmitResolutionChoice, TargetRef, TargetRefKind,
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

fn hand_size(e: &GameEngine, player: usize) -> usize {
    e.state.players[player].hand.len()
}

fn library_size(e: &GameEngine, player: usize) -> usize {
    e.state.players[player].library.len()
}

fn player_target_in_group(pid: i32, group: u32) -> Vec<TargetRef> {
    let mut target = target_player(pid);
    target[0].group_index = group;
    target
}

fn grouped(object_ids: &[u32]) -> Vec<TargetRef> {
    object_ids
        .iter()
        .map(|object_id| TargetRef {
            object_id: *object_id,
            ..Default::default()
        })
        .collect()
}

fn stack_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Stack as i32,
        ..Default::default()
    }]
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(
            tricerules_proto::ruled::v1::ChooseTriggerTarget {
                decline: false,
                selected_modes: Vec::new(),
                targets: target_object(object_id),
            },
        )),
    }
}

/// Activate a permanent ability with the source's current zone-change generation, for a
/// permanent that entered through a madness cast rather than direct fixture insertion.
fn activate_current_with_costs(
    e: &GameEngine,
    source: u32,
    ability_index: u32,
    cost_selections: Vec<tricerules_proto::ruled::v1::CostSelection>,
) -> RuledCommand {
    let mut command = activate_ability_with_costs(source, ability_index, vec![], cost_selections);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.expected_zone_change_generation = e
        .state
        .zone_change_generation
        .get(&source)
        .copied()
        .unwrap_or(0);
    command
}

/// Activate a hand-zone ability (basic landcycling) on the card at `hand_index`.
fn activate_hand_ability(e: &GameEngine, hand_index: usize, ability_index: u32) -> RuledCommand {
    let object = e.state.players[0].hand[hand_index];
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: object,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&object)
                .copied()
                .unwrap_or(0),
            ability_index,
            ..Default::default()
        })),
    }
}

/// The madness special-cast offer command, copied from the shipped queue-v121/q124 helper.
fn madness_code(e: &GameEngine, oid: u32, targets: Vec<TargetRef>) -> RuledCommand {
    let offer_id = e
        .state
        .pending_resolution
        .as_ref()
        .expect("madness offer")
        .continuation
        .stack()
        .unwrap()
        .item
        .id as u64;
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            resolution_prompt_id: 0,
            decision: ResolutionChoiceDecision::CastSpell as i32,
            cast_spell: Some(CastSpell {
                source: Some(CastSource {
                    location: Some(
                        tricerules_proto::ruled::v1::cast_source::Location::ExileObjectId(oid),
                    ),
                    expected_zone_change_generation: Some(e.state.zone_change_generation[&oid]),
                }),
                cast_method: CastMethod::Madness as i32,
                casting_permission_id: Some(offer_id),
                targets,
                ..Default::default()
            }),
            ..Default::default()
        })),
    }
}

/// Discard `card` to Mad Prophet, accept the madness offer with `targets`, and return the card
/// object id. Mad Prophet's {T}, Discard a card: Draw a card is a shipped card and its draw is
/// part of this helper's resolution.
fn discard_to_mad_prophet_then_cast_madness(
    e: &mut GameEngine,
    card: &str,
    madness_mana: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let prophet = inject_permanent_on_battlefield(e, 0, "mad_prophet");
    let oid = inject_card_into_hand(e, 0, card);
    let discard_slot = hand_index_for_card(e, 0, card);
    give_mana(e, 0, madness_mana);
    e.apply_scenario_command(
        0,
        &activate_ability_with_costs(
            prophet,
            0,
            vec![],
            vec![hand_cost_selection(1, discard_slot as u32)],
        ),
    )
    .expect("discard the madness card as an activation cost");
    pass_both_players(e);
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Exile,
        "{card}: madness exiles the discarded card before the offer"
    );
    assert!(
        e.state.pending_resolution.is_some(),
        "{card}: the madness offer is pending"
    );
    e.apply_scenario_command(0, &madness_code(e, oid, targets))
        .unwrap_or_else(|error| panic!("{card}: cast for madness: {error:?}"));
    oid
}

/// Cycle a hand-zone basic-landcycling card and choose `basic` from the published candidates.
/// `nonbasic` must not be a candidate. Returns the chosen basic's object id.
fn cycle_for_basic(e: &mut GameEngine, card: &str, ability_index: u32, basic: u32, nonbasic: u32) {
    let slot = hand_index_for_card(e, 0, card);
    let object = e.state.players[0].hand[slot];
    e.apply_scenario_command(0, &activate_hand_ability(e, slot, ability_index))
        .unwrap_or_else(|error| panic!("{card}: activate basic landcycling: {error:?}"));
    assert_eq!(
        e.state.objects[&object].zone,
        Zone::Graveyard,
        "{card}: discarding itself is an activation cost"
    );
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    let batch = e
        .apply_scenario_command(1, &pass())
        .expect("opponent passes and the landcycling ability resolves");
    let choice = find_resolution_choice(&batch).expect("basic-land search choice");
    assert!(
        choice.candidate_object_ids.contains(&basic),
        "{card}: the basic land is a candidate"
    );
    assert!(
        !choice.candidate_object_ids.contains(&nonbasic),
        "{card}: a nonbasic land is not a candidate"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![basic]))
        .expect("choose the basic land");
    assert_eq!(
        e.state.objects[&basic].zone,
        Zone::Hand,
        "{card}: the searched basic land goes to hand"
    );
}

// ============================================================================
// Family 01: payload cantrips
// ============================================================================

/// Simplest canary: Shake the Foundations is untargeted, so it proves the payload-then-draw
/// composition without a target group: exactly one damage to each nonflying creature, none to a
/// flyer, then one card drawn.
#[test]
fn q125_cantrip_shake_the_foundations_sweeps_nonflyers_and_draws() {
    let mut e = engine(125_010_001, &[], &[]);
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let crow = inject_creature_with_stats(&mut e, 1, "storm_crow", 1, 2);
    inject_card_into_hand(&mut e, 0, "shake_the_foundations");
    give_mana(&mut e, 0, gift(0, 0, 0, 1, 0, 2));
    let hand_before = hand_size(&e, 0);
    let library_before = library_size(&e, 0);
    let slot = hand_index_for_card(&e, 0, "shake_the_foundations");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Shake the Foundations");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&bear].damage, 1, "the nonflyer takes one");
    assert_eq!(
        e.state.objects[&crow].damage, 0,
        "the printed flying exclusion spares Storm Crow"
    );
    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Battlefield,
        "a 2/2 survives one damage"
    );
    assert_eq!(
        hand_size(&e, 0),
        hand_before,
        "the spell leaves the hand and exactly one card is drawn"
    );
    assert_eq!(
        library_size(&e, 0),
        library_before - 1,
        "exactly one card is drawn"
    );
}

/// Cunning Strike: two independent targets, 2 damage to each, then the draw.
#[test]
fn q125_cantrip_cunning_strike_deals_two_and_two_and_draws() {
    let mut e = engine(125_010_002, &[], &[]);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 3);
    inject_card_into_hand(&mut e, 0, "cunning_strike");
    give_mana(&mut e, 0, gift(0, 1, 0, 1, 0, 3));
    let hand_before = hand_size(&e, 0);
    let library_before = library_size(&e, 0);
    let slot = hand_index_for_card(&e, 0, "cunning_strike");
    let mut targets = target_object(bear);
    targets.extend(player_target_in_group(1, 1));
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .expect("cast Cunning Strike at a creature and a player");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Battlefield,
        "a 3/3 survives exactly two damage"
    );
    assert_eq!(
        e.state.objects[&bear].damage, 2,
        "the printed creature damage is exactly two"
    );
    assert_eq!(e.state.players[1].life, 18, "the player takes two");
    assert_eq!(hand_size(&e, 0), hand_before, "cast then draw one");
    assert_eq!(library_size(&e, 0), library_before - 1, "exactly one draw");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "printed cost is paid exactly"
    );
}

/// Cunning Strike's pinned 2014-11-24 ruling: one illegal target still lets the other legal target
/// take damage and still draws.
#[test]
fn q125_cantrip_cunning_strike_stale_creature_still_damages_player_and_draws() {
    let mut e = engine(125_010_003, &[], &[]);
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "cunning_strike");
    give_mana(&mut e, 0, gift(0, 1, 0, 1, 0, 3));
    let slot = hand_index_for_card(&e, 0, "cunning_strike");
    let mut targets = target_object(bear);
    targets.extend(player_target_in_group(1, 1));
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .expect("cast Cunning Strike");
    inject_card_into_hand(&mut e, 0, "unsummon");
    give_mana(&mut e, 0, gift(0, 1, 0, 0, 0, 0));
    let unsummon = hand_index_for_card(&e, 0, "unsummon");
    e.apply_scenario_command(0, &cast_spell(unsummon, target_object(bear)))
        .expect("bounce the creature target in response");
    let library_before = library_size(&e, 0);
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Hand,
        "Unsummon made the creature target illegal"
    );
    assert_eq!(
        e.state.players[1].life, 18,
        "the remaining player target still takes two"
    );
    assert_eq!(
        library_size(&e, 0),
        library_before - 1,
        "the spell still resolves and draws"
    );
}

fn disrupt_branch(pay: bool, seed: u64) {
    let mut e = engine(seed, &[], &[]);
    // Player 0 casts Divination on their own turn so player 1 can cast Disrupt at it.
    inject_card_into_hand(&mut e, 0, "divination");
    give_mana(&mut e, 0, gift(0, 1, 0, 0, 0, 2));
    let divination_slot = hand_index_for_card(&e, 0, "divination");
    let p0_library_before = library_size(&e, 0);
    e.apply_scenario_command(0, &cast_spell(divination_slot, vec![]))
        .expect("player 0 casts Divination");
    let divination = e.state.stack.last().expect("Divination on stack").id;
    e.apply_scenario_command(0, &pass())
        .expect("player 0 yields priority");

    inject_card_into_hand(&mut e, 1, "disrupt");
    give_mana(&mut e, 1, gift(0, 1, 0, 0, 0, 0));
    give_mana(&mut e, 0, gift(0, 0, 0, 0, 0, 1));
    let disrupt = hand_index_for_card(&e, 1, "disrupt");
    let hand_before = hand_size(&e, 1);
    let library_before = library_size(&e, 1);
    e.apply_scenario_command(1, &cast_spell(disrupt, stack_target(divination)))
        .expect("player 1 casts Disrupt at Divination");
    pass_both_players(&mut e);
    let decision = e
        .state
        .pending_resolution
        .as_ref()
        .expect("conditional {1} payment");
    assert_eq!(decision.deciding_player, e.state.players[0].id);
    submit_mana_resolution_decision(
        &mut e,
        0,
        if pay {
            ResolutionChoiceDecision::PayMana
        } else {
            ResolutionChoiceDecision::Decline
        },
    )
    .expect("answer the {1} payment");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.objects[&divination].zone,
        Zone::Graveyard,
        "a resolving or countered Divination is in the graveyard"
    );
    assert_eq!(
        hand_size(&e, 1),
        hand_before,
        "Disrupt leaves the hand and draws one card in both branches"
    );
    assert_eq!(library_size(&e, 1), library_before - 1, "exactly one draw");
    if pay {
        assert_eq!(
            library_size(&e, 0),
            p0_library_before - 2,
            "paying {{1}} lets Divination resolve and draw two"
        );
    } else {
        assert_eq!(
            library_size(&e, 0),
            p0_library_before,
            "declining counters Divination before it draws"
        );
    }
    assert_eq!(e.state.players[0].life, 20, "no life is involved");
}

/// Disrupt's pinned 2008-04-01 ruling: the draw happens whether the targeted spell is countered
/// or its controller pays.
#[test]
fn q125_cantrip_disrupt_draws_whether_the_payment_is_made_or_declined() {
    disrupt_branch(false, 125_010_004);
    disrupt_branch(true, 125_010_005);
}

/// Electrolyze: 2 damage divided as chosen among two creatures, then the draw.
#[test]
fn q125_cantrip_electrolyze_divides_two_damage_and_draws() {
    let mut e = engine(125_010_006, &[], &[]);
    let first = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "electrolyze");
    give_mana(&mut e, 0, gift(0, 1, 0, 1, 0, 1));
    let hand_before = hand_size(&e, 0);
    let library_before = library_size(&e, 0);
    let slot = hand_index_for_card(&e, 0, "electrolyze");
    let targets = vec![
        TargetRef {
            object_id: first,
            damage_amount: 1,
            ..Default::default()
        },
        TargetRef {
            object_id: second,
            damage_amount: 1,
            ..Default::default()
        },
    ];
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .expect("cast Electrolyze divided one and one");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&first].damage, 1);
    assert_eq!(e.state.objects[&second].damage, 1);
    assert_eq!(hand_size(&e, 0), hand_before, "cast then draw one");
    assert_eq!(library_size(&e, 0), library_before - 1, "exactly one draw");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "printed cost is paid exactly"
    );
}

/// Electrolyze's pinned 2017-11-17 ruling: one of two targets illegal leaves only the allocated
/// one damage on the remaining target and still draws.
#[test]
fn q125_cantrip_electrolyze_stale_target_keeps_remaining_damage_and_draw() {
    let mut e = engine(125_010_007, &[], &[]);
    let first = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "electrolyze");
    give_mana(&mut e, 0, gift(0, 1, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "electrolyze");
    let targets = vec![
        TargetRef {
            object_id: first,
            damage_amount: 1,
            ..Default::default()
        },
        TargetRef {
            object_id: second,
            damage_amount: 1,
            ..Default::default()
        },
    ];
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .expect("cast Electrolyze");
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, gift(0, 0, 0, 1, 0, 0));
    let bolt = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(bolt, target_object(first)))
        .expect("kill the first target in response");
    let library_before = library_size(&e, 0);
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.objects[&first].zone,
        Zone::Graveyard,
        "Lightning Bolt killed the first target"
    );
    assert_eq!(
        e.state.objects[&second].damage, 1,
        "the remaining target takes only its allocated one"
    );
    assert_eq!(
        e.state.objects[&second].zone,
        Zone::Battlefield,
        "one damage is not lethal to a 2/2"
    );
    assert_eq!(
        library_size(&e, 0),
        library_before - 1,
        "the spell still draws"
    );
}

/// Electrolyze's one-target branch: the whole two damage goes to a single target, then draw.
#[test]
fn q125_cantrip_electrolyze_single_target_takes_two_and_draws() {
    let mut e = engine(125_010_009, &[], &[]);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 3);
    inject_card_into_hand(&mut e, 0, "electrolyze");
    give_mana(&mut e, 0, gift(0, 1, 0, 1, 0, 1));
    let library_before = library_size(&e, 0);
    let slot = hand_index_for_card(&e, 0, "electrolyze");
    let targets = vec![TargetRef {
        object_id: bear,
        damage_amount: 2,
        ..Default::default()
    }];
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .expect("cast Electrolyze at one target for two");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].damage, 2);
    assert_eq!(e.state.objects[&bear].zone, Zone::Battlefield);
    assert_eq!(library_size(&e, 0), library_before - 1, "exactly one draw");
}

/// Electrolyze's all-targets-illegal branch: it does not resolve and no card is drawn.
#[test]
fn q125_cantrip_electrolyze_all_targets_illegal_fizzles_without_drawing() {
    let mut e = engine(125_010_008, &[], &[]);
    let first = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "electrolyze");
    give_mana(&mut e, 0, gift(0, 1, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "electrolyze");
    let targets = vec![
        TargetRef {
            object_id: first,
            damage_amount: 1,
            ..Default::default()
        },
        TargetRef {
            object_id: second,
            damage_amount: 1,
            ..Default::default()
        },
    ];
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .expect("cast Electrolyze");
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, gift(0, 0, 0, 2, 0, 0));
    for target in [first, second] {
        let bolt = hand_index_for_card(&e, 0, "lightning_bolt");
        e.apply_scenario_command(0, &cast_spell(bolt, target_object(target)))
            .expect("kill a target in response");
    }
    let library_before = library_size(&e, 0);
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&first].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&second].zone, Zone::Graveyard);
    assert_eq!(
        library_size(&e, 0),
        library_before,
        "all targets illegal: the spell does not resolve and does not draw"
    );
}

// ============================================================================
// Family 02: basic-landcycling permanents
// ============================================================================

/// Ash Barrens: the {T}: Add {C} mana ability resolves without the stack, and basic landcycling
/// {1} discards the land and finds only a basic land.
#[test]
fn q125_landcycling_ash_barrens_taps_for_colorless_and_cycles_for_a_basic() {
    let mut e = engine(125_020_001, &[], &[]);
    let land = inject_permanent_on_battlefield(&mut e, 0, "ash_barrens");
    e.apply_scenario_command(0, &activate_ability(land, 0, vec![]))
        .expect("activate the colorless mana ability");
    assert!(
        e.state.objects[&land].tapped,
        "the mana ability taps Ash Barrens"
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 1),
        "the printed {{T}}: Add {{C}} adds one colorless mana"
    );
    assert!(
        e.state.stack.is_empty(),
        "a mana ability does not use the stack"
    );

    inject_card_into_hand(&mut e, 0, "ash_barrens");
    let forest = inject_library_card(&mut e, 0, "forest");
    let taiga = inject_library_card(&mut e, 0, "taiga");
    let library_before = library_size(&e, 0);
    cycle_for_basic(&mut e, "ash_barrens", 1, forest, taiga);
    assert_eq!(
        library_size(&e, 0),
        library_before - 1,
        "the chosen basic land leaves the library"
    );
    assert_eq!(
        e.state.objects[&taiga].zone,
        Zone::Library,
        "the nonbasic land stays in the library"
    );
}

/// Free Borg Revolutionaries: the entry trigger pumps only the controller's creatures, and the
/// card basic-landcycles for {2} from hand.
#[test]
fn q125_landcycling_free_borg_revolutionaries_pumps_on_entry_and_cycles_for_a_basic() {
    let mut e = engine(125_020_002, &[], &[]);
    let early = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "free_borg_revolutionaries");
    give_mana(&mut e, 0, gift(2, 0, 0, 0, 0, 3));
    let slot = hand_index_for_card(&e, 0, "free_borg_revolutionaries");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Free Borg Revolutionaries");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.stack.len(),
        1,
        "the entry trigger waits on the stack"
    );
    let source = battlefield_object_for_card(&e, 0, "free_borg_revolutionaries");
    pass_both_players(&mut e);
    assert_eq!(
        (e.effective_power(early), e.effective_toughness(early)),
        (Some(3), Some(3))
    );
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(5), Some(6)),
        "the source is included in the team pump"
    );
    assert_eq!(
        (e.effective_power(opposing), e.effective_toughness(opposing)),
        (Some(2), Some(2)),
        "an opponent's creature is not pumped"
    );

    inject_card_into_hand(&mut e, 0, "free_borg_revolutionaries");
    let forest = inject_library_card(&mut e, 0, "forest");
    let taiga = inject_library_card(&mut e, 0, "taiga");
    give_mana(&mut e, 0, gift(0, 0, 0, 0, 0, 2));
    cycle_for_basic(&mut e, "free_borg_revolutionaries", 0, forest, taiga);
}

/// Undulating Witness: flying, the {2} +1/-1 self-pump, and basic landcycling {2}.
#[test]
fn q125_landcycling_undulating_witness_flies_pumps_and_cycles_for_a_basic() {
    let mut e = engine(125_020_003, &[], &[]);
    let witness = inject_permanent_on_battlefield(&mut e, 0, "undulating_witness");
    assert!(
        e.effective_has_keyword(witness, Keyword::Flying),
        "printed flying"
    );
    assert_eq!(
        (e.effective_power(witness), e.effective_toughness(witness)),
        (Some(3), Some(5)),
        "printed 3/5 body"
    );
    give_mana(&mut e, 0, gift(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &activate_ability(witness, 0, vec![]))
        .expect("activate the {2} pump");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(witness), e.effective_toughness(witness)),
        (Some(4), Some(4)),
        "the printed +1/-1 pump"
    );

    inject_card_into_hand(&mut e, 0, "undulating_witness");
    let forest = inject_library_card(&mut e, 0, "forest");
    let taiga = inject_library_card(&mut e, 0, "taiga");
    give_mana(&mut e, 0, gift(0, 0, 0, 0, 0, 2));
    cycle_for_basic(&mut e, "undulating_witness", 1, forest, taiga);
}

// ============================================================================
// Family 03: madness remainder
// ============================================================================

/// Simplest canary: Terminal Agony casts for its {B}{R} madness cost and destroys the chosen
/// creature.
#[test]
fn q125_madness_canary_terminal_agony_destroys_for_madness() {
    let mut e = engine(125_030_001, &[], &[]);
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let oid = discard_to_mad_prophet_then_cast_madness(
        &mut e,
        "terminal_agony",
        gift(0, 0, 1, 1, 0, 0),
        target_object(bear),
    );
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Stack,
        "the exiled card becomes the madness spell on the stack"
    );
    assert_eq!(
        e.characteristics(oid).unwrap().mana_value,
        4,
        "the stack spell's mana value is the printed {{2}}{{B}}{{R}}, not the madness cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Graveyard,
        "the printed destroy effect resolves"
    );
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Graveyard,
        "the sorcery goes to the graveyard after resolving"
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the {{B}}{{R}} madness cost is paid exactly"
    );
}

/// Biting Rain: mass -2/-2 at the printed madness cost, with the affected set fixed at
/// resolution (a later creature is not shrunk).
#[test]
fn q125_madness_biting_rain_shrinks_all_creatures_for_madness() {
    let mut e = engine(125_030_002, &[], &[]);
    let small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let large = inject_creature_with_stats(&mut e, 0, "colossal_dreadmaw", 6, 6);
    let oid = discard_to_mad_prophet_then_cast_madness(
        &mut e,
        "biting_rain",
        gift(0, 0, 1, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&small].zone,
        Zone::Graveyard,
        "a 2/2 dies to -2/-2"
    );
    assert_eq!(
        (e.effective_power(large), e.effective_toughness(large)),
        (Some(4), Some(4)),
        "a 6/6 becomes 4/4"
    );
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Graveyard,
        "the sorcery goes to the graveyard"
    );
    let later = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    assert_eq!(
        (e.effective_power(later), e.effective_toughness(later)),
        (Some(2), Some(2)),
        "the affected set is fixed at resolution"
    );
}

/// Broken Concentration: discard it while the opponent's creature spell is on the stack, then
/// cast it for madness and counter that spell. This is the off-turn madness timing override.
#[test]
fn q125_madness_broken_concentration_counters_for_madness_while_another_spell_is_on_the_stack() {
    let mut e = engine(125_030_003, &[], &[]);
    let prophet = inject_permanent_on_battlefield(&mut e, 0, "mad_prophet");
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, gift(0, 0, 0, 0, 1, 1));
    let bears_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &cast_spell(bears_slot, vec![]))
        .expect("player 0 casts Grizzly Bears");
    let bears_spell = e.state.stack.last().expect("Bears on stack").id;

    let oid = inject_card_into_hand(&mut e, 0, "broken_concentration");
    let discard_slot = hand_index_for_card(&e, 0, "broken_concentration");
    give_mana(&mut e, 0, gift(0, 1, 0, 0, 0, 3));
    e.apply_scenario_command(
        0,
        &activate_ability_with_costs(
            prophet,
            0,
            vec![],
            vec![hand_cost_selection(1, discard_slot as u32)],
        ),
    )
    .expect("discard Broken Concentration while Bears is on the stack");
    for _ in 0..4 {
        if e.state.pending_resolution.is_some() {
            break;
        }
        pass_both_players(&mut e);
    }
    assert!(
        e.state.pending_resolution.is_some(),
        "the madness offer resolves above the creature spell"
    );
    e.apply_scenario_command(0, &madness_code(&e, oid, stack_target(bears_spell)))
        .expect("cast Broken Concentration for madness at the creature spell");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bears_spell].zone,
        Zone::Graveyard,
        "the creature spell was countered"
    );
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Graveyard,
        "the instant goes to the graveyard"
    );
}

/// Chilling Grasp: up to two targets, tapped and skipped for their controller's next untap step,
/// at the printed madness cost.
#[test]
fn q125_madness_chilling_grasp_taps_and_skips_for_madness() {
    let mut e = engine(125_030_004, &[], &[]);
    let first = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let third = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let oid = discard_to_mad_prophet_then_cast_madness(
        &mut e,
        "chilling_grasp",
        gift(0, 1, 0, 0, 0, 3),
        grouped(&[first, second]),
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&first].tapped);
    assert!(e.state.objects[&second].tapped);
    assert!(e
        .state
        .skip_next_untap
        .iter()
        .any(|(object_id, _)| *object_id == first));
    assert!(e
        .state
        .skip_next_untap
        .iter()
        .any(|(object_id, _)| *object_id == second));
    assert!(
        !e.state.objects[&third].tapped,
        "only the chosen two are tapped"
    );
    assert!(
        !e.state
            .skip_next_untap
            .iter()
            .any(|(object_id, _)| *object_id == third),
        "an unchosen creature is not skipped"
    );
    assert_eq!(e.state.objects[&oid].zone, Zone::Graveyard);
}

/// Hell Mongrel: enters for madness as a 4/3, then its discard-cost ability adds +1/+1.
#[test]
fn q125_madness_hell_mongrel_pumps_after_madness() {
    let mut e = engine(125_030_005, &[], &[]);
    let oid = discard_to_mad_prophet_then_cast_madness(
        &mut e,
        "hell_mongrel",
        gift(0, 0, 1, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Battlefield,
        "the creature resolved"
    );
    assert_eq!(
        (e.effective_power(oid), e.effective_toughness(oid)),
        (Some(4), Some(3)),
        "printed 4/3 body"
    );
    inject_card_into_hand(&mut e, 0, "forest");
    let slot = hand_index_for_card(&e, 0, "forest");
    let fodder = e.state.players[0].hand[slot];
    e.apply_scenario_command(
        0,
        &activate_current_with_costs(&e, oid, 0, vec![hand_cost_selection(0, slot as u32)]),
    )
    .expect("discard a card to pump Hell Mongrel");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&fodder].zone,
        Zone::Graveyard,
        "the discarded card went to the graveyard"
    );
    assert_eq!(
        (e.effective_power(oid), e.effective_toughness(oid)),
        (Some(5), Some(4)),
        "the printed +1/+1 pump"
    );
}

/// Markov Baron: enters for madness as a 2/2 with lifelink, pumps another Vampire with its
/// anthem, and gains life when it deals damage.
#[test]
fn q125_madness_markov_baron_anthem_and_lifelink_after_madness() {
    let mut e = engine(125_030_006, &[], &[]);
    let other_vampire = inject_creature_with_stats(&mut e, 0, "twins_of_maurer_estate", 3, 5);
    let crow = inject_creature_with_stats(&mut e, 1, "storm_crow", 1, 2);
    let oid = discard_to_mad_prophet_then_cast_madness(
        &mut e,
        "markov_baron",
        gift(0, 0, 1, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(oid), e.effective_toughness(oid)),
        (Some(2), Some(2)),
        "the printed 2/2 body"
    );
    assert!(
        e.effective_has_keyword(oid, Keyword::Lifelink),
        "printed lifelink"
    );
    assert!(
        e.effective_has_keyword(oid, Keyword::Convoke),
        "printed convoke"
    );
    assert_eq!(
        (
            e.effective_power(other_vampire),
            e.effective_toughness(other_vampire)
        ),
        (Some(4), Some(6)),
        "another Vampire gets +1/+1"
    );
    assert_eq!(
        (e.effective_power(crow), e.effective_toughness(crow)),
        (Some(1), Some(2)),
        "a non-Vampire is not pumped"
    );

    inject_card_into_hand(&mut e, 0, "prey_upon");
    give_mana(&mut e, 0, gift(0, 0, 0, 0, 1, 0));
    let prey = hand_index_for_card(&e, 0, "prey_upon");
    let mut targets = target_object(oid);
    let mut second = target_object(crow);
    second[0].group_index = 1;
    targets.extend(second);
    e.apply_scenario_command(0, &cast_spell(prey, targets))
        .expect("Markov Baron fights Storm Crow");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&crow].zone,
        Zone::Graveyard,
        "two damage kills the 1/2"
    );
    assert_eq!(
        e.state.players[0].life, 22,
        "lifelink gains the two damage Markov dealt"
    );
}

/// Murderous Compulsion: the tapped-creature restriction rejects an untapped target, while the
/// madness cast destroys a tapped creature.
#[test]
fn q125_madness_murderous_compulsion_destroys_tapped_for_madness() {
    let mut illegal = engine(125_030_007, &[], &[]);
    let untapped = inject_creature_on_battlefield(&mut illegal, 1, "grizzly_bears");
    inject_card_into_hand(&mut illegal, 0, "murderous_compulsion");
    give_mana(&mut illegal, 0, gift(0, 0, 1, 0, 0, 1));
    let normal = hand_index_for_card(&illegal, 0, "murderous_compulsion");
    illegal
        .apply_scenario_command(0, &cast_spell(normal, target_object(untapped)))
        .expect_err("an untapped creature is not a legal target");

    let mut e = engine(125_030_008, &[], &[]);
    let tapped = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.state.objects.get_mut(&tapped).unwrap().tapped = true;
    let oid = discard_to_mad_prophet_then_cast_madness(
        &mut e,
        "murderous_compulsion",
        gift(0, 0, 1, 0, 0, 1),
        target_object(tapped),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&tapped].zone,
        Zone::Graveyard,
        "the tapped creature is destroyed"
    );
    assert_eq!(e.state.objects[&oid].zone, Zone::Graveyard);
}

/// Psychotic Haze: one damage to each creature and each player at the printed madness cost.
#[test]
fn q125_madness_psychotic_haze_damages_creatures_and_players_for_madness() {
    let mut e = engine(125_030_011, &[], &[]);
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let oid = discard_to_mad_prophet_then_cast_madness(
        &mut e,
        "psychotic_haze",
        gift(0, 0, 1, 0, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].damage, 1);
    assert_eq!(
        e.state.objects[&own].damage, 1,
        "the controller's own creature is also damaged"
    );
    assert_eq!(e.state.players[0].life, 19);
    assert_eq!(e.state.players[1].life, 19);
    assert_eq!(e.state.objects[&oid].zone, Zone::Graveyard);
}

/// Revolutionist: enters for madness and returns a target instant card from the graveyard.
#[test]
fn q125_madness_revolutionist_returns_instant_after_madness() {
    let mut e = engine(125_030_009, &[], &[]);
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let sorcery = inject_graveyard_card(&mut e, 0, "divination");
    let oid = discard_to_mad_prophet_then_cast_madness(
        &mut e,
        "revolutionist",
        gift(0, 0, 0, 1, 0, 3),
        vec![],
    );
    pass_priority_round(&mut e);
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Battlefield,
        "the creature resolved"
    );
    e.apply_scenario_command(0, &choose_trigger_target(bolt))
        .expect("choose the instant card in the graveyard");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bolt].zone,
        Zone::Hand,
        "the instant card returns to hand"
    );
    assert_eq!(
        e.state.objects[&sorcery].zone,
        Zone::Graveyard,
        "a sorcery card is not a legal return target"
    );
    assert_eq!(
        (e.effective_power(oid), e.effective_toughness(oid)),
        (Some(3), Some(3)),
        "printed 3/3 body"
    );
}

/// Declining the madness offer is final and puts the card into the graveyard.
#[test]
fn q125_madness_declining_is_final_and_puts_the_card_into_the_graveyard() {
    let mut e = engine(125_030_010, &[], &[]);
    let prophet = inject_permanent_on_battlefield(&mut e, 0, "mad_prophet");
    let oid = inject_card_into_hand(&mut e, 0, "hell_mongrel");
    let slot = hand_index_for_card(&e, 0, "hell_mongrel");
    e.apply_scenario_command(
        0,
        &activate_ability_with_costs(
            prophet,
            0,
            vec![],
            vec![hand_cost_selection(1, slot as u32)],
        ),
    )
    .expect("discard Hell Mongrel");
    pass_both_players(&mut e);
    assert!(e.state.pending_resolution.is_some(), "madness offer");
    let offered = madness_code(&e, oid, vec![]);
    e.apply_scenario_command(
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect("decline the madness cast");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Graveyard,
        "declining puts the card into the graveyard"
    );
    assert!(
        e.apply_scenario_command(0, &offered).is_err(),
        "the declined offer cannot be retried"
    );
}
