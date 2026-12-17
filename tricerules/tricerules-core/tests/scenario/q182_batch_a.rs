//! Actual-card scenarios for the queue-v182 three-family batch.
//!
//! * `q182-01-double-typecycling-creatures`: Igneous Pouncer, Pale Recluse,
//!   Sanctum Plowbeast, Valley Rannet.
//! * `q182-02-heroic-simple-extensions`: Battlewise Hoplite, Phalanx Leader,
//!   Arena Athlete, Wavecrash Triton, Tethmos High Priest.
//! * `q182-03-keyword-only-creatures`: Mirri, Cat Warrior; Stalker Hag;
//!   Rograkh, Son of Rohgahh; Azorius First-Wing; Horizon Drake;
//!   Righteous Avengers; Zodiac Rooster.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{ProtectionCardType, ProtectionQuality};
use tricerules_cards::{Color, Evasion, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::ruled_event::Ev;
use tricerules_proto::ruled::v1::{
    AbilitySourceZone, ActivateAbility, BlockPair, ChooseTriggerTarget, RuledCommand, TargetRef,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[]), deck_with("island", &[])]);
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

fn nonland_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("grizzly_bears", &[]),
        deck_with("grizzly_bears", &[]),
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

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn choose_trigger_target(targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

fn stack_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: tricerules_proto::ruled::v1::TargetRefKind::Stack as i32,
        ..Default::default()
    }]
}

fn attack_and_reach_blockers(e: &mut GameEngine, attackers: &[u32]) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(0, &declare_attackers(attackers.to_vec()))
        .expect("declare attackers");
    pass_both_players(e);
}

fn legal_block_pair(e: &mut GameEngine, player: i32, attacker: u32, blocker: u32) -> bool {
    e.initial_response_batch().legal_by_player[&player]
        .legal_block_pairs
        .iter()
        .any(|pair| pair.attacker_id == attacker && pair.blocker_id == blocker)
}

fn cast_to_stack(
    e: &mut GameEngine,
    player: i32,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player as usize, card_id);
    give_mana(e, player, payment);
    let slot = hand_index_for_card(e, player as usize, card_id);
    e.apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    card
}

fn cast_permanent(e: &mut GameEngine, player: i32, card_id: &str, payment: ManaGift) -> u32 {
    let card = cast_to_stack(e, player, card_id, payment, vec![]);
    resolve_entire_stack_two_player(e);
    card
}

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

fn seat_on_top(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let object_ids = card_ids
        .iter()
        .map(|card_id| inject_library_card(e, player, card_id))
        .collect::<Vec<_>>();
    e.state.players[player]
        .library
        .retain(|object_id| !object_ids.contains(object_id));
    for object_id in object_ids.iter().rev() {
        e.state.players[player].library.push_front(*object_id);
    }
    object_ids
}

fn card_keywords(e: &GameEngine, card: u32) -> Vec<Keyword> {
    e.characteristics(card)
        .expect("card characteristics")
        .keywords
}

fn card_types(e: &GameEngine, card: u32) -> Vec<String> {
    e.characteristics(card)
        .expect("card characteristics")
        .types
        .to_vec()
}

fn counter_count(e: &GameEngine, card: u32) -> u32 {
    e.state.objects[&card]
        .counters
        .get(&tricerules_cards::CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

#[test]
fn q182_canary_double_typecycling_simplest_valley_rannet_cycles_for_mountain_or_forest() {
    // Mountaincycling from hand: {2}, discard Valley Rannet, find a Mountain-type land.
    let mut e = engine(182_010_001);
    let top = seat_on_top(
        &mut e,
        0,
        &["mountain", "forest", "turbulent_steppe", "island"],
    );
    let source = inject_card_into_hand(&mut e, 0, "valley_rannet");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    let hand_before = e.state.players[0].hand.len();
    let lib_before = e.state.players[0].library.len();
    e.apply_scenario_command(0, &hand_ability(&e, source, 0))
        .expect("activate Mountaincycling");
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    let batch = e
        .apply_scenario_command(1, &pass())
        .expect("Mountaincycling resolves");
    let choice = find_resolution_choice(&batch).expect("private library search");
    assert!(choice.candidate_object_ids.contains(&top[0]));
    assert!(choice.candidate_object_ids.contains(&top[2]));
    assert!(!choice.candidate_object_ids.contains(&top[1]));
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("choose the Mountain");
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.players[0].library.len(), lib_before - 1);

    // Forestcycling from hand: a separate hand activation finds a Forest-type land.
    let mut e = engine(182_010_002);
    let top = seat_on_top(&mut e, 0, &["forest", "island", "mountain"]);
    let source = inject_card_into_hand(&mut e, 0, "valley_rannet");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &hand_ability(&e, source, 1))
        .expect("activate Forestcycling");
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    let batch = e
        .apply_scenario_command(1, &pass())
        .expect("Forestcycling resolves");
    let choice = find_resolution_choice(&batch).expect("private library search");
    assert!(choice.candidate_object_ids.contains(&top[0]));
    assert!(!choice.candidate_object_ids.contains(&top[1]));
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("choose the Forest");
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);
}

#[test]
fn q182_canary_double_typecycling_hardest_sanctum_plowbeast_defends_and_cycles_for_plains_or_island(
) {
    let mut e = engine(182_010_011);
    let card = cast_permanent(&mut e, 0, "sanctum_plowbeast", mana(1, 1, 0, 0, 0, 4));
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(3), Some(6))
    );
    assert_eq!(card_types(&e, card), vec!["Artifact", "Creature", "Beast"]);
    assert_eq!(card_keywords(&e, card), vec![Keyword::Defender]);

    // Plainscycling and Islandcycling each find only cards with their own land type.
    for (ability, subtype_card, wrong_card) in
        [(0u32, "plains", "island"), (1u32, "island", "plains")]
    {
        let mut e = engine(182_010_012 + u64::from(ability));
        let top = seat_on_top(&mut e, 0, &[subtype_card, wrong_card, "tundra"]);
        let source = inject_card_into_hand(&mut e, 0, "sanctum_plowbeast");
        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
        e.apply_scenario_command(0, &hand_ability(&e, source, ability))
            .expect("activate landcycling");
        assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
        e.apply_scenario_command(0, &pass())
            .expect("controller passes");
        let batch = e
            .apply_scenario_command(1, &pass())
            .expect("landcycling resolves");
        let choice = find_resolution_choice(&batch).expect("private library search");
        assert!(choice.candidate_object_ids.contains(&top[0]));
        assert!(choice.candidate_object_ids.contains(&top[2]));
        assert!(!choice.candidate_object_ids.contains(&top[1]));
        e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
            .expect("choose the matching land");
        assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);
    }
}

#[test]
fn q182_canary_heroic_simplest_phalanx_leader_puts_counter_on_each_controlled_creature() {
    let mut e = engine(182_020_001);
    let card = cast_permanent(&mut e, 0, "phalanx_leader", mana(2, 0, 0, 0, 0, 0));
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(1), Some(1))
    );
    assert_eq!(card_types(&e, card), vec!["Creature", "Human", "Soldier"]);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_to_stack(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(card),
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        0,
        "the targetless heroic trigger is already on the stack"
    );
    pass_both_players(&mut e);
    assert_eq!(counter_count(&e, card), 1);
    assert_eq!(counter_count(&e, own), 1);
    assert_eq!(counter_count(&e, opponent), 0);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(2), Some(2))
    );
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(3), Some(3))
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(5), Some(5))
    );
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(3), Some(3))
    );
    assert_eq!(
        (e.effective_power(opponent), e.effective_toughness(opponent)),
        (Some(2), Some(2))
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn q182_canary_heroic_hardest_tethmos_high_priest_returns_small_creature_before_spell() {
    let mut e = engine(182_020_011);
    let card = cast_permanent(&mut e, 0, "tethmos_high_priest", mana(1, 0, 0, 0, 0, 2));
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(2), Some(3))
    );
    assert_eq!(card_types(&e, card), vec!["Creature", "Cat", "Cleric"]);
    let target = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let too_large = inject_graveyard_card(&mut e, 0, "hill_giant");
    let noncreature = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let opponent = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    cast_to_stack(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(card),
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    for rejected in [too_large, noncreature, opponent] {
        assert!(e
            .apply_scenario_command(0, &choose_trigger_target(target_object(rejected)))
            .is_err());
    }
    e.apply_scenario_command(0, &choose_trigger_target(target_object(target)))
        .expect("choose a small own creature card");
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(2), Some(2))
    );
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(2), Some(3))
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(5), Some(6))
    );
    assert_eq!(e.state.objects[&too_large].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&noncreature].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opponent].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q182_canary_keyword_only_simplest_zodiac_rooster_plainswalks_past_a_plains() {
    let mut e = engine(182_030_001);
    let card = cast_permanent(&mut e, 0, "zodiac_rooster", mana(0, 0, 0, 0, 1, 1));
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(2), Some(1))
    );
    assert_eq!(card_types(&e, card), vec!["Creature", "Bird"]);
    assert_eq!(
        e.characteristics(card).expect("characteristics").evasions,
        vec![Evasion::Landwalk {
            land_subtype: "Plains".into()
        }]
    );

    let mut e = engine(182_030_002);
    let rooster = inject_creature_on_battlefield(&mut e, 0, "zodiac_rooster");
    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let _plains = inject_permanent_on_battlefield(&mut e, 1, "plains");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![rooster]))
        .expect("declare the Rooster as attacker");
    pass_both_players(&mut e);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(!legal
        .legal_block_pairs
        .iter()
        .any(|pair| pair.attacker_id == rooster && pair.blocker_id == blocker));
    assert!(e
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: rooster,
                blocker_id: blocker,
            }]),
        )
        .is_err());
}

#[test]
fn q182_canary_keyword_only_hardest_mirri_cat_warrior_strikes_first_and_forestwalks() {
    let mut e = engine(182_030_011);
    let card = cast_permanent(&mut e, 0, "mirri,_cat_warrior", mana(1, 0, 0, 0, 2, 0));
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(2), Some(3))
    );
    let characteristics = e.characteristics(card).expect("characteristics");
    assert_eq!(characteristics.supertypes, vec!["Legendary"]);
    assert_eq!(characteristics.types, vec!["Creature", "Cat", "Warrior"]);
    assert_eq!(
        card_keywords(&e, card),
        vec![Keyword::FirstStrike, Keyword::Vigilance]
    );
    assert_eq!(
        characteristics.evasions,
        vec![Evasion::Landwalk {
            land_subtype: "Forest".into()
        }]
    );

    let mut e = engine(182_030_012);
    let mirri = inject_creature_on_battlefield(&mut e, 0, "mirri,_cat_warrior");
    let vanilla = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let _forest = inject_permanent_on_battlefield(&mut e, 1, "forest");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![mirri, vanilla]))
        .expect("declare Mirri and a vanilla attacker");
    assert!(
        !e.state.objects[&mirri].tapped,
        "vigilance keeps Mirri untapped"
    );
    pass_both_players(&mut e);
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareBlockers
    );
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(!legal
        .legal_block_pairs
        .iter()
        .any(|pair| pair.attacker_id == mirri && pair.blocker_id == blocker));
    assert!(legal
        .legal_block_pairs
        .iter()
        .any(|pair| pair.attacker_id == vanilla && pair.blocker_id == blocker));
    assert!(e
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: mirri,
                blocker_id: blocker,
            }]),
        )
        .is_err());
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: vanilla,
            blocker_id: blocker,
        }]),
    )
    .expect("the blocker can still block the ordinary attacker");
    e.apply_scenario_command(0, &pass())
        .expect("active pass blockers");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass blockers");
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::FirstStrikeDamage
    );
    assert_eq!(
        e.state.players[1].life, 18,
        "first-strike damage is dealt once"
    );
    pass_both_players(&mut e);
    assert_eq!(
        e.state.players[1].life, 18,
        "no regular-step damage from Mirri"
    );
    assert!(!e.state.objects[&mirri].tapped);
}

// ============================================================================
// q182-01-double-typecycling-creatures
// ============================================================================

struct TypecyclingCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    types: &'static [&'static str],
    keywords: &'static [Keyword],
    subtypes: [&'static str; 2],
    wrong_basics: [&'static str; 2],
    nonbasics: [&'static str; 2],
}

fn typecycling_cases() -> [TypecyclingCase; 4] {
    [
        TypecyclingCase {
            id: "igneous_pouncer",
            mana: mana(0, 0, 1, 1, 0, 4),
            power: 5,
            toughness: 1,
            types: &["Creature", "Elemental"],
            keywords: &[Keyword::Haste],
            subtypes: ["Swamp", "Mountain"],
            wrong_basics: ["forest", "island"],
            nonbasics: ["bayou", "turbulent_steppe"],
        },
        TypecyclingCase {
            id: "pale_recluse",
            mana: mana(1, 0, 0, 0, 1, 4),
            power: 4,
            toughness: 5,
            types: &["Creature", "Spider"],
            keywords: &[Keyword::Reach],
            subtypes: ["Forest", "Plains"],
            wrong_basics: ["mountain", "island"],
            nonbasics: ["bayou", "tundra"],
        },
        TypecyclingCase {
            id: "sanctum_plowbeast",
            mana: mana(1, 1, 0, 0, 0, 4),
            power: 3,
            toughness: 6,
            types: &["Artifact", "Creature", "Beast"],
            keywords: &[Keyword::Defender],
            subtypes: ["Plains", "Island"],
            wrong_basics: ["island", "plains"],
            nonbasics: ["tundra", "coastal_peak"],
        },
        TypecyclingCase {
            id: "valley_rannet",
            mana: mana(0, 0, 0, 1, 1, 4),
            power: 6,
            toughness: 3,
            types: &["Creature", "Beast"],
            keywords: &[],
            subtypes: ["Mountain", "Forest"],
            wrong_basics: ["forest", "island"],
            nonbasics: ["turbulent_steppe", "bayou"],
        },
    ]
}

#[test]
fn q182_double_typecycling_cards_cast_at_exact_printed_costs_and_characteristics() {
    for (index, case) in typecycling_cases().iter().enumerate() {
        let mut e = engine(182_040_000 + index as u64);
        let card = cast_permanent(&mut e, 0, case.id, case.mana);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(card_types(&e, card), case.types.to_vec(), "{}", case.id);
        assert_eq!(
            card_keywords(&e, card),
            case.keywords.to_vec(),
            "{}",
            case.id
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q182_double_typecycling_keywords_have_printed_combat_behavior() {
    // Igneous Pouncer's haste lets it attack on the turn it was cast.
    {
        let mut e = engine(182_041_001);
        let attacker = cast_permanent(&mut e, 0, "igneous_pouncer", mana(0, 0, 1, 1, 0, 4));
        e.apply_scenario_command(0, &primitive_yield())
            .expect("main1 to beginning of combat");
        pass_both_players(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .expect("printed Haste allows attacking immediately");
        assert!(e
            .state
            .combat
            .as_ref()
            .expect("combat")
            .attacking
            .contains(&attacker));
    }
    // Pale Recluse's reach lets it block a flyer.
    {
        let mut e = engine(182_041_002);
        let flyer = inject_creature_on_battlefield(&mut e, 0, "duskrider_falcon");
        let recluse = inject_creature_on_battlefield(&mut e, 1, "pale_recluse");
        e.apply_scenario_command(0, &primitive_yield())
            .expect("main1 to beginning of combat");
        pass_both_players(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![flyer]))
            .expect("declare the flyer");
        pass_both_players(&mut e);
        let legal = &e.initial_response_batch().legal_by_player[&1];
        assert!(legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == flyer && pair.blocker_id == recluse));
    }
    // Sanctum Plowbeast's defender forbids attacking.
    {
        let mut e = engine(182_041_003);
        let beast = inject_creature_on_battlefield(&mut e, 0, "sanctum_plowbeast");
        let _decoy = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        e.apply_scenario_command(0, &primitive_yield())
            .expect("main1 to beginning of combat");
        pass_both_players(&mut e);
        assert!(e
            .apply_scenario_command(0, &declare_attackers(vec![beast]))
            .is_err());
    }
}

#[test]
fn q182_double_typecycling_both_abilities_find_basic_and_nonbasic_lands_without_drawing() {
    for (card_index, case) in typecycling_cases().iter().enumerate() {
        for ability in 0..2u32 {
            for choose_nonbasic in [false, true] {
                let mut e = nonland_engine(
                    182_042_000
                        + card_index as u64 * 100
                        + u64::from(ability) * 10
                        + u64::from(choose_nonbasic),
                );
                let matching_basic = [
                    ("Swamp", "swamp"),
                    ("Mountain", "mountain"),
                    ("Forest", "forest"),
                    ("Plains", "plains"),
                    ("Island", "island"),
                ]
                .into_iter()
                .find(|(subtype, _)| *subtype == case.subtypes[ability as usize])
                .expect("basic land for subtype")
                .1;
                let top = seat_on_top(
                    &mut e,
                    0,
                    &[
                        matching_basic,
                        case.wrong_basics[ability as usize],
                        case.nonbasics[ability as usize],
                    ],
                );
                let source = inject_card_into_hand(&mut e, 0, case.id);
                let opp_hand = e.state.players[1].hand.clone();
                let opp_lib = e.state.players[1].library.clone();
                let hand_before = e.state.players[0].hand.len();
                let lib_before = e.state.players[0].library.len();
                let grave_before = e.state.players[0].graveyard.len();
                give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
                let spells_before = e.state.turn_history.current.spells_cast;
                e.apply_scenario_command(0, &hand_ability(&e, source, ability))
                    .unwrap_or_else(|error| {
                        panic!("{} ability {ability}: activation: {error:?}", case.id)
                    });
                assert_eq!(
                    e.state.objects[&source].zone,
                    Zone::Graveyard,
                    "{}: discarded as cost",
                    case.id
                );
                assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}", case.id);
                assert_eq!(
                    e.state.turn_history.current.spells_cast, spells_before,
                    "{}: not a spell",
                    case.id
                );
                assert_eq!(e.state.stack.len(), 1, "{}", case.id);
                assert_eq!(e.state.players[0].hand.len(), hand_before - 1);
                e.apply_scenario_command(0, &pass())
                    .expect("controller passes");
                let batch = e
                    .apply_scenario_command(1, &pass())
                    .expect("landcycling resolves");
                let choice = find_resolution_choice(&batch).expect("private library search");
                assert_eq!(choice.deciding_player_id, 0, "{}", case.id);
                assert!(
                    choice.public_reveal.is_none(),
                    "{}: the search choice is private until revealed",
                    case.id
                );
                assert_eq!(
                    choice.candidate_object_ids.len(),
                    2,
                    "{}: only the basic and nonbasic matching the land type",
                    case.id
                );
                assert!(choice.candidate_object_ids.contains(&top[0]));
                assert!(choice.candidate_object_ids.contains(&top[2]));
                assert!(!choice.candidate_object_ids.contains(&top[1]));
                let chosen = if choose_nonbasic { top[2] } else { top[0] };
                let completed = e
                    .apply_scenario_command(0, &submit_resolution_choice(vec![chosen]))
                    .expect("choose a matching land");
                assert!(
                    completed.events.iter().any(|event| matches!(
                        &event.ev,
                        Some(Ev::CardsRevealed(reveal))
                            if reveal.cards.len() == 1
                                && reveal.cards[0].object_id == chosen
                    )),
                    "{}: the found land is publicly revealed",
                    case.id
                );
                assert!(
                    completed.events.iter().any(|event| matches!(
                        &event.ev,
                        Some(Ev::Log(log)) if log.text == "P0 shuffles their library."
                    )),
                    "{}: the library is shuffled after a successful find",
                    case.id
                );
                assert_eq!(e.state.objects[&chosen].zone, Zone::Hand);
                assert_eq!(
                    e.state.players[0].hand.len(),
                    hand_before,
                    "{}: cycling replaces the discarded card with the found card",
                    case.id
                );
                assert_eq!(
                    e.state.players[0].library.len(),
                    lib_before - 1,
                    "{}: exactly the found card leaves the library; no draw",
                    case.id
                );
                assert_eq!(
                    e.state.players[0].graveyard.len(),
                    grave_before + 1,
                    "{}",
                    case.id
                );
                assert_eq!(
                    e.state.players[1].hand, opp_hand,
                    "{}: opponent hand untouched",
                    case.id
                );
                assert_eq!(
                    e.state.players[1].library, opp_lib,
                    "{}: opponent library untouched",
                    case.id
                );
                assert_eq!(e.state.players[0].life, 20, "{}", case.id);
                assert_eq!(e.state.players[1].life, 20, "{}", case.id);
                assert!(e.state.stack.is_empty(), "{}", case.id);
                assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
                assert!(e.state.pending_resolution.is_none(), "{}", case.id);
            }
        }
    }
}

#[test]
fn q182_double_typecycling_cards_may_decline_and_shuffle_without_drawing() {
    for (card_index, case) in typecycling_cases().iter().enumerate() {
        for ability in 0..2u32 {
            let mut e = nonland_engine(182_043_000 + card_index as u64 * 100 + u64::from(ability));
            let matching_basic = [
                ("Swamp", "swamp"),
                ("Mountain", "mountain"),
                ("Forest", "forest"),
                ("Plains", "plains"),
                ("Island", "island"),
            ]
            .into_iter()
            .find(|(subtype, _)| *subtype == case.subtypes[ability as usize])
            .expect("basic land")
            .1;
            let top = seat_on_top(&mut e, 0, &[matching_basic, "grizzly_bears"]);
            let source = inject_card_into_hand(&mut e, 0, case.id);
            let hand_before = e.state.players[0].hand.len();
            let lib_before = e.state.players[0].library.len();
            give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
            e.apply_scenario_command(0, &hand_ability(&e, source, ability))
                .expect("activate landcycling");
            e.apply_scenario_command(0, &pass())
                .expect("controller passes");
            let batch = e
                .apply_scenario_command(1, &pass())
                .expect("landcycling resolves");
            let choice = find_resolution_choice(&batch).expect("private library search");
            assert!(choice.candidate_object_ids.contains(&top[0]));
            let completed = e
                .apply_scenario_command(0, &submit_resolution_choice(vec![]))
                .expect("declining the search is legal");
            assert!(
                !completed
                    .events
                    .iter()
                    .any(|event| matches!(&event.ev, Some(Ev::CardsRevealed(_)))),
                "{}: declining reveals no card",
                case.id
            );
            assert_eq!(
                e.state.objects[&top[0]].zone,
                Zone::Library,
                "{}: declined find stays in the library",
                case.id
            );
            assert_eq!(
                e.state.players[0].hand.len(),
                hand_before - 1,
                "{}: no card drawn or found after discard",
                case.id
            );
            assert_eq!(
                e.state.players[0].library.len(),
                lib_before,
                "{}: shuffle does not change library size",
                case.id
            );
            assert!(
                completed.events.iter().any(|event| matches!(
                    &event.ev,
                    Some(Ev::Log(log)) if log.text == "P0 shuffles their library."
                )),
                "{}: library is shuffled even when declining",
                case.id
            );
            assert_eq!(e.state.players[0].life, 20, "{}", case.id);
            assert_eq!(e.state.players[1].life, 20, "{}", case.id);
            assert!(e.state.stack.is_empty(), "{}", case.id);
            assert!(e.state.pending_resolution.is_none(), "{}", case.id);
        }
    }
}

#[test]
fn q182_double_typecycling_cards_reject_underfunded_and_invalid_zone_activations() {
    for (index, case) in typecycling_cases().iter().enumerate() {
        for ability in 0..2u32 {
            let mut e = nonland_engine(182_044_000 + index as u64 * 10 + u64::from(ability));
            let source = inject_card_into_hand(&mut e, 0, case.id);
            give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
            let hand_before = e.state.players[0].hand.clone();
            let lib_before = e.state.players[0].library.clone();
            assert!(
                e.apply_scenario_command(0, &hand_ability(&e, source, ability))
                    .is_err(),
                "{}: one generic mana is short of {{2}}",
                case.id
            );
            assert_eq!(pool(&e), (0, 0, 0, 0, 0, 1), "{}: no mana spent", case.id);
            assert_eq!(e.state.players[0].hand, hand_before, "{}", case.id);
            assert_eq!(e.state.players[0].library, lib_before, "{}", case.id);
            assert_eq!(e.state.objects[&source].zone, Zone::Hand, "{}", case.id);
            assert!(e.state.stack.is_empty(), "{}", case.id);

            // The hand-zone ability cannot be activated from the battlefield.
            let elsewhere = inject_creature_on_battlefield(&mut e, 0, case.id);
            give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
            assert!(
                e.apply_scenario_command(0, &hand_ability(&e, elsewhere, ability))
                    .is_err(),
                "{}: landcycling is a hand-zone ability",
                case.id
            );
            assert_eq!(
                e.state.objects[&elsewhere].zone,
                Zone::Battlefield,
                "{}",
                case.id
            );
            assert_eq!(pool(&e), (0, 0, 0, 0, 0, 3), "{}", case.id);
        }
    }
    // Activating one printed landcycling ability moves the card out of hand as a cost, so the
    // other printed ability cannot also be activated while the first is on the stack.
    for (index, case) in typecycling_cases().iter().enumerate() {
        let mut e = nonland_engine(182_044_100 + index as u64);
        let source = inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 4));
        e.apply_scenario_command(0, &hand_ability(&e, source, 0))
            .expect("activate the first landcycling ability");
        assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
        assert!(
            e.apply_scenario_command(0, &hand_ability(&e, source, 1))
                .is_err(),
            "{}: cannot activate both landcycling abilities",
            case.id
        );
        assert_eq!(e.state.stack.len(), 1, "{}", case.id);
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 2),
            "{}: only one cost paid",
            case.id
        );
    }
}

// ============================================================================
// q182-02-heroic-simple-extensions
// ============================================================================

fn underfunded(mut m: ManaGift) -> ManaGift {
    if m.c > 0 {
        m.c -= 1;
    } else if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else if m.g > 0 {
        m.g -= 1;
    }
    m
}

struct HeroicExtensionCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
    types: &'static [&'static str],
}

fn heroic_extension_cases() -> [HeroicExtensionCase; 5] {
    [
        HeroicExtensionCase {
            id: "battlewise_hoplite",
            mana: mana(1, 1, 0, 0, 0, 0),
            power: 2,
            toughness: 2,
            keywords: &[],
            types: &["Creature", "Human", "Soldier"],
        },
        HeroicExtensionCase {
            id: "phalanx_leader",
            mana: mana(2, 0, 0, 0, 0, 0),
            power: 1,
            toughness: 1,
            keywords: &[],
            types: &["Creature", "Human", "Soldier"],
        },
        HeroicExtensionCase {
            id: "arena_athlete",
            mana: mana(0, 0, 0, 1, 0, 1),
            power: 2,
            toughness: 1,
            keywords: &[],
            types: &["Creature", "Human"],
        },
        HeroicExtensionCase {
            id: "wavecrash_triton",
            mana: mana(0, 1, 0, 0, 0, 2),
            power: 1,
            toughness: 4,
            keywords: &[],
            types: &["Creature", "Merfolk", "Wizard"],
        },
        HeroicExtensionCase {
            id: "tethmos_high_priest",
            mana: mana(1, 0, 0, 0, 0, 2),
            power: 2,
            toughness: 3,
            keywords: &[],
            types: &["Creature", "Cat", "Cleric"],
        },
    ]
}

fn resolve_to_choice(
    e: &mut GameEngine,
    mut batch: tricerules_proto::ruled::v1::RuledEventBatch,
) -> tricerules_proto::ruled::v1::ResolutionChoiceRequired {
    for _ in 0..12 {
        if let Some(choice) = find_resolution_choice(&batch) {
            return choice;
        }
        batch = pass_both_players_with_batch(e);
    }
    panic!("resolution choice never parked");
}

fn resolve_stack_with_scry(e: &mut GameEngine, put_top_on_bottom: bool) -> usize {
    let mut prompts = 0;
    loop {
        if e.state.stack.is_empty() {
            break;
        }
        let batch = pass_both_players_with_batch(e);
        if let Some(choice) = find_resolution_choice(&batch) {
            assert_eq!(
                choice.choice_kind(),
                tricerules_proto::ruled::v1::ChoiceKind::LibraryTop,
                "the expected remaining choice is a scry prompt"
            );
            assert_eq!(choice.deciding_player_id, 0, "the controller scries");
            assert!(!choice.candidate_object_ids.is_empty());
            let selected = if put_top_on_bottom {
                vec![choice.candidate_object_ids[0]]
            } else {
                Vec::new()
            };
            e.apply_scenario_command(0, &submit_resolution_choice(selected))
                .expect("answer the scry choice");
            prompts += 1;
        }
    }
    prompts
}

fn answer_heroic_target_if_needed(
    e: &mut GameEngine,
    id: &str,
    opposite_creature: u32,
    grave_card: u32,
) {
    match id {
        "arena_athlete" | "wavecrash_triton" => {
            assert_eq!(e.state.pending_triggers.len(), 1, "{id}: target required");
            e.apply_scenario_command(0, &choose_trigger_target(target_object(opposite_creature)))
                .unwrap_or_else(|error| panic!("{id}: choose opponent creature: {error:?}"));
        }
        "tethmos_high_priest" => {
            assert_eq!(e.state.pending_triggers.len(), 1, "{id}: target required");
            e.apply_scenario_command(0, &choose_trigger_target(target_object(grave_card)))
                .unwrap_or_else(|error| panic!("{id}: choose graveyard card: {error:?}"));
        }
        _ => {}
    }
}

fn skip_marker_present(e: &GameEngine, object: u32) -> bool {
    let generation = e
        .state
        .zone_change_generation
        .get(&object)
        .copied()
        .unwrap_or(0);
    e.state.skip_next_untap.contains(&(object, generation))
}

fn advance_upkeep_to_main1(engine: &mut GameEngine) {
    pass_both_players(engine);
    pass_both_players(engine);
    assert_eq!(engine.state.turn_step, tricerules_core::TurnStep::Main1);
}

#[test]
fn q182_heroic_extensions_cast_at_exact_costs_with_printed_bodies() {
    for (index, case) in heroic_extension_cases().iter().enumerate() {
        let mut e = engine(182_050_000 + index as u64);
        let card = cast_permanent(&mut e, 0, case.id, case.mana);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(card_types(&e, card), case.types.to_vec(), "{}", case.id);
        assert_eq!(
            card_keywords(&e, card),
            case.keywords.to_vec(),
            "{}",
            case.id
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
        assert!(e.state.pending_triggers.is_empty());
    }
}

#[test]
fn q182_heroic_extensions_reject_underfunded_casts_atomically() {
    for (index, case) in heroic_extension_cases().iter().enumerate() {
        let mut e = engine(182_051_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, underfunded(case.mana));
        let before = pool(&e);
        let hand_before = e.state.players[0].hand.len();
        let lib_before = e.state.players[0].library.len();
        let slot = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{}: underfunded cast rejected",
            case.id
        );
        assert_eq!(pool(&e), before, "{}: no mana spent", case.id);
        assert_eq!(e.state.objects[&card].zone, Zone::Hand, "{}", case.id);
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{}", case.id);
        assert_eq!(e.state.players[0].library.len(), lib_before, "{}", case.id);
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
    }
}

#[test]
fn q182_heroic_extensions_ignore_non_targeting_opponent_and_other_spells() {
    for (index, case) in heroic_extension_cases().iter().enumerate() {
        let mut e = engine(182_052_000 + index as u64 * 10);
        let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let grave_target = inject_graveyard_card(&mut e, 0, "grizzly_bears");
        let card = cast_permanent(&mut e, 0, case.id, case.mana);
        let hand0 = e.state.players[0].hand.len();
        let lib0 = e.state.players[0].library.len();
        cast_to_stack(
            &mut e,
            0,
            "lightning_bolt",
            mana(0, 0, 0, 1, 0, 0),
            target_player(1),
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power), Some(case.toughness)),
            "{}: no bonus for a spell aimed elsewhere",
            case.id
        );
        assert_eq!(counter_count(&e, card), 0, "{}", case.id);
        assert_eq!(counter_count(&e, own_bear), 0, "{}", case.id);
        assert_eq!(e.state.objects[&grave_target].zone, Zone::Graveyard);
        assert_eq!(e.state.players[1].life, 17, "{}", case.id);
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[0].hand.len(), hand0, "{}", case.id);
        assert_eq!(e.state.players[0].library.len(), lib0, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);

        let mut e = engine(182_052_001 + index as u64 * 10);
        let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opp_other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let grave_target = inject_graveyard_card(&mut e, 0, "grizzly_bears");
        let card = cast_permanent(&mut e, 0, case.id, case.mana);
        let hand0 = e.state.players[0].hand.len();
        let lib0 = e.state.players[0].library.len();
        e.apply_scenario_command(0, &pass())
            .expect("pass priority to the opponent");
        cast_to_stack(
            &mut e,
            1,
            "giant_growth",
            mana(0, 0, 0, 0, 1, 0),
            target_object(card),
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power + 3), Some(case.toughness + 3)),
            "{}: opponent's targeting spell resolves without a heroic trigger",
            case.id
        );
        assert_eq!(counter_count(&e, card), 0, "{}", case.id);
        assert_eq!(counter_count(&e, own_bear), 0, "{}", case.id);
        assert!(e.state.combat.is_none());
        assert_eq!(
            e.state.objects[&grave_target].zone,
            Zone::Graveyard,
            "{}",
            case.id
        );
        assert!(!e.state.objects[&opp_other].tapped, "{}", case.id);
        assert!(!zone_view_rules_annotation_labels(&mut e, 1, opp_other)
            .iter()
            .any(|label| label == "Can't block"));
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert_eq!(e.state.players[0].hand.len(), hand0, "{}", case.id);
        assert_eq!(e.state.players[0].library.len(), lib0, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
    }
}

#[test]
fn q182_heroic_extensions_fire_once_per_seeds_of_strength_naming_the_hero_thrice() {
    for (index, case) in heroic_extension_cases().iter().enumerate() {
        let mut e = engine(182_053_000 + index as u64);
        let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opp_chosen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let opp_other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let grave_target = inject_graveyard_card(&mut e, 0, "grizzly_bears");
        let top = seat_on_top(&mut e, 0, &["storm_crow"]);
        let card = cast_permanent(&mut e, 0, case.id, case.mana);
        let seeds = inject_card_into_hand(&mut e, 0, "seeds_of_strength");
        give_mana(&mut e, 0, mana(1, 0, 0, 0, 1, 0));
        let slot = hand_index_for_card(&e, 0, "seeds_of_strength");
        let targets: Vec<TargetRef> = (0..3)
            .map(|group_index| TargetRef {
                object_id: card,
                group_index,
                ..Default::default()
            })
            .collect();
        e.apply_scenario_command(0, &cast_spell(slot, targets))
            .expect("cast Seeds of Strength naming the hero three times");
        answer_heroic_target_if_needed(&mut e, case.id, opp_chosen, grave_target);
        let scry_prompts = resolve_stack_with_scry(&mut e, false);
        assert_eq!(
            scry_prompts,
            usize::from(case.id == "battlewise_hoplite"),
            "{}: exactly one heroic scry at most",
            case.id
        );
        let (power, toughness) = match case.id {
            "phalanx_leader" => (5, 5),
            "battlewise_hoplite" => (6, 6),
            "arena_athlete" => (5, 4),
            "wavecrash_triton" => (4, 7),
            "tethmos_high_priest" => (5, 6),
            other => panic!("unknown heroic case {other}"),
        };
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(power), Some(toughness)),
            "{}: one +3/+3 from three references",
            case.id
        );
        assert_eq!(
            counter_count(&e, card),
            u32::from(matches!(case.id, "phalanx_leader" | "battlewise_hoplite")),
            "{}: one counter, never three",
            case.id
        );
        assert_eq!(
            counter_count(&e, own_bear),
            u32::from(case.id == "phalanx_leader"),
            "{}",
            case.id
        );
        assert_eq!(
            (e.effective_power(own_bear), e.effective_toughness(own_bear)),
            (
                Some(2 + u32::from(case.id == "phalanx_leader")),
                Some(2 + u32::from(case.id == "phalanx_leader"))
            ),
            "{}",
            case.id
        );
        match case.id {
            "arena_athlete" => {
                assert!(zone_view_rules_annotation_labels(&mut e, 1, opp_chosen)
                    .iter()
                    .any(|label| label == "Can't block"));
                assert!(!zone_view_rules_annotation_labels(&mut e, 1, opp_other)
                    .iter()
                    .any(|label| label == "Can't block"));
            }
            "wavecrash_triton" => {
                assert!(e.state.objects[&opp_chosen].tapped);
                assert!(skip_marker_present(&e, opp_chosen));
                assert!(!e.state.objects[&opp_other].tapped);
                assert!(!skip_marker_present(&e, opp_other));
            }
            "tethmos_high_priest" => {
                assert_eq!(e.state.objects[&grave_target].zone, Zone::Battlefield);
                assert_eq!(
                    (
                        e.effective_power(grave_target),
                        e.effective_toughness(grave_target)
                    ),
                    (Some(2), Some(2))
                );
            }
            "battlewise_hoplite" => {
                assert_eq!(e.state.players[0].library.front().copied(), Some(top[0]));
            }
            "phalanx_leader" => {}
            other => panic!("unknown heroic case {other}"),
        }
        assert_eq!(e.state.objects[&seeds].zone, Zone::Graveyard);
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert_eq!(e.state.objects[&opp_other].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q182_heroic_extensions_do_not_retrigger_for_a_twincast_copy() {
    for (index, case) in heroic_extension_cases().iter().enumerate() {
        let mut e = engine(182_054_000 + index as u64);
        let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opp_chosen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let opp_other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let grave_target = inject_graveyard_card(&mut e, 0, "grizzly_bears");
        let top = seat_on_top(&mut e, 0, &["storm_crow"]);
        let card = cast_permanent(&mut e, 0, case.id, case.mana);
        let growth = cast_to_stack(
            &mut e,
            0,
            "giant_growth",
            mana(0, 0, 0, 0, 1, 0),
            target_object(card),
        );
        answer_heroic_target_if_needed(&mut e, case.id, opp_chosen, grave_target);
        cast_to_stack(
            &mut e,
            0,
            "twincast",
            mana(0, 2, 0, 0, 0, 0),
            stack_target(growth),
        );
        let batch = pass_both_players_with_batch(&mut e);
        let choice = resolve_to_choice(&mut e, batch);
        assert_eq!(
            choice.deciding_player_id, 0,
            "the copier chooses new targets"
        );
        e.apply_scenario_command(0, &submit_resolution_choice(vec![card]))
            .expect("the copy keeps targeting the hero");
        let scry_prompts = resolve_stack_with_scry(&mut e, false);
        assert_eq!(
            scry_prompts,
            usize::from(case.id == "battlewise_hoplite"),
            "{}: only the original cast triggers once",
            case.id
        );
        let (power, toughness) = match case.id {
            "phalanx_leader" => (8, 8),
            "battlewise_hoplite" => (9, 9),
            "arena_athlete" => (8, 7),
            "wavecrash_triton" => (7, 10),
            "tethmos_high_priest" => (8, 9),
            other => panic!("unknown heroic case {other}"),
        };
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(power), Some(toughness)),
            "{}: both Giant Growths resolve plus one heroic effect",
            case.id
        );
        assert_eq!(
            counter_count(&e, card),
            u32::from(matches!(case.id, "phalanx_leader" | "battlewise_hoplite")),
            "{}: a copied spell adds no heroic trigger",
            case.id
        );
        assert_eq!(
            counter_count(&e, own_bear),
            u32::from(case.id == "phalanx_leader"),
            "{}",
            case.id
        );
        match case.id {
            "arena_athlete" => {
                assert!(zone_view_rules_annotation_labels(&mut e, 1, opp_chosen)
                    .iter()
                    .any(|label| label == "Can't block"));
                assert!(!zone_view_rules_annotation_labels(&mut e, 1, opp_other)
                    .iter()
                    .any(|label| label == "Can't block"));
            }
            "wavecrash_triton" => {
                assert!(e.state.objects[&opp_chosen].tapped);
                assert!(skip_marker_present(&e, opp_chosen));
                assert!(!e.state.objects[&opp_other].tapped);
                assert!(!skip_marker_present(&e, opp_other));
            }
            "tethmos_high_priest" => {
                assert_eq!(e.state.objects[&grave_target].zone, Zone::Battlefield);
            }
            "battlewise_hoplite" => {
                assert_eq!(e.state.players[0].library.front().copied(), Some(top[0]));
            }
            "phalanx_leader" => {}
            other => panic!("unknown heroic case {other}"),
        }
        assert_eq!(e.state.objects[&growth].zone, Zone::Graveyard);
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q182_heroic_extensions_still_resolve_before_a_countered_targeting_spell() {
    for (index, case) in heroic_extension_cases().iter().enumerate() {
        let mut e = engine(182_055_000 + index as u64);
        let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opp_chosen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let opp_other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let grave_target = inject_graveyard_card(&mut e, 0, "grizzly_bears");
        let top = seat_on_top(&mut e, 0, &["storm_crow"]);
        let card = cast_permanent(&mut e, 0, case.id, case.mana);
        let growth = cast_to_stack(
            &mut e,
            0,
            "giant_growth",
            mana(0, 0, 0, 0, 1, 0),
            target_object(card),
        );
        answer_heroic_target_if_needed(&mut e, case.id, opp_chosen, grave_target);
        e.apply_scenario_command(0, &pass())
            .expect("pass to the opponent");
        cast_to_stack(
            &mut e,
            1,
            "counterspell",
            mana(0, 2, 0, 0, 0, 0),
            stack_target(growth),
        );
        let scry_prompts = resolve_stack_with_scry(&mut e, false);
        assert_eq!(
            scry_prompts,
            usize::from(case.id == "battlewise_hoplite"),
            "{}: one scry prompt at most",
            case.id
        );
        assert_eq!(e.state.objects[&growth].zone, Zone::Graveyard);
        let (power, toughness) = match case.id {
            "phalanx_leader" => (2, 2),
            "battlewise_hoplite" => (3, 3),
            "arena_athlete" => (2, 1),
            "wavecrash_triton" => (1, 4),
            "tethmos_high_priest" => (2, 3),
            other => panic!("unknown heroic case {other}"),
        };
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(power), Some(toughness)),
            "{}: countered Giant Growth adds no bonus; heroic still applied",
            case.id
        );
        assert_eq!(
            counter_count(&e, card),
            u32::from(matches!(case.id, "phalanx_leader" | "battlewise_hoplite")),
            "{}",
            case.id
        );
        assert_eq!(
            counter_count(&e, own_bear),
            u32::from(case.id == "phalanx_leader"),
            "{}",
            case.id
        );
        match case.id {
            "arena_athlete" => {
                assert!(zone_view_rules_annotation_labels(&mut e, 1, opp_chosen)
                    .iter()
                    .any(|label| label == "Can't block"));
                assert!(!zone_view_rules_annotation_labels(&mut e, 1, opp_other)
                    .iter()
                    .any(|label| label == "Can't block"));
            }
            "wavecrash_triton" => {
                assert!(e.state.objects[&opp_chosen].tapped);
                assert!(skip_marker_present(&e, opp_chosen));
                assert!(!e.state.objects[&opp_other].tapped);
                assert!(!skip_marker_present(&e, opp_other));
            }
            "tethmos_high_priest" => {
                assert_eq!(e.state.objects[&grave_target].zone, Zone::Battlefield);
            }
            "battlewise_hoplite" => {
                assert_eq!(e.state.players[0].library.front().copied(), Some(top[0]));
            }
            "phalanx_leader" => {}
            other => panic!("unknown heroic case {other}"),
        }
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q182_battlewise_hoplite_heroic_counter_precedes_private_scry_keep_or_bottom() {
    for (index, bottom) in [false, true].into_iter().enumerate() {
        let mut e = engine(182_056_000 + index as u64);
        let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears", "hill_giant"]);
        let card = cast_permanent(&mut e, 0, "battlewise_hoplite", mana(1, 1, 0, 0, 0, 0));
        let lib_before = e.state.players[0].library.len();
        cast_to_stack(
            &mut e,
            0,
            "giant_growth",
            mana(0, 0, 0, 0, 1, 0),
            target_object(card),
        );
        let batch = pass_both_players_with_batch(&mut e);
        let choice = find_resolution_choice(&batch).expect("heroic scry choice parks");
        assert_eq!(
            choice.choice_kind(),
            tricerules_proto::ruled::v1::ChoiceKind::LibraryTop
        );
        assert_eq!(choice.deciding_player_id, 0);
        assert_eq!((choice.min, choice.max), (0, 1));
        assert_eq!(choice.candidate_object_ids, vec![top[0]]);
        assert!(choice.public_reveal.is_none(), "scry is a private look");
        assert_eq!(
            counter_count(&e, card),
            1,
            "the +1/+1 counter applies before the scry prompt"
        );
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(3), Some(3)),
            "the counter is already applied while scry is pending"
        );
        let library_before = e.state.players[0].library.clone();
        assert!(
            e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0], top[1]]))
                .is_err(),
            "more than one card is an illegal scry selection"
        );
        assert_eq!(e.state.players[0].library, library_before);
        assert!(e.state.pending_resolution.is_some());
        let selected = if bottom { vec![top[0]] } else { vec![] };
        e.apply_scenario_command(0, &submit_resolution_choice(selected))
            .expect("answer the scry 1 choice");
        if bottom {
            assert_eq!(e.state.players[0].library.back().copied(), Some(top[0]));
            assert_eq!(e.state.players[0].library.front().copied(), Some(top[1]));
        } else {
            assert_eq!(e.state.players[0].library.front().copied(), Some(top[0]));
        }
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(3), Some(3)),
            "Giant Growth has not resolved while scry was pending"
        );
        assert!(e
            .state
            .stack
            .iter()
            .any(|item| item.card_id == "giant_growth"));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(6), Some(6)),
            "Giant Growth resolves after the counter and scry"
        );
        assert_eq!(e.state.players[0].library.len(), lib_before);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
        assert!(e.state.stack.is_empty());
        assert!(e.state.pending_triggers.is_empty());
        assert!(e.state.pending_resolution.is_none());
    }
}

#[test]
fn q182_arena_athlete_heroic_restricts_chosen_opponent_creature_and_expires() {
    let mut e = engine(182_057_001);
    let card = cast_permanent(&mut e, 0, "arena_athlete", mana(0, 0, 0, 1, 0, 1));
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let chosen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    cast_to_stack(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(card),
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    for rejected in [
        target_object(own),
        target_object(artifact),
        target_object(99_999),
        target_player(1),
    ] {
        assert!(
            e.apply_scenario_command(0, &choose_trigger_target(rejected))
                .is_err(),
            "Arena Athlete's heroic target must be a creature an opponent controls"
        );
    }
    e.apply_scenario_command(0, &choose_trigger_target(target_object(chosen)))
        .expect("choose the opponent-controlled creature");
    pass_both_players(&mut e);
    assert!(
        zone_view_rules_annotation_labels(&mut e, 1, chosen).contains(&"Can't block".to_string())
    );
    assert!(
        !zone_view_rules_annotation_labels(&mut e, 1, other).contains(&"Can't block".to_string())
    );
    assert!(!zone_view_rules_annotation_labels(&mut e, 0, own).contains(&"Can't block".to_string()));
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(2), Some(1)),
        "Giant Growth has not resolved yet"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(5), Some(4))
    );
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    attack_and_reach_blockers(&mut e, &[attacker]);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(!legal
        .legal_block_pairs
        .iter()
        .any(|pair| pair.attacker_id == attacker && pair.blocker_id == chosen));
    assert!(legal
        .legal_block_pairs
        .iter()
        .any(|pair| pair.attacker_id == attacker && pair.blocker_id == other));
    assert!(e
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: chosen,
            }]),
        )
        .is_err());
    assert!(e
        .state
        .combat
        .as_ref()
        .expect("combat")
        .attacking
        .contains(&attacker));

    let mut e = engine(182_057_002);
    let _card = cast_permanent(&mut e, 0, "arena_athlete", mana(0, 0, 0, 1, 0, 1));
    let chosen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_to_stack(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(_card),
    );
    e.apply_scenario_command(0, &choose_trigger_target(target_object(chosen)))
        .expect("choose the opponent creature");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        zone_view_rules_annotation_labels(&mut e, 1, chosen).contains(&"Can't block".to_string())
    );
    end_active_turn(&mut e, 0);
    assert!(
        !zone_view_rules_annotation_labels(&mut e, 1, chosen).contains(&"Can't block".to_string())
    );
}

#[test]
fn q182_arena_athlete_heroic_resolving_after_a_block_keeps_the_blocker_in_combat() {
    let mut e = engine(182_058_001);
    let card = cast_permanent(&mut e, 0, "arena_athlete", mana(0, 0, 0, 1, 0, 1));
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareBlockers
    );
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("declare the blocker");
    assert!(e.state.combat.as_ref().expect("combat").blockers[&attacker].contains(&blocker));
    cast_to_stack(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(card),
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(target_object(blocker)))
        .expect("target the already-blocking creature");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&blocker].zone,
        Zone::Battlefield,
        "the already-blocking creature stays on the battlefield"
    );
    assert!(
        e.state.combat.as_ref().expect("combat").blockers[&attacker].contains(&blocker),
        "the declared block is unchanged after the restriction resolves"
    );
    assert!(
        zone_view_rules_annotation_labels(&mut e, 1, blocker).contains(&"Can't block".to_string())
    );
}

#[test]
fn q182_wavecrash_triton_heroic_taps_target_and_skips_only_its_next_untap() {
    let mut e = engine(182_059_001);
    let card = cast_permanent(&mut e, 0, "wavecrash_triton", mana(0, 1, 0, 0, 0, 2));
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let chosen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    cast_to_stack(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(card),
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    for rejected in [
        target_object(own),
        target_object(artifact),
        target_object(99_999),
        target_player(1),
    ] {
        assert!(
            e.apply_scenario_command(0, &choose_trigger_target(rejected))
                .is_err(),
            "Wavecrash Triton's heroic target must be a creature an opponent controls"
        );
    }
    e.apply_scenario_command(0, &choose_trigger_target(target_object(chosen)))
        .expect("choose the opponent creature");
    pass_both_players(&mut e);
    assert!(e.state.objects[&chosen].tapped);
    assert!(skip_marker_present(&e, chosen));
    assert!(zone_view_rules_annotation_labels(&mut e, 1, chosen)
        .contains(&"Doesn't untap during its controller's next untap step".to_string()));
    assert!(!e.state.objects[&other].tapped);
    assert!(!skip_marker_present(&e, other));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(4), Some(7))
    );
    end_active_turn(&mut e, 0);
    assert_eq!(e.state.active_player_id(), 1);
    assert!(
        e.state.objects[&chosen].tapped,
        "chosen creature skips its controller's next untap step"
    );
    advance_to_main1_from_game_start(&mut e);
    end_active_turn(&mut e, 1);
    assert_eq!(e.state.active_player_id(), 0);
    advance_to_main1_from_game_start(&mut e);
    end_active_turn(&mut e, 0);
    assert_eq!(e.state.active_player_id(), 1);
    assert!(
        !e.state.objects[&chosen].tapped,
        "the skip expires and the creature untaps in the following untap step"
    );
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q182_wavecrash_triton_already_tapped_target_and_controller_change() {
    // An already-tapped target is legal and still skips its controller's next untap step.
    let mut e = engine(182_060_001);
    let card = cast_permanent(&mut e, 0, "wavecrash_triton", mana(0, 1, 0, 0, 0, 2));
    let chosen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.state.objects.get_mut(&chosen).expect("target").tapped = true;
    cast_to_stack(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(card),
    );
    e.apply_scenario_command(0, &choose_trigger_target(target_object(chosen)))
        .expect("already-tapped opponent creature is legal");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&chosen].tapped);
    assert!(skip_marker_present(&e, chosen));
    end_active_turn(&mut e, 0);
    assert_eq!(e.state.active_player_id(), 1);
    assert!(
        e.state.objects[&chosen].tapped,
        "an already-tapped target still skips the next untap step"
    );

    // The skip follows the creature rather than its original controller.
    let mut e = engine(182_061_001);
    let card = cast_permanent(&mut e, 0, "wavecrash_triton", mana(0, 1, 0, 0, 0, 2));
    let _other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let chosen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_to_stack(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(card),
    );
    e.apply_scenario_command(0, &choose_trigger_target(target_object(chosen)))
        .expect("choose the opponent creature");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&chosen].tapped);
    assert!(skip_marker_present(&e, chosen));
    e.state.players[1]
        .battlefield
        .retain(|&object_id| object_id != chosen);
    e.state.players[0].battlefield.push(chosen);
    let object = e.state.objects.get_mut(&chosen).expect("target");
    object.base_controller = 0;
    object.controller = 0;
    end_active_turn(&mut e, 0);
    assert!(e.state.objects[&chosen].tapped);
    assert_eq!(
        e.state.skip_next_untap.len(),
        1,
        "the original controller's untap does not consume the skip on a permanent controlled by the other player"
    );
    advance_upkeep_to_main1(&mut e);
    end_active_turn(&mut e, 1);
    assert!(e.state.objects[&chosen].tapped);
    assert!(
        e.state.skip_next_untap.is_empty(),
        "the skip is consumed during the new controller's next untap step"
    );
}

#[test]
fn q182_wavecrash_triton_stale_target_fizzles() {
    let mut e = engine(182_062_001);
    let card = cast_permanent(&mut e, 0, "wavecrash_triton", mana(0, 1, 0, 0, 0, 2));
    let chosen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_to_stack(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(card),
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(target_object(chosen)))
        .expect("choose target");
    move_permanent_to_graveyard(&mut e, 1, chosen);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&chosen].zone, Zone::Graveyard);
    assert!(!e.state.objects[&other].tapped);
    assert!(!skip_marker_present(&e, other));
    assert!(!skip_marker_present(&e, chosen));
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(4), Some(7))
    );
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q182_tethmos_high_priest_x_card_is_zero_mana_value_and_stale_target_fizzles() {
    // Pinned 2018-12-07: {X} in a graveyard card's mana cost counts as 0; Wan Shi Tong has {X}{U}{U}
    // and is therefore a legal mana-value-2-or-less target.
    let mut e = engine(182_063_001);
    let card = cast_permanent(&mut e, 0, "tethmos_high_priest", mana(1, 0, 0, 0, 0, 2));
    let x_card = inject_graveyard_card(&mut e, 0, "wan_shi_tong,_librarian");
    let hand_before = e.state.players[0].hand.len();
    cast_to_stack(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(card),
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(target_object(x_card)))
        .expect("{X} in the graveyard mana cost counts as zero");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&x_card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(x_card), e.effective_toughness(x_card)),
        (Some(1), Some(1))
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "X = 0 draws no cards from Wan Shi Tong"
    );
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(5), Some(6))
    );
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());

    // A target that leaves the graveyard in response makes the trigger resolve without returning
    // anything.
    let mut e = engine(182_063_002);
    let card = cast_permanent(&mut e, 0, "tethmos_high_priest", mana(1, 0, 0, 0, 0, 2));
    let target = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    cast_to_stack(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(card),
    );
    e.apply_scenario_command(0, &choose_trigger_target(target_object(target)))
        .expect("choose the graveyard creature");
    e.state.players[0]
        .graveyard
        .retain(|object_id| *object_id != target);
    e.state.players[0].hand.push(target);
    e.state.objects.get_mut(&target).expect("target").zone = Zone::Hand;
    *e.state.zone_change_generation.entry(target).or_insert(0) += 1;
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Hand,
        "a stale graveyard target is not returned to the battlefield"
    );
    assert!(!e.state.players[0].battlefield.contains(&target));
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(5), Some(6))
    );
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

// ============================================================================
// q182-03-keyword-only-creatures
// ============================================================================

struct KeywordOnlyCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    supertypes: &'static [&'static str],
    types: &'static [&'static str],
    keywords: &'static [Keyword],
    landwalks: &'static [&'static str],
    protections: &'static [ProtectionQuality],
    colors: &'static [Color],
}

fn keyword_only_cases() -> [KeywordOnlyCase; 7] {
    [
        KeywordOnlyCase {
            id: "mirri,_cat_warrior",
            mana: mana(0, 0, 0, 0, 2, 1),
            power: 2,
            toughness: 3,
            supertypes: &["Legendary"],
            types: &["Creature", "Cat", "Warrior"],
            keywords: &[Keyword::FirstStrike, Keyword::Vigilance],
            landwalks: &["Forest"],
            protections: &[],
            colors: &[Color::Green],
        },
        KeywordOnlyCase {
            id: "stalker_hag",
            mana: mana(0, 0, 2, 0, 1, 0),
            power: 3,
            toughness: 2,
            supertypes: &[],
            types: &["Creature", "Hag"],
            keywords: &[],
            landwalks: &["Swamp", "Forest"],
            protections: &[],
            colors: &[Color::Black, Color::Green],
        },
        KeywordOnlyCase {
            id: "rograkh,_son_of_rohgahh",
            mana: mana(0, 0, 0, 0, 0, 0),
            power: 0,
            toughness: 1,
            supertypes: &["Legendary"],
            types: &["Creature", "Kobold", "Warrior"],
            keywords: &[
                Keyword::FirstStrike,
                Keyword::Menace,
                Keyword::Trample,
                Keyword::Partner,
            ],
            landwalks: &[],
            protections: &[],
            colors: &[Color::Red],
        },
        KeywordOnlyCase {
            id: "azorius_first-wing",
            mana: mana(1, 1, 0, 0, 0, 0),
            power: 2,
            toughness: 2,
            supertypes: &[],
            types: &["Creature", "Griffin"],
            keywords: &[Keyword::Flying],
            landwalks: &[],
            protections: &[ProtectionQuality::CardType(ProtectionCardType::Enchantment)],
            colors: &[Color::White, Color::Blue],
        },
        KeywordOnlyCase {
            id: "horizon_drake",
            mana: mana(0, 2, 0, 0, 0, 1),
            power: 3,
            toughness: 1,
            supertypes: &[],
            types: &["Creature", "Drake"],
            keywords: &[Keyword::Flying],
            landwalks: &[],
            protections: &[ProtectionQuality::CardType(ProtectionCardType::Land)],
            colors: &[Color::Blue],
        },
        KeywordOnlyCase {
            id: "righteous_avengers",
            mana: mana(1, 0, 0, 0, 0, 4),
            power: 3,
            toughness: 1,
            supertypes: &[],
            types: &["Creature", "Human", "Soldier"],
            keywords: &[],
            landwalks: &["Plains"],
            protections: &[],
            colors: &[Color::White],
        },
        KeywordOnlyCase {
            id: "zodiac_rooster",
            mana: mana(0, 0, 0, 0, 1, 1),
            power: 2,
            toughness: 1,
            supertypes: &[],
            types: &["Creature", "Bird"],
            keywords: &[],
            landwalks: &["Plains"],
            protections: &[],
            colors: &[Color::Green],
        },
    ]
}

#[test]
fn q182_keyword_only_creatures_cast_at_exact_costs_with_printed_characteristics() {
    for (index, case) in keyword_only_cases().iter().enumerate() {
        let mut e = engine(182_070_000 + index as u64);
        let opp_hand = e.state.players[1].hand.clone();
        let opp_lib = e.state.players[1].library.clone();
        let card = cast_permanent(&mut e, 0, case.id, case.mana);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        let characteristics = e.characteristics(card).expect("characteristics");
        assert_eq!(
            characteristics.supertypes,
            case.supertypes.to_vec(),
            "{}",
            case.id
        );
        assert_eq!(characteristics.types, case.types.to_vec(), "{}", case.id);
        assert_eq!(
            characteristics.keywords,
            case.keywords.to_vec(),
            "{}",
            case.id
        );
        assert_eq!(characteristics.colors, case.colors.to_vec(), "{}", case.id);
        assert_eq!(
            characteristics.evasions,
            case.landwalks
                .iter()
                .map(|subtype| Evasion::Landwalk {
                    land_subtype: (*subtype).to_string(),
                })
                .collect::<Vec<_>>(),
            "{}",
            case.id
        );
        assert_eq!(
            characteristics.protections,
            case.protections.to_vec(),
            "{}",
            case.id
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
        assert_eq!(e.state.players[1].hand, opp_hand, "{}", case.id);
        assert_eq!(e.state.players[1].library, opp_lib, "{}", case.id);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q182_stalker_hag_accepts_every_black_green_hybrid_payment() {
    for (index, payment) in [
        mana(0, 0, 3, 0, 0, 0),
        mana(0, 0, 0, 0, 3, 0),
        mana(0, 0, 2, 0, 1, 0),
        mana(0, 0, 1, 0, 2, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(182_071_000 + index as u64);
        let card = cast_permanent(&mut e, 0, "stalker_hag", payment);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "hybrid payment consumed");
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(3), Some(2))
        );
        assert_eq!(
            e.characteristics(card).expect("characteristics").colors,
            vec![Color::Black, Color::Green]
        );
    }
    let mut e = engine(182_071_100);
    let card = inject_card_into_hand(&mut e, 0, "stalker_hag");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 1, 0));
    let slot = hand_index_for_card(&e, 0, "stalker_hag");
    assert!(e
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e), (0, 0, 1, 0, 1, 0));
    assert!(e.state.stack.is_empty());
}

fn landwalk_two_attackers_to_declare_blockers(e: &mut GameEngine, card_id: &str) -> (u32, u32) {
    let landwalker = inject_creature_on_battlefield(e, 0, card_id);
    let vanilla = inject_creature_on_battlefield(e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(0, &declare_attackers(vec![landwalker, vanilla]))
        .expect("declare attackers");
    pass_both_players(e);
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareBlockers
    );
    (landwalker, vanilla)
}

#[test]
fn q182_keyword_only_landwalk_creatures_evade_only_the_defenders_matching_land() {
    let landwalk_pairs = [
        ("mirri,_cat_warrior", "Forest"),
        ("stalker_hag", "Swamp"),
        ("stalker_hag", "Forest"),
        ("righteous_avengers", "Plains"),
        ("zodiac_rooster", "Plains"),
    ];
    for (index, (card_id, subtype)) in landwalk_pairs.into_iter().enumerate() {
        let land = subtype.to_lowercase();
        let mut e = engine(182_072_000 + index as u64 * 10);
        let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let _land = inject_permanent_on_battlefield(&mut e, 1, &land);
        let (attacker, vanilla) = landwalk_two_attackers_to_declare_blockers(&mut e, card_id);
        assert!(
            !legal_block_pair(&mut e, 1, attacker, blocker),
            "{card_id}: {subtype}walk attacker is not offered as blockable"
        );
        assert!(
            legal_block_pair(&mut e, 1, vanilla, blocker),
            "{card_id}: ordinary attacker remains blockable"
        );
        let err = e
            .apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: attacker,
                    blocker_id: blocker,
                }]),
            )
            .expect_err("matching landwalk must reject a block");
        assert!(err.to_string().contains("evasion"), "{card_id}: {err}");
        assert!(!e.state.combat.as_ref().expect("combat").blockers_declared);
    }
    // A wrong land on the defender or a matching land controlled only by the attacker does not
    // activate landwalk.
    for (index, card_id) in [
        "mirri,_cat_warrior",
        "stalker_hag",
        "righteous_avengers",
        "zodiac_rooster",
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(182_073_000 + index as u64 * 10);
        let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let _wrong = inject_permanent_on_battlefield(&mut e, 1, "island");
        let (attacker, _vanilla) = landwalk_two_attackers_to_declare_blockers(&mut e, card_id);
        assert!(
            legal_block_pair(&mut e, 1, attacker, blocker),
            "{card_id}: a wrong basic land does not enable landwalk"
        );
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .expect("wrong-land block is legal");

        let land = match card_id {
            "mirri,_cat_warrior" => "forest",
            "stalker_hag" => "swamp",
            _ => "plains",
        };
        let mut e = engine(182_073_100 + index as u64 * 10);
        let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let _own_land = inject_permanent_on_battlefield(&mut e, 0, land);
        let (attacker, _vanilla) = landwalk_two_attackers_to_declare_blockers(&mut e, card_id);
        assert!(
            legal_block_pair(&mut e, 1, attacker, blocker),
            "{card_id}: only the defending player's land counts"
        );
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .expect("block without a defending matching land is legal");
    }
}

#[test]
fn q182_mirri_cat_warrior_first_strike_kills_a_blocker_before_return_damage() {
    let mut e = engine(182_074_001);
    let mirri = inject_creature_on_battlefield(&mut e, 0, "mirri,_cat_warrior");
    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![mirri]))
        .expect("declare Mirri");
    assert!(!e.state.objects[&mirri].tapped, "vigilance");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareBlockers
    );
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: mirri,
            blocker_id: blocker,
        }]),
    )
    .expect("block Mirri without a Forest");
    e.apply_scenario_command(0, &pass())
        .expect("active pass blockers");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass blockers");
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::FirstStrikeDamage
    );
    assert_eq!(
        e.state.objects[&blocker].zone,
        Zone::Graveyard,
        "first-strike combat damage kills the 2/2 blocker"
    );
    assert_eq!(e.state.objects[&mirri].damage, 0);
    assert_eq!(e.state.players[1].life, 20);
    pass_both_players(&mut e);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e
        .state
        .objects
        .get(&blocker)
        .is_none_or(|object| object.zone != Zone::Battlefield));
    assert!(!e.state.objects[&mirri].tapped);
}

#[test]
fn q182_rograkh_zero_cost_red_kobold_has_menace_first_strike_and_trample() {
    let mut e = engine(182_075_001);
    let rograkh = cast_permanent(&mut e, 0, "rograkh,_son_of_rohgahh", mana(0, 0, 0, 0, 0, 0));
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    assert_eq!(
        (e.effective_power(rograkh), e.effective_toughness(rograkh)),
        (Some(0), Some(1))
    );
    let characteristics = e.characteristics(rograkh).expect("characteristics");
    assert_eq!(characteristics.supertypes, vec!["Legendary"]);
    assert_eq!(characteristics.types, vec!["Creature", "Kobold", "Warrior"]);
    assert_eq!(characteristics.colors, vec![Color::Red]);
    assert_eq!(
        characteristics.keywords,
        vec![
            Keyword::FirstStrike,
            Keyword::Menace,
            Keyword::Trample,
            Keyword::Partner
        ]
    );
    assert!(e.effective_has_keyword(rograkh, Keyword::Partner));

    let mut e = engine(182_075_002);
    let rograkh = inject_creature_with_stats(&mut e, 0, "rograkh,_son_of_rohgahh", 0, 1);
    assert_eq!(
        (e.effective_power(rograkh), e.effective_toughness(rograkh)),
        (Some(0), Some(1))
    );
    cast_to_stack(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(rograkh),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(rograkh), e.effective_toughness(rograkh)),
        (Some(3), Some(4))
    );
    let first = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 1, 1);
    let second = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 1, 1);
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![rograkh]))
        .expect("declare Rograkh");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareBlockers
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: rograkh,
                blocker_id: first,
            }]),
        )
        .is_err(),
        "a single blocker is illegal against menace"
    );
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareBlockers
    );
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![
            BlockPair {
                attacker_id: rograkh,
                blocker_id: first,
            },
            BlockPair {
                attacker_id: rograkh,
                blocker_id: second,
            },
        ]),
    )
    .expect("two blockers satisfy menace");
    e.apply_scenario_command(0, &pass())
        .expect("active pass blockers");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass blockers");
    assert!(
        e.state
            .combat
            .as_ref()
            .expect("combat")
            .assign_combat_damage_phase
    );
    e.apply_scenario_command(
        0,
        &assign_combat_damage_cmd_with_player(rograkh, vec![(first, 1), (second, 1)], 1),
    )
    .expect("assign one lethal damage to each 1/1 blocker and one trample damage to the player");
    assert_eq!(
        e.state.players[1].life, 19,
        "trample excess reaches the player"
    );
    assert_eq!(e.state.objects[&first].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&second].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&rograkh].damage, 0,
        "first strike kills before return damage"
    );
    assert_eq!(e.state.objects[&rograkh].zone, Zone::Battlefield);
}

#[test]
fn q182_azorius_first_wing_flying_and_protection_from_enchantments() {
    let mut e = engine(182_076_001);
    inject_card_into_hand(&mut e, 0, "azorius_first-wing");
    give_mana(&mut e, 0, mana(1, 1, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "azorius_first-wing");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Azorius First-Wing");
    resolve_entire_stack_two_player(&mut e);
    let azorius = battlefield_object_for_card(&e, 0, "azorius_first-wing");
    let characteristics = e.characteristics(azorius).expect("characteristics");
    assert_eq!(characteristics.keywords, vec![Keyword::Flying]);
    assert_eq!(
        characteristics.protections,
        vec![ProtectionQuality::CardType(ProtectionCardType::Enchantment)]
    );
    assert_eq!(e.state.objects[&azorius].zone, Zone::Battlefield);

    // An Aura spell cannot target it, while the same Aura can target another creature.
    let rancor = inject_card_into_hand(&mut e, 0, "rancor");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 0));
    let rancor_slot = hand_index_for_card(&e, 0, "rancor");
    assert!(
        e.apply_scenario_command(0, &cast_spell(rancor_slot, target_object(azorius)))
            .is_err(),
        "protection from enchantments forbids Aura spells from targeting it"
    );
    assert_eq!(e.state.objects[&rancor].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(
        e.apply_scenario_command(
            0,
            &cast_spell(hand_index_for_card(&e, 0, "rancor"), target_object(other)),
        )
        .is_ok(),
        "the same Aura legally targets an unprotected creature"
    );
    resolve_entire_stack_two_player(&mut e);

    // Flying: a ground blocker cannot block, while a flying non-enchantment creature can.
    let mut e = engine(182_076_002);
    let azorius = inject_creature_on_battlefield(&mut e, 0, "azorius_first-wing");
    let ground = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let falcon = inject_creature_with_stats(&mut e, 1, "duskrider_falcon", 1, 1);
    let lucent = inject_creature_with_stats(&mut e, 1, "lucent_liminid", 3, 3);
    let vanilla = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![azorius, vanilla]))
        .expect("declare attackers");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareBlockers
    );
    assert!(!legal_block_pair(&mut e, 1, azorius, ground));
    assert!(legal_block_pair(&mut e, 1, azorius, falcon));
    assert!(!legal_block_pair(&mut e, 1, azorius, lucent));
    assert!(legal_block_pair(&mut e, 1, vanilla, lucent));
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: azorius,
                blocker_id: lucent,
            }]),
        )
        .is_err(),
        "an enchantment creature cannot block the protected creature"
    );

    // Damage from an enchantment creature is prevented while damage from a non-enchantment
    // creature is not.
    let mut e = engine(182_076_003);
    let lucent = inject_creature_with_stats(&mut e, 0, "lucent_liminid", 3, 3);
    let azorius = inject_creature_with_stats(&mut e, 1, "azorius_first-wing", 2, 2);
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![lucent]))
        .expect("declare Lucent Liminid");
    pass_both_players(&mut e);
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: lucent,
            blocker_id: azorius,
        }]),
    )
    .expect("Azorius First-Wing blocks the enchantment creature");
    e.apply_scenario_command(0, &pass())
        .expect("active pass blockers");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass blockers");
    assert_eq!(
        e.state.objects[&azorius].damage, 0,
        "damage from an enchantment source is prevented"
    );
    assert_eq!(e.state.objects[&azorius].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&lucent].damage, 2,
        "the non-enchantment protected creature still deals damage"
    );
    assert_eq!(e.state.objects[&lucent].zone, Zone::Battlefield);

    // Protection from enchantments does not protect against a creature that is merely enchanted.
    let mut e = engine(182_076_004);
    let azorius = inject_creature_with_stats(&mut e, 0, "azorius_first-wing", 2, 2);
    let falcon = inject_creature_with_stats(&mut e, 1, "duskrider_falcon", 1, 1);
    cast_to_stack(
        &mut e,
        0,
        "flight",
        mana(0, 1, 0, 0, 0, 0),
        target_object(falcon),
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(!e
        .characteristics(falcon)
        .expect("characteristics")
        .types
        .contains(&"Enchantment".to_string()));
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![azorius]))
        .expect("declare Azorius First-Wing");
    pass_both_players(&mut e);
    assert!(
        legal_block_pair(&mut e, 1, azorius, falcon),
        "an enchanted creature that is not an enchantment can block"
    );
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: azorius,
            blocker_id: falcon,
        }]),
    )
    .expect("declare the enchanted creature as blocker");
    e.apply_scenario_command(0, &pass())
        .expect("active pass blockers");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass blockers");
    assert_eq!(
        e.state.objects[&azorius].damage, 1,
        "damage from an enchanted non-enchantment creature is not prevented"
    );
    assert_eq!(e.state.objects[&azorius].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&falcon].zone, Zone::Graveyard);
}

#[test]
fn q182_azorius_first_wing_rejects_an_enchantment_ability_target() {
    let mut e = engine(182_077_001);
    let azorius = inject_creature_on_battlefield(&mut e, 1, "azorius_first-wing");
    let legal_target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.state.objects.get_mut(&azorius).expect("azorius").tapped = true;
    e.state.objects.get_mut(&legal_target).expect("bear").tapped = true;
    let seal = cast_to_stack(&mut e, 0, "seal_away", mana(1, 0, 0, 0, 0, 1), vec![]);
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&seal].zone, Zone::Battlefield);
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(target_object(azorius)))
            .is_err(),
        "an ability of an enchantment cannot target the protected creature"
    );
    e.apply_scenario_command(0, &choose_trigger_target(target_object(legal_target)))
        .expect("the enchantment can target an unprotected tapped creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&azorius].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&legal_target].zone, Zone::Exile);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q182_horizon_drake_flying_and_protection_from_lands() {
    let mut e = engine(182_078_001);
    let drake = cast_permanent(&mut e, 0, "horizon_drake", mana(0, 2, 0, 0, 0, 1));
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    assert_eq!(
        (e.effective_power(drake), e.effective_toughness(drake)),
        (Some(3), Some(1))
    );
    let characteristics = e.characteristics(drake).expect("characteristics");
    assert_eq!(characteristics.keywords, vec![Keyword::Flying]);
    assert_eq!(
        characteristics.protections,
        vec![ProtectionQuality::CardType(ProtectionCardType::Land)]
    );

    // Flying stops a ground blocker; protection from lands stops a land ability from targeting it.
    let mut e = engine(182_078_002);
    let drake = inject_creature_with_stats(&mut e, 0, "horizon_drake", 3, 1);
    let vanilla = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let ground = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![drake, vanilla]))
        .expect("declare attackers");
    pass_both_players(&mut e);
    assert!(!legal_block_pair(&mut e, 1, drake, ground));
    assert!(legal_block_pair(&mut e, 1, vanilla, ground));
    assert!(e
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: drake,
                blocker_id: ground,
            }]),
        )
        .is_err());

    // A land's triggered ability (including the controller's own Teetering Peaks) cannot target it.
    let mut e = engine(182_078_003);
    let drake = inject_creature_with_stats(&mut e, 0, "horizon_drake", 3, 1);
    let own_creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "teetering_peaks");
    let slot = hand_index_for_card(&e, 0, "teetering_peaks");
    e.apply_scenario_command(0, &play_land(slot))
        .expect("play Teetering Peaks");
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(target_object(drake)))
            .is_err(),
        "a land's triggered ability cannot target the protected creature"
    );
    e.apply_scenario_command(0, &choose_trigger_target(target_object(own_creature)))
        .expect("the land can target another creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.effective_power(drake), Some(3));
    assert_eq!(e.effective_power(own_creature), Some(4));

    // A land's activated ability cannot target it either.
    let mut e = engine(182_078_004);
    let drake = inject_creature_with_stats(&mut e, 0, "horizon_drake", 3, 1);
    let stronghold = inject_permanent_on_battlefield(&mut e, 0, "slayers_stronghold");
    give_mana(&mut e, 0, mana(1, 0, 0, 1, 0, 0));
    let before = pool(&e);
    assert!(
        apply_ability(&mut e, 0, stronghold, 1, target_object(drake)).is_err(),
        "an activated ability of a land cannot target the protected creature"
    );
    assert_eq!(pool(&e), before);
    assert!(e.state.stack.is_empty());
    assert_eq!(
        (e.effective_power(drake), e.effective_toughness(drake)),
        (Some(3), Some(1))
    );

    // Combat damage from a land creature is prevented.
    let mut e = engine(182_078_005);
    let arbor = inject_creature_with_stats(&mut e, 0, "dryad_arbor", 1, 1);
    let drake = inject_creature_with_stats(&mut e, 1, "horizon_drake", 3, 1);
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![arbor]))
        .expect("declare Dryad Arbor");
    pass_both_players(&mut e);
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: arbor,
            blocker_id: drake,
        }]),
    )
    .expect("Horizon Drake blocks Dryad Arbor");
    e.apply_scenario_command(0, &pass())
        .expect("active pass blockers");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass blockers");
    assert_eq!(
        e.state.objects[&drake].damage, 0,
        "combat damage from a land creature is prevented"
    );
    assert_eq!(e.state.objects[&drake].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&arbor].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);

    // A land creature that has flying still cannot block the protected creature.
    let mut e = engine(182_078_006);
    let drake = inject_creature_with_stats(&mut e, 0, "horizon_drake", 3, 1);
    let vanilla = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let arbor = inject_creature_with_stats(&mut e, 1, "dryad_arbor", 1, 1);
    cast_to_stack(
        &mut e,
        0,
        "flight",
        mana(0, 1, 0, 0, 0, 0),
        target_object(arbor),
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(arbor, Keyword::Flying));
    assert!(e
        .characteristics(arbor)
        .expect("characteristics")
        .types
        .contains(&"Land".to_string()));
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![drake, vanilla]))
        .expect("declare attackers");
    pass_both_players(&mut e);
    assert!(!legal_block_pair(&mut e, 1, drake, arbor));
    assert!(legal_block_pair(&mut e, 1, vanilla, arbor));
    assert!(e
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: drake,
                blocker_id: arbor,
            }]),
        )
        .is_err());
}

#[test]
fn q182_targeted_heroic_triggers_are_removed_when_no_legal_target_exists() {
    for (index, (id, mana_gift)) in [
        ("arena_athlete", mana(0, 0, 0, 1, 0, 1)),
        ("wavecrash_triton", mana(0, 1, 0, 0, 0, 2)),
        ("tethmos_high_priest", mana(1, 0, 0, 0, 0, 2)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(182_062_500 + index as u64);
        let card = cast_permanent(&mut e, 0, id, mana_gift);
        cast_to_stack(
            &mut e,
            0,
            "giant_growth",
            mana(0, 0, 0, 0, 1, 0),
            target_object(card),
        );
        assert!(
            e.state.pending_triggers.is_empty(),
            "{id}: a mandatory trigger with no legal target is not put on the stack"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (
                Some(match id {
                    "arena_athlete" => 5,
                    "wavecrash_triton" => 4,
                    _ => 5,
                }),
                Some(match id {
                    "arena_athlete" => 4,
                    "wavecrash_triton" => 7,
                    _ => 6,
                }),
            ),
            "{id}: Giant Growth still resolves"
        );
        assert!(e.state.stack.is_empty(), "{id}");
        assert!(e.state.pending_triggers.is_empty(), "{id}");
        assert!(e.state.pending_resolution.is_none(), "{id}");
        assert_eq!(e.state.players[0].life, 20, "{id}");
        assert_eq!(e.state.players[1].life, 20, "{id}");
    }
}

#[test]
fn q182_landcycling_discard_triggers_a_shipped_cycle_or_discard_observer() {
    // Hekma Sentinels prints "Whenever you cycle or discard a card, this creature gets +1/+1
    // until end of turn." Cycling (including landcycling) discards as a cost, so the same
    // discard trigger observes the hand-zone landcycling activation once per cycled card.
    for (card_index, case) in typecycling_cases().iter().enumerate() {
        for ability in 0..2u32 {
            let mut e = engine(182_042_500 + card_index as u64 * 10 + u64::from(ability));
            let observer = cast_permanent(&mut e, 0, "hekma_sentinels", mana(0, 1, 0, 0, 0, 2));
            assert_eq!(
                (e.effective_power(observer), e.effective_toughness(observer)),
                (Some(2), Some(3)),
                "Hekma Sentinels printed 2/3 body"
            );
            let matching_basic = [
                ("Swamp", "swamp"),
                ("Mountain", "mountain"),
                ("Forest", "forest"),
                ("Plains", "plains"),
                ("Island", "island"),
            ]
            .into_iter()
            .find(|(subtype, _)| *subtype == case.subtypes[ability as usize])
            .expect("basic land")
            .1;
            let top = seat_on_top(&mut e, 0, &[matching_basic]);
            let source = inject_card_into_hand(&mut e, 0, case.id);
            give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
            e.apply_scenario_command(0, &hand_ability(&e, source, ability))
                .unwrap_or_else(|error| {
                    panic!(
                        "{} ability {ability}: activate landcycling: {error:?}",
                        case.id
                    )
                });
            assert_eq!(
                e.state.objects[&source].zone,
                Zone::Graveyard,
                "{}: landcycling discard cost is paid",
                case.id
            );
            assert_eq!(
                e.state
                    .stack
                    .iter()
                    .filter(|item| item.is_triggered)
                    .count(),
                1,
                "{} ability {ability}: one discard trigger per cycled card",
                case.id
            );
            assert!(
                e.state.stack.last().expect("stack item").is_triggered,
                "{}: the discard trigger is above the landcycling ability",
                case.id
            );
            let _ = pass_both_players_with_batch(&mut e);
            assert_eq!(
                (e.effective_power(observer), e.effective_toughness(observer)),
                (Some(3), Some(4)),
                "{} ability {ability}: the observer pump resolves once before the search",
                case.id
            );
            let batch = pass_both_players_with_batch(&mut e);
            let choice = find_resolution_choice(&batch).expect("private library search");
            assert_eq!(choice.deciding_player_id, 0, "{}", case.id);
            assert!(choice.candidate_object_ids.contains(&top[0]));
            let completed = e
                .apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
                .expect("choose the matching basic land");
            assert!(
                completed.events.iter().any(|event| matches!(
                    &event.ev,
                    Some(Ev::CardsRevealed(reveal))
                        if reveal.cards.len() == 1 && reveal.cards[0].object_id == top[0]
                )),
                "{}: the found land is revealed",
                case.id
            );
            assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);
            assert_eq!(
                (e.effective_power(observer), e.effective_toughness(observer)),
                (Some(3), Some(4)),
                "{}: only one pump trigger resolved",
                case.id
            );
            assert!(e.state.stack.is_empty(), "{}", case.id);
            assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
            assert!(e.state.pending_resolution.is_none(), "{}", case.id);
        }
    }
}
