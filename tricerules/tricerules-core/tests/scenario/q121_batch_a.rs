//! Actual-card scenarios for the queue-v121 three-family batch.
//!
//! * `q121-01-once-per-turn-pump`: Blazing Rootwalla, Cutthroat Contender, Putrid Leech;
//! * `q121-02-equipment-modifiers`: Barbed Battlegear, Gilded Pinions, Hook Swords;
//! * `q121-03-qualified-evasion`: Audacious Infiltrator, Bog Rats, Rampart Crawler, Vine Mare.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 118.3/118.3b (resources and paying life as a cost), 119.4 (payment as life loss),
//! 301.5/702.6 (Equipment and equip), 509.1b
//! (blocking restrictions), 602.1a/602.2 (activation and printed cost), 602.5b (once each turn),
//! 603.6a (entry triggers), 611.2c/613.4c (pump), 613.1f (keyword layer), 701.3 (attach),
//! 702.9a-b (flying), 702.11a-b (hexproof), 702.35a-d (madness) and 611.3b/109.5
//! ("during your turn" re-evaluates continuously for the Equipment's controller).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_core::{AttachmentRecipient, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    CastMethod, CastSource, CastSpell, ResolutionChoiceDecision, RuledCommand,
    SubmitResolutionChoice,
};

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

fn cast_from_hand(
    e: &mut GameEngine,
    player: usize,
    card: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let id = inject_card_into_hand(e, player, card);
    give_mana(e, player as i32, mana);
    let slot = hand_index_for_card(e, player, card);
    semantic::accepted(e, player as i32, &cast_spell(slot, targets));
    id
}

fn pass_to_player(e: &mut GameEngine, from: i32, to: i32) {
    e.apply_scenario_command(from, &pass())
        .expect("pass priority");
    assert_eq!(
        e.state.priority_player_id(),
        to,
        "priority reaches the intended player"
    );
}

/// The madness offer command, copied from the shipped queue-v113 madness helper.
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

// ============================================================================
// Family 01: once-per-turn self-pump
// ============================================================================

#[test]
fn q121_pump_canary_simplest_cutthroat_contender_pays_one_life_once() {
    let mut e = engine(121_010_001, &["cutthroat_contender"], &[]);
    let source = inject_permanent_on_battlefield(&mut e, 0, "cutthroat_contender");
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(1), Some(1)),
        "printed 1/1 body"
    );
    assert_eq!(e.state.players[0].life, 20, "starting life");

    e.apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
        .expect("first activation");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 19, "the printed cost is 1 life");
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(1)),
        "the printed +1/+0 applies"
    );

    let rejected = e
        .apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
        .expect_err("the printed once-each-turn limit refuses a second activation");
    assert!(
        format!("{rejected:?}").to_lowercase().contains("limit"),
        "expected the activation-limit rejection, got {rejected:?}"
    );
    assert_eq!(
        e.state.players[0].life, 19,
        "a refused activation does not pay life"
    );
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(1)),
        "a refused activation adds nothing"
    );

    end_active_turn(&mut e, 0);
    assert_eq!(e.state.active_player_id(), 1, "next turn is the opponent's");
    pass_to_player(&mut e, 1, 0);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(1), Some(1)),
        "the pump expired at end of turn"
    );
    e.apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
        .expect("the once-each-turn limit resets on the next turn");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 18, "the second turn pays 1 life");
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(1)),
        "the new turn's pump applies"
    );
}

#[test]
fn q121_pump_putrid_leech_pays_two_life_and_pumps_two() {
    let mut e = engine(121_011_001, &["putrid_leech"], &[]);
    let source = inject_permanent_on_battlefield(&mut e, 0, "putrid_leech");
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );
    e.apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
        .expect("the printed pay-life activation");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 18, "the printed cost is 2 life");
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(4), Some(4)),
        "the printed +2/+2 applies"
    );
    assert!(
        e.apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
            .is_err(),
        "the printed once-each-turn limit refuses a second activation"
    );
    assert_eq!(e.state.players[0].life, 18, "no second life payment");
}

#[test]
fn q121_pump_blazing_rootwalla_requires_red_and_applies_two_power() {
    let mut e = engine(121_012_001, &["blazing_rootwalla"], &[]);
    let source = inject_permanent_on_battlefield(&mut e, 0, "blazing_rootwalla");
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(1), Some(1)),
        "printed 1/1 body"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    assert!(
        e.apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
            .is_err(),
        "the printed {{R}} activation cannot be paid with green mana"
    );
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(1), Some(1)),
        "the failed activation adds nothing"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
        .expect("the printed {R} activation");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(3), Some(1)),
        "the printed +2/+0 applies"
    );
    assert_eq!(e.state.players[0].mana_pool.unrestricted().red, 0);
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let rejected = e
        .apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
        .expect_err("the printed once-each-turn limit refuses a second activation");
    assert!(
        format!("{rejected:?}").to_lowercase().contains("limit"),
        "the rejection is the once-each-turn limit, not the mana cost: {rejected:?}"
    );
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        1,
        "the refused activation does not spend the refilled red mana"
    );
}

#[test]
fn q121_pump_blazing_rootwalla_madness_casts_for_zero_off_turn() {
    let mut e = engine(121_013_001, &["mad_prophet"], &[]);
    let prophet = inject_permanent_on_battlefield(&mut e, 0, "mad_prophet");
    let rootwalla = inject_card_into_hand(&mut e, 0, "blazing_rootwalla");
    e.state.players[0].hand.retain(|oid| *oid == rootwalla);

    // The opponent's turn proves madness ignores the creature spell's normal timing.
    end_active_turn(&mut e, 0);
    assert_eq!(e.state.active_player_id(), 1, "the opponent's turn");
    pass_to_player(&mut e, 1, 0);
    assert!(!e.state.objects[&prophet].tapped, "the Prophet is untapped");
    let discard_slot = hand_index_for_card(&e, 0, "blazing_rootwalla");

    e.apply_scenario_command(
        0,
        &activate_ability_with_costs(
            prophet,
            0,
            vec![],
            vec![hand_cost_selection(1, discard_slot as u32)],
        ),
    )
    .expect("discard the Rootwalla as an activation cost");
    pass_both_players(&mut e); // resolve the madness trigger into its cast/decline offer
    assert_eq!(
        e.state.objects[&rootwalla].zone,
        Zone::Exile,
        "CR 702.35a: madness exiles the discarded card before the offer"
    );
    assert!(
        e.state.pending_resolution.is_some(),
        "the madness offer is pending"
    );

    e.apply_scenario_command(0, &madness_code(&e, rootwalla, vec![]))
        .expect("cast the Rootwalla for its {0} madness cost");
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        0,
        "the madness cost is zero, not the printed {{R}}"
    );
    pass_both_players(&mut e); // the madness spell resolves before the ability whose cost was paid
    assert_eq!(
        e.state.objects[&rootwalla].zone,
        Zone::Battlefield,
        "the madness spell resolved onto the battlefield during the opponent's turn"
    );
    let waiting = e
        .state
        .stack
        .last()
        .expect("Mad Prophet ability still waiting");
    assert_eq!(
        e.state.stack.len(),
        1,
        "the Mad Prophet ability is still waiting after the madness spell resolves"
    );
    assert_eq!(
        waiting.source_permanent_id,
        Some(prophet),
        "the waiting stack object is the ability whose discard cost was paid"
    );
    assert!(
        !waiting.is_triggered,
        "the waiting object is the activated ability, not another trigger"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (
            e.effective_power(rootwalla),
            e.effective_toughness(rootwalla)
        ),
        (Some(1), Some(1)),
        "the resolved Rootwalla keeps its printed body"
    );
    assert_eq!(
        e.state.objects[&rootwalla].card_id, "blazing_rootwalla",
        "the resolved object is the actual card"
    );
}

// ============================================================================
// Family 02: Equipment attached modifiers
// ============================================================================

#[test]
fn q121_equipment_canary_simplest_barbed_battlegear_equips_for_four_minus_one() {
    let mut e = engine(121_020_001, &["barbed_battlegear"], &[]);
    let equipment = cast_from_hand(
        &mut e,
        0,
        "barbed_battlegear",
        ManaGift {
            c: 3,
            ..Default::default()
        },
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&equipment].zone,
        Zone::Battlefield,
        "the Equipment resolved"
    );
    let bear = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(
        0,
        &activate_ability_for(&e, equipment, 0, target_object(bear)),
    )
    .expect("pay {2} and equip");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&equipment].attached_to,
        Some(AttachmentRecipient::Object(bear)),
        "the Equipment is attached to the chosen creature"
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(6), Some(1)),
        "a 2/2 with the printed +4/-1"
    );
}

#[test]
fn q121_equipment_gilded_pinions_creates_a_treasure_and_grants_flying() {
    let mut e = engine(121_021_001, &["gilded_pinions"], &[]);
    let equipment = cast_from_hand(
        &mut e,
        0,
        "gilded_pinions",
        ManaGift {
            c: 2,
            ..Default::default()
        },
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    let treasures = battlefield_token_oids(&e, 0, "treasure");
    assert_eq!(
        treasures.len(),
        1,
        "the entry trigger creates exactly one Treasure token"
    );
    assert_eq!(
        e.state.objects[&treasures[0]].zone,
        Zone::Battlefield,
        "the Treasure is on the battlefield"
    );

    let bear = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(
        0,
        &activate_ability_for(&e, equipment, 0, target_object(bear)),
    )
    .expect("pay {2} and equip");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(bear, Keyword::Flying));
    assert_eq!(
        e.state.objects[&equipment].attached_to,
        Some(AttachmentRecipient::Object(bear))
    );
}

#[test]
fn q121_equipment_canary_hardest_hook_swords_token_attach_and_turn_condition() {
    let mut e = engine(121_022_001, &["hook_swords"], &[]);
    let equipment = cast_from_hand(
        &mut e,
        0,
        "hook_swords",
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    let allies = battlefield_token_oids(&e, 0, "ally_w_1_1");
    assert_eq!(
        allies.len(),
        1,
        "the entry trigger creates exactly one 1/1 white Ally"
    );
    let ally = allies[0];
    assert_eq!(
        e.state.objects[&equipment].attached_to,
        Some(AttachmentRecipient::Object(ally)),
        "the entry trigger attaches the Equipment to the created Ally"
    );
    assert_eq!(
        (e.effective_power(ally), e.effective_toughness(ally)),
        (Some(2), Some(2)),
        "the Ally is 1/1 plus the printed +1/+1 during its controller's turn"
    );
    assert!(
        e.effective_has_keyword(ally, Keyword::FirstStrike),
        "the printed first strike applies during its controller's turn"
    );

    end_active_turn(&mut e, 0);
    assert_eq!(e.state.active_player_id(), 1, "the opponent's turn");
    pass_to_player(&mut e, 1, 0);
    assert_eq!(
        e.state.objects[&equipment].attached_to,
        Some(AttachmentRecipient::Object(ally)),
        "the Equipment remains attached across the turn"
    );
    assert_eq!(
        (e.effective_power(ally), e.effective_toughness(ally)),
        (Some(1), Some(1)),
        "the +1/+1 is off during the opponent's turn"
    );
    assert!(
        !e.effective_has_keyword(ally, Keyword::FirstStrike),
        "first strike is off during the opponent's turn"
    );
}

// ============================================================================
// Family 03: qualified evasion
// ============================================================================

fn attack_and_reach_blockers(e: &mut GameEngine, attackers: &[u32]) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(0, &declare_attackers(attackers.to_vec()))
        .expect("declare attackers");
    pass_both_players(e);
}

#[test]
fn q121_evasion_canary_simplest_bog_rats_walls_cannot_block() {
    let mut e = engine(
        121_030_001,
        &["bog_rats", "grizzly_bears"],
        &["wall_of_wood", "grizzly_bears"],
    );
    let rats = move_ready_to_battlefield(&mut e, 0, "bog_rats");
    let bear = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");
    let wall = move_ready_to_battlefield(&mut e, 1, "wall_of_wood");
    let allowed = move_ready_to_battlefield(&mut e, 1, "grizzly_bears");
    attack_and_reach_blockers(&mut e, &[rats, bear]);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == bear && pair.blocker_id == wall),
        "the same Wall can block an unrestricted attacker"
    );
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == rats && pair.blocker_id == wall),
        "the Wall is not a legal blocker for Bog Rats"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == rats && pair.blocker_id == allowed),
        "a non-Wall creature is still a legal blocker for Bog Rats"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: rats,
                blocker_id: wall,
            }]),
        )
        .is_err(),
        "the engine rejects the forbidden block"
    );
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![
            BlockPair {
                attacker_id: bear,
                blocker_id: wall,
            },
            BlockPair {
                attacker_id: rats,
                blocker_id: allowed,
            },
        ]),
    )
    .expect("the unrestricted attacker and Bog Rats are both legally blocked");
}

#[test]
fn q121_evasion_rampart_crawler_shares_the_wall_restriction() {
    let mut e = engine(
        121_031_001,
        &["rampart_crawler", "grizzly_bears"],
        &["wall_of_wood", "grizzly_bears"],
    );
    let crawler = move_ready_to_battlefield(&mut e, 0, "rampart_crawler");
    let bear = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");
    let wall = move_ready_to_battlefield(&mut e, 1, "wall_of_wood");
    let allowed = move_ready_to_battlefield(&mut e, 1, "grizzly_bears");
    attack_and_reach_blockers(&mut e, &[crawler, bear]);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == bear && pair.blocker_id == wall),
        "the same Wall can block an unrestricted attacker"
    );
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == crawler && pair.blocker_id == wall),
        "the Wall is not a legal blocker for Rampart Crawler"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == crawler && pair.blocker_id == allowed),
        "a non-Wall creature is still a legal blocker for Rampart Crawler"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: crawler,
                blocker_id: wall,
            }]),
        )
        .is_err(),
        "the engine rejects the forbidden block"
    );
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![
            BlockPair {
                attacker_id: bear,
                blocker_id: wall,
            },
            BlockPair {
                attacker_id: crawler,
                blocker_id: allowed,
            },
        ]),
    )
    .expect("the unrestricted attacker and Rampart Crawler are both legally blocked");
}

#[test]
fn q121_evasion_audacious_infiltrator_artifact_creatures_cannot_block() {
    let mut e = engine(
        121_032_001,
        &["audacious_infiltrator", "grizzly_bears"],
        &["ornithopter", "grizzly_bears"],
    );
    let infiltrator = move_ready_to_battlefield(&mut e, 0, "audacious_infiltrator");
    let bear = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");
    let thopter = move_ready_to_battlefield(&mut e, 1, "ornithopter");
    let allowed = move_ready_to_battlefield(&mut e, 1, "grizzly_bears");
    attack_and_reach_blockers(&mut e, &[infiltrator, bear]);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == bear && pair.blocker_id == thopter),
        "the artifact creature can block an unrestricted attacker"
    );
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == infiltrator && pair.blocker_id == thopter),
        "the artifact creature is not a legal blocker for Audacious Infiltrator"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == infiltrator && pair.blocker_id == allowed),
        "a nonartifact creature is still a legal blocker for Audacious Infiltrator"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: infiltrator,
                blocker_id: thopter,
            }]),
        )
        .is_err(),
        "the engine rejects the forbidden artifact-creature block"
    );
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![
            BlockPair {
                attacker_id: bear,
                blocker_id: thopter,
            },
            BlockPair {
                attacker_id: infiltrator,
                blocker_id: allowed,
            },
        ]),
    )
    .expect("the unrestricted attacker and Audacious Infiltrator are both legally blocked");
}

#[test]
fn q121_evasion_canary_hardest_vine_mare_black_creatures_cannot_block() {
    let mut e = engine(
        121_033_001,
        &["vine_mare", "grizzly_bears"],
        &["black_knight", "grizzly_bears"],
    );
    let mare = move_ready_to_battlefield(&mut e, 0, "vine_mare");
    let bear = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");
    let knight = move_ready_to_battlefield(&mut e, 1, "black_knight");
    let allowed = move_ready_to_battlefield(&mut e, 1, "grizzly_bears");
    attack_and_reach_blockers(&mut e, &[mare, bear]);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == bear && pair.blocker_id == knight),
        "the black creature can block an unrestricted attacker"
    );
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == mare && pair.blocker_id == knight),
        "the black creature is not a legal blocker for Vine Mare"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == mare && pair.blocker_id == allowed),
        "a green creature is still a legal blocker for Vine Mare"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: mare,
                blocker_id: knight,
            }]),
        )
        .is_err(),
        "the engine rejects the forbidden black-creature block"
    );
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![
            BlockPair {
                attacker_id: bear,
                blocker_id: knight,
            },
            BlockPair {
                attacker_id: mare,
                blocker_id: allowed,
            },
        ]),
    )
    .expect("the unrestricted attacker and Vine Mare are both legally blocked");
}

#[test]
fn q121_evasion_vine_mare_hexproof_rejects_opponent_removal() {
    let mut e = engine(121_034_001, &["vine_mare"], &[]);
    let mare = move_ready_to_battlefield(&mut e, 0, "vine_mare");
    let murder = inject_card_into_hand(&mut e, 1, "murder");
    give_mana(
        &mut e,
        1,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    pass_to_player(&mut e, 0, 1);
    let slot = hand_index_for_card(&e, 1, "murder");
    assert!(
        e.apply_scenario_command(1, &cast_spell(slot, target_object(mare)))
            .is_err(),
        "CR 702.11a: an opponent cannot target the hexproof creature"
    );
    assert_eq!(
        e.state.objects[&mare].zone,
        Zone::Battlefield,
        "the failed removal leaves Vine Mare on the battlefield"
    );
    assert_eq!(
        e.state.objects[&murder].zone,
        Zone::Hand,
        "the rejected spell stays in hand"
    );
}

#[test]
fn q121_evasion_actual_cards_keep_their_printed_bodies() {
    // Printed bodies and keywords are independent typed data; the restriction must not
    // overwrite the card's other characteristics.
    let mut e = engine(121_035_001, &[], &[]);
    for (id, power, toughness, hexproof) in [
        ("audacious_infiltrator", 3, 1, false),
        ("bog_rats", 1, 1, false),
        ("rampart_crawler", 1, 1, false),
        ("vine_mare", 5, 3, true),
    ] {
        let object = inject_permanent_on_battlefield(&mut e, 0, id);
        assert_eq!(
            (e.effective_power(object), e.effective_toughness(object)),
            (Some(power), Some(toughness)),
            "{id}: printed body"
        );
        assert_eq!(
            e.effective_has_keyword(object, Keyword::Hexproof),
            hexproof,
            "{id}: printed hexproof presence"
        );
    }
}
