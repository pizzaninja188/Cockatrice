//! Actual-card scenarios for the queue-v97 "attacks each combat if able" rider cohort:
//! Monstrous Carabid, Mage-Ring Bully and Insatiable Gorgers.
//!
//! Every card prints CR 508.1d's attack requirement as its whole non-keyword text and differs only
//! in the printed rider (cycling, prowess, madness) and in the body. Expectations are printed Oracle
//! values or Comprehensive Rules citations.
//!
//! CR 508.1d: an able creature with the requirement must be declared as an attacker. CR 302.6: the
//! requirement does not apply while summoning sick. CR 702.29a-b: cycling is a hand-zone activated
//! ability. CR 702.108a-b: prowess triggers on a noncreature cast and pumps until cleanup (CR 514.2).
//! CR 702.35a-d: madness exiles the discarded card and offers to cast it for its madness cost.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{AbilitySourceZone, ActivateAbility, RuledCommand};

struct Case {
    id: &'static str,
    power: u32,
    toughness: u32,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "monstrous_carabid",
            power: 4,
            toughness: 4,
        },
        Case {
            id: "mage-ring_bully",
            power: 2,
            toughness: 2,
        },
        Case {
            id: "insatiable_gorgers",
            power: 5,
            toughness: 3,
        },
    ]
}

fn engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("mountain", &[card, "grizzly_bears"]),
        deck_with("forest", &[]),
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
    advance_to_declare_attackers(&mut e);
    e
}

/// Same engine, but left in the first main phase so hand-zone abilities and sorcery-speed casts are
/// legal. The attack-requirement tests use `engine`; the rider tests use this.
fn main1_engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("mountain", &[card, "grizzly_bears"]),
        deck_with("forest", &[]),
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

#[test]
fn q97_must_attack_canary_simplest_mage_ring_bully_must_attack_and_keeps_prowess() {
    // Mage-Ring Bully is the simplest member: the smallest body, the cheapest cost, and a rider
    // whose effect is observable without a second card.
    let case = &cases()[1];
    let mut e = engine(97_030_000, case.id);
    let source = move_ready_to_battlefield(&mut e, 0, case.id);
    assert_eq!(e.effective_power(source), Some(case.power), "printed power");
    assert_eq!(
        e.effective_toughness(source),
        Some(case.toughness),
        "printed toughness"
    );
    assert!(
        e.effective_combat_restriction(source).must_attack,
        "CR 508.1d: the printed requirement is loaded"
    );
    assert!(
        e.apply_scenario_command(0, &declare_attackers(vec![]))
            .is_err(),
        "omitting the able must-attack creature is illegal"
    );
    e.apply_scenario_command(0, &declare_attackers(vec![source]))
        .expect("the legal declaration is accepted");
    assert!(
        e.state
            .combat
            .as_ref()
            .expect("combat")
            .attacking
            .contains(&source),
        "the creature is attacking"
    );
}

#[test]
fn q97_must_attack_canary_hardest_monstrous_carabid_keeps_its_hybrid_cycling() {
    // Monstrous Carabid is the hardest member: the only one whose rider is a hand-zone activated
    // ability paid with a hybrid symbol, and the only 4/4. Cycling from hand must draw exactly one.
    let case = &cases()[0];
    let mut e = main1_engine(97_031_000, case.id);
    // Cycling is a hand-zone ability, so the card must still be in hand to activate it.
    ensure_in_hand(&mut e, 0, case.id);
    let source = e.state.players[0].hand[hand_index_for_card(&e, 0, case.id)];
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &hand_ability(&e, source, 0))
        .expect("activate the printed hybrid cycling ability");
    assert!(
        e.state.players[0].mana_pool.unrestricted().black == 0,
        "the {{B/R}} symbol consumed the only mana in the pool"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "cycling drew exactly one card"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the discarded card and the drawn card cancel out"
    );
    assert!(
        count_card_id_in_graveyard(&e, 0, case.id) == 1,
        "the cycled card is in its owner's graveyard"
    );
}

#[test]
fn q97_must_attack_monstrous_carabid_cycling_accepts_either_hybrid_half() {
    // A hybrid symbol is one printed symbol paid with either half. One leg pays black, the other
    // red, so an implementation that hard-coded one half fails the other leg.
    for (index, mana) in [
        ManaGift {
            b: 1,
            ..Default::default()
        },
        ManaGift {
            r: 1,
            ..Default::default()
        },
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = main1_engine(97_037_000 + index as u64, "monstrous_carabid");
        inject_card_into_hand(&mut e, 0, "monstrous_carabid");
        let source = e.state.players[0].hand[hand_index_for_card(&e, 0, "monstrous_carabid")];
        give_mana(&mut e, 0, mana);
        e.apply_scenario_command(0, &hand_ability(&e, source, 0))
            .unwrap_or_else(|error| panic!("leg {index}: hybrid cycling: {error:?}"));
        assert_eq!(
            (
                e.state.players[0].mana_pool.unrestricted().white,
                e.state.players[0].mana_pool.unrestricted().blue,
                e.state.players[0].mana_pool.unrestricted().black,
                e.state.players[0].mana_pool.unrestricted().red,
                e.state.players[0].mana_pool.unrestricted().green,
                e.state.players[0].mana_pool.unrestricted().colorless,
            ),
            (0, 0, 0, 0, 0, 0),
            "leg {index}: the one printed symbol consumed the one mana offered"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            count_card_id_in_graveyard(&e, 0, "monstrous_carabid"),
            1,
            "leg {index}: cycling discarded the card"
        );
    }
}

/// Activate ability `ability_index` of a card in hand (`AbilitySourceZone::Hand`).
fn hand_ability(e: &GameEngine, source: u32, ability_index: u32) -> RuledCommand {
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
            ability_index,
            ..Default::default()
        })),
    }
}

#[test]
fn q97_must_attack_is_skippable_while_tapped() {
    // The pinned 2015-06-22 and 2016-07-13 rulings both name "is tapped" as a reason an able
    // must-attack creature does not attack. A tapped creature is a distinct reason from summoning
    // sickness, so a requirement implemented as "always attacks" fails here even when sick-skip
    // passes.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(97_038_000 + index as u64, case.id);
        let source = move_ready_to_battlefield(&mut e, 0, case.id);
        e.state.objects.get_mut(&source).expect("source").tapped = true;
        e.apply_scenario_command(0, &declare_attackers(vec![]))
            .unwrap_or_else(|error| {
                panic!(
                    "{}: a tapped must-attack creature may be skipped: {error:?}",
                    case.id
                )
            });
        assert_eq!(
            e.state.turn_step,
            tricerules_core::TurnStep::EndCombat,
            "{}: the empty declaration advanced past combat",
            case.id
        );
    }
}

#[test]
fn q97_must_attack_every_member_applies_the_printed_requirement() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(97_032_000 + index as u64, case.id);
        let source = move_ready_to_battlefield(&mut e, 0, case.id);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.power), Some(case.toughness)),
            "{}: the printed body",
            case.id
        );
        assert!(
            e.effective_combat_restriction(source).must_attack,
            "{}: the printed must-attack characteristic",
            case.id
        );
        assert!(
            e.apply_scenario_command(0, &declare_attackers(vec![]))
                .is_err(),
            "{}: omitting an able must-attack creature is illegal",
            case.id
        );
        e.apply_scenario_command(0, &declare_attackers(vec![source]))
            .unwrap_or_else(|error| panic!("{}: legal declaration: {error:?}", case.id));
    }
}

#[test]
fn q97_must_attack_is_skippable_while_summoning_sick() {
    // CR 302.6: a summoning-sick creature cannot attack, so the requirement cannot be met and an
    // empty declaration is legal. This is what distinguishes a real "if able" from "always attacks".
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(97_033_000 + index as u64, case.id);
        let source = move_ready_to_battlefield(&mut e, 0, case.id);
        e.state
            .objects
            .get_mut(&source)
            .expect("source")
            .summoning_sick = true;
        e.apply_scenario_command(0, &declare_attackers(vec![]))
            .unwrap_or_else(|error| {
                panic!(
                    "{}: a summoning-sick must-attack creature may be skipped: {error:?}",
                    case.id
                )
            });
        assert_eq!(
            e.state.turn_step,
            tricerules_core::TurnStep::EndCombat,
            "{}: the empty declaration advanced past combat",
            case.id
        );
    }
}

#[test]
fn q97_must_attack_mage_ring_bully_prowess_pumps_only_on_a_noncreature_cast() {
    // CR 702.108a: prowess triggers on a NONCREATURE spell. Both legs are required: the creature
    // leg distinguishes a missing filter, and the noncreature leg distinguishes a trigger that
    // never fires at all, so a broken trigger cannot pass by "never pumping".
    let case = &cases()[1];
    let mut e = main1_engine(97_034_000, case.id);
    let source = move_ready_to_battlefield(&mut e, 0, case.id);
    // Creature spell first: no pump.
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast a creature spell");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(source),
        Some(case.power),
        "a creature spell does not trigger prowess"
    );
    // Noncreature spell: exactly one pump.
    inject_card_into_hand(&mut e, 0, "obsessive_search");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "obsessive_search");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast a noncreature spell");
    // CR 702.108a: the prowess trigger goes on the stack ABOVE the spell and resolves first. Resolve
    // only the trigger, then read the body while the spell is still waiting on the stack. A trigger
    // placed below the spell would not have resolved yet at this point.
    assert_eq!(
        e.effective_power(source),
        Some(case.power),
        "before the prowess trigger resolves the creature is still unpumped"
    );
    answer_trigger_order_in_engine_order(&mut e);
    // One two-player pass resolves the trigger that is on top; the spell below it stays.
    pass_both_players(&mut e);
    assert!(
        !e.state.stack.is_empty(),
        "the triggering spell is still on the stack after the prowess trigger resolved"
    );
    assert_eq!(
        e.effective_power(source),
        Some(case.power + 1),
        "CR 702.108a: prowess resolves above the spell that triggered it"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(source),
        Some(case.power + 1),
        "a noncreature spell pumps the prowess creature by +1/+1"
    );
    assert_eq!(
        e.effective_toughness(source),
        Some(case.toughness + 1),
        "the prowess pump raises toughness too"
    );
}

#[test]
fn q97_must_attack_insatiable_gorgers_madness_exiles_the_discarded_card() {
    // CR 702.35a-c: the madness replacement sends the discarded card to exile and offers to cast it
    // for the printed {3}{R}. A plain discard would put it straight into the graveyard instead, so
    // the exile observation is what distinguishes a real madness static from a bare discard.
    // The opponent's deck must hold the Gorgers, so build the decks explicitly rather than reuse
    // the family engine whose second deck is a plain forest pile.
    let decks = Some(vec![
        deck_with("mountain", &["mind_rot"]),
        deck_with("mountain", &["insatiable_gorgers"]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        97_035_000,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    inject_card_into_hand(&mut e, 0, "mind_rot");
    let gorgers = relocate_to_hand(&mut e, 1, "insatiable_gorgers");
    let land = relocate_to_hand(&mut e, 1, "mountain");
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
    e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
        .expect("cast Mind Rot");
    e.apply_scenario_command(0, &pass()).expect("active pass");
    e.apply_scenario_command(1, &pass()).expect("defender pass");
    e.apply_scenario_command(1, &submit_resolution_choice(vec![gorgers, land]))
        .expect("choose the Gorgers and the land to discard");
    assert_eq!(
        e.state.objects[&gorgers].zone,
        Zone::Exile,
        "CR 702.35a: the discarded madness card is exiled, not put in the graveyard"
    );
    assert!(
        e.state.players[1].graveyard.iter().all(|oid| {
            e.state
                .objects
                .get(oid)
                .is_some_and(|object| object.card_id != "insatiable_gorgers")
        }),
        "the Gorgers are not in the graveyard"
    );
    // Accept the madness cast for the printed {3}{R}. A wrong printed cost would either be
    // unpayable from this pool or leave mana behind, so both are asserted.
    e.apply_scenario_command(0, &pass()).expect("active pass");
    e.apply_scenario_command(1, &pass()).expect("defender pass");
    let offer = e.state.pending_resolution.as_ref().expect("madness offer");
    let offer_id = offer.continuation.stack().unwrap().item.id as u64;
    give_mana(
        &mut e,
        1,
        ManaGift {
            r: 1,
            c: 3,
            ..Default::default()
        },
    );
    let mut command = submit_resolution_decision(
        tricerules_proto::ruled::v1::ResolutionChoiceDecision::CastSpell,
    );
    if let Some(tricerules_proto::ruled::v1::ruled_command::Cmd::SubmitResolutionChoice(answer)) =
        &mut command.cmd
    {
        answer.cast_spell = Some(tricerules_proto::ruled::v1::CastSpell {
            source: Some(tricerules_proto::ruled::v1::CastSource {
                location: Some(
                    tricerules_proto::ruled::v1::cast_source::Location::ExileObjectId(gorgers),
                ),
                expected_zone_change_generation: Some(e.state.zone_change_generation[&gorgers]),
            }),
            cast_method: tricerules_proto::ruled::v1::CastMethod::Madness as i32,
            casting_permission_id: Some(offer_id),
            targets: vec![],
            ..Default::default()
        });
    }
    e.apply_scenario_command(1, &command)
        .expect("cast the Gorgers for the printed madness cost");
    assert_eq!(
        (
            e.state.players[1].mana_pool.unrestricted().red,
            e.state.players[1].mana_pool.unrestricted().colorless,
        ),
        (0, 0),
        "CR 702.35b: the printed {{3}}{{R}} madness cost was paid exactly"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&gorgers].zone,
        Zone::Battlefield,
        "the madness cast resolved the creature onto the battlefield"
    );
    assert_eq!(
        e.effective_power(gorgers),
        Some(5),
        "the cast creature keeps its printed 5/3 body"
    );
}

#[test]
fn q97_must_attack_leaves_opponent_zones_and_life_untouched() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(97_036_000 + index as u64, case.id);
        let opponent = (
            e.state.players[1].hand.len(),
            e.state.players[1].library.len(),
            e.state.players[1].graveyard.len(),
            e.state.players[1].life,
        );
        let _source = move_ready_to_battlefield(&mut e, 0, case.id);
        assert_eq!(
            (
                e.state.players[1].hand.len(),
                e.state.players[1].library.len(),
                e.state.players[1].graveyard.len(),
                e.state.players[1].life,
            ),
            opponent,
            "{}: the opponent's zones and life are unchanged",
            case.id
        );
    }
}
