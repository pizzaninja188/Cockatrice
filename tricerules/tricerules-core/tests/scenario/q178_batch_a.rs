//! Actual-card scenarios for the queue-v178 three-family batch.
//!
//! * `q178-01-destroy-prevent-regeneration`: Befoul, Dark Banishing, Fissure, Purge,
//!   Putrefy, Terror.
//! * `q178-02-dies-token-creatures`: Tukatongue Thallid, Deathbloom Thallid, Doomed Traveler,
//!   Doomed Dissenter, Discordant Piper, Garrison Cat, Hunted Witness.
//! * `q178-03-etb-minus-counters`: Cultbrand Cinder, Pith Driller, Skinrender.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 107.4f/119.4 (Phyrexian mana), 111.10 (token creation), 115.1/601.2c (target at cast),
//! 122.1 (counters), 202.3 (mana value), 603.6a (entry triggers), 603.10a (dies triggers look
//! back in time), 608.2b (stale target), 701.8 (destroy), 701.19c (destruction that cannot be
//! regenerated), 704.5f (zero toughness) and 702.15a-b (lifelink).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{Color, CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ChooseTriggerTarget, FlexPipPayment, RuledCommand, TargetRef, TargetRefKind,
};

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

fn clear_pool(e: &mut GameEngine) {
    let pool = e.state.players[0].mana_pool.ordinary_mut();
    pool.white = 0;
    pool.blue = 0;
    pool.black = 0;
    pool.red = 0;
    pool.green = 0;
    pool.colorless = 0;
}

fn underfunded(mana: ManaGift) -> ManaGift {
    let mut m = mana;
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

fn player_target(player_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: player_id,
        kind: TargetRefKind::Player as i32,
        ..Default::default()
    }]
}

fn choose_trigger_object(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_object(object_id),
        })),
    }
}

fn cast_bolt(e: &mut GameEngine, player: usize, target: u32) {
    inject_card_into_hand(e, player, "lightning_bolt");
    give_mana(
        e,
        player as i32,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, player, "lightning_bolt");
    semantic::accepted(e, player as i32, &cast_spell(slot, target_object(target)));
    resolve_entire_stack_two_player(e);
}

// ============================================================================
// Family 1: destroy preventing regeneration
// ============================================================================

#[derive(Clone, Copy)]
struct DestroyCase {
    id: &'static str,
    mana: ManaGift,
    legal: &'static [&'static str],
    illegal: &'static [&'static str],
    recheck: Option<(&'static str, &'static str)>,
}

fn destroy_cases() -> [DestroyCase; 6] {
    [
        DestroyCase {
            id: "befoul",
            mana: ManaGift {
                b: 2,
                c: 2,
                ..Default::default()
            },
            legal: &["forest", "grizzly_bears", "juggernaut"],
            illegal: &[
                "gavony_unhallowed",
                "bonesplitter",
                "honor_of_the_pure",
                "jace_beleren",
            ],
            recheck: Some(("forest", "bonesplitter")),
        },
        DestroyCase {
            id: "dark_banishing",
            mana: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            legal: &[
                "grizzly_bears",
                "savannah_lions",
                "windreaper_falcon",
                "juggernaut",
            ],
            illegal: &[
                "gavony_unhallowed",
                "bonesplitter",
                "honor_of_the_pure",
                "forest",
                "jace_beleren",
            ],
            recheck: Some(("grizzly_bears", "gavony_unhallowed")),
        },
        DestroyCase {
            id: "fissure",
            mana: ManaGift {
                r: 2,
                c: 3,
                ..Default::default()
            },
            legal: &["grizzly_bears", "juggernaut", "forest"],
            illegal: &["bonesplitter", "honor_of_the_pure", "jace_beleren"],
            recheck: Some(("forest", "bonesplitter")),
        },
        DestroyCase {
            id: "purge",
            mana: ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
            legal: &["juggernaut", "gavony_unhallowed"],
            illegal: &[
                "grizzly_bears",
                "savannah_lions",
                "windreaper_falcon",
                "bonesplitter",
                "honor_of_the_pure",
                "forest",
                "jace_beleren",
            ],
            recheck: Some(("juggernaut", "grizzly_bears")),
        },
        DestroyCase {
            id: "putrefy",
            mana: ManaGift {
                b: 1,
                g: 1,
                c: 1,
                ..Default::default()
            },
            legal: &["bonesplitter", "grizzly_bears", "juggernaut"],
            illegal: &["honor_of_the_pure", "forest", "jace_beleren"],
            recheck: Some(("grizzly_bears", "honor_of_the_pure")),
        },
        DestroyCase {
            id: "terror",
            mana: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
            legal: &[
                "grizzly_bears",
                "savannah_lions",
                "windreaper_falcon",
                "changeling_wayfinder",
            ],
            illegal: &[
                "gavony_unhallowed",
                "juggernaut",
                "bonesplitter",
                "honor_of_the_pure",
                "forest",
                "jace_beleren",
            ],
            recheck: Some(("grizzly_bears", "gavony_unhallowed")),
        },
    ]
}

fn creature_stats(card: &str) -> Option<(u32, u32)> {
    match card {
        "grizzly_bears" => Some((2, 2)),
        "savannah_lions" => Some((2, 1)),
        "windreaper_falcon" => Some((1, 1)),
        "wall_of_wood" => Some((0, 3)),
        "changeling_wayfinder" => Some((1, 2)),
        "gavony_unhallowed" => Some((2, 4)),
        "juggernaut" => Some((5, 3)),
        _ => None,
    }
}

fn inject_fixture(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    if card == "jace_beleren" {
        let walker = inject_permanent_on_battlefield(e, player, card);
        e.state
            .objects
            .get_mut(&walker)
            .expect("planeswalker")
            .set_counter(CounterKind::Loyalty, 3);
        return walker;
    }
    if let Some((power, toughness)) = creature_stats(card) {
        return inject_creature_with_stats(e, player, card, power, toughness);
    }
    inject_permanent_on_battlefield(e, player, card)
}

fn change_fixture(e: &mut GameEngine, target: u32, card: &str) {
    let stats = creature_stats(card);
    let object = e.state.objects.get_mut(&target).expect("target object");
    object.card_id = card.to_string();
    object.power = stats.map(|(p, _)| p as i32);
    object.toughness = stats.map(|(_, t)| t as i32);
}

fn inject_legal_target(e: &mut GameEngine, _case: &DestroyCase, fixture: &str) -> u32 {
    inject_fixture(e, 1, fixture)
}

fn cast_at(
    e: &mut GameEngine,
    case: &DestroyCase,
    targets: Vec<TargetRef>,
) -> Result<(u32, u32), String> {
    let card = inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, case.mana);
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .map(|_| {
            let spell = e.state.stack.last().expect("spell on stack").id;
            (card, spell)
        })
        .map_err(|error| format!("{error:?}"))
}

fn rejected_without_spending(
    e: &mut GameEngine,
    case: &DestroyCase,
    targets: Vec<TargetRef>,
    why: &str,
) {
    let card = inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, case.mana);
    let before = pool(e);
    let slot = hand_index_for_card(e, 0, case.id);
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, targets))
            .is_err(),
        "{}: {why}",
        case.id
    );
    assert_eq!(pool(e), before, "{}: {why} spends no mana", case.id);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Hand,
        "{}: {why} leaves the card in hand",
        case.id
    );
    assert!(
        e.state.stack.is_empty(),
        "{}: {why} leaves stack empty",
        case.id
    );
}

fn stale_target(e: &mut GameEngine, target: u32) {
    e.state.players[1].battlefield.retain(|oid| *oid != target);
    e.state.objects.get_mut(&target).expect("target").zone = Zone::Hand;
    e.state.players[1].hand.push(target);
    *e.state.zone_change_generation.entry(target).or_insert(0) += 1;
}

fn assert_destroy_legal(case: &DestroyCase, fixture: &str, seed: u64) {
    let mut e = engine(seed);
    let target = inject_legal_target(&mut e, case, fixture);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let graveyard_before = e.state.players[1].graveyard.len();
    let battlefield_before = e.state.players[1].battlefield.len();
    let (card, spell) = cast_at(&mut e, case, target_object(target))
        .unwrap_or_else(|error| panic!("{}: legal target {fixture}: {error}", case.id));
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "{}: exact printed cost",
        case.id
    );
    assert_eq!(e.state.stack.len(), 1, "{}", case.id);
    assert_eq!(e.state.objects[&card].zone, Zone::Stack, "{}", case.id);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "{}",
        case.id
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.stack.is_empty(), "{}", case.id);
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Graveyard,
        "{}: resolved spell goes to its owner's graveyard",
        case.id
    );
    assert!(e.state.players[0].graveyard.contains(&spell), "{}", case.id);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Graveyard,
        "{}: destroy with {fixture}",
        case.id
    );
    assert!(
        e.state.players[1].graveyard.contains(&target),
        "{}",
        case.id
    );
    assert_eq!(
        e.state.players[1].graveyard.len(),
        graveyard_before + 1,
        "{}: exactly one card reaches the graveyard",
        case.id
    );
    assert_eq!(
        e.state.players[1].battlefield.len(),
        battlefield_before - 1,
        "{}: exactly one permanent left the battlefield",
        case.id
    );
    assert_eq!(
        e.state.objects[&bystander].zone,
        Zone::Battlefield,
        "{}: bystander survives",
        case.id
    );
    assert_eq!(e.state.players[0].life, 20, "{}", case.id);
    assert_eq!(e.state.players[1].life, 20, "{}", case.id);
}

fn assert_destroy_rejections(case: &DestroyCase, seed: u64) {
    for (offset, illegal) in case.illegal.iter().enumerate() {
        let mut e = engine(seed + offset as u64);
        let target = inject_fixture(&mut e, 1, illegal);
        rejected_without_spending(
            &mut e,
            case,
            target_object(target),
            &format!("rejects {illegal}"),
        );
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Battlefield,
            "{}: illegal target {illegal} untouched",
            case.id
        );
    }
    let mut e = engine(seed + 100);
    rejected_without_spending(&mut e, case, player_target(1), "rejects a player target");
    let mut e = engine(seed + 101);
    rejected_without_spending(&mut e, case, Vec::new(), "requires its one target");
    let mut e = engine(seed + 102);
    let legal = inject_legal_target(&mut e, case, case.legal[0]);
    let card = inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, underfunded(case.mana));
    let before = pool(&e);
    let slot = hand_index_for_card(&e, 0, case.id);
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, target_object(legal)))
            .is_err(),
        "{}: underfunded cast rejected",
        case.id
    );
    assert_eq!(
        pool(&e),
        before,
        "{}: rejected cast spends no mana",
        case.id
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand, "{}", case.id);
    assert_eq!(
        e.state.objects[&legal].zone,
        Zone::Battlefield,
        "{}",
        case.id
    );
    assert!(e.state.stack.is_empty(), "{}", case.id);
}

fn assert_destroy_stale(case: &DestroyCase, seed: u64) {
    let mut e = engine(seed);
    let target = inject_legal_target(&mut e, case, case.legal[0]);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let (_, spell) = cast_at(&mut e, case, target_object(target)).expect("cast at a legal target");
    stale_target(&mut e, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Hand,
        "{}: the departed target stays in its owner's hand",
        case.id
    );
    assert!(e.state.players[1].hand.contains(&target), "{}", case.id);
    assert!(
        !e.state.players[1].graveyard.contains(&target),
        "{}",
        case.id
    );
    assert!(!e.state.players[1].exile.contains(&target), "{}", case.id);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard, "{}", case.id);
    assert!(e.state.players[0].graveyard.contains(&spell), "{}", case.id);
    assert_eq!(
        e.state.objects[&bystander].zone,
        Zone::Battlefield,
        "{}",
        case.id
    );
    assert!(e.state.stack.is_empty(), "{}", case.id);
    assert_eq!(e.state.players[0].life, 20, "{}", case.id);
    assert_eq!(e.state.players[1].life, 20, "{}", case.id);
}

fn assert_destroy_recheck(case: &DestroyCase, seed: u64) {
    let Some((from, to)) = case.recheck else {
        return;
    };
    let mut e = engine(seed);
    let target = inject_fixture(&mut e, 1, from);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let (_, spell) = cast_at(&mut e, case, target_object(target)).expect("cast at a legal target");
    change_fixture(&mut e, target, to);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "{}: target that stopped matching survives",
        case.id
    );
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Graveyard,
        "{}: spell fizzles on recheck",
        case.id
    );
    assert_eq!(
        e.state.objects[&bystander].zone,
        Zone::Battlefield,
        "{}",
        case.id
    );
    assert!(e.state.stack.is_empty(), "{}", case.id);
}

fn assert_destroy_through_regeneration(case: &DestroyCase, seed: u64) {
    let mut e = engine(seed);
    let target = inject_legal_target(&mut e, case, case.legal[0]);
    e.state
        .objects
        .get_mut(&target)
        .expect("target")
        .regeneration_shields = 1;
    let (_, spell) = cast_at(&mut e, case, target_object(target)).expect("cast at a legal target");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Graveyard,
        "{}: 'can't be regenerated' bypasses a regeneration shield",
        case.id
    );
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard, "{}", case.id);
    assert!(e.state.stack.is_empty(), "{}", case.id);
}

#[test]
fn q178_canary_destroy_simplest_dark_banishing_destroys_nonblack_creature() {
    let case = &destroy_cases()[1];
    let mut e = engine(178_001_001);
    let bear = inject_fixture(&mut e, 1, "grizzly_bears");
    let black = inject_fixture(&mut e, 1, "gavony_unhallowed");
    rejected_without_spending(
        &mut e,
        case,
        target_object(black),
        "rejects a black creature",
    );
    clear_pool(&mut e);
    let (_, spell) = cast_at(&mut e, case, target_object(bear)).expect("cast Dark Banishing");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&black].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert!(e.state.players[1].graveyard.contains(&bear));
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q178_canary_destroy_hardest_purge_destroys_artifact_or_black_creature() {
    let case = &destroy_cases()[3];
    let mut e = engine(178_001_002);
    let artifact_creature = inject_fixture(&mut e, 1, "juggernaut");
    let green = inject_fixture(&mut e, 1, "grizzly_bears");
    rejected_without_spending(
        &mut e,
        case,
        target_object(green),
        "rejects a green nonartifact creature",
    );
    clear_pool(&mut e);
    let (_, spell) =
        cast_at(&mut e, case, target_object(artifact_creature)).expect("artifact creature");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact_creature].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert!(e.state.players[1].graveyard.contains(&artifact_creature));
    assert_eq!(e.state.objects[&green].zone, Zone::Battlefield);

    let mut e = engine(178_001_003);
    let black = inject_fixture(&mut e, 1, "gavony_unhallowed");
    let green = inject_fixture(&mut e, 1, "grizzly_bears");
    let (_, spell) = cast_at(&mut e, case, target_object(black)).expect("black creature");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&black].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert!(e.state.players[1].graveyard.contains(&black));
    assert_eq!(e.state.objects[&green].zone, Zone::Battlefield);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q178_destroy_prevent_regeneration_cards_cast_at_exact_costs_and_destroy_legal_targets() {
    for (index, case) in destroy_cases().iter().enumerate() {
        for (sub, fixture) in case.legal.iter().enumerate() {
            assert_destroy_legal(case, fixture, 178_010_000 + index as u64 * 100 + sub as u64);
        }
    }
}

#[test]
fn q178_destroy_prevent_regeneration_cards_reject_illegal_players_underfunded_and_stale() {
    for (index, case) in destroy_cases().iter().enumerate() {
        let base = 178_020_000 + index as u64 * 10_000;
        assert_destroy_rejections(case, base);
        assert_destroy_stale(case, base + 5_000);
    }
}

#[test]
fn q178_destroy_prevent_regeneration_cards_bypass_regeneration_and_recheck_filters() {
    for (index, case) in destroy_cases().iter().enumerate() {
        let base = 178_030_000 + index as u64 * 100;
        assert_destroy_through_regeneration(case, base);
        assert_destroy_recheck(case, base + 50);
    }
}

#[test]
fn q178_union_destroy_prevent_regeneration_cards_apply_nonmodal_recheck_rulings() {
    // Befoul / Putrefy / Purge / Fissure are disjunctions, not modal. Changing the same
    // permanent from one matching branch to another preserves legality; changing it to neither
    // branch makes the spell fizzle.
    let cases = destroy_cases();
    let branch_changes = [
        ("befoul", "forest", "grizzly_bears"),
        ("befoul", "grizzly_bears", "forest"),
        ("putrefy", "grizzly_bears", "bonesplitter"),
        ("putrefy", "bonesplitter", "grizzly_bears"),
        ("purge", "juggernaut", "gavony_unhallowed"),
        ("fissure", "grizzly_bears", "forest"),
    ];
    for (offset, (id, from, to)) in branch_changes.iter().enumerate() {
        let case = cases
            .iter()
            .find(|case| case.id == *id)
            .expect("destroy case");
        let mut e = engine(178_040_000 + offset as u64);
        let target = inject_fixture(&mut e, 1, from);
        let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let (_, spell) =
            cast_at(&mut e, case, target_object(target)).expect("cast at a legal branch");
        change_fixture(&mut e, target, to);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Graveyard,
            "{id}: {from} -> {to} stays legal for a disjunction"
        );
        assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
    }

    let case = &cases[4];
    let mut e = engine(178_041_000);
    let target = inject_fixture(&mut e, 1, "grizzly_bears");
    let (_, spell) = cast_at(&mut e, case, target_object(target)).expect("cast Putrefy");
    change_fixture(&mut e, target, "honor_of_the_pure");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "Putrefy fizzles when the target is neither artifact nor creature"
    );
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
}

// ============================================================================
// Family 2: dies triggers creating one existing token
// ============================================================================

struct DiesCase {
    id: &'static str,
    mana: ManaGift,
    token: &'static str,
    token_name: &'static str,
    power: u32,
    toughness: u32,
    colors: &'static [Color],
    types: &'static [&'static str],
    keywords: &'static [Keyword],
}

fn dies_cases() -> [DiesCase; 7] {
    [
        DiesCase {
            id: "tukatongue_thallid",
            mana: ManaGift {
                g: 1,
                ..Default::default()
            },
            token: "saproling_g_1_1",
            token_name: "Saproling",
            power: 1,
            toughness: 1,
            colors: &[Color::Green],
            types: &["Creature", "Saproling"],
            keywords: &[],
        },
        DiesCase {
            id: "deathbloom_thallid",
            mana: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            token: "saproling_g_1_1",
            token_name: "Saproling",
            power: 1,
            toughness: 1,
            colors: &[Color::Green],
            types: &["Creature", "Saproling"],
            keywords: &[],
        },
        DiesCase {
            id: "doomed_traveler",
            mana: ManaGift {
                w: 1,
                ..Default::default()
            },
            token: "spirit_w_1_1_flying",
            token_name: "Spirit",
            power: 1,
            toughness: 1,
            colors: &[Color::White],
            types: &["Creature", "Spirit"],
            keywords: &[Keyword::Flying],
        },
        DiesCase {
            id: "doomed_dissenter",
            mana: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
            token: "zombie_b_2_2",
            token_name: "Zombie",
            power: 2,
            toughness: 2,
            colors: &[Color::Black],
            types: &["Creature", "Zombie"],
            keywords: &[],
        },
        DiesCase {
            id: "discordant_piper",
            mana: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
            token: "goat_w_0_1",
            token_name: "Goat",
            power: 0,
            toughness: 1,
            colors: &[Color::White],
            types: &["Creature", "Goat"],
            keywords: &[],
        },
        DiesCase {
            id: "garrison_cat",
            mana: ManaGift {
                w: 1,
                ..Default::default()
            },
            token: "human_soldier_w_1_1",
            token_name: "Human Soldier",
            power: 1,
            toughness: 1,
            colors: &[Color::White],
            types: &["Creature", "Human", "Soldier"],
            keywords: &[],
        },
        DiesCase {
            id: "hunted_witness",
            mana: ManaGift {
                w: 1,
                ..Default::default()
            },
            token: "soldier_w_1_1_lifelink",
            token_name: "Soldier",
            power: 1,
            toughness: 1,
            colors: &[Color::White],
            types: &["Creature", "Soldier"],
            keywords: &[Keyword::Lifelink],
        },
    ]
}

fn cast_dies_creature(e: &mut GameEngine, case: &DiesCase) -> u32 {
    let card = inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, case.mana);
    let slot = hand_index_for_card(e, 0, case.id);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Battlefield,
        "{}: entered the battlefield",
        case.id
    );
    assert_eq!(
        pool(e),
        (0, 0, 0, 0, 0, 0),
        "{}: exact printed cost",
        case.id
    );
    assert!(e.state.stack.is_empty(), "{}", case.id);
    card
}

fn assert_token_body(e: &GameEngine, token: u32, case: &DiesCase) {
    let characteristics = e.characteristics(token).expect("token characteristics");
    assert_eq!(
        characteristics.names,
        vec![case.token_name.to_string()],
        "{}: token name",
        case.id
    );
    assert_eq!(
        characteristics.types,
        case.types
            .iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>(),
        "{}: token types",
        case.id
    );
    assert_eq!(
        characteristics.colors,
        case.colors.to_vec(),
        "{}: token colors",
        case.id
    );
    assert_eq!(
        characteristics.power,
        Some(case.power),
        "{}: token power",
        case.id
    );
    assert_eq!(
        characteristics.toughness,
        Some(case.toughness),
        "{}: token toughness",
        case.id
    );
    assert_eq!(
        characteristics.keywords,
        case.keywords.to_vec(),
        "{}: token keywords",
        case.id
    );
}

fn kill_and_assert_token(case: &DiesCase, seed: u64) {
    let mut e = engine(seed);
    let creature = cast_dies_creature(&mut e, case);
    let hand_before_kill = e.state.players[0].hand.len();
    let library_before_kill = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    cast_bolt(&mut e, 0, creature);
    assert_eq!(
        e.state.objects[&creature].zone,
        Zone::Graveyard,
        "{}: creature dies",
        case.id
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before_kill,
        "{}: Lightning Bolt was cast from hand",
        case.id
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before_kill,
        "{}: no library change",
        case.id
    );
    let tokens = battlefield_token_oids(&e, 0, case.token);
    assert_eq!(
        tokens.len(),
        1,
        "{}: exactly one printed token under the controller",
        case.id
    );
    assert!(
        battlefield_token_oids(&e, 1, case.token).is_empty(),
        "{}: no opponent token",
        case.id
    );
    assert_eq!(
        e.state.players[1].hand.len(),
        opponent_hand_before,
        "{}: opponent hand unchanged",
        case.id
    );
    assert_eq!(e.state.players[0].life, 20, "{}", case.id);
    assert_eq!(e.state.players[1].life, 20, "{}", case.id);
    assert_token_body(&e, tokens[0], case);
    assert!(
        !e.state.players[0].graveyard.contains(&tokens[0]),
        "{}: token is not a graveyard card",
        case.id
    );
    assert!(e.state.stack.is_empty(), "{}", case.id);
}

#[test]
fn q178_canary_dies_simplest_tukatongue_thallid_makes_a_saproling() {
    kill_and_assert_token(&dies_cases()[0], 178_060_001);
}

#[test]
fn q178_canary_dies_hardest_hunted_witness_makes_a_lifelink_soldier() {
    kill_and_assert_token(&dies_cases()[6], 178_060_002);
}

#[test]
fn q178_dies_token_cards_cast_and_create_exact_tokens() {
    for (index, case) in dies_cases().iter().enumerate() {
        kill_and_assert_token(case, 178_061_000 + index as u64);
    }
}

#[test]
fn q178_dies_token_cards_reject_underfunded_and_do_not_trigger_on_exile() {
    for (index, case) in dies_cases().iter().enumerate() {
        let mut e = engine(178_062_000 + index as u64 * 2);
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
        assert!(e.state.stack.is_empty(), "{}", case.id);

        let mut e = engine(178_062_001 + index as u64 * 2);
        let card = cast_dies_creature(&mut e, case);
        inject_card_into_hand(&mut e, 0, "swords_to_plowshares");
        give_mana(
            &mut e,
            0,
            ManaGift {
                w: 1,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&e, 0, "swords_to_plowshares");
        semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(card)));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Exile,
            "{}: Swords to Plowshares exiles it",
            case.id
        );
        assert!(
            battlefield_token_oids(&e, 0, case.token).is_empty(),
            "{}: dies trigger does not fire on exile",
            case.id
        );
        assert!(
            battlefield_token_oids(&e, 1, case.token).is_empty(),
            "{}",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}", case.id);
    }
}

#[test]
fn q178_dies_token_cards_credit_the_dying_creatures_controller() {
    for (index, case) in dies_cases().iter().enumerate() {
        let mut e = engine(178_063_000 + index as u64);
        let creature = inject_creature_on_battlefield(&mut e, 1, case.id);
        cast_bolt(&mut e, 0, creature);
        assert_eq!(
            e.state.objects[&creature].zone,
            Zone::Graveyard,
            "{}",
            case.id
        );
        assert!(
            e.state.players[1].graveyard.contains(&creature),
            "{}: the dying creature belongs to its owner's graveyard",
            case.id
        );
        let tokens = battlefield_token_oids(&e, 1, case.token);
        assert_eq!(
            tokens.len(),
            1,
            "{}: token enters under the dying creature's controller",
            case.id
        );
        assert!(
            battlefield_token_oids(&e, 0, case.token).is_empty(),
            "{}: caster does not receive the token",
            case.id
        );
        assert_token_body(&e, tokens[0], case);
        assert!(e.state.stack.is_empty(), "{}", case.id);
    }
}

// ============================================================================
// Family 3: enter-the-battlefield -1/-1 counters
// ============================================================================

struct EtbCase {
    id: &'static str,
    mana: ManaGift,
    counters: u32,
    power: u32,
    toughness: u32,
}

fn etb_cases() -> [EtbCase; 3] {
    [
        EtbCase {
            id: "cultbrand_cinder",
            mana: ManaGift {
                b: 1,
                c: 4,
                ..Default::default()
            },
            counters: 1,
            power: 3,
            toughness: 3,
        },
        EtbCase {
            id: "pith_driller",
            mana: ManaGift {
                b: 1,
                c: 4,
                ..Default::default()
            },
            counters: 1,
            power: 2,
            toughness: 4,
        },
        EtbCase {
            id: "skinrender",
            mana: ManaGift {
                b: 2,
                c: 2,
                ..Default::default()
            },
            counters: 3,
            power: 3,
            toughness: 3,
        },
    ]
}

fn pass_until_pending_trigger(e: &mut GameEngine) {
    for _ in 0..e.state.players.len() {
        let player = e.state.priority_player_id();
        semantic::accepted(e, player, &pass());
    }
}

fn cast_to_pending_trigger_with(
    e: &mut GameEngine,
    id: &str,
    mana: ManaGift,
    flex: Option<Vec<FlexPipPayment>>,
) -> u32 {
    let source = inject_card_into_hand(e, 0, id);
    let slot = hand_index_for_card(e, 0, id);
    give_mana(e, 0, mana);
    let command = match flex {
        Some(payments) => cast_spell_flex(slot, vec![], payments),
        None => cast_spell(slot, vec![]),
    };
    semantic::accepted(e, 0, &command);
    pass_until_pending_trigger(e);
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Battlefield,
        "{id}: entered before its trigger"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "{id}: one mandatory entry trigger"
    );
    assert_eq!(pool(e), (0, 0, 0, 0, 0, 0), "{id}: exact printed cost");
    source
}

fn cast_to_pending_trigger(e: &mut GameEngine, case: &EtbCase) -> u32 {
    cast_to_pending_trigger_with(e, case.id, case.mana, None)
}

fn resolve_etb_target(e: &mut GameEngine, case: &EtbCase, target: u32) -> u32 {
    let source = cast_to_pending_trigger(e, case);
    semantic::accepted(e, 0, &choose_trigger_object(target));
    semantic::complete(e, 24, |_| None).require_exercised();
    assert!(e.state.stack.is_empty(), "{}", case.id);
    source
}

fn assert_counter_payload(e: &GameEngine, target: u32, case: &EtbCase, expected_counters: u32) {
    let object = e.state.objects.get(&target).expect("target object");
    assert_eq!(
        object.counters.get(&CounterKind::MinusOneMinusOne),
        Some(&expected_counters),
        "{}: exact -1/-1 counter count",
        case.id
    );
    assert_eq!(
        object.counters.len(),
        1,
        "{}: no other counter kind",
        case.id
    );
}

#[test]
fn q178_canary_etb_minus_simplest_skinrender_places_three_counters() {
    let case = &etb_cases()[2];
    let mut e = engine(178_070_001);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    let source = resolve_etb_target(&mut e, case, target);
    assert_counter_payload(&e, target, case, 3);
    assert_eq!(e.effective_power(target), Some(2));
    assert_eq!(e.effective_toughness(target), Some(2));
    assert_eq!(e.state.objects[&target].zone, Zone::Battlefield);
    assert_eq!(e.effective_power(source), Some(3));
    assert_eq!(e.effective_toughness(source), Some(3));
    assert!(e.state.objects[&source].counters.is_empty());
}

#[test]
fn q178_canary_etb_minus_hardest_pith_driller_pays_mana_or_life_then_places_counter() {
    let case = &etb_cases()[1];
    let mut e = engine(178_070_002);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    let source = resolve_etb_target(&mut e, case, target);
    assert_counter_payload(&e, target, case, 1);
    assert_eq!(e.effective_power(target), Some(4));
    assert_eq!(e.effective_toughness(target), Some(4));
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.effective_power(source), Some(2));
    assert_eq!(e.effective_toughness(source), Some(4));

    let mut life_paid = engine(178_070_003);
    let target = inject_creature_with_stats(&mut life_paid, 1, "grizzly_bears", 5, 5);
    let source = cast_to_pending_trigger_with(
        &mut life_paid,
        case.id,
        ManaGift {
            c: 4,
            ..Default::default()
        },
        Some(vec![FlexPipPayment {
            pip_index: 1,
            pay_life: true,
            mana_color: 0,
        }]),
    );
    assert_eq!(life_paid.state.players[0].life, 18);
    semantic::accepted(&mut life_paid, 0, &choose_trigger_object(target));
    semantic::complete(&mut life_paid, 24, |_| None).require_exercised();
    assert_counter_payload(&life_paid, target, case, 1);
    assert_eq!(life_paid.effective_power(target), Some(4));
    assert_eq!(life_paid.effective_toughness(target), Some(4));
    assert_eq!(life_paid.effective_power(source), Some(2));
    assert_eq!(life_paid.effective_toughness(source), Some(4));
}

#[test]
fn q178_etb_minus_counter_cards_place_printed_counters_on_any_creature() {
    for (index, case) in etb_cases().iter().enumerate() {
        for (target_owner, offset) in [(1usize, 0u64), (0usize, 50u64)] {
            let mut e = engine(178_080_000 + index as u64 * 100 + offset);
            let target = inject_creature_with_stats(&mut e, target_owner, "grizzly_bears", 5, 5);
            let source = resolve_etb_target(&mut e, case, target);
            assert_counter_payload(&e, target, case, case.counters);
            assert_eq!(
                e.effective_power(target),
                Some(5 - case.counters),
                "{}: target power reduced by exactly its counters",
                case.id
            );
            assert_eq!(
                e.effective_toughness(target),
                Some(5 - case.counters),
                "{}: target toughness reduced by exactly its counters",
                case.id
            );
            assert_eq!(e.state.objects[&target].zone, Zone::Battlefield);
            assert_eq!(e.effective_power(source), Some(case.power));
            assert_eq!(e.effective_toughness(source), Some(case.toughness));
            assert!(e.state.objects[&source].counters.is_empty());
            assert!(e.state.stack.is_empty());
            assert_eq!(e.state.players[0].life, 20);
            assert_eq!(e.state.players[1].life, 20);
        }
    }
}

#[test]
fn q178_etb_minus_counter_cards_require_a_creature_target_and_reject_noncreatures() {
    for (index, case) in etb_cases().iter().enumerate() {
        let mut e = engine(178_081_000 + index as u64);
        let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
        let legal = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
        let source = cast_to_pending_trigger(&mut e, case);
        assert!(
            e.apply_scenario_command(0, &choose_trigger_object(artifact))
                .is_err(),
            "{}: an artifact is not a creature target",
            case.id
        );
        assert_eq!(
            e.state.pending_triggers.len(),
            1,
            "{}: rejected target keeps the trigger pending",
            case.id
        );
        semantic::accepted(&mut e, 0, &choose_trigger_object(legal));
        semantic::complete(&mut e, 24, |_| None).require_exercised();
        assert!(
            e.state.objects[&artifact].counters.is_empty(),
            "{}: artifact received no counter",
            case.id
        );
        assert_counter_payload(&e, legal, case, case.counters);
        assert!(e.state.objects[&source].counters.is_empty());
    }
}

#[test]
fn q178_etb_minus_counter_cards_handle_stale_targets() {
    for (index, case) in etb_cases().iter().enumerate() {
        let mut e = engine(178_082_000 + index as u64);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
        let source = cast_to_pending_trigger(&mut e, case);
        semantic::accepted(&mut e, 0, &choose_trigger_object(target));
        e.state.players[1].battlefield.retain(|oid| *oid != target);
        e.state.objects.get_mut(&target).expect("target").zone = Zone::Exile;
        e.state.players[1].exile.push(target);
        *e.state.zone_change_generation.entry(target).or_insert(0) += 1;
        semantic::complete(&mut e, 24, |_| None).require_exercised();
        assert_eq!(e.state.objects[&target].zone, Zone::Exile, "{}", case.id);
        assert!(
            e.state.objects[&target].counters.is_empty(),
            "{}: stale target receives no counter",
            case.id
        );
        assert!(
            e.state.objects[&source].counters.is_empty(),
            "{}: counter did not move to the source",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}", case.id);
    }
}

#[test]
fn q178_etb_minus_counter_cards_must_target_themselves_when_alone() {
    for (index, case) in etb_cases().iter().enumerate() {
        let mut e = engine(178_083_000 + index as u64);
        let source = cast_to_pending_trigger(&mut e, case);
        semantic::accepted(&mut e, 0, &choose_trigger_object(source));
        semantic::complete(&mut e, 24, |_| None).require_exercised();
        if case.id == "skinrender" {
            assert_eq!(
                e.state.objects[&source].zone,
                Zone::Graveyard,
                "Skinrender's three -1/-1 counters reduce its own 3/3 to 0 toughness"
            );
            assert!(e.state.players[0].graveyard.contains(&source));
        } else {
            assert_counter_payload(&e, source, case, case.counters);
            assert_eq!(
                e.state.objects[&source].zone,
                Zone::Battlefield,
                "{}: remains on the battlefield",
                case.id
            );
            assert_eq!(e.effective_power(source), Some(case.power - case.counters));
            assert_eq!(
                e.effective_toughness(source),
                Some(case.toughness - case.counters)
            );
        }
    }
}

#[test]
fn q178_cultbrand_cinder_pays_either_hybrid_color() {
    let case = &etb_cases()[0];
    for (offset, mana) in [
        ManaGift {
            b: 1,
            c: 4,
            ..Default::default()
        },
        ManaGift {
            r: 1,
            c: 4,
            ..Default::default()
        },
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(178_084_000 + offset as u64);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
        let source = cast_to_pending_trigger_with(&mut e, case.id, mana, None);
        let characteristics = e.characteristics(source).expect("source characteristics");
        assert_eq!(
            characteristics.colors,
            vec![Color::Black, Color::Red],
            "the printed hybrid symbol gives both colors regardless of payment"
        );
        semantic::accepted(&mut e, 0, &choose_trigger_object(target));
        semantic::complete(&mut e, 24, |_| None).require_exercised();
        assert_counter_payload(&e, target, case, 1);
    }
}

#[test]
fn q178_pith_driller_rejects_life_payment_at_one_life_and_keeps_black_branch() {
    let case = &etb_cases()[1];
    let mut e = engine(178_085_001);
    e.state.players[0].life = 1;
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    let card = inject_card_into_hand(&mut e, 0, case.id);
    let slot = hand_index_for_card(&e, 0, case.id);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 4,
            ..Default::default()
        },
    );
    assert!(
        e.apply_scenario_command(
            0,
            &cast_spell_flex(
                slot,
                vec![],
                vec![FlexPipPayment {
                    pip_index: 1,
                    pay_life: true,
                    mana_color: 0,
                }],
            ),
        )
        .is_err(),
        "at 1 life a player cannot pay 2 life for {{B/P}}"
    );
    assert_eq!(e.state.players[0].life, 1);
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 4));
    assert!(e.state.stack.is_empty());

    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, case.id);
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    pass_until_pending_trigger(&mut e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Battlefield,
        "the black mana branch remains available at 1 life"
    );
    assert_eq!(e.state.players[0].life, 1);
    assert_eq!(e.state.pending_triggers.len(), 1);
    semantic::accepted(&mut e, 0, &choose_trigger_object(target));
    semantic::complete(&mut e, 24, |_| None).require_exercised();
    assert_counter_payload(&e, target, case, 1);
}
