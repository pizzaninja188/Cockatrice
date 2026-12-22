//! Actual-card scenarios for the queue-v149 madness cohort.
//!
//! Alms of the Vein, Gisa's Bidding, Strength of Isolation and Strength of Lunacy each print one
//! Madness alternative cast and exactly one simple resolution clause. Expectations are printed
//! Oracle values. CR 119.3 (life loss/gain), 111.1 (tokens), 303.4 (Aura), 613.4c (attached P/T),
//! 702.16a-c (protection) and 702.35a-d (madness) govern. The nine shared 2022-12-08 rulings require
//! the discard to exile the card, the madness trigger to offer the printed madness cost, the cast to
//! ignore the card type's timing, and the spell's mana value to remain its printed mana cost.
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::primitives::ProtectionQuality;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    cast_source, ruled_command, CastMethod, CastSource, CastSpell, ResolutionChoiceDecision,
    RuledCommand, SubmitResolutionChoice,
};

use super::helpers::*;

struct Case {
    id: &'static str,
    printed: ManaGift,
    madness: ManaGift,
    printed_mana_value: u32,
}

const fn gift(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

const CASES: [Case; 4] = [
    Case {
        id: "alms_of_the_vein",
        printed: gift(0, 0, 1, 0, 0, 2),
        madness: gift(0, 0, 1, 0, 0, 0),
        printed_mana_value: 3,
    },
    Case {
        id: "gisas_bidding",
        printed: gift(0, 0, 2, 0, 0, 2),
        madness: gift(0, 0, 1, 0, 0, 2),
        printed_mana_value: 4,
    },
    Case {
        id: "strength_of_isolation",
        printed: gift(1, 0, 0, 0, 0, 1),
        madness: gift(1, 0, 0, 0, 0, 0),
        printed_mana_value: 2,
    },
    Case {
        id: "strength_of_lunacy",
        printed: gift(0, 0, 1, 0, 0, 1),
        madness: gift(0, 0, 1, 0, 0, 0),
        printed_mana_value: 2,
    },
];

fn engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("swamp", &["mind_rot"]),
        deck_with("swamp", &[card]),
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

fn madness_offer(e: &mut GameEngine, card: &str) -> (u32, u64) {
    relocate_to_hand(e, 0, "mind_rot");
    let madness = relocate_to_hand(e, 1, card);
    let spare = inject_card_into_hand(e, 1, "forest");
    e.state.players[1]
        .hand
        .retain(|&oid| oid == madness || oid == spare);
    give_mana(e, 0, gift(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(e, 0, "mind_rot");
    e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
        .expect("cast Mind Rot");
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    e.apply_scenario_command(1, &pass())
        .expect("opponent passes");
    e.apply_scenario_command(1, &submit_resolution_choice(vec![madness, spare]))
        .expect("discard the madness card and the filler");
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    e.apply_scenario_command(1, &pass())
        .expect("the madness triggered ability resolves to its cast offer");
    assert_eq!(
        e.state.objects[&madness].zone,
        Zone::Exile,
        "CR 702.35a: a discarded madness card is exiled"
    );
    let permission = e
        .state
        .pending_resolution
        .as_ref()
        .expect("madness cast offer")
        .continuation
        .stack()
        .expect("stack ability")
        .item
        .id as u64;
    (madness, permission)
}

fn cast_madness(
    e: &mut GameEngine,
    card: u32,
    permission: u64,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) {
    give_mana(e, 1, mana);
    let cast = CastSpell {
        source: Some(CastSource {
            location: Some(cast_source::Location::ExileObjectId(card)),
            expected_zone_change_generation: Some(e.state.zone_change_generation[&card]),
        }),
        cast_method: CastMethod::Madness as i32,
        casting_permission_id: Some(permission),
        targets,
        ..Default::default()
    };
    e.apply_scenario_command(
        1,
        &RuledCommand {
            cmd: Some(ruled_command::Cmd::SubmitResolutionChoice(
                SubmitResolutionChoice {
                    resolution_prompt_id: 0,
                    decision: ResolutionChoiceDecision::CastSpell as i32,
                    cast_spell: Some(cast),
                    ..Default::default()
                },
            )),
        },
    )
    .expect("cast for the printed madness cost");
    let pool = e.state.players[1].mana_pool.unrestricted();
    assert_eq!(
        (
            pool.white,
            pool.blue,
            pool.black,
            pool.red,
            pool.green,
            pool.colorless
        ),
        (0, 0, 0, 0, 0, 0),
        "the printed madness cost was paid exactly"
    );
}

fn normal_cast(e: &mut GameEngine, case: &Case, targets: Vec<TargetRef>) -> u32 {
    let oid = inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, case.printed);
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("{}: normal cast: {error:?}", case.id));
    resolve_entire_stack_two_player(e);
    let pool = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (
            pool.white,
            pool.blue,
            pool.black,
            pool.red,
            pool.green,
            pool.colorless
        ),
        (0, 0, 0, 0, 0, 0),
        "{}: exact printed payment",
        case.id
    );
    oid
}

#[test]
fn q149_madness_canary_simplest_alms_of_the_vein_drains_through_madness() {
    let case = &CASES[0];
    let mut e = engine(149_040_001, case.id);
    let victim = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let (card, permission) = madness_offer(&mut e, case.id);
    cast_madness(&mut e, card, permission, case.madness, target_player(0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 17, "target opponent loses 3");
    assert_eq!(e.state.players[1].life, 23, "controller gains 3");
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&victim].zone, Zone::Battlefield);
}

#[test]
fn q149_madness_canary_hardest_strength_of_isolation_attaches_through_madness() {
    let case = &CASES[2];
    let mut e = engine(149_040_002, case.id);
    let host = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let (card, permission) = madness_offer(&mut e, case.id);
    cast_madness(&mut e, card, permission, case.madness, target_object(host));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&card].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(host))
    );
    let c = e.characteristics(host).expect("characteristics");
    assert_eq!((c.power, c.toughness), (Some(3), Some(4)));
    assert_eq!(
        c.protections,
        [ProtectionQuality::Color(tricerules_cards::Color::Black)]
    );
}

#[test]
fn q149_madness_gisas_bidding_creates_two_zombies_through_madness() {
    let case = &CASES[1];
    let mut e = engine(149_041_001, case.id);
    let (card, permission) = madness_offer(&mut e, case.id);
    cast_madness(&mut e, card, permission, case.madness, vec![]);
    resolve_entire_stack_two_player(&mut e);
    let tokens = battlefield_token_oids(&e, 1, "zombie_b_2_2");
    assert_eq!(tokens.len(), 2, "two 2/2 black Zombie tokens");
    for token in tokens {
        let c = e.characteristics(token).expect("zombie characteristics");
        assert_eq!((c.power, c.toughness), (Some(2), Some(2)));
        assert_eq!(c.colors, [tricerules_cards::Color::Black]);
        assert!(c.types.iter().any(|t| t == "Zombie"));
    }
}

#[test]
fn q149_madness_cards_can_also_be_cast_normally_for_their_printed_cost() {
    for (index, case) in CASES.iter().enumerate() {
        let mut e = engine(149_042_000 + index as u64, case.id);
        match case.id {
            "alms_of_the_vein" => {
                let _ = normal_cast(&mut e, case, target_player(1));
                assert_eq!(e.state.players[1].life, 17);
                assert_eq!(e.state.players[0].life, 23);
            }
            "gisas_bidding" => {
                let _ = normal_cast(&mut e, case, vec![]);
                let tokens = battlefield_token_oids(&e, 0, "zombie_b_2_2");
                assert_eq!(tokens.len(), 2);
                for token in tokens {
                    let c = e.characteristics(token).expect("zombie characteristics");
                    assert_eq!((c.power, c.toughness), (Some(2), Some(2)));
                    assert_eq!(c.colors, [tricerules_cards::Color::Black]);
                    assert!(c.types.iter().any(|t| t == "Zombie"));
                }
            }
            "strength_of_isolation" => {
                let host = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
                let aura = normal_cast(&mut e, case, target_object(host));
                assert_eq!(
                    e.state.objects[&aura].attached_to,
                    Some(tricerules_core::AttachmentRecipient::Object(host))
                );
                assert_eq!(e.effective_power(host), Some(3));
                assert_eq!(e.effective_toughness(host), Some(4));
                assert_eq!(
                    e.characteristics(host).unwrap().protections,
                    [ProtectionQuality::Color(tricerules_cards::Color::Black)]
                );
            }
            "strength_of_lunacy" => {
                let host = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
                let aura = normal_cast(&mut e, case, target_object(host));
                assert_eq!(
                    e.state.objects[&aura].attached_to,
                    Some(tricerules_core::AttachmentRecipient::Object(host))
                );
                assert_eq!(e.effective_power(host), Some(4));
                assert_eq!(e.effective_toughness(host), Some(3));
                assert_eq!(
                    e.characteristics(host).unwrap().protections,
                    [ProtectionQuality::Color(tricerules_cards::Color::White)]
                );
            }
            other => panic!("unknown case {other}"),
        }
    }
}

#[test]
fn q149_madness_spells_keep_printed_mana_value_on_the_stack() {
    for (index, case) in CASES.iter().enumerate() {
        let mut e = engine(149_043_000 + index as u64, case.id);
        let (card, permission) = madness_offer(&mut e, case.id);
        let targets = match case.id {
            "alms_of_the_vein" => target_player(0),
            "gisas_bidding" => vec![],
            _ => {
                let host = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
                target_object(host)
            }
        };
        cast_madness(&mut e, card, permission, case.madness, targets);
        let spell = e
            .state
            .stack
            .iter()
            .find(|item| item.card_id == case.id)
            .unwrap_or_else(|| panic!("{}: madness spell on the stack", case.id));
        assert_eq!(
            e.characteristics(spell.id).map(|c| c.mana_value),
            Some(case.printed_mana_value),
            "{}: mana value stays the printed value",
            case.id
        );
    }
}
