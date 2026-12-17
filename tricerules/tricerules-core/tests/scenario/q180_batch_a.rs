//! Actual-card scenarios for the queue-v180 three-family batch.
//!
//! * `q180-01-etb-gain-life-per-controlled`: Speakeasy Server, Goldnight Redeemer,
//!   Filigree Angel, Aven Gagglemaster, Archway Angel.
//! * `q180-02-etb-graveyard-return`: Eternal Witness, Sanctum Gargoyle, Treasure Hunter,
//!   Cartographer, Stoic Builder, Mnemonic Wall.
//! * `q180-03-etb-untap`: Sparring Mummy, Hyrax Tower Scout, Breaching Hippocamp,
//!   Corridor Monitor.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 603.6a (entry triggers), 603.3d/115.1 (trigger targets), 119.3 (life gain), 608.2b
//! (stale/illegal targets), 608.2h (resolution-time counts), 400.7 (zone changes), 701.26
//! (untap) and 702.8a (flash).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{ChooseTriggerTarget, ResolutionChoiceDecision, RuledCommand};

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("forest", &[])]);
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
    let p = &e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn underfunded(mut mana: ManaGift) -> ManaGift {
    if mana.c > 0 {
        mana.c -= 1;
    } else if mana.w > 0 {
        mana.w -= 1;
    } else if mana.u > 0 {
        mana.u -= 1;
    } else if mana.b > 0 {
        mana.b -= 1;
    } else if mana.r > 0 {
        mana.r -= 1;
    } else if mana.g > 0 {
        mana.g -= 1;
    }
    mana
}

fn choose_trigger_target(targets: Vec<tricerules_proto::ruled::v1::TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

fn cast_from_hand(e: &mut GameEngine, player: i32, card_id: &str, mana: ManaGift) -> u32 {
    let card = inject_card_into_hand(e, player as usize, card_id);
    give_mana(e, player, mana);
    let slot = hand_index_for_card(e, player as usize, card_id);
    semantic::accepted(e, player, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(e);
    card
}

/// Cast a creature spell and resolve only the spell so its targeted entry trigger is parked for
/// announcement. Mandatory and optional entry triggers with targets both park here.
fn cast_to_parked_etb(e: &mut GameEngine, card_id: &str, mana: ManaGift) -> u32 {
    let card = inject_card_into_hand(e, 0, card_id);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card_id);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    pass_both_players(e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Battlefield,
        "{card_id}: enters the battlefield"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "{card_id}: entry trigger parked"
    );
    card
}

/// Cast a creature spell and resolve only the spell, leaving an untargeted mandatory entry
/// trigger on the stack.
fn cast_to_stack_etb(e: &mut GameEngine, card_id: &str, mana: ManaGift) -> u32 {
    let card = inject_card_into_hand(e, 0, card_id);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card_id);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    pass_both_players(e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Battlefield,
        "{card_id}: enters the battlefield"
    );
    assert_eq!(e.state.stack.len(), 1, "{card_id}: entry trigger on stack");
    card
}

fn cast_instant_at(e: &mut GameEngine, player: i32, card_id: &str, mana: ManaGift, target: u32) {
    inject_card_into_hand(e, player as usize, card_id);
    give_mana(e, player, mana);
    let slot = hand_index_for_card(e, player as usize, card_id);
    semantic::accepted(e, player, &cast_spell(slot, target_object(target)));
}

fn resolve_parked_trigger(e: &mut GameEngine) {
    resolve_entire_stack_two_player(e);
}

fn answer_optional(e: &mut GameEngine, decision: ResolutionChoiceDecision) {
    if e.state.pending_resolution.is_some() {
        answer_optional_triggered_ability_choice(e, decision);
    }
}

fn tap_object(e: &mut GameEngine, oid: u32) {
    e.state.objects.get_mut(&oid).expect("object").tapped = true;
}

fn card_keywords(e: &GameEngine, card: u32) -> Vec<Keyword> {
    e.characteristics(card)
        .expect("card characteristics")
        .keywords
}

fn assert_untap_preservation(
    e: &GameEngine,
    permanents: &[u32],
    hand0: usize,
    lib0: usize,
    hand1: usize,
    lib1: usize,
) {
    for &oid in permanents {
        assert_eq!(
            e.state.objects[&oid].zone,
            Zone::Battlefield,
            "permanent {oid} remains on the battlefield"
        );
    }
    assert_eq!(e.state.players[0].hand.len(), hand0, "controller hand size");
    assert_eq!(
        e.state.players[0].library.len(),
        lib0,
        "controller library size"
    );
    assert_eq!(e.state.players[1].hand.len(), hand1, "opponent hand size");
    assert_eq!(
        e.state.players[1].library.len(),
        lib1,
        "opponent library size"
    );
}

// ============================================================================
// q180-01-etb-gain-life-per-controlled
// ============================================================================

struct GainLifeCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    gain: i32,
}

fn gain_life_cases() -> [GainLifeCase; 5] {
    [
        GainLifeCase {
            id: "speakeasy_server",
            mana: ManaGift {
                w: 1,
                c: 4,
                ..Default::default()
            },
            power: 3,
            toughness: 3,
            gain: 2,
        },
        GainLifeCase {
            id: "goldnight_redeemer",
            mana: ManaGift {
                w: 2,
                c: 4,
                ..Default::default()
            },
            power: 4,
            toughness: 4,
            gain: 6,
        },
        GainLifeCase {
            id: "filigree_angel",
            mana: ManaGift {
                w: 2,
                u: 1,
                c: 5,
                ..Default::default()
            },
            power: 4,
            toughness: 4,
            gain: 9,
        },
        GainLifeCase {
            id: "aven_gagglemaster",
            mana: ManaGift {
                w: 2,
                c: 3,
                ..Default::default()
            },
            power: 4,
            toughness: 3,
            gain: 6,
        },
        GainLifeCase {
            id: "archway_angel",
            mana: ManaGift {
                w: 1,
                c: 5,
                ..Default::default()
            },
            power: 3,
            toughness: 4,
            gain: 4,
        },
    ]
}

fn setup_gain_life_board(e: &mut GameEngine, id: &str) {
    match id {
        "speakeasy_server" => {
            inject_creature_on_battlefield(e, 0, "grizzly_bears");
            inject_creature_on_battlefield(e, 0, "grizzly_bears");
            inject_permanent_on_battlefield(e, 0, "sol_ring");
            inject_creature_on_battlefield(e, 1, "grizzly_bears");
        }
        "goldnight_redeemer" => {
            for _ in 0..3 {
                inject_creature_on_battlefield(e, 0, "grizzly_bears");
            }
            inject_creature_on_battlefield(e, 1, "grizzly_bears");
            inject_creature_on_battlefield(e, 1, "grizzly_bears");
            inject_permanent_on_battlefield(e, 1, "sol_ring");
        }
        "filigree_angel" => {
            inject_permanent_on_battlefield(e, 0, "sol_ring");
            inject_permanent_on_battlefield(e, 0, "darksteel_relic");
            inject_creature_on_battlefield(e, 0, "grizzly_bears");
            inject_permanent_on_battlefield(e, 1, "sol_ring");
            inject_permanent_on_battlefield(e, 1, "darksteel_relic");
        }
        "aven_gagglemaster" => {
            inject_creature_on_battlefield(e, 0, "windborn_muse");
            inject_creature_on_battlefield(e, 0, "windborn_muse");
            inject_creature_on_battlefield(e, 0, "grizzly_bears");
            inject_creature_on_battlefield(e, 1, "windborn_muse");
            inject_creature_on_battlefield(e, 1, "grizzly_bears");
        }
        "archway_angel" => {
            inject_permanent_on_battlefield(e, 0, "simic_guildgate");
            inject_permanent_on_battlefield(e, 0, "azorius_guildgate");
            inject_permanent_on_battlefield(e, 0, "forest");
            inject_permanent_on_battlefield(e, 1, "simic_guildgate");
            inject_permanent_on_battlefield(e, 1, "forest");
        }
        other => panic!("unknown gain-life case {other}"),
    }
}

#[test]
fn q180_canary_gain_life_simplest_speakeasy_server_gains_one_per_other_creature() {
    let mut e = engine(180_010_001);
    inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let card = cast_from_hand(
        &mut e,
        0,
        "speakeasy_server",
        ManaGift {
            w: 1,
            c: 4,
            ..Default::default()
        },
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(3), Some(3)),
        "printed 3/3 body"
    );
    assert_eq!(card_keywords(&e, card), vec![Keyword::Flying]);
    assert_eq!(
        e.state.players[0].life, 22,
        "one life for each of two other controlled creatures; source itself is not counted"
    );
    assert_eq!(e.state.players[1].life, 20, "opponent life unchanged");
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.players[0].library.len(), library_before);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q180_canary_gain_life_hardest_filigree_angel_gains_three_per_artifact_including_itself() {
    let mut e = engine(180_010_002);
    inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_permanent_on_battlefield(&mut e, 1, "darksteel_relic");
    let card = cast_from_hand(
        &mut e,
        0,
        "filigree_angel",
        ManaGift {
            w: 2,
            u: 1,
            c: 5,
            ..Default::default()
        },
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(4), Some(4)),
        "printed 4/4 body"
    );
    assert_eq!(card_keywords(&e, card), vec![Keyword::Flying]);
    let types: Vec<String> = e
        .characteristics(card)
        .expect("characteristics")
        .types
        .to_vec();
    assert_eq!(types, vec!["Artifact", "Creature", "Angel"]);
    assert_eq!(
        e.state.players[0].life, 26,
        "three life for each of two controlled artifacts, including Filigree Angel itself"
    );
    assert_eq!(
        e.state.players[1].life, 20,
        "opponent artifact and life excluded"
    );
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
}

#[test]
fn q180_gain_life_cards_cast_at_exact_costs_and_count_printed_controller_scope() {
    for (index, case) in gain_life_cases().iter().enumerate() {
        let mut e = engine(180_011_000 + index as u64);
        setup_gain_life_board(&mut e, case.id);
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();
        let opp_hand_before = e.state.players[1].hand.len();
        let opp_library_before = e.state.players[1].library.len();
        let card = cast_from_hand(&mut e, 0, case.id, case.mana);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            card_keywords(&e, card),
            vec![Keyword::Flying],
            "{}: printed keyword",
            case.id
        );
        assert_eq!(
            e.state.players[0].life,
            20 + case.gain,
            "{}: printed controlled-permanent count and coefficient",
            case.id
        );
        assert_eq!(e.state.players[1].life, 20, "{}: opponent life", case.id);
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{}", case.id);
        assert_eq!(
            e.state.players[0].library.len(),
            library_before,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.players[1].hand.len(),
            opp_hand_before,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.players[1].library.len(),
            opp_library_before,
            "{}",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q180_gain_life_cards_reject_underfunded_casts_without_gaining_life() {
    for (index, case) in gain_life_cases().iter().enumerate() {
        let mut e = engine(180_012_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, underfunded(case.mana));
        let before = pool(&e);
        let slot = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{}: underfunded cast rejected",
            case.id
        );
        assert_eq!(pool(&e), before, "{}: no mana spent", case.id);
        assert_eq!(e.state.objects[&card].zone, Zone::Hand, "{}", case.id);
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
    }
}

#[test]
fn q180_gain_life_cards_count_at_resolution_and_include_self_where_printed() {
    // Speakeasy Server: kill one other creature before the entry trigger resolves.
    {
        let mut e = engine(180_013_001);
        let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let _server = cast_to_stack_etb(
            &mut e,
            "speakeasy_server",
            ManaGift {
                w: 1,
                c: 4,
                ..Default::default()
            },
        );
        cast_instant_at(
            &mut e,
            0,
            "murder",
            ManaGift {
                b: 2,
                c: 1,
                ..Default::default()
            },
            bear,
        );
        pass_both_players(&mut e);
        assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.players[0].life, 21,
            "only one other creature remains at resolution"
        );
        assert!(e.state.stack.is_empty());
    }
    // Goldnight Redeemer: same resolution-time other-creature count with coefficient two.
    {
        let mut e = engine(180_013_002);
        let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let _redeemer = cast_to_stack_etb(
            &mut e,
            "goldnight_redeemer",
            ManaGift {
                w: 2,
                c: 4,
                ..Default::default()
            },
        );
        cast_instant_at(
            &mut e,
            0,
            "murder",
            ManaGift {
                b: 2,
                c: 1,
                ..Default::default()
            },
            bear,
        );
        pass_both_players(&mut e);
        assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.players[0].life, 22,
            "one other creature times two life at resolution"
        );
        assert!(e.state.stack.is_empty());
    }
    // Filigree Angel: remove the Angel before resolution; it no longer counts itself.
    {
        let mut e = engine(180_013_003);
        inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
        let angel = cast_to_stack_etb(
            &mut e,
            "filigree_angel",
            ManaGift {
                w: 2,
                u: 1,
                c: 5,
                ..Default::default()
            },
        );
        cast_instant_at(
            &mut e,
            0,
            "murder",
            ManaGift {
                b: 2,
                c: 1,
                ..Default::default()
            },
            angel,
        );
        pass_both_players(&mut e);
        assert_eq!(e.state.objects[&angel].zone, Zone::Graveyard);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.players[0].life, 23,
            "only the remaining artifact is counted at resolution"
        );
        assert!(e.state.stack.is_empty());
    }
    // Aven Gagglemaster: remove the Gagglemaster before resolution; only the other flier counts.
    {
        let mut e = engine(180_013_004);
        inject_creature_on_battlefield(&mut e, 0, "windborn_muse");
        inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let aven = cast_to_stack_etb(
            &mut e,
            "aven_gagglemaster",
            ManaGift {
                w: 2,
                c: 3,
                ..Default::default()
            },
        );
        cast_instant_at(
            &mut e,
            0,
            "murder",
            ManaGift {
                b: 2,
                c: 1,
                ..Default::default()
            },
            aven,
        );
        pass_both_players(&mut e);
        assert_eq!(e.state.objects[&aven].zone, Zone::Graveyard);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.players[0].life, 22,
            "only the remaining controlled flier is counted at resolution"
        );
        assert!(e.state.stack.is_empty());
    }
}

// ============================================================================
// q180-02-etb-graveyard-return
// ============================================================================

struct ReturnCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
    target_card: &'static str,
    other_card: &'static str,
    wrong_own_card: Option<&'static str>,
    opponent_card: &'static str,
}

fn return_cases() -> [ReturnCase; 6] {
    [
        ReturnCase {
            id: "eternal_witness",
            mana: ManaGift {
                g: 2,
                c: 1,
                ..Default::default()
            },
            power: 2,
            toughness: 1,
            keywords: &[],
            target_card: "lightning_bolt",
            other_card: "grizzly_bears",
            wrong_own_card: None,
            opponent_card: "grizzly_bears",
        },
        ReturnCase {
            id: "sanctum_gargoyle",
            mana: ManaGift {
                w: 1,
                c: 3,
                ..Default::default()
            },
            power: 2,
            toughness: 3,
            keywords: &[Keyword::Flying],
            target_card: "marble_chalice",
            other_card: "grizzly_bears",
            wrong_own_card: Some("grizzly_bears"),
            opponent_card: "sol_ring",
        },
        ReturnCase {
            id: "treasure_hunter",
            mana: ManaGift {
                w: 1,
                c: 2,
                ..Default::default()
            },
            power: 2,
            toughness: 2,
            keywords: &[],
            target_card: "darksteel_relic",
            other_card: "grizzly_bears",
            wrong_own_card: Some("grizzly_bears"),
            opponent_card: "sol_ring",
        },
        ReturnCase {
            id: "cartographer",
            mana: ManaGift {
                g: 1,
                c: 2,
                ..Default::default()
            },
            power: 2,
            toughness: 2,
            keywords: &[],
            target_card: "forest",
            other_card: "sol_ring",
            wrong_own_card: Some("sol_ring"),
            opponent_card: "forest",
        },
        ReturnCase {
            id: "stoic_builder",
            mana: ManaGift {
                g: 1,
                c: 2,
                ..Default::default()
            },
            power: 2,
            toughness: 3,
            keywords: &[],
            target_card: "forest",
            other_card: "sol_ring",
            wrong_own_card: Some("sol_ring"),
            opponent_card: "forest",
        },
        ReturnCase {
            id: "mnemonic_wall",
            mana: ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
            power: 0,
            toughness: 4,
            keywords: &[Keyword::Defender],
            target_card: "regrowth",
            other_card: "grizzly_bears",
            wrong_own_card: Some("grizzly_bears"),
            opponent_card: "lightning_bolt",
        },
    ]
}

#[test]
fn q180_canary_graveyard_return_simplest_treasure_hunter_returns_artifact_card() {
    let mut e = engine(180_020_001);
    let own_artifact = inject_graveyard_card(&mut e, 0, "sol_ring");
    let own_creature = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opp_artifact = inject_graveyard_card(&mut e, 1, "darksteel_relic");
    let card = cast_to_parked_etb(
        &mut e,
        "treasure_hunter",
        ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(target_object(opp_artifact)))
            .is_err(),
        "opponent graveyard is not legal"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(target_object(own_creature)))
            .is_err(),
        "nonartifact graveyard card is not legal"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(target_object(own_artifact)))
        .expect("choose own artifact card");
    resolve_parked_trigger(&mut e);
    answer_optional(&mut e, ResolutionChoiceDecision::SelectBranch);
    assert_eq!(e.state.objects[&own_artifact].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&own_artifact));
    assert_eq!(e.state.objects[&own_creature].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q180_canary_graveyard_return_hardest_eternal_witness_returns_any_own_graveyard_card() {
    let mut e = engine(180_020_002);
    let own_instant = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let own_creature = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opp_card = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    let card = cast_to_parked_etb(
        &mut e,
        "eternal_witness",
        ManaGift {
            g: 2,
            c: 1,
            ..Default::default()
        },
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(target_object(opp_card)))
            .is_err(),
        "opponent graveyard is not legal"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(target_object(own_instant)))
        .expect("choose any own graveyard card");
    resolve_parked_trigger(&mut e);
    answer_optional(&mut e, ResolutionChoiceDecision::SelectBranch);
    assert_eq!(e.state.objects[&own_instant].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&own_instant));
    assert_eq!(e.state.objects[&own_creature].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_card].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(2), Some(1)),
        "printed 2/1 body"
    );
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q180_graveyard_return_cards_cast_at_exact_costs_and_return_matching_card_types() {
    for (index, case) in return_cases().iter().enumerate() {
        let mut e = engine(180_021_000 + index as u64);
        let target = inject_graveyard_card(&mut e, 0, case.target_card);
        let other = inject_graveyard_card(&mut e, 0, case.other_card);
        let opponent = inject_graveyard_card(&mut e, 1, case.opponent_card);
        let hand_before = e.state.players[0].hand.len();
        let opp_hand_before = e.state.players[1].hand.len();
        let card = cast_to_parked_etb(&mut e, case.id, case.mana);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            card_keywords(&e, card),
            case.keywords.to_vec(),
            "{}: printed keywords",
            case.id
        );
        assert!(
            e.apply_scenario_command(0, &choose_trigger_target(target_object(opponent)))
                .is_err(),
            "{}: opponent graveyard rejected",
            case.id
        );
        if let Some(wrong) = case.wrong_own_card {
            let wrong_oid = if wrong == case.other_card {
                other
            } else {
                inject_graveyard_card(&mut e, 0, wrong)
            };
            assert!(
                e.apply_scenario_command(0, &choose_trigger_target(target_object(wrong_oid)))
                    .is_err(),
                "{}: wrong card type rejected",
                case.id
            );
        }
        assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.id);
        e.apply_scenario_command(0, &choose_trigger_target(target_object(target)))
            .unwrap_or_else(|error| panic!("{}: choose legal target: {error:?}", case.id));
        resolve_parked_trigger(&mut e);
        answer_optional(&mut e, ResolutionChoiceDecision::SelectBranch);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Hand,
            "{}: chosen card returned",
            case.id
        );
        assert!(e.state.players[0].hand.contains(&target), "{}", case.id);
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before + 1,
            "{}: exact hand gain",
            case.id
        );
        assert_eq!(e.state.objects[&other].zone, Zone::Graveyard, "{}", case.id);
        assert_eq!(
            e.state.objects[&opponent].zone,
            Zone::Graveyard,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
        assert_eq!(
            e.state.players[1].hand.len(),
            opp_hand_before,
            "{}: opponent hand unchanged",
            case.id
        );
    }
}

#[test]
fn q180_graveyard_return_cards_may_decline_optional_return() {
    let cases = [
        ("eternal_witness", "grizzly_bears"),
        ("sanctum_gargoyle", "sol_ring"),
        ("treasure_hunter", "sol_ring"),
        ("cartographer", "forest"),
        ("stoic_builder", "forest"),
        ("mnemonic_wall", "lightning_bolt"),
    ];
    for (index, (id, target_card)) in cases.iter().enumerate() {
        let mut e = engine(180_022_000 + index as u64);
        let target = inject_graveyard_card(&mut e, 0, target_card);
        let hand_before = e.state.players[0].hand.len();
        let card = cast_to_parked_etb(
            &mut e,
            id,
            match *id {
                "eternal_witness" => ManaGift {
                    g: 2,
                    c: 1,
                    ..Default::default()
                },
                "sanctum_gargoyle" => ManaGift {
                    w: 1,
                    c: 3,
                    ..Default::default()
                },
                "treasure_hunter" => ManaGift {
                    w: 1,
                    c: 2,
                    ..Default::default()
                },
                "cartographer" | "stoic_builder" => ManaGift {
                    g: 1,
                    c: 2,
                    ..Default::default()
                },
                "mnemonic_wall" => ManaGift {
                    u: 1,
                    c: 4,
                    ..Default::default()
                },
                _ => unreachable!(),
            },
        );
        e.apply_scenario_command(0, &choose_trigger_target(target_object(target)))
            .unwrap_or_else(|error| panic!("{id}: choose target: {error:?}"));
        resolve_parked_trigger(&mut e);
        answer_optional(&mut e, ResolutionChoiceDecision::Decline);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Graveyard,
            "{id}: declining leaves the card in the graveyard"
        );
        assert!(
            !e.state.players[0].hand.contains(&target),
            "{id}: no card returned on decline"
        );
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{id}");
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield, "{id}");
        assert!(e.state.stack.is_empty(), "{id}");
        assert!(e.state.pending_triggers.is_empty(), "{id}");
        assert!(e.state.pending_resolution.is_none(), "{id}");
    }
}

#[test]
fn q180_graveyard_return_cards_fizzle_on_stale_target() {
    let mut e = engine(180_023_001);
    let artifact = inject_graveyard_card(&mut e, 0, "sol_ring");
    let hunter = cast_to_parked_etb(
        &mut e,
        "treasure_hunter",
        ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &choose_trigger_target(target_object(artifact)))
        .expect("choose the artifact card");
    cast_instant_at(
        &mut e,
        0,
        "purify_the_grave",
        ManaGift {
            w: 1,
            ..Default::default()
        },
        artifact,
    );
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&artifact].zone,
        Zone::Exile,
        "response exiles the announced graveyard target"
    );
    resolve_entire_stack_two_player(&mut e);
    answer_optional(&mut e, ResolutionChoiceDecision::SelectBranch);
    assert_eq!(
        e.state.objects[&artifact].zone,
        Zone::Exile,
        "stale target is not returned"
    );
    assert!(!e.state.players[0].hand.contains(&artifact));
    assert_eq!(e.state.objects[&hunter].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q180_graveyard_return_cards_reject_underfunded_casts() {
    for (index, case) in return_cases().iter().enumerate() {
        let mut e = engine(180_024_000 + index as u64);
        let grave_card = inject_graveyard_card(&mut e, 0, "sol_ring");
        let card = inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, underfunded(case.mana));
        let before = pool(&e);
        let slot = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{}: underfunded cast rejected",
            case.id
        );
        assert_eq!(pool(&e), before, "{}: no mana spent", case.id);
        assert_eq!(e.state.objects[&card].zone, Zone::Hand, "{}", case.id);
        assert_eq!(
            e.state.objects[&grave_card].zone,
            Zone::Graveyard,
            "{}: graveyard untouched",
            case.id
        );
        assert_eq!(
            e.state.players[0].graveyard.len(),
            1,
            "{}: no graveyard change",
            case.id
        );
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q180_eternal_witness_returns_each_own_graveyard_card_type() {
    for (index, card_id) in ["grizzly_bears", "forest", "lightning_bolt"]
        .iter()
        .enumerate()
    {
        let mut e = engine(180_024_010 + index as u64);
        let target = inject_graveyard_card(&mut e, 0, card_id);
        let distractor = inject_graveyard_card(&mut e, 0, "regrowth");
        let witness = cast_to_parked_etb(
            &mut e,
            "eternal_witness",
            ManaGift {
                g: 2,
                c: 1,
                ..Default::default()
            },
        );
        e.apply_scenario_command(0, &choose_trigger_target(target_object(target)))
            .unwrap_or_else(|error| panic!("{card_id}: any own card type is legal: {error:?}"));
        resolve_parked_trigger(&mut e);
        answer_optional(&mut e, ResolutionChoiceDecision::SelectBranch);
        assert_eq!(e.state.objects[&target].zone, Zone::Hand, "{card_id}");
        assert!(e.state.players[0].hand.contains(&target), "{card_id}");
        assert_eq!(
            e.state.objects[&distractor].zone,
            Zone::Graveyard,
            "{card_id}: other card untouched"
        );
        assert_eq!(e.state.objects[&witness].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty(), "{card_id}");
        assert!(e.state.pending_triggers.is_empty(), "{card_id}");
        assert!(e.state.pending_resolution.is_none(), "{card_id}");
    }
}

#[test]
fn q180_eternal_witness_can_return_the_reanimating_spell() {
    let mut e = engine(180_024_020);
    let witness = inject_graveyard_card(&mut e, 0, "eternal_witness");
    inject_card_into_hand(&mut e, 0, "zombify");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "zombify");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(witness)));
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&witness].zone, Zone::Battlefield);
    assert_eq!(e.state.pending_triggers.len(), 1);
    let zombify = e.state.players[0]
        .graveyard
        .iter()
        .copied()
        .find(|oid| e.state.objects[oid].card_id == "zombify")
        .expect("Zombify is in the graveyard after resolving");
    e.apply_scenario_command(0, &choose_trigger_target(target_object(zombify)))
        .expect("the resolving reanimation spell is a legal graveyard target");
    resolve_parked_trigger(&mut e);
    answer_optional(&mut e, ResolutionChoiceDecision::SelectBranch);
    assert_eq!(e.state.objects[&zombify].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&zombify));
    assert_eq!(e.state.objects[&witness].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q180_mnemonic_wall_returns_instant_and_sorcery_cards() {
    for (index, card_id) in ["lightning_bolt", "regrowth"].iter().enumerate() {
        let mut e = engine(180_024_030 + index as u64);
        let target = inject_graveyard_card(&mut e, 0, card_id);
        let creature = inject_graveyard_card(&mut e, 0, "grizzly_bears");
        let wall = cast_to_parked_etb(
            &mut e,
            "mnemonic_wall",
            ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
        );
        e.apply_scenario_command(0, &choose_trigger_target(target_object(target)))
            .unwrap_or_else(|error| panic!("{card_id}: instant/sorcery accepted: {error:?}"));
        resolve_parked_trigger(&mut e);
        answer_optional(&mut e, ResolutionChoiceDecision::SelectBranch);
        assert_eq!(e.state.objects[&target].zone, Zone::Hand, "{card_id}");
        assert!(e.state.players[0].hand.contains(&target), "{card_id}");
        assert_eq!(e.state.objects[&creature].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&wall].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty(), "{card_id}");
        assert!(e.state.pending_triggers.is_empty(), "{card_id}");
        assert!(e.state.pending_resolution.is_none(), "{card_id}");
    }
}

// ============================================================================
// q180-03-etb-untap
// ============================================================================

struct UntapCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
}

fn untap_cases() -> [UntapCase; 4] {
    [
        UntapCase {
            id: "sparring_mummy",
            mana: ManaGift {
                w: 1,
                c: 3,
                ..Default::default()
            },
            power: 3,
            toughness: 3,
            keywords: &[],
        },
        UntapCase {
            id: "hyrax_tower_scout",
            mana: ManaGift {
                g: 1,
                c: 2,
                ..Default::default()
            },
            power: 3,
            toughness: 3,
            keywords: &[],
        },
        UntapCase {
            id: "breaching_hippocamp",
            mana: ManaGift {
                u: 1,
                c: 3,
                ..Default::default()
            },
            power: 3,
            toughness: 2,
            keywords: &[Keyword::Flash],
        },
        UntapCase {
            id: "corridor_monitor",
            mana: ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
            power: 1,
            toughness: 4,
            keywords: &[],
        },
    ]
}

#[test]
fn q180_canary_untap_simplest_sparring_mummy_untaps_target_creature() {
    let mut e = engine(180_030_001);
    let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    tap_object(&mut e, target);
    tap_object(&mut e, bystander);
    let hand0 = e.state.players[0].hand.len();
    let lib0 = e.state.players[0].library.len();
    let hand1 = e.state.players[1].hand.len();
    let lib1 = e.state.players[1].library.len();
    let card = cast_to_parked_etb(
        &mut e,
        "sparring_mummy",
        ManaGift {
            w: 1,
            c: 3,
            ..Default::default()
        },
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    e.apply_scenario_command(0, &choose_trigger_target(target_object(target)))
        .expect("choose tapped creature");
    resolve_parked_trigger(&mut e);
    assert!(!e.state.objects[&target].tapped, "target is untapped");
    assert!(e.state.objects[&bystander].tapped, "bystander stays tapped");
    let types: Vec<String> = e
        .characteristics(card)
        .expect("characteristics")
        .types
        .to_vec();
    assert_eq!(types, vec!["Creature", "Zombie"]);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(3), Some(3)),
        "printed 3/3 body"
    );
    assert_untap_preservation(&e, &[target, bystander, card], hand0, lib0, hand1, lib1);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q180_canary_untap_hardest_corridor_monitor_untaps_own_artifact_or_creature() {
    let mut e = engine(180_030_002);
    let own_artifact = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let own_creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let own_land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let opp_creature = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    tap_object(&mut e, own_artifact);
    tap_object(&mut e, own_creature);
    tap_object(&mut e, opp_creature);
    let hand0 = e.state.players[0].hand.len();
    let lib0 = e.state.players[0].library.len();
    let hand1 = e.state.players[1].hand.len();
    let lib1 = e.state.players[1].library.len();
    let card = cast_to_parked_etb(
        &mut e,
        "corridor_monitor",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(target_object(opp_creature)))
            .is_err(),
        "opponent creature is not legal"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(target_object(own_land)))
            .is_err(),
        "nonartifact noncreature permanent is not legal"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(target_object(own_artifact)))
        .expect("choose own artifact");
    resolve_parked_trigger(&mut e);
    assert!(
        !e.state.objects[&own_artifact].tapped,
        "artifact is untapped"
    );
    assert!(
        e.state.objects[&own_creature].tapped,
        "non-target own creature stays tapped"
    );
    assert!(
        e.state.objects[&opp_creature].tapped,
        "non-target opponent creature stays tapped"
    );
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(1), Some(4)),
        "printed 1/4 body"
    );
    let types: Vec<String> = e
        .characteristics(card)
        .expect("characteristics")
        .types
        .to_vec();
    assert_eq!(types, vec!["Artifact", "Creature", "Construct"]);
    assert_untap_preservation(
        &e,
        &[own_artifact, own_creature, own_land, opp_creature, card],
        hand0,
        lib0,
        hand1,
        lib1,
    );
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q180_untap_cards_cast_at_exact_costs_and_untap_only_the_target() {
    for (index, case) in untap_cases().iter().enumerate() {
        let mut e = engine(180_031_000 + index as u64);
        let own_creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let own_bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let own_artifact = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
        let own_land = inject_permanent_on_battlefield(&mut e, 0, "forest");
        let opp_creature = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let opp_artifact = inject_permanent_on_battlefield(&mut e, 1, "darksteel_relic");
        for oid in [
            own_creature,
            own_bystander,
            own_artifact,
            own_land,
            opp_creature,
            opp_artifact,
        ] {
            tap_object(&mut e, oid);
        }
        let hand0 = e.state.players[0].hand.len();
        let lib0 = e.state.players[0].library.len();
        let hand1 = e.state.players[1].hand.len();
        let lib1 = e.state.players[1].library.len();
        let card = cast_to_parked_etb(&mut e, case.id, case.mana);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            card_keywords(&e, card),
            case.keywords.to_vec(),
            "{}: printed keywords",
            case.id
        );
        let target = match case.id {
            "sparring_mummy" | "hyrax_tower_scout" | "breaching_hippocamp" => own_creature,
            "corridor_monitor" => own_creature,
            other => panic!("unknown untap case {other}"),
        };
        match case.id {
            "sparring_mummy" | "hyrax_tower_scout" => {
                assert!(
                    e.apply_scenario_command(
                        0,
                        &choose_trigger_target(target_object(own_artifact))
                    )
                    .is_err(),
                    "{}: noncreature permanent rejected",
                    case.id
                );
            }
            "breaching_hippocamp" => {
                assert!(
                    e.apply_scenario_command(0, &choose_trigger_target(target_object(card)))
                        .is_err(),
                    "{}: self is excluded by another",
                    case.id
                );
                assert!(
                    e.apply_scenario_command(
                        0,
                        &choose_trigger_target(target_object(opp_creature))
                    )
                    .is_err(),
                    "{}: opponent creature rejected",
                    case.id
                );
                assert!(
                    e.apply_scenario_command(
                        0,
                        &choose_trigger_target(target_object(own_artifact))
                    )
                    .is_err(),
                    "{}: noncreature artifact rejected",
                    case.id
                );
            }
            "corridor_monitor" => {
                assert!(
                    e.apply_scenario_command(0, &choose_trigger_target(target_object(own_land)))
                        .is_err(),
                    "{}: land rejected",
                    case.id
                );
                assert!(
                    e.apply_scenario_command(
                        0,
                        &choose_trigger_target(target_object(opp_creature))
                    )
                    .is_err(),
                    "{}: opponent creature rejected",
                    case.id
                );
                assert!(
                    e.apply_scenario_command(
                        0,
                        &choose_trigger_target(target_object(opp_artifact))
                    )
                    .is_err(),
                    "{}: opponent artifact rejected",
                    case.id
                );
            }
            _ => unreachable!(),
        }
        assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.id);
        e.apply_scenario_command(0, &choose_trigger_target(target_object(target)))
            .unwrap_or_else(|error| panic!("{}: choose legal target: {error:?}", case.id));
        resolve_parked_trigger(&mut e);
        assert!(
            !e.state.objects[&target].tapped,
            "{}: chosen target untapped",
            case.id
        );
        for oid in [
            own_bystander,
            own_artifact,
            own_land,
            opp_creature,
            opp_artifact,
        ] {
            assert!(
                e.state.objects[&oid].tapped,
                "{}: non-target permanent stays tapped",
                case.id
            );
        }
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
        assert_untap_preservation(
            &e,
            &[
                own_creature,
                own_bystander,
                own_artifact,
                own_land,
                opp_creature,
                opp_artifact,
                card,
            ],
            hand0,
            lib0,
            hand1,
            lib1,
        );
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q180_untap_cards_reject_underfunded_casts() {
    for (index, case) in untap_cases().iter().enumerate() {
        let mut e = engine(180_032_000 + index as u64);
        let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        tap_object(&mut e, target);
        let card = inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, underfunded(case.mana));
        let before = pool(&e);
        let slot = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{}: underfunded cast rejected",
            case.id
        );
        assert_eq!(pool(&e), before, "{}: no mana spent", case.id);
        assert_eq!(e.state.objects[&card].zone, Zone::Hand, "{}", case.id);
        assert!(
            e.state.objects[&target].tapped,
            "{}: target stays tapped",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
    }
}

#[test]
fn q180_untap_cards_accept_untapped_and_printed_self_or_opponent_targets() {
    // Hyrax Tower Scout's pinned ruling: it may target itself or an untapped creature.
    {
        let mut e = engine(180_033_001);
        let hand0 = e.state.players[0].hand.len();
        let lib0 = e.state.players[0].library.len();
        let hand1 = e.state.players[1].hand.len();
        let lib1 = e.state.players[1].library.len();
        let card = cast_to_parked_etb(
            &mut e,
            "hyrax_tower_scout",
            ManaGift {
                g: 1,
                c: 2,
                ..Default::default()
            },
        );
        e.apply_scenario_command(0, &choose_trigger_target(target_object(card)))
            .expect("Hyrax Tower Scout may target itself while untapped");
        resolve_parked_trigger(&mut e);
        assert!(!e.state.objects[&card].tapped);
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
        assert_untap_preservation(&e, &[card], hand0, lib0, hand1, lib1);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
        assert!(e.state.stack.is_empty());
        assert!(e.state.pending_triggers.is_empty());
    }
    {
        let mut e = engine(180_033_002);
        let untapped = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let hand0 = e.state.players[0].hand.len();
        let lib0 = e.state.players[0].library.len();
        let hand1 = e.state.players[1].hand.len();
        let lib1 = e.state.players[1].library.len();
        let scout = cast_to_parked_etb(
            &mut e,
            "hyrax_tower_scout",
            ManaGift {
                g: 1,
                c: 2,
                ..Default::default()
            },
        );
        e.apply_scenario_command(0, &choose_trigger_target(target_object(untapped)))
            .expect("an untapped creature is a legal target");
        resolve_parked_trigger(&mut e);
        assert!(!e.state.objects[&untapped].tapped);
        assert_untap_preservation(&e, &[untapped, scout], hand0, lib0, hand1, lib1);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
        assert!(e.state.stack.is_empty());
    }
    // Sparring Mummy may target any creature, including an opponent's tapped creature.
    {
        let mut e = engine(180_033_003);
        let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        tap_object(&mut e, opponent);
        let hand0 = e.state.players[0].hand.len();
        let lib0 = e.state.players[0].library.len();
        let hand1 = e.state.players[1].hand.len();
        let lib1 = e.state.players[1].library.len();
        let mummy = cast_to_parked_etb(
            &mut e,
            "sparring_mummy",
            ManaGift {
                w: 1,
                c: 3,
                ..Default::default()
            },
        );
        e.apply_scenario_command(0, &choose_trigger_target(target_object(opponent)))
            .expect("target creature has no controller restriction");
        resolve_parked_trigger(&mut e);
        assert!(!e.state.objects[&opponent].tapped);
        assert_untap_preservation(&e, &[opponent, mummy], hand0, lib0, hand1, lib1);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
        assert!(e.state.stack.is_empty());
    }
    // Breaching Hippocamp may target another own creature even when untapped, but not itself.
    {
        let mut e = engine(180_033_004);
        let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let hand0 = e.state.players[0].hand.len();
        let lib0 = e.state.players[0].library.len();
        let hand1 = e.state.players[1].hand.len();
        let lib1 = e.state.players[1].library.len();
        let card = cast_to_parked_etb(
            &mut e,
            "breaching_hippocamp",
            ManaGift {
                u: 1,
                c: 3,
                ..Default::default()
            },
        );
        assert!(
            e.apply_scenario_command(0, &choose_trigger_target(target_object(card)))
                .is_err(),
            "another excludes the source"
        );
        e.apply_scenario_command(0, &choose_trigger_target(target_object(other)))
            .expect("another untapped own creature is legal");
        resolve_parked_trigger(&mut e);
        assert!(!e.state.objects[&other].tapped);
        assert_eq!(card_keywords(&e, card), vec![Keyword::Flash]);
        assert_untap_preservation(&e, &[other, card], hand0, lib0, hand1, lib1);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
        assert!(e.state.stack.is_empty());
    }
    // Corridor Monitor may target itself (an artifact creature you control, not "another").
    {
        let mut e = engine(180_033_005);
        let hand0 = e.state.players[0].hand.len();
        let lib0 = e.state.players[0].library.len();
        let hand1 = e.state.players[1].hand.len();
        let lib1 = e.state.players[1].library.len();
        let card = cast_to_parked_etb(
            &mut e,
            "corridor_monitor",
            ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
        );
        e.apply_scenario_command(0, &choose_trigger_target(target_object(card)))
            .expect("Corridor Monitor may target itself");
        resolve_parked_trigger(&mut e);
        assert!(!e.state.objects[&card].tapped);
        assert_untap_preservation(&e, &[card], hand0, lib0, hand1, lib1);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q180_untap_cards_fizzle_on_stale_target() {
    for (index, case) in untap_cases().iter().enumerate() {
        let mut e = engine(180_034_000 + index as u64);
        let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        tap_object(&mut e, target);
        tap_object(&mut e, bystander);
        let hand0 = e.state.players[0].hand.len();
        let lib0 = e.state.players[0].library.len();
        let hand1 = e.state.players[1].hand.len();
        let lib1 = e.state.players[1].library.len();
        let source = cast_to_parked_etb(&mut e, case.id, case.mana);
        e.apply_scenario_command(0, &choose_trigger_target(target_object(target)))
            .unwrap_or_else(|error| panic!("{}: choose target: {error:?}", case.id));
        cast_instant_at(
            &mut e,
            0,
            "murder",
            ManaGift {
                b: 2,
                c: 1,
                ..Default::default()
            },
            target,
        );
        pass_both_players(&mut e);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Graveyard,
            "{}: response destroys the announced target",
            case.id
        );
        resolve_parked_trigger(&mut e);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Graveyard,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.objects[&bystander].zone,
            Zone::Battlefield,
            "{}: bystander remains",
            case.id
        );
        assert!(
            e.state.objects[&bystander].tapped,
            "{}: bystander stays tapped",
            case.id
        );
        assert_untap_preservation(&e, &[bystander, source], hand0, lib0, hand1, lib1);
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}
