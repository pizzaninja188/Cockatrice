//! Actual-card scenarios for the queue-v194 three-family batch.
//!
//! * `q194-01-protection-activated`: Apostle of Purifying Light, Stromgald Crusader,
//!   White Shield Crusader, Withered Wretch.
//! * `q194-02-self-modify-creatures`: Duergar Cave-Guard, Pavel Maliki, Rakshasa
//!   Deathdealer, Trestle Troll, Truefire Paladin.
//! * `q194-03-mana-ability-compositions`: Blood Celebrant, Crystal Vein, Fire Sprites,
//!   Goldhound, Skyshroud Elf.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules consequence,
//! never a value read back from the definition under test.
//!
//! CR 107.4e (hybrid costs), 107.4h ({S}), 115.1/601.2c (targets), 118.3 (costs),
//! 119.3/119.4 (life gain/loss and payment), 121.1 (draw), 302.6/602.5a (summoning sickness),
//! 400.7 (new object), 402.1 (hand), 400.3/404.1 (graveyard), 406.2/701.7b (exile),
//! 406.2 (graveyard-card targets), 509.1b (can't block/block restrictions), 602.1/602.2
//! (activated abilities), 603.6a (entry triggers), 605.1a/605.3b (mana abilities),
//! 608.2b (stale targets), 608.2c (printed order), 611.2a/611.2c/613.4c/514.2 (until-end-of-turn
//! modifiers), 701.8 (destroy), 701.19a-b (regeneration), 702.2 (deathtouch), 702.4 (double
//! strike), 702.7 (first strike), 702.9 (flying), 702.10 (haste), 702.15 (lifelink), 702.16
//! (protection), 702.17 (reach), 702.19 (trample), 702.20 (vigilance), 702.3 (defender),
//! 702.80 (wither), 702.111 (menace) and 704.5f/704.5g (state-based actions).
use super::helpers::{mana_gift, player_mana};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::ProtectionQuality;
use tricerules_cards::{registry, Color, CounterKind, Keyword};
use tricerules_core::{GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{RuledCommand, TargetRef, TargetRefKind};

fn pid(e: &GameEngine, player: usize) -> i32 {
    e.state.players[player].id
}

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("forest", &[]), deck_with("forest", &[])]),
    )
}

fn underfunded(mut m: ManaGift) -> ManaGift {
    if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else if m.g > 0 {
        m.g -= 1;
    } else if m.c > 0 {
        m.c -= 1;
    }
    m
}

fn graveyard_target(oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        kind: TargetRefKind::Graveyard as i32,
        object_id: oid,
        group_index: 0,
        ..Default::default()
    }]
}

fn cast_from_hand(
    e: &mut GameEngine,
    player: usize,
    card: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let oid = inject_card_into_hand(e, player, card);
    let p = pid(e, player);
    give_mana(e, p, payment);
    let slot = hand_index_for_card(e, player, card);
    e.apply_scenario_command(p, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("{card}: cast rejected: {error}"));
    assert_eq!(
        player_mana(e, player),
        (0, 0, 0, 0, 0, 0),
        "{card}: exact printed cast cost"
    );
    oid
}

fn cast_to_battlefield(e: &mut GameEngine, player: usize, card: &str, payment: ManaGift) -> u32 {
    let oid = cast_from_hand(e, player, card, payment, vec![]);
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Battlefield,
        "{card}: resolves onto the battlefield"
    );
    oid
}

fn play_land_card(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let oid = inject_card_into_hand(e, player, card);
    let p = pid(e, player);
    let slot = hand_index_for_card(e, player, card);
    e.apply_scenario_command(p, &play_land(slot))
        .unwrap_or_else(|error| panic!("{card}: land play rejected: {error}"));
    assert_eq!(e.state.objects[&oid].zone, Zone::Battlefield);
    oid
}

fn ready_creature(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let (power, toughness) = match card_id {
        "apostle_of_purifying_light" => (2, 1),
        "stromgald_crusader" => (2, 1),
        "white_shield_crusader" => (2, 1),
        "withered_wretch" => (2, 2),
        "duergar_cave-guard" => (1, 3),
        "pavel_maliki" => (5, 3),
        "rakshasa_deathdealer" => (2, 2),
        "trestle_troll" => (1, 4),
        "truefire_paladin" => (2, 2),
        "blood_celebrant" => (1, 1),
        "fire_sprites" => (1, 1),
        "goldhound" => (1, 1),
        "skyshroud_elf" => (1, 1),
        "grizzly_bears" => (2, 2),
        "scathe_zombies" => (2, 2),
        "savannah_lions" => (2, 1),
        "storm_crow" => (1, 2),
        _ => panic!("missing printed stats fixture for {card_id}"),
    };
    inject_creature_with_stats(e, player, card_id, power, toughness)
}

fn mana_command(e: &GameEngine, source: u32, ability_index: u32, option: u32) -> RuledCommand {
    let mut command = activate_ability_for(e, source, ability_index, vec![]);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!();
    };
    activation.mana_option_index = option;
    command
}

fn activate_mana(
    e: &mut GameEngine,
    player: usize,
    source: u32,
    ability_index: u32,
    option: u32,
) -> Result<(), tricerules_core::EngineError> {
    let p = pid(e, player);
    let command = mana_command(e, source, ability_index, option);
    e.apply_scenario_command(p, &command).map(|_| ())
}

fn advance_to_next_own_turn(e: &mut GameEngine) {
    let p0 = pid(e, 0);
    let p1 = pid(e, 1);
    end_active_turn(e, p0);
    advance_to_main1_from_game_start(e);
    assert_eq!(e.state.active_player_id(), p1, "opponent turn");
    end_active_turn(e, p1);
    advance_to_main1_from_game_start(e);
    assert_eq!(e.state.active_player_id(), p0, "own next turn");
}

fn declare_attacker(e: &mut GameEngine, active: usize, attacker: u32) {
    let ap = pid(e, active);
    let dp = pid(e, 1 - active);
    e.apply_scenario_command(ap, &primitive_yield())
        .expect("main1 to beginning of combat");
    e.apply_scenario_command(ap, &pass())
        .expect("active pass in beginning of combat");
    e.apply_scenario_command(dp, &pass())
        .expect("defender pass in beginning of combat");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(ap, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
}

fn reach_blockers(e: &mut GameEngine, active: usize, attacker: u32) {
    declare_attacker(e, active, attacker);
    let ap = pid(e, active);
    let dp = pid(e, 1 - active);
    e.apply_scenario_command(ap, &pass())
        .expect("active pass after attackers");
    e.apply_scenario_command(dp, &pass())
        .expect("defender pass to blockers");
    assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
}

fn move_graveyard_card_to_exile(e: &mut GameEngine, player: usize, object_id: u32) {
    e.state.players[player]
        .graveyard
        .retain(|id| *id != object_id);
    e.state.players[player].exile.push(object_id);
    e.state
        .objects
        .get_mut(&object_id)
        .expect("graveyard object")
        .zone = Zone::Exile;
    *e.state.zone_change_generation.entry(object_id).or_default() += 1;
}

// ============================================================================
// Family 01: protection + activated graveyard/keyword abilities
// ============================================================================

#[test]
fn q194_canary_protection_simplest_withered_wretch() {
    let mut e = engine(194_010_001);
    let p0 = pid(&e, 0);
    let wretch = cast_to_battlefield(&mut e, 0, "withered_wretch", mana_gift(0, 0, 2, 0, 0, 0));
    let characteristics = e.characteristics(wretch).expect("characteristics");
    assert!(characteristics.is_creature());
    assert_eq!(
        characteristics
            .types
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["Creature", "Zombie", "Cleric"]
    );
    assert_eq!(characteristics.colors, vec![Color::Black]);
    assert_eq!(
        (e.effective_power(wretch), e.effective_toughness(wretch)),
        (Some(2), Some(2))
    );
    assert!(characteristics.protections.is_empty());

    let victim = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    let bystander = inject_graveyard_card(&mut e, 0, "forest");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 1));
    e.apply_scenario_command(
        p0,
        &activate_ability_for(&e, wretch, 0, graveyard_target(victim)),
    )
    .expect("activate {1}: exile target card from a graveyard");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{1}} cost");
    assert_eq!(e.state.stack.len(), 1, "targeted ability uses the stack");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&victim].zone, Zone::Exile);
    assert!(e.state.players[1].exile.contains(&victim));
    assert_eq!(
        e.state.objects[&bystander].zone,
        Zone::Graveyard,
        "only the chosen graveyard card is exiled"
    );
    assert_eq!(e.state.objects[&wretch].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q194_canary_protection_hardest_apostle_of_purifying_light() {
    let mut e = engine(194_011_001);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let apostle = cast_to_battlefield(
        &mut e,
        0,
        "apostle_of_purifying_light",
        mana_gift(1, 0, 0, 0, 0, 1),
    );
    let characteristics = e.characteristics(apostle).expect("characteristics");
    assert_eq!(
        characteristics
            .types
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["Creature", "Human", "Cleric"]
    );
    assert_eq!(characteristics.colors, vec![Color::White]);
    assert_eq!(
        (e.effective_power(apostle), e.effective_toughness(apostle)),
        (Some(2), Some(1))
    );
    assert_eq!(
        characteristics.protections,
        vec![ProtectionQuality::Color(Color::Black)]
    );

    // Protection from black: a black instant cannot target it.
    inject_card_into_hand(&mut e, 1, "murder");
    give_mana(&mut e, p1, mana_gift(0, 0, 2, 0, 0, 1));
    let murder_slot = hand_index_for_card(&e, 1, "murder");
    let hand_before = e.state.players[1].hand.len();
    e.apply_scenario_command(p0, &pass())
        .expect("p0 passes priority");
    assert!(
        e.apply_scenario_command(p1, &cast_spell(murder_slot, target_object(apostle)))
            .is_err(),
        "protection from black rejects a black spell targeting the creature"
    );
    assert_eq!(e.state.objects[&apostle].zone, Zone::Battlefield);
    assert_eq!(e.state.players[1].hand.len(), hand_before);
    assert_eq!(player_mana(&e, 1), (0, 0, 2, 0, 0, 1));
    assert!(e.state.stack.is_empty());
    e.apply_scenario_command(p1, &pass())
        .expect("p1 returns priority");
    assert_eq!(e.state.priority_player_id(), p0);

    // {2}: exile target card from a graveyard.
    let victim = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(
        p0,
        &activate_ability_for(&e, apostle, 0, graveyard_target(victim)),
    )
    .expect("activate the printed {2} graveyard exile");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&victim].zone, Zone::Exile);
    assert_eq!(e.state.objects[&apostle].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q194_protection_cards_cast_with_exact_characteristics_and_protection_quality() {
    struct Case {
        id: &'static str,
        cast: ManaGift,
        types: &'static [&'static str],
        color: Color,
        power: u32,
        toughness: u32,
        protection: Option<Color>,
    }
    let cases = [
        Case {
            id: "apostle_of_purifying_light",
            cast: mana_gift(1, 0, 0, 0, 0, 1),
            types: &["Creature", "Human", "Cleric"],
            color: Color::White,
            power: 2,
            toughness: 1,
            protection: Some(Color::Black),
        },
        Case {
            id: "stromgald_crusader",
            cast: mana_gift(0, 0, 2, 0, 0, 0),
            types: &["Creature", "Zombie", "Knight"],
            color: Color::Black,
            power: 2,
            toughness: 1,
            protection: Some(Color::White),
        },
        Case {
            id: "white_shield_crusader",
            cast: mana_gift(2, 0, 0, 0, 0, 0),
            types: &["Creature", "Human", "Knight"],
            color: Color::White,
            power: 2,
            toughness: 1,
            protection: Some(Color::Black),
        },
        Case {
            id: "withered_wretch",
            cast: mana_gift(0, 0, 2, 0, 0, 0),
            types: &["Creature", "Zombie", "Cleric"],
            color: Color::Black,
            power: 2,
            toughness: 2,
            protection: None,
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(194_012_000 + index as u64);
        let id = cast_to_battlefield(&mut e, 0, case.id, case.cast);
        let characteristics = e.characteristics(id).expect("characteristics");
        assert!(characteristics.is_creature());
        assert_eq!(
            characteristics
                .types
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            case.types,
            "{}: printed types",
            case.id
        );
        assert_eq!(characteristics.colors, vec![case.color], "{}", case.id);
        assert_eq!(
            (e.effective_power(id), e.effective_toughness(id)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            characteristics.protections,
            case.protection
                .map(|color| vec![ProtectionQuality::Color(color)])
                .unwrap_or_default(),
            "{}: printed protection quality",
            case.id
        );
        assert!(
            characteristics.keywords.is_empty(),
            "{}: no printed keyword ability",
            case.id
        );
    }
}

#[test]
fn q194_protection_cards_protect_from_black_and_white_sources() {
    // Black removal cannot target either black-protected creature.
    for (index, card) in ["apostle_of_purifying_light", "white_shield_crusader"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(194_013_000 + index as u64);
        let p0 = pid(&e, 0);
        let p1 = pid(&e, 1);
        let protected = ready_creature(&mut e, 0, card);
        inject_card_into_hand(&mut e, 1, "murder");
        give_mana(&mut e, p1, mana_gift(0, 0, 2, 0, 0, 1));
        let slot = hand_index_for_card(&e, 1, "murder");
        e.apply_scenario_command(p0, &pass()).expect("p0 passes");
        assert!(
            e.apply_scenario_command(p1, &cast_spell(slot, target_object(protected)))
                .is_err(),
            "{card}: black spell cannot target protection from black"
        );
        assert_eq!(e.state.objects[&protected].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
    }

    // White removal cannot target protection from white.
    let mut e = engine(194_013_020);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let crusader = ready_creature(&mut e, 0, "stromgald_crusader");
    inject_card_into_hand(&mut e, 1, "swords_to_plowshares");
    give_mana(&mut e, p1, mana_gift(1, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 1, "swords_to_plowshares");
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    assert!(
        e.apply_scenario_command(p1, &cast_spell(slot, target_object(crusader)))
            .is_err(),
        "stromgald_crusader: white spell cannot target protection from white"
    );
    assert_eq!(e.state.objects[&crusader].zone, Zone::Battlefield);

    // Black creatures cannot block the black-protected creature.
    for (index, card) in ["apostle_of_purifying_light", "white_shield_crusader"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(194_013_030 + index as u64);
        let p1 = pid(&e, 1);
        let attacker = ready_creature(&mut e, 0, card);
        let illegal_blocker = ready_creature(&mut e, 1, "scathe_zombies");
        let _legal_blocker = ready_creature(&mut e, 1, "grizzly_bears");
        reach_blockers(&mut e, 0, attacker);
        assert!(
            e.apply_scenario_command(
                p1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: attacker,
                    blocker_id: illegal_blocker,
                }]),
            )
            .is_err(),
            "{card}: black creature cannot block protection from black"
        );
        assert_eq!(e.state.objects[&attacker].zone, Zone::Battlefield);
    }

    // White creature cannot block protection from white.
    let mut e = engine(194_013_040);
    let p1 = pid(&e, 1);
    let attacker = ready_creature(&mut e, 0, "stromgald_crusader");
    let illegal_blocker = ready_creature(&mut e, 1, "savannah_lions");
    let _legal_blocker = ready_creature(&mut e, 1, "grizzly_bears");
    reach_blockers(&mut e, 0, attacker);
    assert!(
        e.apply_scenario_command(
            p1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: illegal_blocker,
            }]),
        )
        .is_err(),
        "stromgald_crusader: white creature cannot block protection from white"
    );
    assert_eq!(e.state.objects[&attacker].zone, Zone::Battlefield);

    // Damage from the protected color is prevented when a blocked attacker would deal it.
    for (index, (protector, attacker_card, attacker_color)) in [
        ("apostle_of_purifying_light", "scathe_zombies", Color::Black),
        ("white_shield_crusader", "scathe_zombies", Color::Black),
        ("stromgald_crusader", "savannah_lions", Color::White),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(194_013_050 + index as u64);
        let p0 = pid(&e, 0);
        let p1 = pid(&e, 1);
        let blocker = ready_creature(&mut e, 0, protector);
        let attacker = ready_creature(&mut e, 1, attacker_card);
        end_active_turn(&mut e, p0);
        advance_to_main1_from_game_start(&mut e);
        assert_eq!(e.state.active_player_id(), p1);
        reach_blockers(&mut e, 1, attacker);
        e.apply_scenario_command(
            p0,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .expect("the protected creature can block the colored attacker");
        pass_both_players(&mut e);
        assert_eq!(
            e.state.objects[&blocker].damage, 0,
            "{protector}: damage from {attacker_color:?} source is prevented"
        );
        assert_eq!(
            e.state.objects[&blocker].zone,
            Zone::Battlefield,
            "{protector}: survives combat"
        );
        assert_eq!(
            e.state.objects[&attacker].zone,
            Zone::Graveyard,
            "{protector}: still deals its 2 combat damage to the blocker's attacker"
        );
    }
}

#[test]
fn q194_protection_cards_exile_graveyard_cards_with_exact_costs_scope_and_stale_targets() {
    struct Case {
        id: &'static str,
        cost: ManaGift,
    }
    let cases = [
        Case {
            id: "apostle_of_purifying_light",
            cost: mana_gift(0, 0, 0, 0, 0, 2),
        },
        Case {
            id: "withered_wretch",
            cost: mana_gift(0, 0, 0, 0, 0, 1),
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let base = 194_014_000 + index as u64 * 20;
        // Opponent's graveyard card is a legal target; only the target moves.
        let mut e = engine(base);
        let p0 = pid(&e, 0);
        let source = ready_creature(&mut e, 0, case.id);
        let victim = inject_graveyard_card(&mut e, 1, "grizzly_bears");
        let own_bystander = inject_graveyard_card(&mut e, 0, "forest");
        give_mana(&mut e, p0, case.cost);
        e.apply_scenario_command(
            p0,
            &activate_ability_for(&e, source, 0, graveyard_target(victim)),
        )
        .expect("activate graveyard exile with exact cost");
        assert_eq!(
            player_mana(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: exact cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&victim].zone, Zone::Exile);
        assert_eq!(e.state.objects[&own_bystander].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);

        // The controller's own graveyard is equally legal.
        let mut e = engine(base + 1);
        let p0 = pid(&e, 0);
        let source = ready_creature(&mut e, 0, case.id);
        let victim = inject_graveyard_card(&mut e, 0, "grizzly_bears");
        give_mana(&mut e, p0, case.cost);
        e.apply_scenario_command(
            p0,
            &activate_ability_for(&e, source, 0, graveyard_target(victim)),
        )
        .expect("own graveyard card is a legal target");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&victim].zone, Zone::Exile);

        // Underfunded, missing-target, and permanent-target activations fail atomically.
        for (offset, label) in [
            "underfunded",
            "missing target",
            "battlefield permanent target",
        ]
        .into_iter()
        .enumerate()
        {
            let mut e = engine(base + 2 + offset as u64);
            let p0 = pid(&e, 0);
            let source = ready_creature(&mut e, 0, case.id);
            let victim = inject_graveyard_card(&mut e, 1, "grizzly_bears");
            let payment = if label == "underfunded" {
                mana_gift(0, 0, 0, 0, 0, 0)
            } else {
                case.cost
            };
            let targets = match label {
                "underfunded" => graveyard_target(victim),
                "missing target" => vec![],
                _ => target_object(source),
            };
            give_mana(&mut e, p0, payment);
            let before = player_mana(&e, 0);
            assert!(
                e.apply_scenario_command(p0, &activate_ability_for(&e, source, 0, targets),)
                    .is_err(),
                "{}: {label} activation rejected",
                case.id
            );
            assert_eq!(
                player_mana(&e, 0),
                before,
                "{}: {label} preserves mana",
                case.id
            );
            assert_eq!(e.state.objects[&victim].zone, Zone::Graveyard);
            assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
            assert!(e.state.stack.is_empty());
        }

        // Foreign player cannot activate the owner's creature ability.
        let mut e = engine(base + 5);
        let p0 = pid(&e, 0);
        let p1 = pid(&e, 1);
        let source = ready_creature(&mut e, 0, case.id);
        let victim = inject_graveyard_card(&mut e, 1, "grizzly_bears");
        give_mana(&mut e, p1, case.cost);
        let before_pool = player_mana(&e, 1);
        e.apply_scenario_command(p0, &pass()).expect("p0 passes");
        assert!(
            e.apply_scenario_command(
                p1,
                &activate_ability_for(&e, source, 0, graveyard_target(victim)),
            )
            .is_err(),
            "{}: foreign player cannot activate",
            case.id
        );
        assert_eq!(
            player_mana(&e, 1),
            before_pool,
            "{}: foreign mana preserved",
            case.id
        );
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&victim].zone, Zone::Graveyard);
        assert!(e.state.stack.is_empty());

        // Stale target: the target left the graveyard before resolution.
        let mut e = engine(base + 6);
        let p0 = pid(&e, 0);
        let source = ready_creature(&mut e, 0, case.id);
        let victim = inject_graveyard_card(&mut e, 1, "grizzly_bears");
        let bystander = inject_graveyard_card(&mut e, 1, "forest");
        give_mana(&mut e, p0, case.cost);
        e.apply_scenario_command(
            p0,
            &activate_ability_for(&e, source, 0, graveyard_target(victim)),
        )
        .expect("activate before target leaves");
        move_graveyard_card_to_exile(&mut e, 1, victim);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&victim].zone, Zone::Exile);
        assert_eq!(e.state.objects[&bystander].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q194_protection_cards_grant_flying_pump_expire_and_reject_underfunded_foreign() {
    struct Case {
        id: &'static str,
        cast: ManaGift,
        protection: Color,
        fly_cost: ManaGift,
        pump_cost: ManaGift,
        underfunded_fly: ManaGift,
        underfunded_pump: ManaGift,
    }
    let cases = [
        Case {
            id: "stromgald_crusader",
            cast: mana_gift(0, 0, 2, 0, 0, 0),
            protection: Color::White,
            fly_cost: mana_gift(0, 0, 1, 0, 0, 0),
            pump_cost: mana_gift(0, 0, 2, 0, 0, 0),
            underfunded_fly: mana_gift(0, 0, 0, 0, 0, 0),
            underfunded_pump: mana_gift(0, 0, 1, 0, 0, 0),
        },
        Case {
            id: "white_shield_crusader",
            cast: mana_gift(2, 0, 0, 0, 0, 0),
            protection: Color::Black,
            fly_cost: mana_gift(1, 0, 0, 0, 0, 0),
            pump_cost: mana_gift(2, 0, 0, 0, 0, 0),
            underfunded_fly: mana_gift(0, 0, 0, 0, 0, 0),
            underfunded_pump: mana_gift(1, 0, 0, 0, 0, 0),
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let base = 194_015_000 + index as u64 * 20;
        // {ability 0}: gains flying until end of turn.
        let mut e = engine(base);
        let p0 = pid(&e, 0);
        let source = cast_to_battlefield(&mut e, 0, case.id, case.cast);
        assert_eq!(
            e.characteristics(source).unwrap().protections,
            vec![ProtectionQuality::Color(case.protection)]
        );
        give_mana(&mut e, p0, case.fly_cost);
        e.apply_scenario_command(p0, &activate_ability_for(&e, source, 0, vec![]))
            .expect("activate flying grant");
        assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0), "{}", case.id);
        assert_eq!(e.state.stack.len(), 1);
        resolve_entire_stack_two_player(&mut e);
        assert!(e.effective_has_keyword(source, Keyword::Flying));
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(2), Some(1)),
            "{}: flying grant does not pump",
            case.id
        );
        end_active_turn(&mut e, p0);
        assert!(
            !e.effective_has_keyword(source, Keyword::Flying),
            "{}: flying expires at cleanup",
            case.id
        );

        // {ability 1}: gets +1/+0 until end of turn.
        let mut e = engine(base + 1);
        let p0 = pid(&e, 0);
        let source = cast_to_battlefield(&mut e, 0, case.id, case.cast);
        give_mana(&mut e, p0, case.pump_cost);
        e.apply_scenario_command(p0, &activate_ability_for(&e, source, 1, vec![]))
            .expect("activate printed pump");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(3), Some(1)),
            "{}: printed +1/+0",
            case.id
        );
        end_active_turn(&mut e, p0);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(2), Some(1)),
            "{}: pump expires at cleanup",
            case.id
        );

        // Underfunded activations preserve mana, zone and stack.
        for (offset, (ability, payment)) in
            [(0u32, case.underfunded_fly), (1u32, case.underfunded_pump)]
                .into_iter()
                .enumerate()
        {
            let mut e = engine(base + 2 + offset as u64);
            let p0 = pid(&e, 0);
            let source = ready_creature(&mut e, 0, case.id);
            give_mana(&mut e, p0, payment);
            let before = player_mana(&e, 0);
            assert!(
                e.apply_scenario_command(p0, &activate_ability_for(&e, source, ability, vec![]),)
                    .is_err(),
                "{}: underfunded ability {ability} rejected",
                case.id
            );
            assert_eq!(player_mana(&e, 0), before, "{}", case.id);
            assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
            assert!(e.state.stack.is_empty());
            assert!(!e.effective_has_keyword(source, Keyword::Flying));
            assert_eq!(
                (e.effective_power(source), e.effective_toughness(source)),
                (Some(2), Some(1))
            );
        }

        // Foreign player cannot activate either ability.
        for (offset, (ability, payment)) in [(0u32, case.fly_cost), (1u32, case.pump_cost)]
            .into_iter()
            .enumerate()
        {
            let mut e = engine(base + 4 + offset as u64);
            let p0 = pid(&e, 0);
            let p1 = pid(&e, 1);
            let source = ready_creature(&mut e, 0, case.id);
            give_mana(&mut e, p1, payment);
            e.apply_scenario_command(p0, &pass()).expect("p0 passes");
            assert!(
                e.apply_scenario_command(p1, &activate_ability_for(&e, source, ability, vec![]),)
                    .is_err(),
                "{}: foreign player cannot activate ability {ability}",
                case.id
            );
            assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
            assert!(e.state.stack.is_empty());
        }
    }
}

// ============================================================================
// Family 02: keyword self-modify creatures
// ============================================================================

#[test]
fn q194_canary_self_modify_simplest_pavel_maliki() {
    let mut e = engine(194_020_001);
    let p0 = pid(&e, 0);
    let pavel = cast_to_battlefield(&mut e, 0, "pavel_maliki", mana_gift(0, 0, 1, 1, 0, 4));
    let characteristics = e.characteristics(pavel).expect("characteristics");
    assert_eq!(characteristics.supertypes, vec!["Legendary"]);
    assert_eq!(
        characteristics
            .types
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["Creature", "Human"]
    );
    assert_eq!(characteristics.colors, vec![Color::Black, Color::Red]);
    assert_eq!(
        (e.effective_power(pavel), e.effective_toughness(pavel)),
        (Some(5), Some(3))
    );
    assert!(characteristics.keywords.is_empty());

    give_mana(&mut e, p0, mana_gift(0, 0, 1, 1, 0, 0));
    e.apply_scenario_command(p0, &activate_ability_for(&e, pavel, 0, vec![]))
        .expect("activate {B}{R} pump");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(pavel), e.effective_toughness(pavel)),
        (Some(6), Some(3)),
        "printed +1/+0"
    );
    end_active_turn(&mut e, p0);
    assert_eq!(
        (e.effective_power(pavel), e.effective_toughness(pavel)),
        (Some(5), Some(3)),
        "pump expires at cleanup"
    );
}

#[test]
fn q194_canary_self_modify_hardest_rakhasa_deathdealer() {
    let mut e = engine(194_021_001);
    let p0 = pid(&e, 0);
    let rakshasa = cast_to_battlefield(
        &mut e,
        0,
        "rakshasa_deathdealer",
        mana_gift(0, 0, 1, 0, 1, 0),
    );
    let characteristics = e.characteristics(rakshasa).expect("characteristics");
    assert_eq!(
        characteristics
            .types
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["Creature", "Demon"]
    );
    assert_eq!(characteristics.colors, vec![Color::Black, Color::Green]);
    assert_eq!(
        (e.effective_power(rakshasa), e.effective_toughness(rakshasa)),
        (Some(2), Some(2))
    );

    give_mana(&mut e, p0, mana_gift(0, 0, 1, 0, 1, 0));
    e.apply_scenario_command(p0, &activate_ability_for(&e, rakshasa, 0, vec![]))
        .expect("activate {B}{G} +2/+2");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{B}}{{G}} pump cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(rakshasa), e.effective_toughness(rakshasa)),
        (Some(4), Some(4))
    );

    give_mana(&mut e, p0, mana_gift(0, 0, 1, 0, 1, 0));
    e.apply_scenario_command(p0, &activate_ability_for(&e, rakshasa, 1, vec![]))
        .expect("activate {B}{G} regenerate");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{B}}{{G}} regeneration cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&rakshasa].regeneration_shields, 1);
    assert!(!e.state.objects[&rakshasa].tapped);

    e.state.objects.get_mut(&rakshasa).unwrap().damage = 4;
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&rakshasa].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&rakshasa].regeneration_shields, 0);
    assert_eq!(e.state.objects[&rakshasa].damage, 0);
    assert!(e.state.objects[&rakshasa].tapped);

    // Without a shield, lethal damage destroys it.
    e.state.objects.get_mut(&rakshasa).unwrap().damage = 4;
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&rakshasa].zone, Zone::Graveyard);
}

#[test]
fn q194_self_modify_cards_cast_with_exact_characteristics_and_keywords() {
    struct Case {
        id: &'static str,
        cast: ManaGift,
        types: &'static [&'static str],
        supertypes: &'static [&'static str],
        colors: &'static [Color],
        power: u32,
        toughness: u32,
        keywords: &'static [Keyword],
    }
    let cases = [
        Case {
            id: "duergar_cave-guard",
            cast: mana_gift(0, 0, 0, 1, 0, 3),
            types: &["Creature", "Dwarf", "Warrior"],
            supertypes: &[],
            colors: &[Color::Red],
            power: 1,
            toughness: 3,
            keywords: &[Keyword::Wither],
        },
        Case {
            id: "pavel_maliki",
            cast: mana_gift(0, 0, 1, 1, 0, 4),
            types: &["Creature", "Human"],
            supertypes: &["Legendary"],
            colors: &[Color::Black, Color::Red],
            power: 5,
            toughness: 3,
            keywords: &[],
        },
        Case {
            id: "rakshasa_deathdealer",
            cast: mana_gift(0, 0, 1, 0, 1, 0),
            types: &["Creature", "Demon"],
            supertypes: &[],
            colors: &[Color::Black, Color::Green],
            power: 2,
            toughness: 2,
            keywords: &[],
        },
        Case {
            id: "trestle_troll",
            cast: mana_gift(0, 0, 1, 0, 1, 1),
            types: &["Creature", "Troll"],
            supertypes: &[],
            colors: &[Color::Black, Color::Green],
            power: 1,
            toughness: 4,
            keywords: &[Keyword::Defender, Keyword::Reach],
        },
        Case {
            id: "truefire_paladin",
            cast: mana_gift(1, 0, 0, 1, 0, 0),
            types: &["Creature", "Human", "Knight"],
            supertypes: &[],
            colors: &[Color::Red, Color::White],
            power: 2,
            toughness: 2,
            keywords: &[Keyword::Vigilance],
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(194_022_000 + index as u64);
        let id = cast_to_battlefield(&mut e, 0, case.id, case.cast);
        let characteristics = e.characteristics(id).expect("characteristics");
        assert_eq!(
            characteristics
                .types
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            case.types,
            "{}: types",
            case.id
        );
        assert_eq!(characteristics.supertypes, case.supertypes, "{}", case.id);
        assert_eq!(characteristics.colors, case.colors, "{}", case.id);
        assert_eq!(
            (e.effective_power(id), e.effective_toughness(id)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(characteristics.keywords, case.keywords, "{}", case.id);
        for keyword in case.keywords {
            assert!(e.effective_has_keyword(id, *keyword), "{}", case.id);
        }
        assert!(e.characteristics(id).unwrap().protections.is_empty());
    }
}

#[test]
fn q194_self_modify_cards_pump_and_hybrid_activation_costs_and_expiry() {
    // Duergar Cave-Guard: both halves of {R/W} pay for +1/+0.
    for (index, payment) in [mana_gift(0, 0, 0, 1, 0, 0), mana_gift(1, 0, 0, 0, 0, 0)]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(194_023_000 + index as u64);
        let p0 = pid(&e, 0);
        let source = ready_creature(&mut e, 0, "duergar_cave-guard");
        give_mana(&mut e, p0, payment);
        e.apply_scenario_command(p0, &activate_ability_for(&e, source, 0, vec![]))
            .expect("activate either hybrid half");
        assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(2), Some(3))
        );
        end_active_turn(&mut e, p0);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(1), Some(3))
        );
    }

    // Pavel Maliki: {B}{R} +1/+0.
    let mut e = engine(194_023_010);
    let p0 = pid(&e, 0);
    let pavel = ready_creature(&mut e, 0, "pavel_maliki");
    give_mana(&mut e, p0, mana_gift(0, 0, 1, 1, 0, 0));
    e.apply_scenario_command(p0, &activate_ability_for(&e, pavel, 0, vec![]))
        .expect("activate Pavel Maliki");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{B}}{{R}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(pavel), e.effective_toughness(pavel)),
        (Some(6), Some(3))
    );
    end_active_turn(&mut e, p0);
    assert_eq!(
        (e.effective_power(pavel), e.effective_toughness(pavel)),
        (Some(5), Some(3))
    );

    // Rakshasa Deathdealer: {B}{G} +2/+2 is ability 0; ability 1 is regeneration.
    let mut e = engine(194_023_020);
    let p0 = pid(&e, 0);
    let rakshasa = ready_creature(&mut e, 0, "rakshasa_deathdealer");
    give_mana(&mut e, p0, mana_gift(0, 0, 1, 0, 1, 0));
    e.apply_scenario_command(p0, &activate_ability_for(&e, rakshasa, 0, vec![]))
        .expect("activate +2/+2");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{B}}{{G}} pump cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(rakshasa), e.effective_toughness(rakshasa)),
        (Some(4), Some(4))
    );
    assert_eq!(e.state.objects[&rakshasa].regeneration_shields, 0);
    end_active_turn(&mut e, p0);
    assert_eq!(
        (e.effective_power(rakshasa), e.effective_toughness(rakshasa)),
        (Some(2), Some(2)),
        "Rakshasa +2/+2 expires at cleanup"
    );

    // Truefire Paladin: {R}{W} +2/+0 and {R}{W} first strike, both until end of turn.
    let mut e = engine(194_023_030);
    let p0 = pid(&e, 0);
    let paladin = ready_creature(&mut e, 0, "truefire_paladin");
    give_mana(&mut e, p0, mana_gift(1, 0, 0, 1, 0, 0));
    e.apply_scenario_command(p0, &activate_ability_for(&e, paladin, 0, vec![]))
        .expect("activate +2/+0");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{R}}{{W}} pump cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(paladin), e.effective_toughness(paladin)),
        (Some(4), Some(2))
    );
    give_mana(&mut e, p0, mana_gift(1, 0, 0, 1, 0, 0));
    e.apply_scenario_command(p0, &activate_ability_for(&e, paladin, 1, vec![]))
        .expect("activate first strike grant");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{R}}{{W}} grant cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(paladin, Keyword::FirstStrike));
    end_active_turn(&mut e, p0);
    assert_eq!(
        (e.effective_power(paladin), e.effective_toughness(paladin)),
        (Some(2), Some(2))
    );
    assert!(!e.effective_has_keyword(paladin, Keyword::FirstStrike));
}

#[test]
fn q194_self_modify_cards_regenerate_wither_vigilance_and_combat_roles() {
    // Rakshasa Deathdealer's {B}{G} regeneration shield (ability 1).
    let mut e = engine(194_024_000);
    let p0 = pid(&e, 0);
    let rakshasa = ready_creature(&mut e, 0, "rakshasa_deathdealer");
    give_mana(&mut e, p0, mana_gift(0, 0, 1, 0, 1, 0));
    e.apply_scenario_command(p0, &activate_ability_for(&e, rakshasa, 1, vec![]))
        .expect("activate regeneration");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{B}}{{G}} regeneration cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&rakshasa].regeneration_shields, 1);
    e.state.objects.get_mut(&rakshasa).unwrap().damage = 2;
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&rakshasa].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&rakshasa].regeneration_shields, 0);
    assert!(e.state.objects[&rakshasa].tapped);
    assert_eq!(e.state.objects[&rakshasa].damage, 0);

    // Trestle Troll regeneration at {1}{B}{G}.
    let mut e = engine(194_024_010);
    let p0 = pid(&e, 0);
    let troll = ready_creature(&mut e, 0, "trestle_troll");
    give_mana(&mut e, p0, mana_gift(0, 0, 1, 0, 1, 1));
    e.apply_scenario_command(p0, &activate_ability_for(&e, troll, 0, vec![]))
        .expect("activate regen on Trestle Troll");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{1}}{{B}}{{G}} regeneration cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&troll].regeneration_shields, 1);
    e.state.objects.get_mut(&troll).unwrap().damage = 4;
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&troll].zone, Zone::Battlefield);
    assert!(e.state.objects[&troll].tapped);
    assert_eq!(e.state.objects[&troll].damage, 0);
    assert_eq!(e.state.objects[&troll].regeneration_shields, 0);

    // Duergar Cave-Guard's Wither deals -1/-1 counters in combat instead of marked damage.
    let mut e = engine(194_024_020);
    let duergar = ready_creature(&mut e, 0, "duergar_cave-guard");
    let bear = ready_creature(&mut e, 1, "grizzly_bears");
    reach_blockers(&mut e, 0, duergar);
    e.apply_scenario_command(
        pid(&e, 1),
        &declare_blockers(vec![BlockPair {
            attacker_id: duergar,
            blocker_id: bear,
        }]),
    )
    .expect("bear blocks Duergar Cave-Guard");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&bear].counter_count(CounterKind::MinusOneMinusOne),
        1,
        "wither places one -1/-1 counter"
    );
    assert_eq!(e.state.objects[&bear].damage, 0, "wither marks no damage");
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(1), Some(1)),
        "the -1/-1 counter reduces the blocker"
    );

    // Trestle Troll has Defender: it cannot be declared as an attacker.
    let mut e = engine(194_024_030);
    let troll = ready_creature(&mut e, 0, "trestle_troll");
    let _other_attacker = ready_creature(&mut e, 0, "grizzly_bears");
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    e.apply_scenario_command(p0, &primitive_yield())
        .expect("main1 to beginning of combat");
    e.apply_scenario_command(p0, &pass()).expect("p0 pass");
    e.apply_scenario_command(p1, &pass()).expect("p1 pass");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    assert!(
        e.apply_scenario_command(p0, &declare_attackers(vec![troll]))
            .is_err(),
        "Defender cannot attack"
    );
    assert_eq!(e.state.objects[&troll].zone, Zone::Battlefield);

    // Trestle Troll has Reach: it may block a flying attacker.
    let mut e = engine(194_024_040);
    let flyer = ready_creature(&mut e, 0, "storm_crow");
    let troll = ready_creature(&mut e, 1, "trestle_troll");
    reach_blockers(&mut e, 0, flyer);
    e.apply_scenario_command(
        pid(&e, 1),
        &declare_blockers(vec![BlockPair {
            attacker_id: flyer,
            blocker_id: troll,
        }]),
    )
    .expect("Reach allows Trestle Troll to block a flyer");
    assert!(e.state.combat.as_ref().expect("combat").blockers_declared);

    // Truefire Paladin has Vigilance: attacking does not tap it.
    let mut e = engine(194_024_050);
    let paladin = ready_creature(&mut e, 0, "truefire_paladin");
    declare_attacker(&mut e, 0, paladin);
    assert!(
        !e.state.objects[&paladin].tapped,
        "Vigilance keeps the attacking Truefire Paladin untapped"
    );
}

#[test]
fn q194_self_modify_cards_reject_underfunded_foreign_and_stale_source() {
    let cases: [(&str, u32, ManaGift, ManaGift); 8] = [
        (
            "duergar_cave-guard",
            0,
            mana_gift(0, 0, 0, 0, 0, 1),
            mana_gift(0, 0, 0, 1, 0, 0),
        ),
        (
            "pavel_maliki",
            0,
            mana_gift(0, 0, 1, 0, 0, 0),
            mana_gift(0, 0, 1, 1, 0, 0),
        ),
        (
            "rakshasa_deathdealer",
            0,
            mana_gift(0, 0, 1, 0, 0, 0),
            mana_gift(0, 0, 1, 0, 1, 0),
        ),
        (
            "rakshasa_deathdealer",
            1,
            mana_gift(0, 0, 1, 0, 0, 0),
            mana_gift(0, 0, 1, 0, 1, 0),
        ),
        (
            "trestle_troll",
            0,
            mana_gift(0, 0, 1, 0, 1, 0),
            mana_gift(0, 0, 1, 0, 1, 1),
        ),
        (
            "truefire_paladin",
            0,
            mana_gift(0, 0, 0, 1, 0, 0),
            mana_gift(1, 0, 0, 1, 0, 0),
        ),
        (
            "truefire_paladin",
            1,
            mana_gift(0, 0, 0, 1, 0, 0),
            mana_gift(1, 0, 0, 1, 0, 0),
        ),
        (
            "trestle_troll",
            0,
            mana_gift(0, 0, 0, 0, 0, 1),
            mana_gift(0, 0, 1, 0, 1, 1),
        ),
    ];
    for (index, (card, ability, underfunded_payment, exact)) in cases.into_iter().enumerate() {
        let mut e = engine(194_025_000 + index as u64 * 3);
        let p0 = pid(&e, 0);
        let source = ready_creature(&mut e, 0, card);
        give_mana(&mut e, p0, underfunded_payment);
        let before = player_mana(&e, 0);
        assert!(
            e.apply_scenario_command(p0, &activate_ability_for(&e, source, ability, vec![]),)
                .is_err(),
            "{card} ability {ability}: underfunded activation rejected"
        );
        assert_eq!(player_mana(&e, 0), before, "{card}: mana preserved");
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert_eq!(e.state.stack.len(), 0);
        assert_eq!(e.state.objects[&source].regeneration_shields, 0);

        // Foreign player activation rejection.
        let mut e = engine(194_025_001 + index as u64 * 3);
        let p0 = pid(&e, 0);
        let p1 = pid(&e, 1);
        let source = ready_creature(&mut e, 0, card);
        give_mana(&mut e, p1, exact);
        let before_pool = player_mana(&e, 1);
        let before_power = e.effective_power(source);
        let before_toughness = e.effective_toughness(source);
        let before_first_strike = e.effective_has_keyword(source, Keyword::FirstStrike);
        let before_flying = e.effective_has_keyword(source, Keyword::Flying);
        e.apply_scenario_command(p0, &pass()).expect("p0 passes");
        assert!(
            e.apply_scenario_command(p1, &activate_ability_for(&e, source, ability, vec![]),)
                .is_err(),
            "{card} ability {ability}: foreign activation rejected"
        );
        assert_eq!(
            player_mana(&e, 1),
            before_pool,
            "{card}: foreign mana preserved"
        );
        assert_eq!(e.effective_power(source), before_power, "{card}");
        assert_eq!(e.effective_toughness(source), before_toughness, "{card}");
        assert_eq!(
            e.effective_has_keyword(source, Keyword::FirstStrike),
            before_first_strike,
            "{card}: no stale first strike"
        );
        assert_eq!(
            e.effective_has_keyword(source, Keyword::Flying),
            before_flying,
            "{card}: no stale flying"
        );
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert!(!e.state.objects[&source].tapped);
        assert_eq!(e.state.objects[&source].regeneration_shields, 0);
        assert!(e.state.stack.is_empty());
    }

    // Every self-modify activation whose source leaves before resolution has no stale effect.
    let stale_cases: [(&str, u32, ManaGift); 7] = [
        ("duergar_cave-guard", 0, mana_gift(0, 0, 0, 1, 0, 0)),
        ("pavel_maliki", 0, mana_gift(0, 0, 1, 1, 0, 0)),
        ("rakshasa_deathdealer", 0, mana_gift(0, 0, 1, 0, 1, 0)),
        ("rakshasa_deathdealer", 1, mana_gift(0, 0, 1, 0, 1, 0)),
        ("trestle_troll", 0, mana_gift(0, 0, 1, 0, 1, 1)),
        ("truefire_paladin", 0, mana_gift(1, 0, 0, 1, 0, 0)),
        ("truefire_paladin", 1, mana_gift(1, 0, 0, 1, 0, 0)),
    ];
    for (index, (card, ability, cost)) in stale_cases.into_iter().enumerate() {
        let mut e = engine(194_025_090 + index as u64);
        let p0 = pid(&e, 0);
        let source = ready_creature(&mut e, 0, card);
        give_mana(&mut e, p0, cost);
        let effects_before = e.state.continuous_effects.len();
        e.apply_scenario_command(p0, &activate_ability_for(&e, source, ability, vec![]))
            .unwrap_or_else(|error| panic!("{card} ability {ability}: {error}"));
        assert_eq!(
            player_mana(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{card}: exact cost paid"
        );
        assert_eq!(e.state.stack.len(), 1, "{card}: uses the stack");
        move_permanent_to_graveyard(&mut e, 0, source);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Graveyard,
            "{card} ability {ability}: departed source stays gone"
        );
        assert_eq!(
            e.state.objects[&source].regeneration_shields, 0,
            "{card} ability {ability}: no stale shield"
        );
        assert_eq!(
            e.state.continuous_effects.len(),
            effects_before,
            "{card} ability {ability}: no stale continuous effect"
        );
        assert!(e.state.players[0].battlefield.is_empty());
        assert!(e.state.stack.is_empty());
    }
}

// ============================================================================
// Family 03: mana-ability compositions
// ============================================================================

#[test]
fn q194_canary_mana_simplest_fire_sprites() {
    let mut e = engine(194_030_001);
    let p0 = pid(&e, 0);
    let sprites = cast_to_battlefield(&mut e, 0, "fire_sprites", mana_gift(0, 0, 0, 0, 1, 1));
    let characteristics = e.characteristics(sprites).expect("characteristics");
    assert_eq!(
        characteristics
            .types
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["Creature", "Faerie"]
    );
    assert_eq!(characteristics.colors, vec![Color::Green]);
    assert_eq!(
        (e.effective_power(sprites), e.effective_toughness(sprites)),
        (Some(1), Some(1))
    );
    assert!(e.effective_has_keyword(sprites, Keyword::Flying));

    advance_to_next_own_turn(&mut e);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 1, 0));
    activate_mana(&mut e, 0, sprites, 0, 0).expect("activate {G}, {T}: Add {R}.");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 1, 0, 0));
    assert!(e.state.objects[&sprites].tapped);
    assert!(
        e.state.stack.is_empty(),
        "mana ability does not use the stack"
    );
    assert_eq!(e.state.objects[&sprites].zone, Zone::Battlefield);
}

#[test]
fn q194_canary_mana_hardest_goldhound() {
    let mut e = engine(194_031_001);
    let goldhound = cast_to_battlefield(&mut e, 0, "goldhound", mana_gift(0, 0, 0, 1, 0, 0));
    let characteristics = e.characteristics(goldhound).expect("characteristics");
    assert_eq!(
        characteristics
            .types
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["Artifact", "Creature", "Treasure", "Dog"]
    );
    assert!(characteristics.is_artifact());
    assert!(characteristics.is_creature());
    assert_eq!(characteristics.colors, vec![Color::Red]);
    assert_eq!(
        (
            e.effective_power(goldhound),
            e.effective_toughness(goldhound)
        ),
        (Some(1), Some(1))
    );
    assert!(e.effective_has_keyword(goldhound, Keyword::FirstStrike));
    assert!(e.effective_has_keyword(goldhound, Keyword::Menace));
    assert!(e.state.objects[&goldhound].summoning_sick);

    // Ruling 2022-04-29: the {T} mana ability respects summoning sickness.
    assert!(
        activate_mana(&mut e, 0, goldhound, 0, 0).is_err(),
        "summoning-sick Goldhound cannot pay {{T}}"
    );
    assert_eq!(e.state.objects[&goldhound].zone, Zone::Battlefield);
    assert!(!e.state.objects[&goldhound].tapped);
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));

    advance_to_next_own_turn(&mut e);
    activate_mana(&mut e, 0, goldhound, 0, 4).expect("Choose green mana");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 1, 0));
    assert_eq!(e.state.objects[&goldhound].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
    assert!(
        activate_mana(&mut e, 0, goldhound, 0, 0).is_err(),
        "sacrificing the source ends the ability"
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 1, 0));
}

#[test]
fn q194_mana_cards_cast_or_play_with_exact_characteristics_and_identity() {
    struct Case {
        id: &'static str,
        cast: ManaGift,
        is_land: bool,
        types: &'static [&'static str],
        colors: &'static [Color],
        color_identity: &'static [Color],
        power: Option<u32>,
        toughness: Option<u32>,
        keywords: &'static [Keyword],
    }
    let cases = [
        Case {
            id: "blood_celebrant",
            cast: mana_gift(0, 0, 1, 0, 0, 0),
            is_land: false,
            types: &["Creature", "Human", "Cleric"],
            colors: &[Color::Black],
            color_identity: &[Color::Black],
            power: Some(1),
            toughness: Some(1),
            keywords: &[],
        },
        Case {
            id: "crystal_vein",
            cast: mana_gift(0, 0, 0, 0, 0, 0),
            is_land: true,
            types: &["Land"],
            colors: &[],
            color_identity: &[],
            power: None,
            toughness: None,
            keywords: &[],
        },
        Case {
            id: "fire_sprites",
            cast: mana_gift(0, 0, 0, 0, 1, 1),
            is_land: false,
            types: &["Creature", "Faerie"],
            colors: &[Color::Green],
            color_identity: &[Color::Red, Color::Green],
            power: Some(1),
            toughness: Some(1),
            keywords: &[Keyword::Flying],
        },
        Case {
            id: "goldhound",
            cast: mana_gift(0, 0, 0, 1, 0, 0),
            is_land: false,
            types: &["Artifact", "Creature", "Treasure", "Dog"],
            colors: &[Color::Red],
            color_identity: &[Color::Red],
            power: Some(1),
            toughness: Some(1),
            keywords: &[Keyword::FirstStrike, Keyword::Menace],
        },
        Case {
            id: "skyshroud_elf",
            cast: mana_gift(0, 0, 0, 0, 1, 1),
            is_land: false,
            types: &["Creature", "Elf", "Druid"],
            colors: &[Color::Green],
            color_identity: &[Color::White, Color::Red, Color::Green],
            power: Some(1),
            toughness: Some(1),
            keywords: &[],
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(194_032_000 + index as u64);
        let id = if case.is_land {
            play_land_card(&mut e, 0, case.id)
        } else {
            cast_to_battlefield(&mut e, 0, case.id, case.cast)
        };
        let characteristics = e.characteristics(id).expect("characteristics");
        assert_eq!(
            characteristics
                .types
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            case.types,
            "{}: types",
            case.id
        );
        assert_eq!(characteristics.colors, case.colors, "{}", case.id);
        assert_eq!(
            (e.effective_power(id), e.effective_toughness(id)),
            (case.power, case.toughness),
            "{}: printed body",
            case.id
        );
        assert_eq!(characteristics.keywords, case.keywords, "{}", case.id);
        let identity = registry::global()
            .get(case.id)
            .expect("registry definition")
            .color_identity();
        assert_eq!(identity, case.color_identity, "{}: color identity", case.id);
    }
}

#[test]
fn q194_mana_cards_produce_exact_mana_options_and_reject_extra_options() {
    // Blood Celebrant: {B}, Pay 1 life: Add one mana of any color.
    for option in 0..5u32 {
        let mut e = engine(194_033_000 + u64::from(option));
        let p0 = pid(&e, 0);
        let source = ready_creature(&mut e, 0, "blood_celebrant");
        give_mana(&mut e, p0, mana_gift(0, 0, 1, 0, 0, 0));
        e.state.players[0].life = 10;
        activate_mana(&mut e, 0, source, 0, option)
            .unwrap_or_else(|err| panic!("option {option}: {err}"));
        let mut expected = (0, 0, 0, 0, 0, 0);
        match option {
            0 => expected.0 = 1,
            1 => expected.1 = 1,
            2 => expected.2 = 1,
            3 => expected.3 = 1,
            4 => expected.4 = 1,
            _ => unreachable!(),
        }
        assert_eq!(player_mana(&e, 0), expected, "option {option}");
        assert_eq!(e.state.players[0].life, 9);
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
    }
    let mut e = engine(194_033_010);
    let p0 = pid(&e, 0);
    let source = ready_creature(&mut e, 0, "blood_celebrant");
    give_mana(&mut e, p0, mana_gift(0, 0, 1, 0, 0, 0));
    e.state.players[0].life = 10;
    assert!(activate_mana(&mut e, 0, source, 0, 5).is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 1, 0, 0, 0));
    assert_eq!(e.state.players[0].life, 10);
    assert!(e.state.stack.is_empty());

    // Goldhound: {T}, Sacrifice this creature: Add one mana of any color.
    for option in 0..5u32 {
        let mut e = engine(194_033_100 + u64::from(option));
        let source = ready_creature(&mut e, 0, "goldhound");
        activate_mana(&mut e, 0, source, 0, option)
            .unwrap_or_else(|err| panic!("goldhound option {option}: {err}"));
        let mut expected = (0, 0, 0, 0, 0, 0);
        match option {
            0 => expected.0 = 1,
            1 => expected.1 = 1,
            2 => expected.2 = 1,
            3 => expected.3 = 1,
            4 => expected.4 = 1,
            _ => unreachable!(),
        }
        assert_eq!(player_mana(&e, 0), expected, "option {option}");
        assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
        assert!(e.state.stack.is_empty());
    }
    let mut e = engine(194_033_110);
    let source = ready_creature(&mut e, 0, "goldhound");
    assert!(activate_mana(&mut e, 0, source, 0, 5).is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert!(!e.state.objects[&source].tapped);

    // Fire Sprites: {G}, {T}: Add {R}.
    let mut e = engine(194_033_200);
    let p0 = pid(&e, 0);
    let source = ready_creature(&mut e, 0, "fire_sprites");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 1, 0));
    activate_mana(&mut e, 0, source, 0, 0).expect("Fire Sprites red mana");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 1, 0, 0));
    assert!(e.state.objects[&source].tapped);
    let mut e = engine(194_033_201);
    let p0 = pid(&e, 0);
    let source = ready_creature(&mut e, 0, "fire_sprites");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 1, 0));
    assert!(activate_mana(&mut e, 0, source, 0, 1).is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 1, 0));
    assert!(!e.state.objects[&source].tapped);

    // Skyshroud Elf: {T}: Add {G}, then {1}: Add {R} or {W}.
    let mut e = engine(194_033_300);
    let source = ready_creature(&mut e, 0, "skyshroud_elf");
    activate_mana(&mut e, 0, source, 0, 0).expect("Skyshroud Elf green mana");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 1, 0));
    assert!(e.state.objects[&source].tapped);
    let mut e = engine(194_033_301);
    let p0 = pid(&e, 0);
    let source = ready_creature(&mut e, 0, "skyshroud_elf");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 1));
    activate_mana(&mut e, 0, source, 1, 0).expect("Skyshroud Elf red option");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 1, 0, 0));
    assert!(!e.state.objects[&source].tapped);
    let mut e = engine(194_033_302);
    let p0 = pid(&e, 0);
    let source = ready_creature(&mut e, 0, "skyshroud_elf");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 1));
    activate_mana(&mut e, 0, source, 1, 1).expect("Skyshroud Elf white option");
    assert_eq!(player_mana(&e, 0), (1, 0, 0, 0, 0, 0));
    let mut e = engine(194_033_303);
    let p0 = pid(&e, 0);
    let source = ready_creature(&mut e, 0, "skyshroud_elf");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 1));
    assert!(activate_mana(&mut e, 0, source, 1, 2).is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 1));
    let mut e = engine(194_033_304);
    let p0 = pid(&e, 0);
    let source = ready_creature(&mut e, 0, "skyshroud_elf");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 1));
    activate_mana(&mut e, 0, source, 1, 0).expect("the second ability does not tap");
    assert!(!e.state.objects[&source].tapped);
    activate_mana(&mut e, 0, source, 0, 0).expect("tap ability also works");

    // Crystal Vein: {T}: Add {C}; {T}, Sacrifice this land: Add {C}{C}.
    let mut e = engine(194_033_400);
    let vein = play_land_card(&mut e, 0, "crystal_vein");
    activate_mana(&mut e, 0, vein, 0, 0).expect("Crystal Vein {C}");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 1));
    assert!(e.state.objects[&vein].tapped);
    assert_eq!(e.state.objects[&vein].zone, Zone::Battlefield);
    let mut e = engine(194_033_401);
    let vein = play_land_card(&mut e, 0, "crystal_vein");
    activate_mana(&mut e, 0, vein, 1, 0).expect("Crystal Vein {C}{C}");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 2));
    assert_eq!(e.state.objects[&vein].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
    let mut e = engine(194_033_402);
    let vein = play_land_card(&mut e, 0, "crystal_vein");
    e.state.objects.get_mut(&vein).unwrap().tapped = true;
    assert!(activate_mana(&mut e, 0, vein, 1, 0).is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&vein].zone, Zone::Battlefield);
}

#[test]
fn q194_mana_cards_require_exact_costs_and_respect_summoning_sickness() {
    // Fire Sprites: summoning-sick creature cannot pay {T}; next turn it can.
    let mut e = engine(194_034_000);
    let p0 = pid(&e, 0);
    let sprites = cast_to_battlefield(&mut e, 0, "fire_sprites", mana_gift(0, 0, 0, 0, 1, 1));
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 1, 0));
    assert!(activate_mana(&mut e, 0, sprites, 0, 0).is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 1, 0));
    assert!(!e.state.objects[&sprites].tapped);
    advance_to_next_own_turn(&mut e);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 1, 0));
    activate_mana(&mut e, 0, sprites, 0, 0).expect("next turn Fire Sprites activates");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 1, 0, 0));
    assert!(e.state.objects[&sprites].tapped);

    // A tapped ready Fire Sprites with green mana available is rejected atomically.
    let mut e = engine(194_034_001);
    let p0 = pid(&e, 0);
    let source = ready_creature(&mut e, 0, "fire_sprites");
    e.state.objects.get_mut(&source).unwrap().tapped = true;
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 1, 0));
    let before = player_mana(&e, 0);
    assert!(activate_mana(&mut e, 0, source, 0, 0).is_err());
    assert_eq!(player_mana(&e, 0), before);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert!(e.state.objects[&source].tapped);
    assert!(e.state.stack.is_empty());

    // A ready Fire Sprites without green mana (only red/colorless) is rejected atomically.
    let mut e = engine(194_034_002);
    let p0 = pid(&e, 0);
    let source = ready_creature(&mut e, 0, "fire_sprites");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 1, 0, 1));
    let before = player_mana(&e, 0);
    assert!(activate_mana(&mut e, 0, source, 0, 0).is_err());
    assert_eq!(player_mana(&e, 0), before);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert!(!e.state.objects[&source].tapped);
    assert!(e.state.stack.is_empty());

    // Skyshroud Elf: summoning sickness blocks {T} but not the tap-free {1} ability.
    let mut e = engine(194_034_010);
    let p0 = pid(&e, 0);
    let elf = cast_to_battlefield(&mut e, 0, "skyshroud_elf", mana_gift(0, 0, 0, 0, 1, 1));
    assert!(activate_mana(&mut e, 0, elf, 0, 0).is_err());
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 1));
    activate_mana(&mut e, 0, elf, 1, 0)
        .expect("the tap-free {1} mana ability works while summoning sick");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 1, 0, 0));
    assert!(!e.state.objects[&elf].tapped);
    assert!(activate_mana(&mut e, 0, elf, 0, 0).is_err());
    advance_to_next_own_turn(&mut e);
    activate_mana(&mut e, 0, elf, 0, 0).expect("next turn the tap ability works");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 1, 0));
    assert!(e.state.objects[&elf].tapped);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 1));
    activate_mana(&mut e, 0, elf, 1, 1).expect("the tap-free ability still works while tapped");
    assert_eq!(player_mana(&e, 0), (1, 0, 0, 0, 1, 0));

    // Skyshroud Elf's tap-free {1} ability rejects zero mana atomically.
    let mut e = engine(194_034_011);
    let source = ready_creature(&mut e, 0, "skyshroud_elf");
    assert!(activate_mana(&mut e, 0, source, 1, 0).is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert!(!e.state.objects[&source].tapped);
    assert!(e.state.stack.is_empty());

    // Skyshroud Elf's {T} ability rejects an already-tapped source atomically.
    let mut e = engine(194_034_012);
    let source = ready_creature(&mut e, 0, "skyshroud_elf");
    e.state.objects.get_mut(&source).unwrap().tapped = true;
    assert!(activate_mana(&mut e, 0, source, 0, 0).is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert!(e.state.objects[&source].tapped);
    assert!(e.state.stack.is_empty());

    // Blood Celebrant: exact {B}+1 life; missing black or wrong activation rejected.
    let mut e = engine(194_034_020);
    let p0 = pid(&e, 0);
    let source = ready_creature(&mut e, 0, "blood_celebrant");
    e.state.players[0].life = 10;
    assert!(activate_mana(&mut e, 0, source, 0, 0).is_err());
    assert_eq!(e.state.players[0].life, 10);
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    give_mana(&mut e, p0, mana_gift(0, 0, 1, 0, 0, 0));
    activate_mana(&mut e, 0, source, 0, 0).expect("exact {B}+1 life");
    assert_eq!(e.state.players[0].life, 9);
    assert_eq!(player_mana(&e, 0), (1, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());

    // A non-black mana source cannot pay Blood Celebrant's {B} cost; life is preserved.
    let mut e = engine(194_034_021);
    let p0 = pid(&e, 0);
    let source = ready_creature(&mut e, 0, "blood_celebrant");
    give_mana(&mut e, p0, mana_gift(0, 1, 0, 0, 0, 0));
    e.state.players[0].life = 10;
    let before = player_mana(&e, 0);
    assert!(activate_mana(&mut e, 0, source, 0, 0).is_err());
    assert_eq!(player_mana(&e, 0), before);
    assert_eq!(e.state.players[0].life, 10);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&source].regeneration_shields, 0);
    assert!(e.state.stack.is_empty());

    // Goldhound: already-tapped source cannot pay {T} and is not sacrificed.
    let mut e = engine(194_034_030);
    let source = ready_creature(&mut e, 0, "goldhound");
    e.state.objects.get_mut(&source).unwrap().tapped = true;
    assert!(activate_mana(&mut e, 0, source, 0, 0).is_err());
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));

    // Crystal Vein: tapped land cannot activate either ability, and remains in place.
    for ability in [0u32, 1u32] {
        let mut e = engine(194_034_040 + u64::from(ability));
        let source = inject_permanent_on_battlefield(&mut e, 0, "crystal_vein");
        e.state.objects.get_mut(&source).unwrap().tapped = true;
        assert!(activate_mana(&mut e, 0, source, ability, 0).is_err());
        assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    }
}

#[test]
fn q194_mana_cards_reject_foreign_activation_and_unsupported_costs() {
    for (index, (card, ability, payment)) in [
        ("blood_celebrant", 0u32, mana_gift(0, 0, 1, 0, 0, 0)),
        ("fire_sprites", 0, mana_gift(0, 0, 0, 0, 1, 0)),
        ("skyshroud_elf", 0, mana_gift(0, 0, 0, 0, 0, 0)),
        ("skyshroud_elf", 1, mana_gift(0, 0, 0, 0, 0, 1)),
        ("goldhound", 0, mana_gift(0, 0, 0, 0, 0, 0)),
        ("crystal_vein", 0, mana_gift(0, 0, 0, 0, 0, 0)),
        ("crystal_vein", 1, mana_gift(0, 0, 0, 0, 0, 0)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(194_035_000 + index as u64);
        let p0 = pid(&e, 0);
        let p1 = pid(&e, 1);
        let source = if card == "crystal_vein" {
            inject_permanent_on_battlefield(&mut e, 0, card)
        } else {
            ready_creature(&mut e, 0, card)
        };
        give_mana(&mut e, p1, payment);
        let before_pool = player_mana(&e, 1);
        let before_life0 = e.state.players[0].life;
        let before_life1 = e.state.players[1].life;
        e.apply_scenario_command(p0, &pass()).expect("p0 passes");
        assert!(
            activate_mana(&mut e, 1, source, ability, 0).is_err(),
            "{card} ability {ability}: foreign player rejected"
        );
        assert_eq!(
            player_mana(&e, 1),
            before_pool,
            "{card}: foreign mana preserved"
        );
        assert_eq!(
            e.state.players[0].life, before_life0,
            "{card}: controller life preserved"
        );
        assert_eq!(
            e.state.players[1].life, before_life1,
            "{card}: foreign life preserved"
        );
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert!(!e.state.objects[&source].tapped);
        assert!(e.state.stack.is_empty());
    }

    // Invalid option indexes are rejected atomically for the two any-color abilities.
    for (offset, card) in ["blood_celebrant", "goldhound"].into_iter().enumerate() {
        let mut e = engine(194_035_100 + offset as u64);
        let p0 = pid(&e, 0);
        let source = ready_creature(&mut e, 0, card);
        if card == "blood_celebrant" {
            give_mana(&mut e, p0, mana_gift(0, 0, 1, 0, 0, 0));
            e.state.players[0].life = 10;
        }
        assert!(activate_mana(&mut e, 0, source, 0, 5).is_err());
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert!(!e.state.objects[&source].tapped);
        assert_eq!(
            player_mana(&e, 0),
            if card == "blood_celebrant" {
                (0, 0, 1, 0, 0, 0)
            } else {
                (0, 0, 0, 0, 0, 0)
            }
        );
        assert_eq!(
            e.state.players[0].life,
            if card == "blood_celebrant" { 10 } else { 20 }
        );
    }
}

#[test]
fn q194_all_cards_reject_underfunded_casts_atomically() {
    let casts: [(&str, ManaGift); 13] = [
        ("apostle_of_purifying_light", mana_gift(1, 0, 0, 0, 0, 1)),
        ("stromgald_crusader", mana_gift(0, 0, 2, 0, 0, 0)),
        ("white_shield_crusader", mana_gift(2, 0, 0, 0, 0, 0)),
        ("withered_wretch", mana_gift(0, 0, 2, 0, 0, 0)),
        ("duergar_cave-guard", mana_gift(0, 0, 0, 1, 0, 3)),
        ("pavel_maliki", mana_gift(0, 0, 1, 1, 0, 4)),
        ("rakshasa_deathdealer", mana_gift(0, 0, 1, 0, 1, 0)),
        ("trestle_troll", mana_gift(0, 0, 1, 0, 1, 1)),
        ("truefire_paladin", mana_gift(1, 0, 0, 1, 0, 0)),
        ("blood_celebrant", mana_gift(0, 0, 1, 0, 0, 0)),
        ("fire_sprites", mana_gift(0, 0, 0, 0, 1, 1)),
        ("goldhound", mana_gift(0, 0, 0, 1, 0, 0)),
        ("skyshroud_elf", mana_gift(0, 0, 0, 0, 1, 1)),
    ];
    for (index, (card, cost)) in casts.into_iter().enumerate() {
        let mut e = engine(194_036_000 + index as u64);
        let p0 = pid(&e, 0);
        let oid = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, p0, underfunded(cost));
        let before = player_mana(&e, 0);
        let hand_before = e.state.players[0].hand.len();
        let slot = hand_index_for_card(&e, 0, card);
        assert!(
            e.apply_scenario_command(p0, &cast_spell(slot, vec![]))
                .is_err(),
            "{card}: underfunded cast rejected atomically"
        );
        assert_eq!(player_mana(&e, 0), before, "{card}: mana preserved");
        assert_eq!(
            e.state.objects[&oid].zone,
            Zone::Hand,
            "{card}: stays in hand"
        );
        assert_eq!(e.state.players[0].hand.len(), hand_before);
        assert!(e.state.stack.is_empty());
        assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    }
}

#[test]
fn q194_goldhound_treasure_and_dog_subtypes_match_actual_card_predicates() {
    // Goldhound's Treasure subtype counts as a Treasure artifact for "any Treasure" effects.
    let mut e = engine(194_037_000);
    let goldhound = cast_to_battlefield(&mut e, 0, "goldhound", mana_gift(0, 0, 0, 1, 0, 0));
    let bear = ready_creature(&mut e, 0, "grizzly_bears");
    let spell = cast_from_hand(
        &mut e,
        0,
        "gold_rush",
        mana_gift(0, 0, 0, 0, 1, 1),
        target_object(bear),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(6), Some(6)),
        "Goldhound plus the created Treasure token are two Treasures -> +4/+4"
    );
    assert_eq!(e.state.objects[&goldhound].zone, Zone::Battlefield);

    // Goldhound is also an artifact and a creature for ordinary type predicates.
    let mut e = engine(194_037_010);
    let goldhound = cast_to_battlefield(&mut e, 0, "goldhound", mana_gift(0, 0, 0, 1, 0, 0));
    let spell = cast_from_hand(
        &mut e,
        0,
        "shatter",
        mana_gift(0, 0, 0, 1, 0, 1),
        target_object(goldhound),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&goldhound].zone, Zone::Graveyard);

    let mut e = engine(194_037_020);
    let goldhound = cast_to_battlefield(&mut e, 0, "goldhound", mana_gift(0, 0, 0, 1, 0, 0));
    let spell = cast_from_hand(
        &mut e,
        0,
        "murder",
        mana_gift(0, 0, 2, 0, 0, 1),
        target_object(goldhound),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&goldhound].zone, Zone::Graveyard);
}
