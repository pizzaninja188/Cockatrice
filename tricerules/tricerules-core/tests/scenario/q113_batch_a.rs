//! Actual-card scenarios for the queue-v113 three-shape batch.
//!
//! * `01-aura-pump-riders`: Divine Favor, Grafted Identity, Senseless Rage, Vineweft,
//!   Tricks of the Trade;
//! * `02-etb-bounce-creatures`: Angler Drake, Mist Raven, Interstellar Effigy,
//!   Academy Journeymage;
//! * `03-negative-aura-riders`: Ancestral Vengeance, Mists of Littjara, World-Weary.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules citation, never a
//! value read back from the engine definition it is checking.
//!
//! CR 303.4a (Aura attach), 603.6a (entry triggers), 613.1b (control), 613.4c (layer 7c), 614.1a
//! (counters), 702.8a (flash), 702.29a-b and 701.23a-b/701.24 (basic landcycling), 702.35a-d
//! (madness), 608.2b (stale targets), 115.1/115.3 (targets), 509.1b (blocking restrictions),
//! 601.2f (cost reduction) and 704.5m (unattached Aura cleanup).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::{AttachmentRecipient, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    AbilitySourceZone, ActivateAbility, CastMethod, CastSource, CastSpell, ChooseTriggerTarget,
    ResolutionChoiceDecision, RuledCommand, SubmitResolutionChoice, TargetRef, TargetRefKind,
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

fn choose_trigger_target(object_id: u32) -> RuledCommand {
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

fn sacrifice(permanent: u32) -> Vec<tricerules_proto::ruled::v1::CostSelection> {
    vec![permanent_cost_selection(0, permanent)]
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

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn counter_count(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object].counter_count(CounterKind::PlusOnePlusOne)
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

fn graveyard_ability(e: &GameEngine, source: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Graveyard as i32,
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

/// Puts `card` and a spare land in player 0's hand, then makes player 0 discard both to Mind Rot so
/// the Madness offer is waiting on player 0. Returns the engine and the exiled madness object.
fn madness_offer(card: &str, seed: u64) -> (GameEngine, u32) {
    let mut e = engine(seed, &[], &[]);
    let oid = inject_card_into_hand(&mut e, 0, card);
    inject_card_into_hand(&mut e, 0, "forest");
    inject_card_into_hand(&mut e, 0, "mind_rot");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "mind_rot");
    e.apply_scenario_command(0, &cast_spell(slot, target_player(0)))
        .expect("cast Mind Rot at self");
    e.apply_scenario_command(0, &pass()).expect("pass");
    let batch = e
        .apply_scenario_command(1, &pass())
        .expect("resolve Mind Rot");
    let req = find_resolution_choice(&batch).expect("discard choice");
    assert_eq!(req.deciding_player_id, 0, "discarding player chooses");
    let fuel = *e.state.players[0]
        .hand
        .iter()
        .find(|candidate| e.state.objects[*candidate].card_id == "forest")
        .expect("spare land in hand");
    e.apply_scenario_command(0, &submit_resolution_choice(vec![oid, fuel]))
        .expect("discard madness card and land");
    if e.state.pending_resolution.is_none() {
        e.apply_scenario_command(0, &pass()).expect("pass");
    }
    if e.state.pending_resolution.is_none() {
        e.apply_scenario_command(1, &pass())
            .expect("resolve madness trigger");
    }
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Exile,
        "{card}: madness exiles the discarded card first"
    );
    assert!(
        e.state.pending_resolution.is_some(),
        "{card}: madness offer pending"
    );
    (e, oid)
}

// ============================================================================
// Family 01: Aura pump riders
// ============================================================================

#[test]
fn q113_aura_pump_canary_simplest_divine_favor() {
    let mut e = engine(113_010_001, &["divine_favor"], &[]);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let life_before = e.state.players[0].life;
    let aura = cast_from_hand(
        &mut e,
        0,
        "divine_favor",
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
        target_object(bear),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life,
        life_before + 3,
        "the entry trigger gains exactly the printed 3 life"
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(3), Some(5)),
        "printed +1/+3 on a 2/2"
    );
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(bear))
    );
}

#[test]
fn q113_aura_pump_hardest_grafted_identity_sacrifices_and_controls() {
    let mut e = engine(113_010_002, &["grafted_identity"], &[]);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "grafted_identity");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "grafted_identity");
    e.apply_scenario_command(
        0,
        &cast_spell_with_costs(slot, target_object(victim), sacrifice(fodder)),
    )
    .expect("cast Grafted Identity paying the printed sacrifice");
    // CR 118.8/601.2f-h: the creature is sacrificed as a cost, before the spell resolves.
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the sacrifice is paid while the Aura is still on the stack"
    );
    assert!(!e.state.players[0].battlefield.contains(&fodder));
    assert_eq!(
        e.state.objects[&victim].controller, 1,
        "control has not changed before resolution"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&victim].owner, 1, "ownership never changes");
    assert_eq!(
        e.state.objects[&victim].controller, 0,
        "the Aura controls the enchanted creature"
    );
    assert_eq!(
        (e.effective_power(victim), e.effective_toughness(victim)),
        (Some(3), Some(3)),
        "printed +1/+1 on a 2/2"
    );
    let aura = battlefield_object_for_card(&e, 0, "grafted_identity");
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(victim))
    );
}

#[test]
fn q113_aura_pump_grafted_identity_cost_is_not_refunded() {
    let mut e = engine(113_010_003, &["grafted_identity"], &[]);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "grafted_identity");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "grafted_identity");
    e.apply_scenario_command(
        0,
        &cast_spell_with_costs(slot, target_object(victim), sacrifice(fodder)),
    )
    .expect("cast Grafted Identity");
    inject_card_into_hand(&mut e, 0, "murder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let murder = hand_index_for_card(&e, 0, "murder");
    semantic::accepted(&mut e, 0, &cast_spell(murder, target_object(victim)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&victim].zone, Zone::Graveyard);
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "CR 608.2b: the additional cost is not refunded when the target is stale"
    );
    let aura = e.state.players[0]
        .graveyard
        .iter()
        .find(|oid| e.state.objects[oid].card_id == "grafted_identity")
        .copied()
        .expect("the fizzled Aura is in the graveyard");
    assert_eq!(e.state.objects[&aura].zone, Zone::Graveyard);
}

#[test]
fn q113_aura_pump_each_member_applies_printed_pump() {
    for (index, (id, power, toughness, mana)) in [
        (
            "divine_favor",
            1,
            3,
            ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "senseless_rage",
            2,
            2,
            ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "vineweft",
            1,
            1,
            ManaGift {
                g: 1,
                ..Default::default()
            },
        ),
        (
            "tricks_of_the_trade",
            2,
            0,
            ManaGift {
                u: 1,
                c: 3,
                ..Default::default()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(113_011_000 + index as u64, &[id], &[]);
        let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        cast_from_hand(&mut e, 0, id, mana, target_object(bear));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(bear), e.effective_toughness(bear)),
            (Some(2 + power), Some(2 + toughness)),
            "{}: printed pump",
            id
        );
        let aura = battlefield_object_for_card(&e, 0, id);
        assert_eq!(
            e.state.objects[&aura].attached_to,
            Some(AttachmentRecipient::Object(bear)),
            "{}: attached after resolution",
            id
        );
    }
}

#[test]
fn q113_aura_pump_senseless_rage_casts_for_madness() {
    let (mut e, oid) = madness_offer("senseless_rage", 113_012_001);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &madness_code(&e, oid, target_object(bear)))
        .expect("cast Senseless Rage for its madness cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed madness cost"
    );
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Battlefield,
        "the Aura resolves from exile onto the battlefield"
    );
    assert_eq!(
        e.state.objects[&oid].attached_to,
        Some(AttachmentRecipient::Object(bear))
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(4), Some(4)),
        "printed +2/+2"
    );
}

#[test]
fn q113_aura_pump_vineweft_returns_itself_from_the_graveyard() {
    let mut e = engine(113_013_001, &["vineweft"], &[]);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let _cast_id = cast_from_hand(
        &mut e,
        0,
        "vineweft",
        ManaGift {
            g: 1,
            ..Default::default()
        },
        target_object(bear),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(3), Some(3)),
        "printed +1/+1"
    );
    let aura = battlefield_object_for_card(&e, 0, "vineweft");
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(bear))
    );

    // The ability has source_zone: Graveyard, so it is not available on the battlefield.
    e.apply_scenario_command(0, &graveyard_ability(&e, aura))
        .expect_err("Vineweft's ability is not activatable from the battlefield");
    assert_eq!(
        e.state.objects[&aura].zone,
        Zone::Battlefield,
        "a rejected activation preserves the Aura on the battlefield"
    );

    inject_card_into_hand(&mut e, 0, "murder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let murder = hand_index_for_card(&e, 0, "murder");
    semantic::accepted(&mut e, 0, &cast_spell(murder, target_object(bear)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&aura].zone,
        Zone::Graveyard,
        "the Aura follows its creature to the graveyard"
    );

    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 4,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &graveyard_ability(&e, aura))
        .expect("activate {4}{G} from the graveyard");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&aura].zone,
        Zone::Hand,
        "the card returns only itself to its owner's hand"
    );
    assert!(e.state.players[0].hand.contains(&aura));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
}

#[test]
fn q113_aura_pump_tricks_of_the_trade_is_unblockable() {
    let mut e = engine(113_014_001, &["tricks_of_the_trade"], &[]);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_from_hand(
        &mut e,
        0,
        "tricks_of_the_trade",
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
        target_object(bear),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(4), Some(2)),
        "printed +2/+0"
    );
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 0, bear),
        vec!["Can't be blocked"],
        "the attached modifier publishes the blocking restriction"
    );

    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![bear]))
        .expect("declare the enchanted creature as an attacker");
    pass_both_players(&mut e);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == bear),
        "CR 509.1b: no blocker is legal against the enchanted creature"
    );
}

#[test]
fn q113_aura_pump_fizzled_divine_favor_gains_no_life() {
    let mut e = engine(113_015_001, &["divine_favor"], &[]);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "divine_favor");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let before = e.state.players[0].hand.len();
    let slot = hand_index_for_card(&e, 0, "divine_favor");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(bear)));

    inject_card_into_hand(&mut e, 0, "murder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let murder = hand_index_for_card(&e, 0, "murder");
    semantic::accepted(&mut e, 0, &cast_spell(murder, target_object(bear)));
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[0].life, 20,
        "CR 608.2b: the fizzled Aura never enters and never gains life"
    );
    let aura = e.state.players[0]
        .graveyard
        .iter()
        .find(|oid| e.state.objects[oid].card_id == "divine_favor")
        .copied()
        .expect("the fizzled Aura is in the graveyard");
    assert_eq!(e.state.objects[&aura].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[0].hand.len(),
        before - 1,
        "the Aura and Murder leave the hand with no replacement draw"
    );
}

// ============================================================================
// Family 02: ETB bounce creatures
// ============================================================================

struct BounceCase {
    id: &'static str,
    mana: ManaGift,
    body: (u32, u32),
    may: bool,
    opponent_only: bool,
}

fn bounce_cases() -> [BounceCase; 4] {
    [
        BounceCase {
            id: "angler_drake",
            mana: ManaGift {
                u: 2,
                c: 4,
                ..Default::default()
            },
            body: (4, 4),
            may: true,
            opponent_only: false,
        },
        BounceCase {
            id: "mist_raven",
            mana: ManaGift {
                u: 2,
                c: 2,
                ..Default::default()
            },
            body: (2, 2),
            may: false,
            opponent_only: false,
        },
        BounceCase {
            id: "interstellar_effigy",
            mana: ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
            body: (4, 3),
            may: false,
            opponent_only: true,
        },
        BounceCase {
            id: "academy_journeymage",
            mana: ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
            body: (3, 2),
            may: false,
            opponent_only: true,
        },
    ]
}

fn cast_bounce(e: &mut GameEngine, case: &BounceCase) {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, case.mana);
    let slot = hand_index_for_card(e, 0, case.id);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    pass_both_players(e);
    assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.id);
}

fn accept_if_pending(e: &mut GameEngine) {
    if e.state.pending_resolution.is_some() {
        answer_optional_triggered_ability_choice(e, ResolutionChoiceDecision::SelectBranch);
    }
}

#[test]
fn q113_bounce_canary_simplest_mist_raven() {
    let case = &bounce_cases()[1];
    let mut e = engine(113_020_001, &[case.id], &[]);
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_bounce(&mut e, case);
    e.apply_scenario_command(0, &choose_trigger_target(target))
        .expect("choose the only creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&target));
    let raven = battlefield_object_for_card(&e, 0, case.id);
    assert_eq!(
        (e.effective_power(raven), e.effective_toughness(raven)),
        (Some(2), Some(2)),
        "printed 2/2"
    );
    assert!(
        e.effective_has_keyword(raven, Keyword::Flying),
        "printed Flying"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed cost");
}

#[test]
fn q113_bounce_each_member_bounces_the_legal_creature() {
    for (index, case) in bounce_cases().into_iter().enumerate() {
        let mut e = engine(113_021_000 + index as u64, &[case.id], &[]);
        let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        cast_bounce(&mut e, &case);
        e.apply_scenario_command(0, &choose_trigger_target(target))
            .expect("choose the legal creature");
        resolve_entire_stack_two_player(&mut e);
        if case.may {
            accept_if_pending(&mut e);
        } else {
            assert!(
                e.state.pending_resolution.is_none(),
                "{}: the printed ability is not optional",
                case.id
            );
        }
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Hand,
            "{}: bounces the chosen creature",
            case.id
        );
        assert!(
            e.state.players[1].hand.contains(&target),
            "{}: the owner's hand receives it",
            case.id
        );
        let source = battlefield_object_for_card(&e, 0, case.id);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            pool(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: exact printed cost",
            case.id
        );
    }
}

#[test]
fn q113_bounce_angler_drake_may_decline() {
    let case = &bounce_cases()[0];
    let mut e = engine(113_022_001, &[case.id], &[]);
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_bounce(&mut e, case);
    e.apply_scenario_command(0, &choose_trigger_target(target))
        .expect("choose the target before declining");
    resolve_entire_stack_two_player(&mut e);
    if e.state.pending_resolution.is_some() {
        answer_optional_triggered_ability_choice(&mut e, ResolutionChoiceDecision::Decline);
    }
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "the optional bounce is declined"
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn q113_bounce_opponent_only_members_reject_your_creature() {
    for (index, case) in bounce_cases()
        .into_iter()
        .enumerate()
        .filter(|(_, case)| case.opponent_only)
    {
        let mut e = engine(113_023_000 + index as u64, &[case.id], &[]);
        let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        cast_bounce(&mut e, &case);
        e.apply_scenario_command(0, &choose_trigger_target(own))
            .expect_err("the printed filter rejects a creature you control");
        e.apply_scenario_command(0, &choose_trigger_target(opposing))
            .expect("the opponent's creature is legal");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&own].zone,
            Zone::Battlefield,
            "{}: your creature stays",
            case.id
        );
        assert_eq!(
            e.state.objects[&opposing].zone,
            Zone::Hand,
            "{}: the opponent's creature is bounced",
            case.id
        );
    }
}

#[test]
fn q113_bounce_academy_journeymage_costs_one_less_with_a_wizard() {
    // With a Wizard, the printed {4}{U} is reduced to {3}{U}.
    let mut e = engine(113_024_001, &["academy_journeymage"], &[]);
    inject_creature_on_battlefield(&mut e, 0, "exclusion_mage");
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "academy_journeymage");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "academy_journeymage");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("a controlled Wizard reduces the cost by {1}");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &choose_trigger_target(target))
        .expect("choose the opponent's creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));

    // Without a Wizard, {3}{U} is short and the same card requires the full {4}{U}.
    let mut e = engine(113_024_002, &["academy_journeymage"], &[]);
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "academy_journeymage");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "academy_journeymage");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect_err("without a Wizard the printed cost is not reduced");
    assert!(
        e.state.players[0]
            .hand
            .iter()
            .any(|oid| e.state.objects[oid].card_id == "academy_journeymage"),
        "the rejected cast leaves the card in hand"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "academy_journeymage");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("the full {4}{U} is accepted");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &choose_trigger_target(target))
        .expect("choose the opponent's creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Hand);

    // Two Wizards still reduce the cost by only {1}: {2}{U} is short and {3}{U} is exact.
    let mut e = engine(113_024_003, &["academy_journeymage"], &[]);
    inject_creature_on_battlefield(&mut e, 0, "exclusion_mage");
    inject_creature_on_battlefield(&mut e, 0, "aether_adept");
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "academy_journeymage");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "academy_journeymage");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect_err("a second Wizard does not reduce the cost by another {1}");
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "academy_journeymage");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("the single {1} reduction is still applied with two Wizards");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &choose_trigger_target(target))
        .expect("choose the opponent's creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Hand);
}

#[test]
fn q113_bounce_mist_raven_mandatory_self_target() {
    let case = &bounce_cases()[1];
    let mut e = engine(113_026_001, &[case.id], &[]);
    cast_bounce(&mut e, case);
    let raven = battlefield_object_for_card(&e, 0, case.id);
    e.apply_scenario_command(0, &choose_trigger_target(raven))
        .expect("the mandatory ability may target the Raven itself");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&raven].zone,
        Zone::Hand,
        "the 2012-05-01 ruling: the only creature is a legal mandatory target"
    );
}

#[test]
fn q113_bounce_stale_target_fizzles() {
    let case = &bounce_cases()[1];
    let mut e = engine(113_025_001, &[case.id], &[]);
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_bounce(&mut e, case);
    e.apply_scenario_command(0, &choose_trigger_target(target))
        .expect("choose the target");
    e.state.players[1].battlefield.retain(|oid| *oid != target);
    e.state.objects.get_mut(&target).expect("creature").zone = Zone::Graveyard;
    e.state.players[1].graveyard.push(target);
    *e.state.zone_change_generation.entry(target).or_insert(0) += 1;
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Graveyard,
        "CR 608.2b: the stale target is not returned"
    );
    let raven = battlefield_object_for_card(&e, 0, case.id);
    assert_eq!(e.state.objects[&raven].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
}

// ============================================================================
// Family 03: negative Aura riders
// ============================================================================

#[test]
fn q113_negative_aura_canary_simplest_mists_of_littjara() {
    let mut e = engine(113_030_001, &["mists_of_littjara"], &[]);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "mists_of_littjara");
    // CR 702.8a: Flash is castable when a sorcery could not be. Move to the opponent's turn and
    // hand priority back before casting.
    end_active_turn(&mut e, 0);
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.priority_player_id(),
        e.state.players[1].id,
        "the opponent has priority on their own turn"
    );
    e.apply_scenario_command(e.state.players[1].id, &pass())
        .expect("opponent passes priority");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "mists_of_littjara");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(bear)))
        .expect("cast Mists of Littjara during the opponent's turn");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(0), Some(2)),
        "printed -3/-0 on a 2/2"
    );
    let aura = battlefield_object_for_card(&e, 0, "mists_of_littjara");
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(bear))
    );
}

#[test]
fn q113_negative_aura_each_member_applies_printed_penalty() {
    // Mists of Littjara: -3/-0.
    let mut e = engine(113_031_001, &["mists_of_littjara"], &[]);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_from_hand(
        &mut e,
        0,
        "mists_of_littjara",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        target_object(bear),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(0), Some(2)),
        "mists: printed -3/-0"
    );

    // World-Weary: -4/-4 on a 6/6 fixture body.
    let mut e = engine(113_031_002, &["world-weary"], &[]);
    let prowler = inject_creature_with_stats(&mut e, 0, "cowl_prowler", 6, 6);
    cast_from_hand(
        &mut e,
        0,
        "world-weary",
        ManaGift {
            b: 2,
            c: 3,
            ..Default::default()
        },
        target_object(prowler),
    );
    resolve_entire_stack_two_player(&mut e);
    let aura = battlefield_object_for_card(&e, 0, "world-weary");
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(prowler))
    );
    assert_eq!(
        (e.effective_power(prowler), e.effective_toughness(prowler)),
        (Some(2), Some(2)),
        "world-weary: printed -4/-4 on a 6/6"
    );
}

#[test]
fn q113_negative_aura_ancestral_vengeance_puts_the_counter() {
    let mut e = engine(113_032_001, &["ancestral_vengeance"], &[]);
    let enchanted = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let counter_target = inject_creature_on_battlefield(&mut e, 0, "savannah_lions");
    let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "ancestral_vengeance");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "ancestral_vengeance");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(enchanted)));
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &choose_trigger_target(opponent))
        .expect_err("the entry counter targets only a creature you control");
    e.apply_scenario_command(0, &choose_trigger_target(counter_target))
        .expect("choose the controlled creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        counter_count(&e, counter_target),
        1,
        "printed +1/+1 counter"
    );
    assert_eq!(
        (
            e.effective_power(enchanted),
            e.effective_toughness(enchanted)
        ),
        (Some(1), Some(1)),
        "printed -1/-1 on a 2/2"
    );
    assert_eq!(
        (
            e.effective_power(counter_target),
            e.effective_toughness(counter_target)
        ),
        (Some(3), Some(3)),
        "printed +1/+1 on a 2/2"
    );
}

#[test]
fn q113_negative_aura_ancestral_vengeance_kills_a_one_toughness_creature() {
    let mut e = engine(113_032_002, &["ancestral_vengeance"], &[]);
    let victim = inject_creature_with_stats(&mut e, 0, "savannah_lions", 1, 1);
    let counter_target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_from_hand(
        &mut e,
        0,
        "ancestral_vengeance",
        ManaGift {
            b: 2,
            ..Default::default()
        },
        target_object(victim),
    );
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &choose_trigger_target(counter_target))
        .expect("the entry trigger still has a legal target");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&victim].zone,
        Zone::Graveyard,
        "the 2014-11-24 ruling: toughness 0 destroys the creature"
    );
    let aura = e.state.players[0]
        .graveyard
        .iter()
        .find(|oid| e.state.objects[oid].card_id == "ancestral_vengeance")
        .copied()
        .expect("the Aura follows the creature");
    assert_eq!(e.state.objects[&aura].zone, Zone::Graveyard);
    assert_eq!(
        counter_count(&e, counter_target),
        1,
        "the entry trigger still resolves after the Aura leaves"
    );
    assert_eq!(
        (
            e.effective_power(counter_target),
            e.effective_toughness(counter_target)
        ),
        (Some(3), Some(3))
    );
}

#[test]
fn q113_negative_aura_mists_enchants_a_vehicle() {
    let mut e = engine(113_033_001, &["mists_of_littjara"], &[]);
    let vehicle = inject_permanent_on_battlefield(&mut e, 0, "veloheart_bike");
    cast_from_hand(
        &mut e,
        0,
        "mists_of_littjara",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        target_object(vehicle),
    );
    resolve_entire_stack_two_player(&mut e);
    let aura = battlefield_object_for_card(&e, 0, "mists_of_littjara");
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(vehicle)),
        "the printed creature-or-Vehicle attach accepts a noncreature Vehicle"
    );
}

#[test]
fn q113_negative_aura_world_weary_landcycles() {
    let decks = Some(vec![
        vec!["grizzly_bears".to_string(); 20],
        vec!["forest".to_string(); 20],
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        113_034_001,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    let source = inject_card_into_hand(&mut e, 0, "world-weary");
    let mountain = inject_library_card(&mut e, 0, "mountain");
    let forest = inject_library_card(&mut e, 0, "forest");
    e.apply_scenario_command(0, &hand_ability(&e, source))
        .expect_err("the full {1}{B} cost is checked before any discard");
    assert_eq!(e.state.objects[&source].zone, Zone::Hand);
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &hand_ability(&e, source))
        .expect("activate basic landcycling");
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    let search = e
        .apply_scenario_command(1, &pass())
        .expect("basic landcycling resolves to a private search");
    let choice = find_resolution_choice(&search).expect("private library search");
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!(choice.candidate_object_ids, vec![mountain, forest]);
    let completed = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![forest]))
        .expect("choose the basic land");
    assert_eq!(e.state.objects[&forest].zone, Zone::Hand);
    assert!(completed.events.iter().any(|event| matches!(
        &event.ev,
        Some(tricerules_proto::ruled::v1::ruled_event::Ev::Log(log))
            if log.text == "P0 shuffles their library."
    )));
}

#[test]
fn q113_negative_aura_world_weary_stale_target_fizzles() {
    let mut e = engine(113_035_001, &["world-weary"], &[]);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "world-weary");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "world-weary");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(bear)));
    inject_card_into_hand(&mut e, 0, "murder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let murder = hand_index_for_card(&e, 0, "murder");
    semantic::accepted(&mut e, 0, &cast_spell(murder, target_object(bear)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    let aura = e.state.players[0]
        .graveyard
        .iter()
        .find(|oid| e.state.objects[oid].card_id == "world-weary")
        .copied()
        .expect("the fizzled Aura is in the graveyard");
    assert_eq!(e.state.objects[&aura].zone, Zone::Graveyard);
    assert_eq!(
        (
            e.effective_power(bystander),
            e.effective_toughness(bystander)
        ),
        (Some(2), Some(2)),
        "the stale Aura never applies its -4/-4 to another creature"
    );
}
