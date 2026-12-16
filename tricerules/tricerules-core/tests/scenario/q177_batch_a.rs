//! Actual-card scenarios for the queue-v177 three-family batch.
//!
//! * `q177-01-union-destroy-spells`: Bedevil, Fracture, Creeping Mold, Reclaiming Vines,
//!   Desecration Plague, Lava Flow, Wrecking Ball, Stream of Acid.
//! * `q177-02-filtered-destroy-spells`: Defenestrate, Crush, Saltblast, Reach of Shadows,
//!   Ultimate Price, Bramblecrush, Fragmentize, Natural State.
//! * `q177-03-filtered-exile-spells`: Pillar of Light, Vanishing Verse, Shoot Down,
//!   Celestial Purge, Isolate.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 115.1/601.2c (target at cast), 608.2b (stale/rechecked sole target fizzles the spell),
//! 701.8 (destroy), 701.13 (exile), 701.19 (regeneration replaces destruction), 105.2/202.2
//! (colors and colorless lands), 202.3 (mana value; X in a permanent's mana cost is 0) and
//! 702.9 (flying).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::CounterKind;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    CastCostGroupSelection, CastMethod, CastSpell, RuledCommand, SelectedSpellMode, TargetRef,
    TargetRefKind,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Destroy,
    Exile,
}

struct Case {
    id: &'static str,
    mana: ManaGift,
    outcome: Outcome,
    legal: &'static [&'static str],
    illegal: &'static [&'static str],
    recheck_target: &'static str,
    recheck_to: &'static str,
}

fn creature_stats(card: &str) -> Option<(u32, u32)> {
    match card {
        "grizzly_bears" => Some((2, 2)),
        "savannah_lions" => Some((2, 1)),
        "windreaper_falcon" => Some((1, 1)),
        "wall_of_wood" => Some((0, 3)),
        "gavony_unhallowed" => Some((2, 4)),
        "bloodcrazed_neonate" => Some((2, 1)),
        "juggernaut" => Some((5, 3)),
        "nyxborn_brute" => Some((7, 3)),
        _ => None,
    }
}

fn inject_target(e: &mut GameEngine, player: usize, card: &str) -> u32 {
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

fn change_target_card(e: &mut GameEngine, target: u32, card: &str) {
    let stats = creature_stats(card);
    let object = e.state.objects.get_mut(&target).expect("target object");
    object.card_id = card.to_string();
    object.power = stats.map(|(p, _)| p as i32);
    object.toughness = stats.map(|(_, t)| t as i32);
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("swamp", &[])]);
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

fn cast_at(e: &mut GameEngine, case: &Case, targets: Vec<TargetRef>) -> Result<(u32, u32), String> {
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

fn rejected_without_spending(e: &mut GameEngine, case: &Case, targets: Vec<TargetRef>, why: &str) {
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

fn union_cases() -> [Case; 8] {
    [
        Case {
            id: "bedevil",
            mana: ManaGift {
                b: 2,
                r: 1,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["grizzly_bears", "bonesplitter", "jace_beleren"],
            illegal: &["honor_of_the_pure", "forest"],
            recheck_target: "bonesplitter",
            recheck_to: "honor_of_the_pure",
        },
        Case {
            id: "fracture",
            mana: ManaGift {
                w: 1,
                b: 1,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["bonesplitter", "honor_of_the_pure", "jace_beleren"],
            illegal: &["grizzly_bears", "forest"],
            recheck_target: "honor_of_the_pure",
            recheck_to: "grizzly_bears",
        },
        Case {
            id: "creeping_mold",
            mana: ManaGift {
                g: 2,
                c: 2,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["bonesplitter", "honor_of_the_pure", "forest"],
            illegal: &["grizzly_bears", "jace_beleren"],
            recheck_target: "forest",
            recheck_to: "grizzly_bears",
        },
        Case {
            id: "reclaiming_vines",
            mana: ManaGift {
                g: 2,
                c: 2,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["bonesplitter", "honor_of_the_pure", "forest"],
            illegal: &["grizzly_bears", "jace_beleren"],
            recheck_target: "forest",
            recheck_to: "grizzly_bears",
        },
        Case {
            id: "desecration_plague",
            mana: ManaGift {
                g: 1,
                c: 3,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["honor_of_the_pure", "forest"],
            illegal: &["bonesplitter", "grizzly_bears", "jace_beleren"],
            recheck_target: "forest",
            recheck_to: "bonesplitter",
        },
        Case {
            id: "lava_flow",
            mana: ManaGift {
                r: 2,
                c: 3,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["grizzly_bears", "forest"],
            illegal: &["bonesplitter", "honor_of_the_pure", "jace_beleren"],
            recheck_target: "forest",
            recheck_to: "bonesplitter",
        },
        Case {
            id: "wrecking_ball",
            mana: ManaGift {
                b: 1,
                r: 1,
                c: 2,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["grizzly_bears", "forest"],
            illegal: &["bonesplitter", "honor_of_the_pure", "jace_beleren"],
            recheck_target: "forest",
            recheck_to: "bonesplitter",
        },
        Case {
            id: "stream_of_acid",
            mana: ManaGift {
                b: 2,
                c: 2,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["grizzly_bears", "juggernaut", "forest"],
            illegal: &[
                "gavony_unhallowed",
                "bonesplitter",
                "honor_of_the_pure",
                "jace_beleren",
            ],
            recheck_target: "grizzly_bears",
            recheck_to: "gavony_unhallowed",
        },
    ]
}

fn filtered_destroy_cases() -> [Case; 8] {
    [
        Case {
            id: "defenestrate",
            mana: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["grizzly_bears", "wall_of_wood"],
            illegal: &["windreaper_falcon", "bonesplitter"],
            recheck_target: "grizzly_bears",
            recheck_to: "windreaper_falcon",
        },
        Case {
            id: "crush",
            mana: ManaGift {
                r: 1,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["bonesplitter"],
            illegal: &["juggernaut", "grizzly_bears", "honor_of_the_pure", "forest"],
            recheck_target: "bonesplitter",
            recheck_to: "juggernaut",
        },
        Case {
            id: "saltblast",
            mana: ManaGift {
                w: 2,
                c: 3,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["grizzly_bears", "juggernaut", "bonesplitter", "forest"],
            illegal: &["savannah_lions", "honor_of_the_pure"],
            recheck_target: "grizzly_bears",
            recheck_to: "savannah_lions",
        },
        Case {
            id: "reach_of_shadows",
            mana: ManaGift {
                b: 1,
                c: 4,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["grizzly_bears", "windreaper_falcon", "savannah_lions"],
            illegal: &["juggernaut", "bonesplitter", "honor_of_the_pure"],
            recheck_target: "grizzly_bears",
            recheck_to: "juggernaut",
        },
        Case {
            id: "ultimate_price",
            mana: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["grizzly_bears", "gavony_unhallowed"],
            illegal: &["windreaper_falcon", "juggernaut", "bonesplitter"],
            recheck_target: "grizzly_bears",
            recheck_to: "windreaper_falcon",
        },
        Case {
            id: "bramblecrush",
            mana: ManaGift {
                g: 2,
                c: 2,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &[
                "bonesplitter",
                "honor_of_the_pure",
                "forest",
                "jace_beleren",
            ],
            illegal: &["grizzly_bears", "juggernaut"],
            recheck_target: "bonesplitter",
            recheck_to: "juggernaut",
        },
        Case {
            id: "fragmentize",
            mana: ManaGift {
                w: 1,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["bonesplitter", "honor_of_the_pure", "juggernaut"],
            illegal: &["nyxborn_brute", "grizzly_bears", "forest"],
            recheck_target: "bonesplitter",
            recheck_to: "nyxborn_brute",
        },
        Case {
            id: "natural_state",
            mana: ManaGift {
                g: 1,
                ..Default::default()
            },
            outcome: Outcome::Destroy,
            legal: &["bonesplitter", "honor_of_the_pure", "glorious_anthem"],
            illegal: &["juggernaut", "grizzly_bears", "forest"],
            recheck_target: "bonesplitter",
            recheck_to: "juggernaut",
        },
    ]
}

fn exile_cases() -> [Case; 5] {
    [
        Case {
            id: "pillar_of_light",
            mana: ManaGift {
                w: 1,
                c: 2,
                ..Default::default()
            },
            outcome: Outcome::Exile,
            legal: &["gavony_unhallowed"],
            illegal: &["grizzly_bears", "juggernaut", "bonesplitter"],
            recheck_target: "gavony_unhallowed",
            recheck_to: "grizzly_bears",
        },
        Case {
            id: "vanishing_verse",
            mana: ManaGift {
                w: 1,
                b: 1,
                ..Default::default()
            },
            outcome: Outcome::Exile,
            legal: &["grizzly_bears", "savannah_lions", "honor_of_the_pure"],
            illegal: &["bonesplitter", "juggernaut", "windreaper_falcon", "forest"],
            recheck_target: "grizzly_bears",
            recheck_to: "windreaper_falcon",
        },
        Case {
            id: "shoot_down",
            mana: ManaGift {
                g: 1,
                c: 3,
                ..Default::default()
            },
            outcome: Outcome::Exile,
            legal: &["bonesplitter", "honor_of_the_pure", "windreaper_falcon"],
            illegal: &[
                "grizzly_bears",
                "gavony_unhallowed",
                "forest",
                "jace_beleren",
            ],
            recheck_target: "windreaper_falcon",
            recheck_to: "grizzly_bears",
        },
        Case {
            id: "celestial_purge",
            mana: ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
            outcome: Outcome::Exile,
            legal: &["gavony_unhallowed", "bloodcrazed_neonate"],
            illegal: &[
                "grizzly_bears",
                "juggernaut",
                "bonesplitter",
                "forest",
                "savannah_lions",
            ],
            recheck_target: "gavony_unhallowed",
            recheck_to: "grizzly_bears",
        },
        Case {
            id: "isolate",
            mana: ManaGift {
                w: 1,
                ..Default::default()
            },
            outcome: Outcome::Exile,
            legal: &["bonesplitter", "sol_ring", "savannah_lions"],
            illegal: &[
                "grizzly_bears",
                "honor_of_the_pure",
                "jace_beleren",
                "forest",
                "astral_cornucopia",
            ],
            recheck_target: "savannah_lions",
            recheck_to: "grizzly_bears",
        },
    ]
}

fn assert_legal_cast(case: &Case, fixture: &str, seed: u64) {
    let mut e = engine(seed);
    let target = inject_target(&mut e, 1, fixture);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let graveyard_before = e.state.players[1].graveyard.len();
    let exile_before = e.state.players[1].exile.len();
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
    match case.outcome {
        Outcome::Destroy => {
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
            assert_eq!(e.state.players[1].exile.len(), exile_before, "{}", case.id);
        }
        Outcome::Exile => {
            assert_eq!(
                e.state.objects[&target].zone,
                Zone::Exile,
                "{}: exile with {fixture}",
                case.id
            );
            assert!(e.state.players[1].exile.contains(&target), "{}", case.id);
            assert_eq!(
                e.state.players[1].exile.len(),
                exile_before + 1,
                "{}: exactly one card reaches exile",
                case.id
            );
            assert_eq!(
                e.state.players[1].graveyard.len(),
                graveyard_before,
                "{}: no target card reaches the graveyard",
                case.id
            );
        }
    }
    assert!(
        !e.state.players[1].battlefield.contains(&target),
        "{}: target left the battlefield",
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

fn assert_rejections(case: &Case, seed: u64) {
    for (offset, illegal) in case.illegal.iter().enumerate() {
        let mut e = engine(seed + offset as u64);
        let target = inject_target(&mut e, 1, illegal);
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
    let legal = inject_target(&mut e, 1, case.legal[0]);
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

fn assert_stale(case: &Case, seed: u64) {
    let mut e = engine(seed);
    let target = inject_target(&mut e, 1, case.legal[0]);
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

fn assert_recheck(case: &Case, seed: u64) {
    let mut e = engine(seed);
    let target = inject_target(&mut e, 1, case.recheck_target);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let (_, spell) = cast_at(&mut e, case, target_object(target)).expect("cast at a legal target");
    change_target_card(&mut e, target, case.recheck_to);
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

fn assert_regeneration_saves(case: &Case, seed: u64) {
    let mut e = engine(seed);
    let target = inject_target(&mut e, 1, case.legal[0]);
    e.state
        .objects
        .get_mut(&target)
        .expect("target")
        .regeneration_shields = 1;
    let (_, spell) = cast_at(&mut e, case, target_object(target)).expect("cast at a legal target");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "{}: a regeneration shield replaces ordinary destroy",
        case.id
    );
    assert_eq!(
        e.state.objects[&target].regeneration_shields, 0,
        "{}: the shield is consumed",
        case.id
    );
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard, "{}", case.id);
    assert!(e.state.stack.is_empty(), "{}", case.id);
}

fn cast_astral_cornucopia_x4(e: &mut GameEngine) -> u32 {
    let card = inject_card_into_hand(e, 0, "astral_cornucopia");
    give_mana(
        e,
        0,
        ManaGift {
            c: 12,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "astral_cornucopia");
    e.apply_scenario_command(0, &cast_spell_x(slot, vec![], 4))
        .expect("cast Astral Cornucopia with X=4");
    resolve_entire_stack_two_player(e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&card].counter_count(CounterKind::Charge),
        4,
        "X=4 on the stack creates four charge counters"
    );
    assert_eq!(
        e.characteristics(card).expect("characteristics").mana_value,
        0,
        "CR 202.3e: X in a permanent's mana cost is 0 on the battlefield"
    );
    card
}

fn create_clue_token(e: &mut GameEngine) -> u32 {
    let before = e.state.players[0].battlefield.clone();
    inject_card_into_hand(e, 0, "air_nomad_legacy");
    give_mana(
        e,
        0,
        ManaGift {
            w: 1,
            u: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "air_nomad_legacy");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Air Nomad Legacy");
    resolve_entire_stack_two_player(e);
    let clue = e.state.players[0]
        .battlefield
        .iter()
        .copied()
        .find(|oid| {
            !before.contains(oid)
                && e.state.objects[oid].is_token()
                && e.state.objects[oid].card_id == "clue"
        })
        .expect("Air Nomad Legacy's entry trigger creates a Clue token");
    assert_eq!(
        e.characteristics(clue)
            .expect("token characteristics")
            .mana_value,
        0,
        "a non-copy token has mana value 0"
    );
    clue
}

fn cast_three_steps_ahead_copy(e: &mut GameEngine, source: u32) -> u32 {
    inject_card_into_hand(e, 0, "three_steps_ahead");
    give_mana(
        e,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "three_steps_ahead");
    let command = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(hand_cast_source(slot)),
            selected_modes: vec![SelectedSpellMode {
                mode_index: 1,
                targets: target_object(source),
            }],
            cast_cost_group_selections: vec![CastCostGroupSelection {
                group_index: 0,
                option_index: 1,
                ..Default::default()
            }],
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &command)
        .expect("cast Three Steps Ahead in its copy mode");
    resolve_entire_stack_two_player(e);
    e.state.players[0]
        .battlefield
        .iter()
        .copied()
        .find(|oid| *oid != source && e.state.objects[oid].is_token())
        .expect("Three Steps Ahead creates a token copy")
}

fn copy_permanent_token(
    e: &mut GameEngine,
    card_id: &str,
    power: u32,
    toughness: u32,
) -> (u32, u32) {
    let source = inject_creature_with_stats(e, 0, card_id, power, toughness);
    let token = cast_three_steps_ahead_copy(e, source);
    assert!(e.state.objects[&token].is_token());
    assert!(e.state.objects[&token].token_origin.is_some());
    (source, token)
}

// ---------------------------------------------------------------------------
// Simplest and hardest canaries for each family.

#[test]
fn q177_canary_union_simplest_lava_flow_destroys_creature_or_land() {
    let mut e = engine(177_001_001);
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let bystander = inject_creature_with_stats(&mut e, 1, "savannah_lions", 2, 1);
    let case = &union_cases()[5];
    let (_, spell) = cast_at(&mut e, case, target_object(creature)).expect("cast Lava Flow");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&creature].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);

    let mut e = engine(177_001_002);
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let (_, _) = cast_at(&mut e, case, target_object(land)).expect("cast Lava Flow at a land");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&land].zone, Zone::Graveyard);
}

#[test]
fn q177_canary_union_hardest_stream_of_acid_destroys_land_or_nonblack_creature() {
    let case = &union_cases()[7];
    let mut e = engine(177_001_003);
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let black = inject_creature_with_stats(&mut e, 1, "gavony_unhallowed", 2, 4);
    let (_, _) = cast_at(&mut e, case, target_object(land)).expect("cast Stream of Acid at land");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&land].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&black].zone, Zone::Battlefield);

    let mut e = engine(177_001_004);
    let green = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let black = inject_creature_with_stats(&mut e, 1, "gavony_unhallowed", 2, 4);
    rejected_without_spending(&mut e, case, target_object(black), "rejects black creature");
    clear_pool(&mut e);
    let (_, _) = cast_at(&mut e, case, target_object(green)).expect("cast at nonblack creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&green].zone, Zone::Graveyard);
}

#[test]
fn q177_canary_filtered_simplest_defenestrate_destroys_nonflying_creature() {
    let mut e = engine(177_002_001);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let flier = inject_creature_with_stats(&mut e, 1, "windreaper_falcon", 1, 1);
    let case = &filtered_destroy_cases()[0];
    rejected_without_spending(&mut e, case, target_object(flier), "rejects a flier");
    clear_pool(&mut e);
    let (_, spell) = cast_at(&mut e, case, target_object(bear)).expect("cast Defenestrate");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&flier].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
}

#[test]
fn q177_canary_filtered_hardest_ultimate_price_destroys_monocolored_creature() {
    let case = &filtered_destroy_cases()[4];
    let mut e = engine(177_002_002);
    let mono = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let multi = inject_creature_with_stats(&mut e, 1, "windreaper_falcon", 1, 1);
    let colorless = inject_creature_with_stats(&mut e, 1, "juggernaut", 5, 3);
    rejected_without_spending(&mut e, case, target_object(multi), "rejects multicolored");
    rejected_without_spending(&mut e, case, target_object(colorless), "rejects colorless");
    clear_pool(&mut e);
    let (_, spell) = cast_at(&mut e, case, target_object(mono)).expect("cast at monocolored");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&mono].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&multi].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&colorless].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
}

#[test]
fn q177_canary_exile_simplest_pillar_of_light_exiles_toughness_four() {
    let mut e = engine(177_003_001);
    let big = inject_creature_with_stats(&mut e, 1, "gavony_unhallowed", 2, 4);
    let small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let case = &exile_cases()[0];
    rejected_without_spending(&mut e, case, target_object(small), "rejects toughness 2");
    clear_pool(&mut e);
    let (_, spell) = cast_at(&mut e, case, target_object(big)).expect("cast Pillar of Light");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&big].zone, Zone::Exile);
    assert!(e.state.players[1].exile.contains(&big));
    assert_eq!(e.state.objects[&small].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
}

#[test]
fn q177_canary_exile_hardest_shoot_down_exiles_artifact_enchantment_or_flier() {
    let case = &exile_cases()[2];
    let mut e = engine(177_003_002);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
    let flier = inject_creature_with_stats(&mut e, 1, "windreaper_falcon", 1, 1);
    let grounded = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    rejected_without_spending(
        &mut e,
        case,
        target_object(grounded),
        "rejects a nonflying creature",
    );
    rejected_without_spending(&mut e, case, target_object(land), "rejects a land");
    clear_pool(&mut e);
    for target in [artifact, enchantment, flier] {
        let (_, _) = cast_at(&mut e, case, target_object(target)).expect("cast Shoot Down");
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&target].zone, Zone::Exile);
    }
    assert_eq!(e.state.objects[&grounded].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);
}

#[test]
fn q177_fragmentize_and_natural_state_apply_x_and_token_mana_value_rulings() {
    let cases = filtered_destroy_cases();
    for (offset, id) in ["fragmentize", "natural_state"].iter().enumerate() {
        let case = cases
            .iter()
            .find(|case| case.id == *id)
            .expect("filtered destroy case");

        let mut e = engine(177_070_000 + offset as u64 * 100);
        let x_permanent = cast_astral_cornucopia_x4(&mut e);
        let (_, spell) = cast_at(&mut e, case, target_object(x_permanent))
            .unwrap_or_else(|error| panic!("{id}: X-cost permanent: {error}"));
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{id}: exact printed cost");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&x_permanent].zone,
            Zone::Graveyard,
            "{id}: destroys an X-cost artifact whose battlefield mana value is 0"
        );
        assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard, "{id}");

        let mut e = engine(177_070_050 + offset as u64 * 100);
        let clue = create_clue_token(&mut e);
        let (_, spell) = cast_at(&mut e, case, target_object(clue))
            .unwrap_or_else(|error| panic!("{id}: artifact token: {error}"));
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{id}: exact printed cost");
        resolve_entire_stack_two_player(&mut e);
        assert!(
            !e.state.objects.contains_key(&clue),
            "{id}: destroys a non-copy artifact token with mana value 0, then it ceases to exist"
        );
        assert!(!e.state.players[0].graveyard.contains(&clue), "{id}");
        assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard, "{id}");
    }

    let fragmentize = cases
        .iter()
        .find(|case| case.id == "fragmentize")
        .expect("Fragmentize");
    let natural_state = cases
        .iter()
        .find(|case| case.id == "natural_state")
        .expect("Natural State");

    let mut e = engine(177_071_001);
    let (source, token) = copy_permanent_token(&mut e, "juggernaut", 5, 3);
    assert_eq!(e.characteristics(token).unwrap().mana_value, 4);
    let (_, spell) = cast_at(&mut e, fragmentize, target_object(token))
        .expect("Fragmentize accepts a copied artifact with mana value 4");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert!(!e.state.objects.contains_key(&token));
    assert!(!e.state.players[0].graveyard.contains(&token));
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);

    let mut e = engine(177_071_002);
    let (source, token) = copy_permanent_token(&mut e, "nyxborn_brute", 7, 3);
    assert_eq!(e.characteristics(token).unwrap().mana_value, 5);
    rejected_without_spending(
        &mut e,
        fragmentize,
        target_object(token),
        "rejects a copied enchantment with mana value 5",
    );
    assert_eq!(e.state.objects[&token].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);

    let mut e = engine(177_071_003);
    let (source, token) = copy_permanent_token(&mut e, "nyxborn_courser", 2, 4);
    assert_eq!(e.characteristics(token).unwrap().mana_value, 3);
    let (_, spell) = cast_at(&mut e, natural_state, target_object(token))
        .expect("Natural State accepts a copied enchantment with mana value 3");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert!(!e.state.objects.contains_key(&token));
    assert!(!e.state.players[0].graveyard.contains(&token));
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);

    let mut e = engine(177_071_004);
    let (source, token) = copy_permanent_token(&mut e, "juggernaut", 5, 3);
    assert_eq!(e.characteristics(token).unwrap().mana_value, 4);
    rejected_without_spending(
        &mut e,
        natural_state,
        target_object(token),
        "rejects a copied artifact with mana value 4",
    );
    assert_eq!(e.state.objects[&token].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
}

// ---------------------------------------------------------------------------
// Shared family coverage.

#[test]
fn q177_union_destroy_cards_cast_at_exact_costs_and_destroy_each_legal_type() {
    for (index, case) in union_cases().iter().enumerate() {
        for (branch, fixture) in case.legal.iter().enumerate() {
            assert_legal_cast(case, fixture, 177_010_000 + (index * 16 + branch) as u64);
        }
    }
}

#[test]
fn q177_union_destroy_cards_reject_excluded_types_players_underfunded_and_stale_targets() {
    for (index, case) in union_cases().iter().enumerate() {
        assert_rejections(case, 177_020_000 + index as u64 * 200);
        assert_stale(case, 177_021_000 + index as u64 * 200);
    }
}

#[test]
fn q177_union_destroy_cards_allow_regeneration_and_recheck_resolution() {
    for (index, case) in union_cases().iter().enumerate() {
        assert_regeneration_saves(case, 177_022_000 + index as u64);
        assert_recheck(case, 177_023_000 + index as u64);
    }
}

#[test]
fn q177_filtered_destroy_cards_cast_at_exact_costs_and_destroy_matching_types() {
    for (index, case) in filtered_destroy_cases().iter().enumerate() {
        for (branch, fixture) in case.legal.iter().enumerate() {
            assert_legal_cast(case, fixture, 177_030_000 + (index * 16 + branch) as u64);
        }
    }
}

#[test]
fn q177_filtered_destroy_cards_reject_nonmatching_targets_players_underfunded_and_stale() {
    for (index, case) in filtered_destroy_cases().iter().enumerate() {
        assert_rejections(case, 177_040_000 + index as u64 * 200);
        assert_stale(case, 177_041_000 + index as u64 * 200);
    }
}

#[test]
fn q177_filtered_destroy_cards_allow_regeneration_and_recheck_target_characteristics() {
    for (index, case) in filtered_destroy_cases().iter().enumerate() {
        assert_regeneration_saves(case, 177_042_000 + index as u64);
        assert_recheck(case, 177_043_000 + index as u64);
    }
}

#[test]
fn q177_filtered_exile_cards_cast_at_exact_costs_and_exile_matching_permanents() {
    for (index, case) in exile_cases().iter().enumerate() {
        for (branch, fixture) in case.legal.iter().enumerate() {
            assert_legal_cast(case, fixture, 177_050_000 + (index * 16 + branch) as u64);
        }
    }
}

#[test]
fn q177_filtered_exile_cards_reject_nonmatching_targets_players_underfunded_and_stale() {
    for (index, case) in exile_cases().iter().enumerate() {
        assert_rejections(case, 177_060_000 + index as u64 * 200);
        assert_stale(case, 177_061_000 + index as u64 * 200);
    }
}

#[test]
fn q177_filtered_exile_cards_recheck_target_characteristics_on_resolution() {
    for (index, case) in exile_cases().iter().enumerate() {
        assert_recheck(case, 177_062_000 + index as u64);
    }
}
