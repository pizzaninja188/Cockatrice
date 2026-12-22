//! Actual-card scenarios for the queue-v139 three-family batch:
//!
//! * `q139-01-graveyard-exile-spells`: Coffin Purge, Cremate, Fade from Memory, Headstone,
//!   Purify the Grave;
//! * `q139-02-sacrifice-graveyard-exile`: Crypt Creeper, Heap Doll, Sewerdreg;
//! * `q139-03-tap-untap-cantrips`: Pressure Point, Refocus, Twitch.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 115.1/601.2c (targets), 121.1 (draw), 406.2/701.7b (exile), 503.1 (the next upkeep), 602.1a/
//! 602.2 (activated abilities choose targets before costs), 603.7a-b/d (delayed triggers),
//! 608.2b (stale targets), 701.21a (sacrifice as a cost), 701.26 (tap and untap), 702.14a-d
//! (landwalk), 702.29a-b (cycling) and 702.34a-b (flashback).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, AbilitySourceZone, ActivateAbility, CastMethod, CastSpell,
    ResolutionChoiceDecision, RuledCommand, TargetRef,
};

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("island", opposing),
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

fn target(object_id: u32) -> TargetRef {
    TargetRef {
        object_id,
        group_index: 0,
        ..Default::default()
    }
}

fn gift(m: &ManaGift) -> ManaGift {
    ManaGift {
        w: m.w,
        u: m.u,
        b: m.b,
        r: m.r,
        g: m.g,
        c: m.c,
    }
}

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn card_in_graveyard(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let object = inject_card_into_hand(e, player, card_id);
    e.state.players[player].hand.retain(|oid| *oid != object);
    e.state.players[player].graveyard.push(object);
    let state = e.state.objects.get_mut(&object).expect("graveyard card");
    state.zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(object).or_default() += 1;
    object
}

fn move_to_exile(e: &mut GameEngine, object: u32) {
    let owner = e.state.objects[&object].owner as usize;
    e.state.players[owner]
        .graveyard
        .retain(|oid| *oid != object);
    e.state.players[owner].exile.push(object);
    e.state.objects.get_mut(&object).expect("object").zone = Zone::Exile;
    *e.state.zone_change_generation.entry(object).or_default() += 1;
}

fn cast_from_hand(
    e: &mut GameEngine,
    player: i32,
    card_id: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) {
    let index = player as usize;
    give_mana(e, player, mana);
    let slot = inject_card_into_hand(e, index, card_id);
    let hand_slot = e.state.players[index]
        .hand
        .iter()
        .position(|oid| *oid == slot)
        .expect("the injected spell is in hand");
    e.apply_scenario_command(player, &cast_spell(hand_slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error}"));
    resolve_entire_stack_two_player(e);
}

fn cast_flashback(
    e: &mut GameEngine,
    player: i32,
    object: u32,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) {
    give_mana(e, player, mana);
    let generation = e
        .state
        .zone_change_generation
        .get(&object)
        .copied()
        .unwrap_or(0);
    e.apply_scenario_command(
        player,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(CastSpell {
                cast_method: CastMethod::Flashback as i32,
                targets,
                source: Some(graveyard_cast_source(object, generation)),
                ..Default::default()
            })),
        },
    )
    .unwrap_or_else(|error| panic!("flashback cast: {error}"));
    resolve_entire_stack_two_player(e);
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

fn advance_to_upkeep_of(e: &mut GameEngine, _caster: i32) {
    let ending = e.state.active_player_id();
    end_active_turn(e, ending);
    assert_eq!(e.state.active_player_id(), 1 - ending);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
    pass_priority_round(e);
    resolve_entire_stack_two_player(e);
}

// ── 01 spells that exile one graveyard card ─────────────────────────────

#[test]
fn q139_graveyard_exile_canary_cremate_exiles_and_draws() {
    let mut e = engine(139_010_001, &[], &[]);
    let victim = card_in_graveyard(&mut e, 1, "grizzly_bears");
    let library_before = e.state.players[0].library.len();
    let opponent_library_before = e.state.players[1].library.len();
    cast_from_hand(
        &mut e,
        0,
        "cremate",
        ManaGift {
            b: 1,
            ..Default::default()
        },
        vec![target(victim)],
    );
    assert_eq!(e.state.objects[&victim].zone, Zone::Exile);
    assert!(
        !e.state.players[1].graveyard.contains(&victim),
        "the chosen card left the graveyard"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "Cremate draws exactly one card"
    );
    assert_eq!(
        e.state.players[1].library.len(),
        opponent_library_before,
        "the opponent's library is untouched"
    );
}

#[test]
fn q139_graveyard_exile_cards_exile_the_printed_targets_and_apply_no_immediate_draw() {
    // Coffin Purge, Purify the Grave and Fade from Memory have no draw on cast; Headstone defers
    // its draw to the next upkeep. Cast each and verify only the exile happened immediately.
    for (index, (id, mana)) in [
        (
            "coffin_purge",
            ManaGift {
                b: 1,
                ..Default::default()
            },
        ),
        (
            "fade_from_memory",
            ManaGift {
                b: 1,
                ..Default::default()
            },
        ),
        (
            "headstone",
            ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "purify_the_grave",
            ManaGift {
                w: 1,
                ..Default::default()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(139_011_000 + index as u64, &[], &[]);
        let victim = card_in_graveyard(&mut e, 1, "grizzly_bears");
        let library_before = e.state.players[0].library.len();
        cast_from_hand(&mut e, 0, id, gift(&mana), vec![target(victim)]);
        assert_eq!(e.state.objects[&victim].zone, Zone::Exile, "{id}: exiled");
        assert_eq!(
            e.state.players[0].library.len(),
            library_before,
            "{id}: no immediate draw"
        );
    }
}

#[test]
fn q139_graveyard_exile_headstone_draws_at_the_next_upkeep() {
    let mut e = engine(139_012_001, &[], &[]);
    let victim = card_in_graveyard(&mut e, 1, "grizzly_bears");
    let library_before = e.state.players[0].library.len();
    let hand_before = e.state.players[0].hand.len();
    cast_from_hand(
        &mut e,
        0,
        "headstone",
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
        vec![target(victim)],
    );
    assert_eq!(e.state.objects[&victim].zone, Zone::Exile);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "no draw when Headstone resolves"
    );
    advance_to_upkeep_of(&mut e, 0);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "the delayed draw adds one card beyond the injected Headstone"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "the delayed draw takes exactly one card at the next upkeep"
    );
}

#[test]
fn q139_graveyard_exile_flashback_cards_exile_themselves_after_resolving() {
    for (index, (id, mana)) in [
        (
            "coffin_purge",
            ManaGift {
                b: 1,
                ..Default::default()
            },
        ),
        (
            "purify_the_grave",
            ManaGift {
                w: 1,
                ..Default::default()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(139_013_000 + index as u64, &[], &[]);
        let spell = card_in_graveyard(&mut e, 0, id);
        let victim = card_in_graveyard(&mut e, 1, "grizzly_bears");
        cast_flashback(&mut e, 0, spell, gift(&mana), vec![target(victim)]);
        assert_eq!(e.state.objects[&victim].zone, Zone::Exile, "{id}: target");
        assert_eq!(
            e.state.objects[&spell].zone,
            Zone::Exile,
            "{id}: CR 702.34a exiles the flashback spell"
        );
        assert!(
            !e.state.players[0].graveyard.contains(&spell),
            "{id}: it is not put into the graveyard"
        );
    }
}

#[test]
fn q139_graveyard_exile_fade_from_memory_cycles_from_hand() {
    let mut e = engine(139_014_001, &[], &[]);
    let source = inject_card_into_hand(&mut e, 0, "fade_from_memory");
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
        .expect("activate the printed cycling ability");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "cycling draws exactly one card"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the discarded card and the drawn card cancel out"
    );
    assert!(
        e.state.players[0].graveyard.contains(&source),
        "the cycled card is in its owner's graveyard"
    );
}

#[test]
fn q139_graveyard_exile_rejects_a_stale_target_and_does_not_draw() {
    let mut e = engine(139_015_001, &[], &[]);
    let victim = card_in_graveyard(&mut e, 1, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let slot = inject_card_into_hand(&mut e, 0, "cremate");
    let hand_slot = hand_index_for_card(&e, 0, "cremate");
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![target(victim)]))
        .expect("cast Cremate");
    move_to_exile(&mut e, victim);
    let library_before = e.state.players[0].library.len();
    pass_both_players(&mut e);
    assert!(
        e.state.players[0].graveyard.contains(&slot),
        "the spell fizzles into the graveyard"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "CR 608.2b: the stale sole target means no draw"
    );
}

#[test]
fn q139_graveyard_exile_rejects_a_non_graveyard_target() {
    let mut e = engine(139_016_001, &[], &["grizzly_bears"]);
    let creature = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let slot = inject_card_into_hand(&mut e, 0, "cremate");
    let hand_slot = hand_index_for_card(&e, 0, "cremate");
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand_slot, vec![target(creature)]))
            .is_err(),
        "a battlefield creature is not a card in a graveyard"
    );
    assert_eq!(e.state.objects[&slot].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());
    assert_eq!(pool(&e).2, 1, "the rejected cast spends no black mana");
}

// ── 02 creatures that sacrifice themselves to exile a graveyard card ─────

struct SacrificeCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
}

fn sacrifice_cases() -> [SacrificeCase; 3] {
    [
        SacrificeCase {
            id: "crypt_creeper",
            mana: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
            power: 2,
            toughness: 1,
        },
        SacrificeCase {
            id: "heap_doll",
            mana: ManaGift {
                c: 1,
                ..Default::default()
            },
            power: 1,
            toughness: 1,
        },
        SacrificeCase {
            id: "sewerdreg",
            mana: ManaGift {
                b: 2,
                c: 3,
                ..Default::default()
            },
            power: 3,
            toughness: 3,
        },
    ]
}

fn cast_creature_exact(e: &mut GameEngine, case: &SacrificeCase) -> u32 {
    give_mana(e, 0, gift(&case.mana));
    let slot = inject_card_into_hand(e, 0, case.id);
    let hand_slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {}: {error}", case.id));
    assert_eq!(pool(e), (0, 0, 0, 0, 0, 0), "{}: exact cast cost", case.id);
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Battlefield,
        "{}",
        case.id
    );
    assert_eq!(e.effective_power(slot), Some(case.power), "{}", case.id);
    assert_eq!(
        e.effective_toughness(slot),
        Some(case.toughness),
        "{}",
        case.id
    );
    slot
}

#[test]
fn q139_sacrifice_graveyard_canary_heap_doll_sacrifices_and_exiles() {
    let case = &sacrifice_cases()[1];
    let mut e = engine(139_020_001, &[], &[]);
    let source = cast_creature_exact(&mut e, case);
    let victim = card_in_graveyard(&mut e, 1, "grizzly_bears");
    e.apply_scenario_command(
        0,
        &activate_ability_for(&e, source, 0, vec![target(victim)]),
    )
    .expect("activate the sacrifice ability");
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Graveyard,
        "the source paid its own cost"
    );
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&victim].zone, Zone::Exile);
}

#[test]
fn q139_sacrifice_graveyard_cards_have_the_printed_body_and_exile_one_card() {
    for (index, case) in sacrifice_cases().iter().enumerate() {
        let mut e = engine(139_021_000 + index as u64, &[], &[]);
        let source = cast_creature_exact(&mut e, case);
        let first = card_in_graveyard(&mut e, 0, "forest");
        let second = card_in_graveyard(&mut e, 1, "grizzly_bears");
        e.apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![target(first)]))
            .unwrap_or_else(|error| panic!("{}: activate: {error}", case.id));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&first].zone, Zone::Exile, "{}", case.id);
        assert_eq!(
            e.state.objects[&second].zone,
            Zone::Graveyard,
            "{}: only the chosen card is exiled",
            case.id
        );
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Graveyard,
            "{}: the source was sacrificed",
            case.id
        );
    }
}

#[test]
fn q139_sacrifice_graveyard_rejects_a_battlefield_permanent_target() {
    // CR 602.2b: targets are chosen before costs are paid. The source is still on the battlefield,
    // so it is not a card in a graveyard and cannot be its own target.
    let mut e = engine(139_022_001, &[], &[]);
    let source = cast_creature_exact(&mut e, &sacrifice_cases()[0]);
    assert!(
        e.apply_scenario_command(
            0,
            &activate_ability_for(&e, source, 0, vec![target(source)]),
        )
        .is_err(),
        "the battlefield source is not a legal graveyard target"
    );
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q139_sacrifice_graveyard_rejects_activation_without_a_graveyard_card() {
    let mut e = engine(139_023_001, &[], &[]);
    let source = cast_creature_exact(&mut e, &sacrifice_cases()[1]);
    // No card is in either graveyard at this point.
    assert!(
        e.apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
            .is_err(),
        "there is no legal graveyard target"
    );
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q139_sacrifice_graveyard_sewerdreg_casts_and_exiles() {
    let mut e = engine(139_024_001, &[], &[]);
    let source = cast_creature_exact(&mut e, &sacrifice_cases()[2]);
    let victim = card_in_graveyard(&mut e, 1, "grizzly_bears");
    e.apply_scenario_command(
        0,
        &activate_ability_for(&e, source, 0, vec![target(victim)]),
    )
    .expect("activate the printed ability");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&victim].zone, Zone::Exile);
}

// ── 03 tap/untap cantrips ───────────────────────────────────────────────

#[test]
fn q139_tap_untap_canary_pressure_point_taps_and_draws() {
    let mut e = engine(139_030_001, &[], &["grizzly_bears"]);
    let creature = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let library_before = e.state.players[0].library.len();
    cast_from_hand(
        &mut e,
        0,
        "pressure_point",
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
        vec![target(creature)],
    );
    assert!(e.state.objects[&creature].tapped, "the target is tapped");
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "Pressure Point draws exactly one card"
    );
}

#[test]
fn q139_tap_untap_refocus_untaps_and_draws() {
    let mut e = engine(139_031_001, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state.objects.get_mut(&creature).expect("creature").tapped = true;
    let library_before = e.state.players[0].library.len();
    cast_from_hand(
        &mut e,
        0,
        "refocus",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        vec![target(creature)],
    );
    assert!(!e.state.objects[&creature].tapped, "the target is untapped");
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "Refocus draws exactly one card"
    );
}

#[test]
fn q139_tap_untap_twitch_taps_or_untaps_each_printed_class() {
    // Twitch's target may be an artifact, creature, or land. Both resolution branches are
    // exercised on each class. The branch list is the engine's published Tap/Untap pair.
    for (index, (card_id, starts_tapped)) in [
        ("bonesplitter", false),
        ("grizzly_bears", false),
        ("forest", true),
    ]
    .into_iter()
    .enumerate()
    {
        for (branch, expect_tapped) in [(0u32, true), (1u32, false)] {
            let mut e = engine(139_032_000 + (index as u64 * 2) + branch as u64, &[], &[]);
            let permanent = inject_permanent_on_battlefield(&mut e, 0, card_id);
            e.state
                .objects
                .get_mut(&permanent)
                .expect("permanent")
                .tapped = starts_tapped;
            give_mana(
                &mut e,
                0,
                ManaGift {
                    u: 1,
                    c: 2,
                    ..Default::default()
                },
            );
            let library_before = e.state.players[0].library.len();
            let slot = inject_card_into_hand(&mut e, 0, "twitch");
            let hand_slot = hand_index_for_card(&e, 0, "twitch");
            e.apply_scenario_command(0, &cast_spell(hand_slot, vec![target(permanent)]))
                .expect("cast Twitch");
            let _parked = e.apply_scenario_command(0, &pass()).expect("caster pass");
            let parked = e.apply_scenario_command(1, &pass()).expect("opponent pass");
            let choice = find_resolution_choice(&parked).expect("tap-or-untap choice");
            assert_eq!(choice.deciding_player_id, 0);
            let mut command = submit_resolution_decision(ResolutionChoiceDecision::SelectBranch);
            let Some(Cmd::SubmitResolutionChoice(answer)) = command.cmd.as_mut() else {
                unreachable!()
            };
            answer.resolution_prompt_id = choice.resolution_prompt_id;
            answer.selected_branch_index = branch;
            e.apply_scenario_command(0, &command)
                .unwrap_or_else(|error| panic!("{card_id} branch {branch}: {error}"));
            resolve_entire_stack_two_player(&mut e);
            assert_eq!(
                e.state.objects[&permanent].tapped, expect_tapped,
                "{card_id} branch {branch}"
            );
            assert!(
                e.state.players[0].graveyard.contains(&slot),
                "{card_id} branch {branch}: the spell went to the graveyard"
            );
            assert_eq!(
                e.state.players[0].library.len(),
                library_before - 1,
                "{card_id} branch {branch}: Twitch draws exactly one card"
            );
        }
    }
}

#[test]
fn q139_tap_untap_spells_draw_when_the_state_change_is_a_no_op() {
    // Pressure Point on an already-tapped creature still draws; Refocus on an already-untapped
    // creature still draws. The rulings distinguish that from an illegal target.
    let mut e = engine(139_033_001, &[], &["grizzly_bears"]);
    let tapped = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.state.objects.get_mut(&tapped).expect("creature").tapped = true;
    let library_before = e.state.players[0].library.len();
    cast_from_hand(
        &mut e,
        0,
        "pressure_point",
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
        vec![target(tapped)],
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "Pressure Point draws even when the creature was already tapped"
    );

    let mut e = engine(139_033_002, &[], &[]);
    let untapped = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let library_before = e.state.players[0].library.len();
    cast_from_hand(
        &mut e,
        0,
        "refocus",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        vec![target(untapped)],
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "Refocus draws even when the creature was already untapped"
    );
}

#[test]
fn q139_tap_untap_spells_reject_illegal_targets_and_fizzle_stale_ones() {
    let mut e = engine(139_034_001, &[], &[]);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "abundance");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = inject_card_into_hand(&mut e, 0, "twitch");
    let hand_slot = hand_index_for_card(&e, 0, "twitch");
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand_slot, vec![target(enchantment)]))
            .is_err(),
        "Twitch cannot target an enchantment"
    );
    assert_eq!(e.state.objects[&slot].zone, Zone::Hand);

    let mut e = engine(139_034_002, &[], &["grizzly_bears"]);
    let creature = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = inject_card_into_hand(&mut e, 0, "pressure_point");
    let hand_slot = hand_index_for_card(&e, 0, "pressure_point");
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![target(creature)]))
        .expect("cast Pressure Point");
    e.state.players[1]
        .battlefield
        .retain(|oid| *oid != creature);
    e.state.players[1].graveyard.push(creature);
    e.state.objects.get_mut(&creature).expect("creature").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(creature).or_default() += 1;
    let library_before = e.state.players[0].library.len();
    pass_both_players(&mut e);
    assert!(
        e.state.players[0].graveyard.contains(&slot),
        "the stale spell fizzles"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "an illegal target at resolution means no draw"
    );

    // Refocus shares the same stale-sole-target contract.
    let mut e = engine(139_034_003, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = inject_card_into_hand(&mut e, 0, "refocus");
    let hand_slot = hand_index_for_card(&e, 0, "refocus");
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![target(creature)]))
        .expect("cast Refocus");
    e.state.players[0]
        .battlefield
        .retain(|oid| *oid != creature);
    e.state.players[0].graveyard.push(creature);
    e.state.objects.get_mut(&creature).expect("creature").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(creature).or_default() += 1;
    let library_before = e.state.players[0].library.len();
    pass_both_players(&mut e);
    assert!(
        e.state.players[0].graveyard.contains(&slot),
        "the stale Refocus fizzles"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "Refocus does not draw for a stale target"
    );
}

#[test]
fn q139_tap_untap_twitch_may_decline_the_state_change_and_still_draws() {
    let mut e = engine(139_035_001, &[], &["grizzly_bears"]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let library_before = e.state.players[0].library.len();
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = inject_card_into_hand(&mut e, 0, "twitch");
    let hand_slot = hand_index_for_card(&e, 0, "twitch");
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![target(creature)]))
        .expect("cast Twitch");
    let _parked = e.apply_scenario_command(0, &pass()).expect("caster pass");
    let parked = e.apply_scenario_command(1, &pass()).expect("opponent pass");
    let choice = find_resolution_choice(&parked).expect("tap-or-untap choice");
    let mut command = submit_resolution_decision(ResolutionChoiceDecision::Decline);
    let Some(Cmd::SubmitResolutionChoice(answer)) = command.cmd.as_mut() else {
        unreachable!()
    };
    answer.resolution_prompt_id = choice.resolution_prompt_id;
    e.apply_scenario_command(0, &command)
        .expect("decline the state change");
    resolve_entire_stack_two_player(&mut e);
    assert!(!e.state.objects[&creature].tapped, "no state change");
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "Twitch still draws after the may choice is declined"
    );
    assert!(e.state.players[0].graveyard.contains(&slot));
}

#[test]
fn q139_tap_untap_twitch_fizzles_when_the_legal_target_leaves_before_resolution() {
    let mut e = engine(139_036_001, &[], &["grizzly_bears"]);
    let creature = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = inject_card_into_hand(&mut e, 0, "twitch");
    let hand_slot = hand_index_for_card(&e, 0, "twitch");
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![target(creature)]))
        .expect("cast Twitch");
    e.state.players[1]
        .battlefield
        .retain(|oid| *oid != creature);
    e.state.players[1].graveyard.push(creature);
    e.state.objects.get_mut(&creature).expect("creature").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(creature).or_default() += 1;
    let library_before = e.state.players[0].library.len();
    pass_both_players(&mut e);
    assert!(
        e.state.players[0].graveyard.contains(&slot),
        "the stale Twitch fizzles"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "no branch and no draw after the legal target left"
    );
}
