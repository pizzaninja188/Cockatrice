//! Actual-card scenarios for the queue-v124 three-family batch.
//!
//! * `q124-01-ward-riders`: Malfunctioning Holodeck, Owlin Shieldmage, Cetacean Ops,
//!   Unflinching Hortimancer;
//! * `q124-02-madness-creatures`: Twins of Maurer Estate, Weirded Vampire, Incorrigible Youths,
//!   Reckless Wurm;
//! * `q124-03-cycling-riders`: Lay Claim, Drifting Djinn, Marshaling Cry, Ichor Slick.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 115.1a/601.2c (targets), 118.12/118.12a (optional payment on resolution), 119.3/119.4
//! (life gain and paying life), 121.1 (draw), 122.1a (+1/+1 counters), 400.7 (new objects),
//! 503.1 (upkeep), 601.2b (alternative costs), 603.6a (entry triggers), 608.2b (stale targets),
//! 610.3 (linked one-shot exile), 611.2a/613.4c (pump until end of turn), 613.1f (vigilance),
//! 702.9a-b (flying), 702.10a-b (haste), 702.19 (trample), 702.21a-c (ward), 702.29a-b (cycling),
//! 702.34a-d (flashback) and 702.35a-d (madness).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::{AttachmentRecipient, GameEngine, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    AbilitySourceZone, ActivateAbility, CastMethod, CastSpell, ResolutionChoiceDecision,
    RuledCommand, SubmitResolutionChoice, TargetRef,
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

fn cast_named(e: &mut GameEngine, card: &str, mana: ManaGift, targets: Vec<TargetRef>) {
    inject_card_into_hand(e, 0, card);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    resolve_entire_stack_two_player(e);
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

fn hand_ability(e: &GameEngine, source: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index: 0,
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

fn put_on_top(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_front(object);
    object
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

/// Cast Malfunctioning Holodeck, resolve the artifact spell, and answer its entry trigger's
/// target choice. Returns the Holodeck object.
fn cast_holodeck(e: &mut GameEngine, target: u32) -> u32 {
    inject_card_into_hand(e, 0, "malfunctioning_holodeck");
    give_mana(e, 0, gift(1, 0, 0, 0, 0, 2));
    let slot = hand_index_for_card(e, 0, "malfunctioning_holodeck");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast the Holodeck without a spell target");
    pass_priority_round(e);
    let holodeck = e.state.players[0]
        .battlefield
        .iter()
        .copied()
        .find(|oid| e.state.objects[oid].card_id == "malfunctioning_holodeck")
        .expect("the Holodeck entered the battlefield");
    e.apply_scenario_command(0, &choose_trigger_target(target))
        .expect("choose the entry trigger's nonland permanent target");
    holodeck
}

/// The madness offer command, copied from the shipped queue-v121 madness helper.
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

fn flashback_cast_no_targets(spell: u32, generation: u64) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(spell, generation)),
            targets: vec![],
            ..Default::default()
        })),
    }
}

/// Discard `card` to Mad Prophet, accept the madness offer, and return the card object id.
fn discard_to_mad_prophet_then_cast_madness(
    e: &mut GameEngine,
    card: &str,
    madness_mana: ManaGift,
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
    e.apply_scenario_command(0, &madness_code(e, oid, vec![]))
        .unwrap_or_else(|error| panic!("{card}: cast for madness: {error:?}"));
    oid
}

// ============================================================================
// Family 01: Ward riders
// ============================================================================

/// Simplest canary: Unflinching Hortimancer. Ward {1} counters an opponent's Unsummon unless the
/// opponent pays {1}; later a separate life-gain event puts exactly one +1/+1 counter on it.
#[test]
fn q124_ward_canary_simplest_hortimancer_ward_one_and_lifegain_counter() {
    let mut e = engine(124_010_001, &[], &["unsummon"]);
    let hortimancer = inject_permanent_on_battlefield(&mut e, 0, "unflinching_hortimancer");
    assert_eq!(
        (
            e.effective_power(hortimancer),
            e.effective_toughness(hortimancer)
        ),
        (Some(2), Some(1)),
        "printed 2/1 body"
    );

    e.apply_scenario_command(0, &pass())
        .expect("player 0 passes priority to the opponent");
    inject_card_into_hand(&mut e, 1, "unsummon");
    give_mana(&mut e, 1, gift(0, 1, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 1, "unsummon");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(hortimancer)))
        .expect("the opponent may cast into ward");
    pass_both_players(&mut e);
    assert!(
        e.state.pending_resolution.is_some(),
        "Ward {{1}} publishes its payment prompt"
    );
    e.apply_scenario_command(
        1,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect("decline Ward {1}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&hortimancer].zone,
        Zone::Battlefield,
        "the un-paid Unsummon was countered"
    );
    assert_eq!(e.state.players[0].life, 20, "no life was paid");
    assert_eq!(
        e.state.players[1].life, 20,
        "the opponent's life is unchanged"
    );

    cast_named(
        &mut e,
        "healing_hands",
        gift(1, 0, 0, 0, 0, 2),
        target_player(0),
    );
    assert_eq!(
        e.state.players[0].life, 24,
        "Healing Hands gains exactly four"
    );
    assert_eq!(
        e.state.objects[&hortimancer].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "one life-gain event puts exactly one +1/+1 counter on the Hortimancer"
    );
    assert_eq!(
        (
            e.effective_power(hortimancer),
            e.effective_toughness(hortimancer)
        ),
        (Some(3), Some(2)),
        "the counter is applied in layer 7d"
    );
    assert_eq!(
        e.state.objects[&hortimancer].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "no second counter is created by the same event"
    );
}

/// Hardest ward canary: Malfunctioning Holodeck's linked exile plus Ward {2}. A Naturalize aimed
/// at the Holodeck is countered when {2} is declined; a later Naturalize cast by the controller
/// destroys it and returns the exiled permanent.
#[test]
fn q124_ward_malfunctioning_holodeck_linked_exile_return_and_ward_two() {
    let mut e = engine(124_010_002, &[], &["naturalize", "shatter"]);
    let bears = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let holodeck = cast_holodeck(&mut e, bears);
    pass_priority_round(&mut e);
    assert_eq!(
        e.state.objects[&holodeck].zone,
        Zone::Battlefield,
        "the Holodeck resolved"
    );
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Exile,
        "the chosen nonland permanent is exiled"
    );

    e.apply_scenario_command(0, &pass())
        .expect("player 0 passes priority to the opponent");
    inject_card_into_hand(&mut e, 1, "shatter");
    give_mana(&mut e, 1, gift(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 1, "shatter");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(holodeck)))
        .expect("the opponent may cast into Ward {2}");
    pass_both_players(&mut e);
    assert!(e.state.pending_resolution.is_some(), "Ward {{2}} prompt");
    e.apply_scenario_command(
        1,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect("decline Ward {2}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&holodeck].zone,
        Zone::Battlefield,
        "declining Ward {{2}} countered Shatter"
    );
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Exile,
        "the linked exile survives the countered Shatter"
    );

    inject_card_into_hand(&mut e, 0, "naturalize");
    give_mana(&mut e, 0, gift(0, 0, 0, 0, 1, 1));
    let slot = hand_index_for_card(&e, 0, "naturalize");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(holodeck)))
        .expect("the controller may destroy its own Holodeck without triggering Ward");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&holodeck].zone,
        Zone::Graveyard,
        "the controller's Naturalize destroys the Holodeck"
    );
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Battlefield,
        "the exiled permanent returns when the linked source leaves"
    );
    assert_eq!(
        e.state.objects[&bears].controller, 1,
        "the permanent returns under its owner's control"
    );
}

/// Malfunctioning Holodeck's entry trigger is removed when the source left before it resolves.
#[test]
fn q124_ward_holodeck_does_not_exile_when_it_left_before_the_trigger() {
    let mut e = engine(124_010_003, &[], &["shatter"]);
    let bears = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let holodeck = cast_holodeck(&mut e, bears);
    e.apply_scenario_command(0, &pass())
        .expect("player 0 passes priority to the opponent");
    inject_card_into_hand(&mut e, 1, "shatter");
    give_mana(&mut e, 1, gift(0, 0, 0, 1, 0, 3));
    let slot = hand_index_for_card(&e, 1, "shatter");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(holodeck)))
        .expect("target the Holodeck before its entry trigger resolves");
    pass_both_players(&mut e);
    assert!(
        e.state.pending_resolution.is_some(),
        "Ward {{2}} prompt for Shatter"
    );
    submit_mana_resolution_decision(&mut e, 1, ResolutionChoiceDecision::PayMana)
        .expect("pay Ward {2} so Shatter can resolve");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&holodeck].zone,
        Zone::Graveyard,
        "the Holodeck left the battlefield"
    );
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Battlefield,
        "the source-left branch does not exile the target"
    );
}

/// Malfunctioning Holodeck's entry trigger fizzles when its target left before resolution.
#[test]
fn q124_ward_holodeck_fizzles_when_its_target_left() {
    let mut e = engine(124_010_004, &[], &["unsummon"]);
    let bears = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let _holodeck = cast_holodeck(&mut e, bears);
    e.apply_scenario_command(0, &pass())
        .expect("player 0 passes priority to the opponent");
    inject_card_into_hand(&mut e, 1, "unsummon");
    give_mana(&mut e, 1, gift(0, 1, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 1, "unsummon");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(bears)))
        .expect("the opponent bounces its own targeted permanent");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Hand,
        "the target left the battlefield"
    );
    assert_eq!(
        e.state
            .zone_change_generation
            .get(&bears)
            .copied()
            .unwrap_or(0),
        1,
        "the bounced target changed zones exactly once and was never exiled"
    );
}

/// Owlin Shieldmage: printed flying, and Ward—Pay 3 life preserves the spell when the 3 life is
/// paid, while declining counters it.
#[test]
fn q124_ward_owlin_shieldmage_pays_three_life_or_counters() {
    let mut e = engine(124_011_001, &[], &["unsummon"]);
    let owlin = inject_permanent_on_battlefield(&mut e, 0, "owlin_shieldmage");
    assert!(
        e.effective_has_keyword(owlin, Keyword::Flying),
        "printed flying"
    );
    e.apply_scenario_command(0, &pass())
        .expect("player 0 passes priority to the opponent");
    inject_card_into_hand(&mut e, 1, "unsummon");
    give_mana(&mut e, 1, gift(0, 1, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 1, "unsummon");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(owlin)))
        .expect("the opponent casts into ward");
    pass_both_players(&mut e);
    assert!(e.state.pending_resolution.is_some(), "Ward—Pay 3 life");
    e.apply_scenario_command(1, &select_branch(0))
        .expect("pay the printed 3 life");
    assert_eq!(e.state.players[1].life, 17, "exactly 3 life is paid");
    assert_eq!(
        e.state.players[0].life, 20,
        "the controller's life is unchanged"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&owlin].zone,
        Zone::Hand,
        "paying Ward lets Unsummon resolve"
    );

    let mut declined = engine(124_011_002, &[], &["unsummon"]);
    let owlin = inject_permanent_on_battlefield(&mut declined, 0, "owlin_shieldmage");
    declined
        .apply_scenario_command(0, &pass())
        .expect("pass to the opponent");
    inject_card_into_hand(&mut declined, 1, "unsummon");
    give_mana(&mut declined, 1, gift(0, 1, 0, 0, 0, 0));
    let slot = hand_index_for_card(&declined, 1, "unsummon");
    declined
        .apply_scenario_command(1, &cast_spell(slot, target_object(owlin)))
        .expect("cast into ward");
    pass_both_players(&mut declined);
    declined
        .apply_scenario_command(
            1,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline),
        )
        .expect("decline the 3-life payment");
    resolve_entire_stack_two_player(&mut declined);
    assert_eq!(
        declined.state.objects[&owlin].zone,
        Zone::Battlefield,
        "declining Ward countered Unsummon"
    );
    assert_eq!(declined.state.players[1].life, 20, "no life was paid");
}

/// Cetacean Ops: Ward {1}; its counter trigger fires only for its controller's noncreature spells.
#[test]
fn q124_ward_cetacean_ops_counts_only_its_controllers_noncreature_spells() {
    let mut e = engine(124_012_001, &[], &["unsummon"]);
    let ops = inject_permanent_on_battlefield(&mut e, 0, "cetacean_ops");
    assert_eq!(
        (e.effective_power(ops), e.effective_toughness(ops)),
        (Some(3), Some(3)),
        "printed 3/3 body"
    );

    cast_named(
        &mut e,
        "healing_hands",
        gift(1, 0, 0, 0, 0, 2),
        target_player(0),
    );
    assert_eq!(e.state.players[0].life, 24, "Healing Hands gains four");
    assert_eq!(
        e.state.objects[&ops].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "one noncreature spell puts one +1/+1 counter on Cetacean Ops"
    );

    cast_named(&mut e, "grizzly_bears", gift(0, 0, 0, 0, 1, 1), vec![]);
    assert_eq!(
        e.state.objects[&ops].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "a creature spell does not add a counter"
    );

    e.apply_scenario_command(0, &pass())
        .expect("player 0 passes priority to the opponent");
    inject_card_into_hand(&mut e, 1, "unsummon");
    give_mana(&mut e, 1, gift(0, 1, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 1, "unsummon");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(ops)))
        .expect("the opponent casts into Ward {1}");
    pass_both_players(&mut e);
    assert!(e.state.pending_resolution.is_some(), "Ward {{1}} prompt");
    e.apply_scenario_command(
        1,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect("decline Ward {1}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&ops].zone,
        Zone::Battlefield,
        "declining Ward {{1}} countered the opponent's Unsummon"
    );
    assert_eq!(
        e.state.objects[&ops].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "the opponent's noncreature spell does not trigger Cetacean Ops"
    );
}

// ============================================================================
// Family 02: Madness creatures
// ============================================================================

/// Simplest canary: Twins of Maurer Estate is discarded to Mad Prophet's cost, exiled, cast for
/// its {2}{B} madness cost during the same main phase, and enters as a printed 3/5.
#[test]
fn q124_madness_canary_simplest_twins_casts_for_madness_and_enters() {
    let mut e = engine(124_020_001, &[], &[]);
    let oid = discard_to_mad_prophet_then_cast_madness(
        &mut e,
        "twins_of_maurer_estate",
        gift(0, 0, 1, 0, 0, 2),
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the {{2}}{{B}} madness cost is paid exactly"
    );
    assert_eq!(
        e.characteristics(oid).unwrap().mana_value,
        5,
        "the stack spell's mana value is the printed {{4}}{{B}} cost, not the madness cost"
    );
    let hand_before = e.state.players[0].hand.len();
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Battlefield,
        "the madness spell resolved onto the battlefield"
    );
    assert_eq!(
        (e.effective_power(oid), e.effective_toughness(oid)),
        (Some(3), Some(5)),
        "the resolved Twins is the printed 3/5"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "Mad Prophet's draw resolves after the madness spell"
    );
}

struct MadnessCase {
    id: &'static str,
    mana: ManaGift,
    body: (u32, u32),
    haste: bool,
    trample: bool,
}

fn madness_cases() -> [MadnessCase; 4] {
    [
        MadnessCase {
            id: "twins_of_maurer_estate",
            mana: gift(0, 0, 2, 0, 0, 2),
            body: (3, 5),
            haste: false,
            trample: false,
        },
        MadnessCase {
            id: "weirded_vampire",
            mana: gift(0, 0, 2, 0, 0, 2),
            body: (3, 3),
            haste: false,
            trample: false,
        },
        MadnessCase {
            id: "incorrigible_youths",
            mana: gift(0, 0, 0, 2, 0, 2),
            body: (4, 3),
            haste: true,
            trample: false,
        },
        MadnessCase {
            id: "reckless_wurm",
            mana: gift(0, 0, 0, 2, 0, 2),
            body: (4, 4),
            haste: false,
            trample: true,
        },
    ]
}

/// Every madness creature pays its own printed madness cost and keeps its body and keywords.
#[test]
fn q124_madness_cards_cast_for_their_printed_costs_and_keep_their_bodies() {
    for (index, case) in madness_cases().into_iter().enumerate() {
        let mut e = engine(124_021_000 + index as u64, &[], &[]);
        let oid = discard_to_mad_prophet_then_cast_madness(&mut e, case.id, case.mana);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&oid].zone,
            Zone::Battlefield,
            "{}: resolved",
            case.id
        );
        assert_eq!(
            (e.effective_power(oid), e.effective_toughness(oid)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            e.effective_has_keyword(oid, Keyword::Haste),
            case.haste,
            "{}: printed haste",
            case.id
        );
        assert_eq!(
            e.effective_has_keyword(oid, Keyword::Trample),
            case.trample,
            "{}: printed trample",
            case.id
        );
    }
}

/// Declining the madness offer puts the card into its owner's graveyard and is final.
#[test]
fn q124_madness_declining_is_final_and_puts_the_card_into_the_graveyard() {
    let mut e = engine(124_022_001, &[], &[]);
    let prophet = inject_permanent_on_battlefield(&mut e, 0, "mad_prophet");
    let oid = inject_card_into_hand(&mut e, 0, "weirded_vampire");
    let slot = hand_index_for_card(&e, 0, "weirded_vampire");
    e.apply_scenario_command(
        0,
        &activate_ability_with_costs(
            prophet,
            0,
            vec![],
            vec![hand_cost_selection(1, slot as u32)],
        ),
    )
    .expect("discard the Vampire");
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

/// The madness offer belongs to the player who discarded, not to the spell's caster.
#[test]
fn q124_madness_offer_belongs_to_the_discarding_player() {
    let mut e = engine(124_023_001, &["mind_rot"], &["twins_of_maurer_estate"]);
    inject_card_into_hand(&mut e, 0, "mind_rot");
    let oid = inject_card_into_hand(&mut e, 1, "twins_of_maurer_estate");
    let land = inject_card_into_hand(&mut e, 1, "forest");
    give_mana(&mut e, 0, gift(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "mind_rot");
    e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
        .expect("player 0 casts Mind Rot at player 1");
    e.apply_scenario_command(0, &pass()).expect("pass");
    e.apply_scenario_command(1, &pass()).expect("pass");
    e.apply_scenario_command(1, &submit_resolution_choice(vec![oid, land]))
        .expect("player 1 chooses the two discards");
    e.apply_scenario_command(0, &pass()).expect("pass");
    e.apply_scenario_command(1, &pass()).expect("pass");
    let offer = e
        .state
        .pending_resolution
        .as_ref()
        .expect("player 1's madness offer");
    assert_eq!(
        offer.deciding_player, e.state.players[1].id,
        "the discarding player owns the madness decision"
    );
    assert!(
        e.apply_scenario_command(0, &madness_code(&e, oid, vec![]))
            .is_err(),
        "player 0 cannot answer player 1's offer"
    );
    give_mana(&mut e, 1, gift(0, 0, 1, 0, 0, 2));
    e.apply_scenario_command(1, &madness_code(&e, oid, vec![]))
        .expect("player 1 casts the Vampire for madness");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Battlefield,
        "the madness creature resolves under its discarding owner"
    );
    assert_eq!(
        e.state.objects[&oid].controller, 1,
        "player 1 controls the resolved creature"
    );
}

// ============================================================================
// Family 03: Cycling {2} riders
// ============================================================================

/// Cycling {2} discards the card as a cost, draws exactly one, and never touches the opponent.
#[test]
fn q124_cycling_cards_cycle_for_two_discard_and_draw_one() {
    for (index, id) in ["lay_claim", "drifting_djinn", "marshaling_cry"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(124_030_000 + index as u64, &[], &[]);
        let card = inject_card_into_hand(&mut e, 0, id);
        let drawn = put_on_top(&mut e, 0, "grizzly_bears");
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();
        let opponent_hand_before = e.state.players[1].hand.clone();
        let opponent_library_before = e.state.players[1].library.clone();
        give_mana(&mut e, 0, gift(0, 0, 0, 0, 0, 2));
        e.apply_scenario_command(0, &hand_ability(&e, card))
            .unwrap_or_else(|error| panic!("{id}: activate cycling: {error:?}"));
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Graveyard,
            "{id}: cycling discards itself as a cost"
        );
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "{id}: exact {{2}} cost");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&drawn].zone,
            Zone::Hand,
            "{id}: cycling draws exactly one card"
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before,
            "{id}: discarding one and drawing one leaves the hand size unchanged"
        );
        assert_eq!(
            e.state.players[0].library.len(),
            library_before - 1,
            "{id}: exactly one card leaves the library"
        );
        assert_eq!(
            e.state.players[1].hand, opponent_hand_before,
            "{id}: the opponent's hand is unchanged"
        );
        assert_eq!(
            e.state.players[1].library, opponent_library_before,
            "{id}: the opponent's library is unchanged"
        );
    }
}

/// Lay Claim controls the enchanted permanent; an Aura already attached stays where it is and
/// keeps its own controller. A stale target makes the Aura spell fizzle.
#[test]
fn q124_cycling_lay_claim_controls_only_the_enchanted_permanent_and_fizzles_stale() {
    let mut e = engine(124_031_001, &[], &[]);
    let bears = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let rancor = inject_permanent_on_battlefield(&mut e, 1, "unholy_strength");
    e.state.objects.get_mut(&rancor).expect("Aura").attached_to =
        Some(AttachmentRecipient::Object(bears));
    cast_named(
        &mut e,
        "lay_claim",
        gift(0, 2, 0, 0, 0, 5),
        target_object(bears),
    );
    assert_eq!(
        e.state.objects[&bears].controller, 0,
        "Lay Claim's controller controls the enchanted creature"
    );
    assert_eq!(
        e.state.objects[&rancor].controller, 1,
        "the attached Aura keeps its own controller"
    );
    assert_eq!(
        e.state.objects[&rancor].attached_to,
        Some(AttachmentRecipient::Object(bears)),
        "the attached Aura stays attached after the control change"
    );

    let mut stale = engine(124_031_002, &[], &["unsummon"]);
    let bears = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut stale, 0, "lay_claim");
    give_mana(&mut stale, 0, gift(0, 2, 0, 0, 0, 5));
    let slot = hand_index_for_card(&stale, 0, "lay_claim");
    let aura = stale.state.players[0].hand[slot];
    stale
        .apply_scenario_command(0, &cast_spell(slot, target_object(bears)))
        .expect("cast Lay Claim");
    stale
        .apply_scenario_command(0, &pass())
        .expect("pass to the opponent");
    inject_card_into_hand(&mut stale, 1, "unsummon");
    give_mana(&mut stale, 1, gift(0, 1, 0, 0, 0, 0));
    let slot = hand_index_for_card(&stale, 1, "unsummon");
    stale
        .apply_scenario_command(1, &cast_spell(slot, target_object(bears)))
        .expect("bounce the Aura's target in response");
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(
        stale.state.objects[&aura].zone,
        Zone::Graveyard,
        "the Aura spell fizzled when its target left"
    );
    assert_eq!(
        stale.state.objects[&bears].zone,
        Zone::Hand,
        "the bounced creature is in its owner's hand"
    );
}

/// Drifting Djinn's upkeep payment keeps it; declining sacrifices it. Flying is printed.
#[test]
fn q124_cycling_drifting_djinn_pays_upkeep_or_is_sacrificed() {
    let mut e = engine(124_032_001, &[], &[]);
    let djinn = inject_permanent_on_battlefield(&mut e, 0, "drifting_djinn");
    assert!(
        e.effective_has_keyword(djinn, Keyword::Flying),
        "printed flying"
    );
    advance_to_player_upkeep(&mut e, 0);
    give_mana(&mut e, 0, gift(0, 1, 0, 0, 0, 1));
    let batch = pass_both_players_with_batch(&mut e);
    assert!(
        find_resolution_choice(&batch).is_some(),
        "the upkeep pay-or-sacrifice prompt"
    );
    e.apply_scenario_command(0, &select_branch(0))
        .expect("choose to pay {1}{U}");
    submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::PayMana)
        .expect("pay the printed upkeep cost");
    assert_eq!(
        e.state.objects[&djinn].zone,
        Zone::Battlefield,
        "paying the upkeep keeps the Djinn"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "the exact cost was paid");

    let mut declined = engine(124_032_002, &[], &[]);
    let djinn = inject_permanent_on_battlefield(&mut declined, 0, "drifting_djinn");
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
        declined.state.objects[&djinn].zone,
        Zone::Graveyard,
        "declining sacrifices the Djinn"
    );
}

/// Marshaling Cry pumps and grants vigilance to its controller's creatures only, then flashbacks
/// for {3}{W}, pumps again, and is exiled afterward.
#[test]
fn q124_cycling_marshaling_cry_pumps_team_and_flashbacks() {
    let mut e = engine(124_033_001, &[], &[]);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let other = inject_creature_with_stats(&mut e, 0, "gray_ogre", 3, 3);
    let opposing = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "marshaling_cry");
    give_mana(&mut e, 0, gift(2, 0, 0, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "marshaling_cry");
    let spell = e.state.players[0].hand[slot];
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Marshaling Cry");
    resolve_entire_stack_two_player(&mut e);
    for (id, (power, toughness)) in [(own, (3, 3)), (other, (4, 4))] {
        assert_eq!(
            (e.effective_power(id), e.effective_toughness(id)),
            (Some(power), Some(toughness)),
            "the controller's creatures get +1/+1"
        );
        assert!(
            e.effective_has_keyword(id, Keyword::Vigilance),
            "the controller's creatures gain vigilance"
        );
    }
    assert_eq!(
        (e.effective_power(opposing), e.effective_toughness(opposing)),
        (Some(2), Some(2)),
        "the opponent's creature is unaffected"
    );
    assert!(
        !e.effective_has_keyword(opposing, Keyword::Vigilance),
        "the opponent's creature gains no vigilance"
    );
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Graveyard,
        "the first cast goes to the graveyard"
    );

    let generation = e.state.zone_change_generation[&spell];
    give_mana(&mut e, 0, gift(1, 0, 0, 0, 0, 3));
    e.apply_scenario_command(0, &flashback_cast_no_targets(spell, generation))
        .expect("flashback Marshaling Cry for {3}{W}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().colorless,
        0,
        "the exact flashback cost was paid"
    );
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(4), Some(4)),
        "the flashback cast pumps the team again"
    );
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Exile,
        "CR 702.34a exiles the flashback spell"
    );
    assert!(
        e.apply_scenario_command(0, &flashback_cast_no_targets(spell, generation))
            .is_err(),
        "the exiled flashback card cannot be cast again"
    );
}
