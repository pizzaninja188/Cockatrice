//! Issue #422: "This creature saddles Mounts and crews Vehicles as though its power were 2
//! greater" / "using its toughness rather than its power", the 1/1 colorless Pilot token, and the
//! cards they unlock.
//!
//! Governing rules (CR 2026-11-06): 609.4 (an "as though" applies only to the stated effect),
//! 702.122a / 702.171a (crew and saddle count the total power of the tapped creatures), 613.11
//! (rule-changing effects), 702.29c (when you cycle this card), 603.2h (once each turn), 614.1d, 608.2b and 208.3. Rulings 2025-02-07
//! and 2021-02-05: saddling or crewing never changes the creature's own power or toughness.
use super::helpers::generation_of;
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{ContinuousEffectKind, EffectDuration, PermanentDesignation};
use tricerules_cards::{ActivatedKeyword, Keyword};
use tricerules_core::state::{AffectedScope, ContinuousEffect};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    cost_selection::Selection, ruled_command::Cmd, CostObjectRef, CostObjectRefs, CostSelection,
    RuledCommand,
};

const PILOT: &str = "pilot_c_1_1";
/// Crew 3.
const CRUSHER: &str = "irontread_crusher";
/// Saddle 3.
const GLIDER: &str = "brightfield_glider";

fn new_engine(seed: u64, cards: &[&str]) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("plains", cards), deck_with("forest", &[])]),
    )
}

fn pt(engine: &GameEngine, object_id: u32) -> (Option<u32>, Option<u32>) {
    (
        engine.effective_power(object_id),
        engine.effective_toughness(object_id),
    )
}

fn is_creature(engine: &GameEngine, object_id: u32) -> bool {
    engine.characteristics(object_id).unwrap().is_creature()
}

fn saddled(engine: &GameEngine, object_id: u32) -> bool {
    engine
        .state
        .has_designation(object_id, PermanentDesignation::Saddled)
}

fn keyword_index(engine: &GameEngine, permanent: u32, keyword: ActivatedKeyword) -> u32 {
    tricerules_cards::registry::global()
        .get(&engine.state.objects[&permanent].card_id)
        .unwrap()
        .primary_face()
        .activated_abilities
        .iter()
        .position(|ability| ability.keyword == Some(keyword))
        .expect("the keyword ability") as u32
}

/// Activate `permanent`'s ability `index` by tapping `payers`.
fn tap_for(engine: &GameEngine, permanent: u32, index: u32, payers: &[u32]) -> RuledCommand {
    let selection = CostSelection {
        cost_index: 0,
        selection: Some(Selection::BattlefieldObjects(CostObjectRefs {
            objects: payers
                .iter()
                .map(|object_id| CostObjectRef {
                    object_id: *object_id,
                    zone_change_generation: generation_of(engine, *object_id),
                })
                .collect(),
        })),
    };
    let mut command = activate_ability_with_costs(permanent, index, vec![], vec![selection]);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activation.expected_zone_change_generation = generation_of(engine, permanent);
    command
}

fn pay(
    engine: &mut GameEngine,
    player: i32,
    permanent: u32,
    keyword: ActivatedKeyword,
    payers: &[u32],
) -> bool {
    let command = tap_for(
        engine,
        permanent,
        keyword_index(engine, permanent, keyword),
        payers,
    );
    let paid = engine.apply_scenario_command(player, &command).is_ok();
    for payer in payers {
        assert_eq!(
            engine.state.objects[payer].tapped, paid,
            "a rejected payment taps nothing"
        );
    }
    paid
}

/// What the engine publishes to P0 as `payer`'s contribution, and whether the cost is payable.
fn offered(engine: &mut GameEngine, permanent: u32, index: u32, payer: u32) -> (i64, bool) {
    let legal = engine.initial_response_batch();
    let key = (u64::from(permanent) << 32) | u64::from(index);
    let choices = &legal.legal_by_player[&0].cost_choices_by_ability[&key];
    let candidate = choices.choices[0]
        .candidate_objects
        .iter()
        .find(|candidate| candidate.object.as_ref().unwrap().object_id == payer)
        .expect("an offered payer");
    (candidate.contribution, choices.non_mana_costs_payable)
}

fn cast(engine: &mut GameEngine, command: impl FnOnce(usize) -> RuledCommand, card: &str) {
    relocate_to_hand(engine, 0, card);
    grant_pool(engine, 0);
    let slot = hand_index_for_card(engine, 0, card);
    engine
        .apply_scenario_command(0, &command(slot))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
}

fn only_pilot(engine: &GameEngine) -> u32 {
    let pilots = battlefield_token_oids(engine, 0, PILOT);
    let [pilot] = pilots.as_slice() else {
        panic!("exactly one Pilot token, found {}", pilots.len());
    };
    assert_eq!(pt(engine, *pilot), (Some(1), Some(1)));
    assert!(engine.characteristics(*pilot).unwrap().colors.is_empty());
    *pilot
}

fn activate_from_graveyard(engine: &GameEngine, object_id: u32) -> RuledCommand {
    let mut command = activate_ability_for(engine, object_id, 0, vec![]);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activation.source_zone = tricerules_proto::ruled::v1::AbilitySourceZone::Graveyard as i32;
    command
}

fn lose_all_abilities(engine: &mut GameEngine, object_id: u32) {
    engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Single(object_id),
        kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
        condition: None,
        duration: EffectDuration::Indefinite,
        timestamp: engine.state.command_index + 1,
    });
}

// ---------------------------------------------------------------------------
// What a creature contributes to saddle and crew costs
// ---------------------------------------------------------------------------

#[test]
fn issue_422_two_greater_applies_to_saddle_and_crew_without_changing_power() {
    for (seed, card, power) in [
        (422_001, "dynamite_diver", 1),
        (422_002, "deathless_pilot", 2),
    ] {
        let mut engine = new_engine(seed, &[card, CRUSHER, GLIDER]);
        let crusher = relocate_to_battlefield(&mut engine, 0, CRUSHER, false);
        let glider = relocate_to_battlefield(&mut engine, 0, GLIDER, false);
        let pilot = relocate_to_battlefield(&mut engine, 0, card, false);
        for (permanent, keyword) in [
            (crusher, ActivatedKeyword::Crew),
            (glider, ActivatedKeyword::Saddle),
        ] {
            let index = keyword_index(&engine, permanent, keyword);
            assert_eq!(
                offered(&mut engine, permanent, index, pilot),
                (power + 2, true),
                "{card}: the offer already counts the bonus"
            );
            assert!(pay(&mut engine, 0, permanent, keyword, &[pilot]), "{card}");
            assert_eq!(engine.effective_power(pilot), Some(power as u32), "{card}");
            resolve_entire_stack_two_player(&mut engine);
            engine.state.objects.get_mut(&pilot).unwrap().tapped = false;
        }
        assert!(is_creature(&engine, crusher));
        assert!(saddled(&engine, glider));
    }
}

#[test]
fn issue_422_an_ordinary_creature_of_the_same_power_cannot_pay_alone() {
    let mut engine = new_engine(
        422_003,
        &[CRUSHER, "hotshot_mechanic", "consulate_dreadnought"],
    );
    let crusher = relocate_to_battlefield(&mut engine, 0, CRUSHER, false);
    let dreadnought = relocate_to_battlefield(&mut engine, 0, "consulate_dreadnought", false);
    let bear = inject_permanent_on_battlefield(&mut engine, 0, "grizzly_bears");
    let mechanic = relocate_to_battlefield(&mut engine, 0, "hotshot_mechanic", false);
    let crew = ActivatedKeyword::Crew;
    assert!(!pay(&mut engine, 0, crusher, crew, &[bear]));
    // Crew 6: the Mechanic's 2 + 2 plus the Bears' 2 is exactly enough; alone it is not.
    assert!(!pay(&mut engine, 0, dreadnought, crew, &[mechanic]));
    assert!(pay(&mut engine, 0, dreadnought, crew, &[mechanic, bear]));
}

#[test]
fn issue_422_crew_only_abilities_do_not_help_saddle() {
    for (seed, card, saddle_contribution) in
        [(422_010, "hotshot_mechanic", 2), (422_011, "giant_ox", 0)]
    {
        let mut engine = new_engine(seed, &[card, CRUSHER, GLIDER]);
        let crusher = relocate_to_battlefield(&mut engine, 0, CRUSHER, false);
        let glider = relocate_to_battlefield(&mut engine, 0, GLIDER, false);
        let creature = relocate_to_battlefield(&mut engine, 0, card, false);
        let saddle = ActivatedKeyword::Saddle;
        let index = keyword_index(&engine, glider, saddle);
        assert_eq!(
            offered(&mut engine, glider, index, creature).0,
            saddle_contribution
        );
        assert!(!pay(&mut engine, 0, glider, saddle, &[creature]), "{card}");
        assert!(
            pay(&mut engine, 0, crusher, ActivatedKeyword::Crew, &[creature]),
            "{card}"
        );
    }
}

#[test]
fn issue_422_toughness_replaces_power_and_follows_current_toughness() {
    let mut engine = new_engine(422_020, &["giant_ox", "consulate_dreadnought"]);
    let dreadnought = relocate_to_battlefield(&mut engine, 0, "consulate_dreadnought", false);
    let ox = relocate_to_battlefield(&mut engine, 0, "giant_ox", false);
    let crew = ActivatedKeyword::Crew;
    let index = keyword_index(&engine, dreadnought, crew);
    assert_eq!(offered(&mut engine, dreadnought, index, ox), (6, true));
    // Damage doesn't reduce toughness; a -1/-1 counter does, leaving 5 against Crew 6.
    engine.state.objects.get_mut(&ox).unwrap().damage = 3;
    assert_eq!(offered(&mut engine, dreadnought, index, ox), (6, true));
    engine
        .state
        .objects
        .get_mut(&ox)
        .unwrap()
        .set_counter(tricerules_cards::CounterKind::MinusOneMinusOne, 1);
    assert_eq!(offered(&mut engine, dreadnought, index, ox), (5, false));
    assert!(!pay(&mut engine, 0, dreadnought, crew, &[ox]));
    engine
        .state
        .objects
        .get_mut(&ox)
        .unwrap()
        .set_counter(tricerules_cards::CounterKind::MinusOneMinusOne, 0);
    assert!(pay(&mut engine, 0, dreadnought, crew, &[ox]));
    assert_eq!(pt(&engine, ox), (Some(0), Some(6)));
}

#[test]
fn issue_422_other_total_power_costs_read_actual_power() {
    let mut engine = new_engine(
        422_030,
        &["mossbridge_troll", "dynamite_diver", "interface_ace"],
    );
    let troll = relocate_to_battlefield(&mut engine, 0, "mossbridge_troll", false);
    let diver = relocate_to_battlefield(&mut engine, 0, "dynamite_diver", false);
    let ace = relocate_to_battlefield(&mut engine, 0, "interface_ace", false);
    // Mossbridge Troll's cost is neither crew nor saddle (CR 609.4).
    assert_eq!(offered(&mut engine, troll, 0, diver).0, 1);
    assert_eq!(offered(&mut engine, troll, 0, ace).0, 0);
}

#[test]
fn issue_422_a_creature_that_lost_its_abilities_contributes_its_power() {
    let mut engine = new_engine(422_040, &["dynamite_diver", CRUSHER]);
    let crusher = relocate_to_battlefield(&mut engine, 0, CRUSHER, false);
    let diver = relocate_to_battlefield(&mut engine, 0, "dynamite_diver", false);
    lose_all_abilities(&mut engine, diver);
    let crew = ActivatedKeyword::Crew;
    let index = keyword_index(&engine, crusher, crew);
    assert_eq!(offered(&mut engine, crusher, index, diver), (1, false));
    assert!(!pay(&mut engine, 0, crusher, crew, &[diver]));
}

// ---------------------------------------------------------------------------
// The Pilot token and the cards that create it
// ---------------------------------------------------------------------------

#[test]
fn issue_422_each_road_makes_mana_and_trades_itself_for_a_pilot_at_sorcery_speed() {
    for (offset, card) in [
        "country_roads",
        "foul_roads",
        "reef_roads",
        "rocky_roads",
        "wild_roads",
    ]
    .into_iter()
    .enumerate()
    {
        let mut engine = new_engine(422_100 + offset as u64, &[card, CRUSHER, "lightning_bolt"]);
        let road = relocate_to_battlefield(&mut engine, 0, card, false);
        let crusher = relocate_to_battlefield(&mut engine, 0, CRUSHER, false);

        apply_ability(&mut engine, 0, road, 0, vec![]).expect("tap for mana");
        let pool = engine.state.players[0].mana_pool.ordinary_mut();
        let printed = match card {
            "country_roads" => &mut pool.white,
            "foul_roads" => &mut pool.black,
            "reef_roads" => &mut pool.blue,
            "rocky_roads" => &mut pool.red,
            _ => &mut pool.green,
        };
        assert_eq!(*printed, 1, "{card} adds its printed color");
        engine.state.objects.get_mut(&road).unwrap().tapped = false;

        // Not while a spell is on the stack.
        cast(
            &mut engine,
            |slot| cast_spell(slot, target_player(1)),
            "lightning_bolt",
        );
        assert!(apply_ability(&mut engine, 0, road, 1, vec![]).is_err());
        assert_eq!(engine.state.objects[&road].zone, Zone::Battlefield);
        resolve_entire_stack_two_player(&mut engine);

        apply_ability(&mut engine, 0, road, 1, vec![]).expect("sacrifice for a Pilot");
        assert_eq!(engine.state.objects[&road].zone, Zone::Graveyard, "{card}");
        resolve_entire_stack_two_player(&mut engine);
        let pilot = only_pilot(&engine);
        // A summoning-sick 1/1 Pilot pays Crew 3 alone: 1 + 2.
        assert!(
            pay(&mut engine, 0, crusher, ActivatedKeyword::Crew, &[pilot]),
            "{card}"
        );
        assert_eq!(pt(&engine, pilot), (Some(1), Some(1)));
    }
}

#[test]
fn issue_422_defend_the_rider_protects_your_permanent_or_makes_a_pilot() {
    let mut engine = new_engine(422_110, &["defend_the_rider"]);
    let theirs = inject_permanent_on_battlefield(&mut engine, 1, "grizzly_bears");
    let land = inject_permanent_on_battlefield(&mut engine, 0, "forest");
    relocate_to_hand(&mut engine, 0, "defend_the_rider");
    grant_pool(&mut engine, 0);
    let slot = hand_index_for_card(&engine, 0, "defend_the_rider");
    assert!(engine
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, target_object(theirs))]))
        .is_err());
    engine
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, target_object(land))]))
        .expect("any permanent you control");
    resolve_entire_stack_two_player(&mut engine);
    let has = |engine: &GameEngine, keyword| {
        engine
            .characteristics(land)
            .is_some_and(|characteristics| characteristics.has_keyword(keyword))
    };
    assert!(has(&engine, Keyword::Hexproof) && has(&engine, Keyword::Indestructible));
    assert!(battlefield_token_oids(&engine, 0, PILOT).is_empty());
    end_active_turn(&mut engine, 0);
    assert!(!has(&engine, Keyword::Hexproof) && !has(&engine, Keyword::Indestructible));

    let mut engine = new_engine(422_111, &["defend_the_rider"]);
    cast(
        &mut engine,
        |slot| cast_modal_spell(slot, vec![(1, vec![])]),
        "defend_the_rider",
    );
    resolve_entire_stack_two_player(&mut engine);
    only_pilot(&engine);
}

#[test]
fn issue_422_cloudspire_coordinator_counts_mounts_and_vehicles_that_entered_this_turn() {
    let mut engine = new_engine(
        422_120,
        &["cloudspire_coordinator", CRUSHER, GLIDER, "sky_skiff"],
    );
    let coordinator = move_ready_to_battlefield(&mut engine, 0, "cloudspire_coordinator");
    // "Scry 2" is on the stack.
    answer_trigger_order_in_engine_order(&mut engine);
    engine.apply_scenario_command(0, &pass()).unwrap();
    let batch = engine.apply_scenario_command(1, &pass()).unwrap();
    let scry = find_resolution_choice(&batch).expect("scry 2");
    assert_eq!((scry.min, scry.max), (0, 2));
    let top = engine.state.players[0].library[0];
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![top]))
        .expect("one to the bottom, one stays on top");
    assert_eq!(engine.state.players[0].library.back(), Some(&top));

    // Already there before this turn, and an opponent's: neither counts.
    relocate_to_battlefield(&mut engine, 0, "sky_skiff", false);
    inject_permanent_on_battlefield(&mut engine, 1, CRUSHER);
    let crusher = move_ready_to_battlefield(&mut engine, 0, CRUSHER);
    move_ready_to_battlefield(&mut engine, 0, GLIDER);
    // A Vehicle that entered and left still entered this turn.
    move_permanent_to_graveyard(&mut engine, 0, crusher);
    apply_ability(&mut engine, 0, coordinator, 0, vec![]).expect("{T}");
    assert!(engine.state.objects[&coordinator].tapped);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(battlefield_token_oids(&engine, 0, PILOT).len(), 2);

    let mut engine = new_engine(422_121, &["cloudspire_coordinator"]);
    let coordinator = relocate_to_battlefield(&mut engine, 0, "cloudspire_coordinator", false);
    apply_ability(&mut engine, 0, coordinator, 0, vec![]).expect("X can be 0");
    resolve_entire_stack_two_player(&mut engine);
    assert!(battlefield_token_oids(&engine, 0, PILOT).is_empty());
}

#[test]
fn issue_422_roadside_assistance_enchants_a_vehicle_and_stays_when_it_stops_being_a_creature() {
    let mut engine = new_engine(422_130, &["roadside_assistance", CRUSHER]);
    let crusher = move_ready_to_battlefield(&mut engine, 0, CRUSHER);
    let land = inject_permanent_on_battlefield(&mut engine, 0, "forest");
    relocate_to_hand(&mut engine, 0, "roadside_assistance");
    grant_pool(&mut engine, 0);
    let slot = hand_index_for_card(&engine, 0, "roadside_assistance");
    assert!(engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(land)))
        .is_err());
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(crusher)))
        .expect("enchant a noncreature Vehicle");
    resolve_entire_stack_two_player(&mut engine);
    let aura = battlefield_object_for_card(&engine, 0, "roadside_assistance");
    let pilot = only_pilot(&engine);
    assert!(pay(
        &mut engine,
        0,
        crusher,
        ActivatedKeyword::Crew,
        &[pilot]
    ));
    resolve_entire_stack_two_player(&mut engine);
    // Irontread Crusher is a 6/6.
    assert_eq!(pt(&engine, crusher), (Some(7), Some(7)));
    assert!(engine
        .characteristics(crusher)
        .unwrap()
        .has_keyword(Keyword::Lifelink));
    end_active_turn(&mut engine, 0);
    assert!(!is_creature(&engine, crusher));
    assert_eq!(engine.state.objects[&aura].zone, Zone::Battlefield);
    assert_eq!(
        engine.state.objects[&aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(crusher))
    );
}

#[test]
fn issue_422_back_on_track_returns_a_creature_or_vehicle_and_makes_a_pilot() {
    for (seed, card) in [(422_140, "grizzly_bears"), (422_141, CRUSHER)] {
        let mut engine = new_engine(seed, &["back_on_track"]);
        let target = inject_graveyard_card(&mut engine, 0, card);
        let bolt = inject_graveyard_card(&mut engine, 0, "lightning_bolt");
        let theirs = inject_graveyard_card(&mut engine, 1, card);
        relocate_to_hand(&mut engine, 0, "back_on_track");
        grant_pool(&mut engine, 0);
        let slot = hand_index_for_card(&engine, 0, "back_on_track");
        for illegal in [bolt, theirs] {
            assert!(engine
                .apply_scenario_command(0, &cast_spell(slot, target_object(illegal)))
                .is_err());
        }
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
            .expect("target a creature or Vehicle card");
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(engine.state.objects[&target].zone, Zone::Battlefield);
        assert!(!engine.state.objects[&target].tapped);
        only_pilot(&engine);
    }

    // CR 608.2b: the only target is gone, so nothing happens, including the token.
    let mut engine = new_engine(422_142, &["back_on_track"]);
    let target = inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    cast(
        &mut engine,
        |slot| cast_spell(slot, target_object(target)),
        "back_on_track",
    );
    engine.state.players[0].graveyard.retain(|id| *id != target);
    engine.state.players[0].exile.push(target);
    engine.state.objects.get_mut(&target).unwrap().zone = Zone::Exile;
    *engine
        .state
        .zone_change_generation
        .entry(target)
        .or_default() += 1;
    resolve_entire_stack_two_player(&mut engine);
    assert!(battlefield_token_oids(&engine, 0, PILOT).is_empty());
}

// ---------------------------------------------------------------------------
// The Pilot creatures' other abilities
// ---------------------------------------------------------------------------

#[test]
fn issue_422_deathless_pilot_returns_from_the_graveyard_to_hand() {
    let mut engine = new_engine(422_200, &["deathless_pilot"]);
    let pilot = inject_graveyard_card(&mut engine, 0, "deathless_pilot");
    let command = activate_from_graveyard(&engine, pilot);
    assert!(
        engine.apply_scenario_command(0, &command).is_err(),
        "{{3}}{{B}} must be paid"
    );
    grant_pool(&mut engine, 0);
    engine
        .apply_scenario_command(0, &command)
        .expect("return it");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&pilot].zone, Zone::Hand);

    let mut engine = new_engine(422_201, &["deathless_pilot"]);
    let pilot = relocate_to_battlefield(&mut engine, 0, "deathless_pilot", false);
    grant_pool(&mut engine, 0);
    let command = activate_from_graveyard(&engine, pilot);
    assert!(
        engine.apply_scenario_command(0, &command).is_err(),
        "it functions only from the graveyard"
    );
}

#[test]
fn issue_422_dynamite_diver_deals_one_damage_when_it_dies() {
    let mut engine = new_engine(422_210, &["dynamite_diver", "lightning_bolt"]);
    let diver = move_ready_to_battlefield(&mut engine, 0, "dynamite_diver");
    cast(
        &mut engine,
        |slot| cast_spell(slot, target_object(diver)),
        "lightning_bolt",
    );
    engine.apply_scenario_command(0, &pass()).unwrap();
    engine.apply_scenario_command(1, &pass()).unwrap();
    assert_eq!(engine.state.objects[&diver].zone, Zone::Graveyard);
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::ChooseTriggerTarget(
                    tricerules_proto::ruled::v1::ChooseTriggerTarget {
                        decline: false,
                        selected_modes: vec![],
                        targets: target_player(1),
                    },
                )),
            },
        )
        .expect("any target");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[1].life, 19);
}

#[test]
fn issue_422_cloudspire_captain_boosts_your_mounts_and_vehicles_once_they_are_creatures() {
    let mut engine = new_engine(422_220, &["cloudspire_captain", CRUSHER, GLIDER]);
    let captain = move_ready_to_battlefield(&mut engine, 0, "cloudspire_captain");
    let crusher = move_ready_to_battlefield(&mut engine, 0, CRUSHER);
    let glider = move_ready_to_battlefield(&mut engine, 0, GLIDER);
    let theirs = inject_permanent_on_battlefield(&mut engine, 1, GLIDER);
    let base = pt(&engine, theirs);
    assert_eq!(
        pt(&engine, glider),
        (base.0.map(|p| p + 1), base.1.map(|t| t + 1)),
        "only your Mounts"
    );
    assert_eq!(pt(&engine, captain), (Some(2), Some(3)));
    assert!(!is_creature(&engine, crusher));
    // The Captain's own 2 + 2 pays Crew 3.
    assert!(pay(
        &mut engine,
        0,
        crusher,
        ActivatedKeyword::Crew,
        &[captain]
    ));
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(pt(&engine, crusher), (Some(7), Some(7)));
}

#[test]
fn issue_422_interface_ace_untaps_once_each_turn_and_only_during_your_turn() {
    let crew = ActivatedKeyword::Crew;
    let mut engine = new_engine(422_230, &["interface_ace", CRUSHER, GLIDER]);
    let ace = move_ready_to_battlefield(&mut engine, 0, "interface_ace");
    let crusher = move_ready_to_battlefield(&mut engine, 0, CRUSHER);
    let glider = move_ready_to_battlefield(&mut engine, 0, GLIDER);
    // Toughness 4 pays Saddle 3; becoming tapped untaps it.
    assert!(pay(
        &mut engine,
        0,
        glider,
        ActivatedKeyword::Saddle,
        &[ace]
    ));
    answer_trigger_order_in_engine_order(&mut engine);
    resolve_entire_stack_two_player(&mut engine);
    assert!(saddled(&engine, glider));
    assert!(!engine.state.objects[&ace].tapped);
    // The second time this turn it stays tapped.
    assert!(pay(&mut engine, 0, crusher, crew, &[ace]));
    answer_trigger_order_in_engine_order(&mut engine);
    resolve_entire_stack_two_player(&mut engine);
    assert!(is_creature(&engine, crusher));
    assert!(engine.state.objects[&ace].tapped);

    // During an opponent's turn it never triggers.
    let mut engine = new_engine(422_231, &["interface_ace", CRUSHER]);
    let ace = move_ready_to_battlefield(&mut engine, 0, "interface_ace");
    let crusher = move_ready_to_battlefield(&mut engine, 0, CRUSHER);
    end_active_turn(&mut engine, 0);
    for _ in 0..8 {
        if engine.state.priority_player_id() == 0 {
            break;
        }
        engine
            .apply_scenario_command(1, &pass())
            .expect("P1 passes priority");
    }
    assert_eq!(engine.state.active_player_id(), 1);
    assert!(pay(&mut engine, 0, crusher, crew, &[ace]));
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.state.objects[&ace].tapped);
}

#[test]
fn issue_422_a_cycled_card_triggers_from_the_zone_the_discard_put_it_in() {
    let mut engine = new_engine(422_240, &["valors_flagship"]);
    inject_permanent_on_battlefield(&mut engine, 1, "leyline_of_the_void");
    let flagship = inject_card_into_hand(&mut engine, 0, "valors_flagship");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            c: 5,
            ..Default::default()
        },
    );
    let mut command = activate_from_hand(&engine, flagship, 1);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activation.x_value = 3;
    engine
        .apply_scenario_command(0, &command)
        .expect("cycle for X = 3");
    // Leyline of the Void exiles the discarded card instead, and it triggers from there.
    assert_eq!(engine.state.objects[&flagship].zone, Zone::Exile);
    let stack = &engine.state.stack;
    assert_eq!(stack.len(), 2);
    assert!(!stack[0].is_triggered && stack[1].is_triggered);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(battlefield_token_oids(&engine, 0, PILOT).len(), 3);
}

#[test]
fn issue_422_discarding_a_card_without_cycling_it_does_not_trigger() {
    let mut engine = new_engine(422_241, &[]);
    let rot = inject_card_into_hand(&mut engine, 0, "mind_rot");
    let flagship = inject_card_into_hand(&mut engine, 1, "valors_flagship");
    let other = inject_card_into_hand(&mut engine, 1, "forest");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
    );
    let index = engine.state.players[0]
        .hand
        .iter()
        .position(|object| *object == rot)
        .unwrap();
    engine
        .apply_scenario_command(0, &cast_spell(index, target_player(1)))
        .expect("cast Mind Rot");
    pass_both_players(&mut engine);
    engine
        .apply_scenario_command(1, &submit_resolution_choice(vec![flagship, other]))
        .expect("discard both");
    assert_eq!(engine.state.objects[&flagship].zone, Zone::Graveyard);
    assert!(engine.state.stack.is_empty());
    assert!(battlefield_token_oids(&engine, 1, PILOT).is_empty());
}
