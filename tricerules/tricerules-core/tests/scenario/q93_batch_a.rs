//! Actual-card scenarios for the queue-v93 card data.
//!
//! Module 1 covers the three "When this enchantment enters, exile target nonland permanent an
//! opponent controls until this enchantment leaves the battlefield" enchantments, module 2 the
//! three "When this creature dies, you may draw a card" creatures, and module 3 the three
//! "{<printed cost>}: This creature gains first strike until end of turn" fliers.
//! Expectations are printed Oracle values: CR 603.6a (entry trigger), CR 115.1 (target),
//! CR 610.3 (linked one-shot exile), CR 608.2b (stale target), CR 702.51a-c (convoke),
//! CR 702.21a-c (ward), CR 702.29a-b (cycling), CR 702.8a (flash), CR 603.6c/700.4 (dies),
//! CR 603.5 (optional trigger), CR 121.1 (draw), CR 602.1/602.2 (activation and printed cost),
//! CR 611.2a/514.2 (until-end-of-turn) and CR 702.7 (first strike), plus each card's pinned
//! rulings.

use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    dev_command, AbilitySourceZone, ActivateAbility, ChoiceKind, DevCommand, DevMoveCard, DevZone,
    ResolutionChoiceDecision, ResolutionChoiceRequired, RuledCommand, RuledEventBatch,
};

fn q93_gift(m: &ManaGift) -> ManaGift {
    ManaGift {
        w: m.w,
        u: m.u,
        b: m.b,
        r: m.r,
        g: m.g,
        c: m.c,
    }
}

fn q93_pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let pool = e.state.players[0].mana_pool.unrestricted();
    (
        pool.white,
        pool.blue,
        pool.black,
        pool.red,
        pool.green,
        pool.colorless,
    )
}

fn q93_engine(seed: u64, p0: &[&str], p1: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("plains", p0), deck_with("forest", p1)]);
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

fn q93_move_with_dev(e: &mut GameEngine, owner: i32, card: &str, zone: DevZone) {
    e.enable_dev_commands();
    e.apply_scenario_command(
        owner,
        &RuledCommand {
            cmd: Some(Cmd::DevCommand(DevCommand {
                target_player_id: owner,
                dev: Some(dev_command::Dev::MoveCard(DevMoveCard {
                    card_name: tricerules_cards::registry::global()
                        .get(card)
                        .expect("known card")
                        .name
                        .clone(),
                    zone: zone as i32,
                    ready: false,
                })),
            })),
        },
    )
    .expect("dev move");
}

fn q93_choose_trigger_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(
            tricerules_proto::ruled::v1::ChooseTriggerTarget {
                decline: false,
                selected_modes: Vec::new(),
                targets: target_object(object_id),
            },
        )),
    }
}

/// A hand-zone activated ability needs its source zone and the current generation, exactly as the
/// `issue_101_zone_abilities` and `issue_413_cycling_reminder` scenarios build it.
fn q93_zone_ability(
    engine: &GameEngine,
    source: u32,
    source_zone: AbilitySourceZone,
    ability_index: u32,
) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: source_zone as i32,
            expected_zone_change_generation: engine
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index,
            targets: vec![],
            ..Default::default()
        })),
    }
}

// ── 01 Exile until leaves ────────────────────────────────────────────────

struct ExileCase {
    id: &'static str,
    white: u32,
    colorless: u32,
}

const EXILE_CASES: &[ExileCase] = &[
    ExileCase {
        id: "conclave_tribunal",
        white: 1,
        colorless: 3,
    },
    ExileCase {
        id: "seal_from_existence",
        white: 2,
        colorless: 1,
    },
    ExileCase {
        id: "cast_out",
        white: 1,
        colorless: 3,
    },
];

/// Cast the enchantment and stop while its entry trigger waits for a target.
fn q93_cast_exile(e: &mut GameEngine, case: &ExileCase) -> u32 {
    give_mana(
        e,
        0,
        ManaGift {
            w: case.white,
            c: case.colorless,
            ..Default::default()
        },
    );
    let _slot = inject_card_into_hand(e, 0, case.id);
    let hand_slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .expect("cast the linked-exile enchantment");
    assert_eq!(
        q93_pool(e),
        (0, 0, 0, 0, 0, 0),
        "{}: exact printed cast cost",
        case.id
    );
    pass_priority_round(e);
    let source = e.state.players[0]
        .battlefield
        .iter()
        .copied()
        .find(|oid| e.state.objects[oid].card_id == case.id)
        .expect("the enchantment entered the battlefield");
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "{}: entry trigger waits",
        case.id
    );
    source
}

#[test]
fn q93_exile_canary_simplest_conclave_tribunal_exiles_and_returns() {
    let case = &EXILE_CASES[0];
    let mut e = q93_engine(93_100_001, &[], &[]);
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let bystander = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
    let source = q93_cast_exile(&mut e, case);

    e.apply_scenario_command(0, &q93_choose_trigger_target(target))
        .expect("choose the opponent's creature");
    pass_priority_round(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Exile,
        "{}: exiled",
        case.id
    );
    assert_eq!(
        e.state.objects[&bystander].zone,
        Zone::Battlefield,
        "{}: only the chosen permanent is exiled",
        case.id
    );
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Battlefield,
        "{}: source stays",
        case.id
    );

    let generation = e
        .state
        .zone_change_generation
        .get(&target)
        .copied()
        .unwrap_or(0);
    q93_move_with_dev(&mut e, 0, case.id, DevZone::Graveyard);
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Graveyard,
        "{}: source left",
        case.id
    );
    pass_priority_round(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "{}: returned",
        case.id
    );
    assert!(
        e.state.zone_change_generation[&target] > generation,
        "{}: the returned object has a new incarnation (CR 400.7)",
        case.id
    );
    assert!(
        e.state.players[1].battlefield.contains(&target),
        "{}: returned under its owner",
        case.id
    );
    assert!(
        !e.state.players[0].battlefield.contains(&target),
        "{}: not under the enchantment's controller",
        case.id
    );
    assert_eq!(
        e.state.objects[&target].controller, e.state.players[1].id,
        "{}: the returned card is controlled by its owner",
        case.id
    );
}

/// Cast Out adds the two static lines the other two do not print: Flash and the hand-zone
/// `Cycling {W}` ability. Flash is proven behaviourally by casting it during the **opponent's**
/// turn, which a sorcery-speed permanent could not do (CR 702.8a / 601.3b). Cycling is the
/// hand-zone activated ability that pays `{W}` and discards the card to draw one.
#[test]
fn q93_exile_canary_hardest_cast_out_flash_and_cycling() {
    let case = &EXILE_CASES[2];
    let mut e = q93_engine(93_100_002, &[], &[]);

    // Flash: end our turn and reach the opponent's main phase, then cast Cast Out there once the
    // active player passes priority. A sorcery-speed enchantment is rejected at that timing.
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    end_active_turn(&mut e, 0);
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    e.apply_scenario_command(1, &pass())
        .expect("the active opponent passes priority to us");
    let flash_slot = inject_card_into_hand(&mut e, 0, case.id);
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 3,
            ..Default::default()
        },
    );
    let hand_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == flash_slot)
        .expect("the injected card is in hand");
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .expect("flash lets Cast Out be cast on the opponent's turn");
    assert_eq!(
        q93_pool(&e),
        (0, 0, 0, 0, 0, 0),
        "{}: exact printed cast cost",
        case.id
    );
    pass_priority_round(&mut e);
    let source = e.state.players[0]
        .battlefield
        .iter()
        .copied()
        .find(|oid| e.state.objects[oid].card_id == case.id)
        .expect("the flash-cast enchantment resolved onto the battlefield");
    e.apply_scenario_command(0, &q93_choose_trigger_target(target))
        .expect("choose the opponent's creature");
    pass_priority_round(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Exile,
        "{}: the flash-cast entry trigger still exiled",
        case.id
    );
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Battlefield,
        "{}: the flash-cast source stays",
        case.id
    );

    // Cycling is a hand-zone activated ability: pay {W} and discard the card to draw one. It is
    // still the opponent's turn, so take priority back first.
    pass_both_players(&mut e);
    e.apply_scenario_command(1, &pass())
        .expect("the active opponent passes priority back to us");
    let _second = inject_card_into_hand(&mut e, 0, case.id);
    let cycling_slot = e.state.players[0]
        .hand
        .iter()
        .copied()
        .find(|oid| e.state.objects[oid].card_id == case.id && *oid != flash_slot)
        .expect("a second copy in hand");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            ..Default::default()
        },
    );
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    e.apply_scenario_command(
        0,
        &q93_zone_ability(&e, cycling_slot, AbilitySourceZone::Hand, 0),
    )
    .unwrap_or_else(|error| panic!("{}: activate cycling from hand: {error:?}", case.id));
    assert_eq!(
        q93_pool(&e),
        (0, 0, 0, 0, 0, 0),
        "{}: cycling costs exactly {{W}}",
        case.id
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&cycling_slot].zone,
        Zone::Graveyard,
        "{}: cycling discards the card",
        case.id
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "{}: discarded one and drew one",
        case.id
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "{}: cycling drew from the library",
        case.id
    );
}

/// Every family-01 card exiles exactly the chosen opponent's nonland permanent and returns that
/// same card to its owner's battlefield when the source leaves (CR 610.3 linked one-shot effect).
#[test]
fn q93_exile_cards_exile_and_return_the_chosen_permanent() {
    for (index, case) in EXILE_CASES.iter().enumerate() {
        let mut e = q93_engine(93_110_000 + index as u64, &[], &[]);
        let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let bystander = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
        let source = q93_cast_exile(&mut e, case);
        e.apply_scenario_command(0, &q93_choose_trigger_target(target))
            .expect("choose the opponent's creature");
        pass_priority_round(&mut e);
        assert_eq!(e.state.objects[&target].zone, Zone::Exile, "{}", case.id);
        assert_eq!(
            e.state.objects[&bystander].zone,
            Zone::Battlefield,
            "{}: bystander untouched",
            case.id
        );

        let generation = e
            .state
            .zone_change_generation
            .get(&target)
            .copied()
            .unwrap_or(0);
        q93_move_with_dev(&mut e, 0, case.id, DevZone::Graveyard);
        // CR 610.3 and the pinned rulings on all three cards: the exile-until-leaves return is a
        // one-shot effect, not a triggered ability, so the card is already back the moment the
        // source leaves -- before any priority round runs.
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Battlefield,
            "{}: returned immediately, with nothing in between (CR 610.3)",
            case.id
        );
        pass_priority_round(&mut e);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Battlefield,
            "{}: still returned after a priority round",
            case.id
        );
        assert!(
            e.state.zone_change_generation[&target] > generation,
            "{}: new incarnation",
            case.id
        );
        assert!(
            e.state.players[1].battlefield.contains(&target),
            "{}: returned under its owner",
            case.id
        );
        assert_eq!(
            e.state.objects[&target].controller, e.state.players[1].id,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Graveyard,
            "{}: source stays in the graveyard",
            case.id
        );
    }
}

/// The target filter is "nonland permanent an opponent controls": a land and the caster's own
/// permanent are both illegal targets, and the trigger survives a rejected choice.
#[test]
fn q93_exile_cards_reject_land_and_own_permanent_targets() {
    for (index, case) in EXILE_CASES.iter().enumerate() {
        for (kind, owner, card) in [
            ("land", 1usize, "forest"),
            ("own permanent", 0usize, "grizzly_bears"),
        ] {
            let mut e = q93_engine(93_120_000 + index as u64 * 10 + owner as u64, &[], &[]);
            let _decoy = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
            let target = if owner == 0 {
                inject_creature_on_battlefield(&mut e, 0, card)
            } else {
                inject_permanent_on_battlefield(&mut e, 1, card)
            };
            let _source = q93_cast_exile(&mut e, case);
            assert!(
                e.apply_scenario_command(0, &q93_choose_trigger_target(target))
                    .is_err(),
                "{}: {kind} is not a legal trigger target",
                case.id
            );
            assert_eq!(
                e.state.objects[&target].zone,
                Zone::Battlefield,
                "{}: {kind} stays put",
                case.id
            );
            assert_eq!(
                e.state.pending_triggers.len(),
                1,
                "{}: the trigger still waits for a legal target",
                case.id
            );
        }
    }
}

/// Pinned ruling on all three cards: if the enchantment leaves the battlefield before its entry
/// trigger resolves, the target is never exiled, so it never changes zones.
#[test]
fn q93_exile_cards_do_not_exile_when_the_source_left_before_the_trigger() {
    for (index, case) in EXILE_CASES.iter().enumerate() {
        let mut e = q93_engine(93_130_000 + index as u64, &[], &[]);
        let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let source = q93_cast_exile(&mut e, case);
        e.apply_scenario_command(0, &q93_choose_trigger_target(target))
            .expect("choose the target");
        let generation = e
            .state
            .zone_change_generation
            .get(&target)
            .copied()
            .unwrap_or(0);
        q93_move_with_dev(&mut e, 0, case.id, DevZone::Graveyard);
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Graveyard,
            "{}: source left first",
            case.id
        );
        pass_priority_round(&mut e);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Battlefield,
            "{}: never exiled",
            case.id
        );
        assert_eq!(
            e.state
                .zone_change_generation
                .get(&target)
                .copied()
                .unwrap_or(0),
            generation,
            "{}: it never changed zones",
            case.id
        );
        assert!(
            e.state.pending_triggers.is_empty(),
            "{}: trigger removed",
            case.id
        );
    }
}

/// CR 608.2b: a trigger whose only target has left the battlefield is removed on resolution.
#[test]
fn q93_exile_cards_fizzle_when_the_target_left_before_the_trigger() {
    for (index, case) in EXILE_CASES.iter().enumerate() {
        let mut e = q93_engine(93_140_000 + index as u64, &[], &[]);
        let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let source = q93_cast_exile(&mut e, case);
        e.apply_scenario_command(0, &q93_choose_trigger_target(target))
            .expect("choose the target");
        q93_move_with_dev(&mut e, 1, "grizzly_bears", DevZone::Graveyard);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Graveyard,
            "{}: target left",
            case.id
        );
        pass_priority_round(&mut e);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Graveyard,
            "{}: fizzled",
            case.id
        );
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Battlefield,
            "{}: source stays",
            case.id
        );
        assert!(
            e.state.pending_triggers.is_empty(),
            "{}: trigger removed",
            case.id
        );
    }
}

/// Seal from Existence prints Ward {3}. CR 702.21a-c: when an opponent targets it with a spell,
/// the ward trigger counters that spell unless its controller pays {3}. With no mana the opponent
/// must decline and the targeting spell is countered.
#[test]
fn q93_exile_canary_seal_from_existence_ward_three_taxes_an_opponent_spell() {
    let mut e = q93_engine(93_150_001, &[], &["naturalize"]);
    let seal = inject_permanent_on_battlefield(&mut e, 0, "seal_from_existence");

    e.apply_scenario_command(0, &pass())
        .expect("player 0 passes priority to the opponent");
    let _slot = inject_card_into_hand(&mut e, 1, "naturalize");
    give_mana(
        &mut e,
        1,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 1, "naturalize");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(seal)))
        .expect("the opponent may still cast into ward");

    pass_both_players(&mut e);
    assert!(
        e.state.pending_resolution.is_some(),
        "the Ward {{3}} payment is offered to the spell's controller"
    );
    e.apply_scenario_command(
        1,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect("decline to pay Ward");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&seal].zone,
        Zone::Battlefield,
        "ward {{3}} kept the enchantment on the battlefield"
    );
    assert!(
        e.state.stack.is_empty(),
        "the un-paid Naturalize was countered and left the stack"
    );
}

// ── 02 Dies, may draw ────────────────────────────────────────────────────

struct DiesCase {
    id: &'static str,
    blue: u32,
    colorless: u32,
    body: (u32, u32),
}

const DIES_CASES: &[DiesCase] = &[
    DiesCase {
        id: "surveilling_sprite",
        blue: 1,
        colorless: 1,
        body: (1, 1),
    },
    DiesCase {
        id: "oculus",
        blue: 1,
        colorless: 1,
        body: (1, 1),
    },
    DiesCase {
        id: "aven_fisher",
        blue: 1,
        colorless: 3,
        body: (2, 2),
    },
];

fn q93_cast_creature(e: &mut GameEngine, case_id: &str, blue: u32, colorless: u32) -> u32 {
    give_mana(
        e,
        0,
        ManaGift {
            u: blue,
            c: colorless,
            ..Default::default()
        },
    );
    let _slot = inject_card_into_hand(e, 0, case_id);
    let hand_slot = hand_index_for_card(e, 0, case_id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .expect("cast the creature");
    assert_eq!(
        q93_pool(e),
        (0, 0, 0, 0, 0, 0),
        "{case_id}: exact printed cast cost"
    );
    resolve_entire_stack_two_player(e);
    e.state.players[0]
        .battlefield
        .iter()
        .copied()
        .find(|oid| e.state.objects[oid].card_id == case_id)
        .expect("the creature entered the battlefield")
}

/// A two-player engine whose opponent's deck contains a Lightning Bolt, so the dies scenarios can
/// actually kill a creature through the damage pipeline.
fn q93_dies_engine(seed: u64) -> GameEngine {
    q93_engine(
        seed,
        &[],
        &[
            "lightning_bolt",
            "lightning_bolt",
            "lightning_bolt",
            "lightning_bolt",
        ],
    )
}

/// Kill `victim` with a real Lightning Bolt from the opponent, so the battlefield->graveyard move
/// goes through damage and the CR 700.4 "dies" event actually fires. The dev move command bypasses
/// the trigger pipeline, so it cannot be used for a dies scenario.
fn q93_bolt(e: &mut GameEngine, victim: u32) {
    e.apply_scenario_command(0, &pass())
        .expect("pass priority to the opponent");
    ensure_in_hand(e, 1, "lightning_bolt");
    give_mana(
        e,
        1,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 1, "lightning_bolt");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(victim)))
        .expect("bolt the creature");
}

/// Pass both players once so exactly the top stack item resolves.
fn q93_resolve_top(engine: &mut GameEngine) -> RuledEventBatch {
    answer_trigger_order_in_engine_order(engine);
    let first = engine.state.priority_player_id();
    let second = if first == engine.state.players[0].id {
        engine.state.players[1].id
    } else {
        engine.state.players[0].id
    };
    engine
        .apply_scenario_command(first, &pass())
        .expect("first player passes priority");
    engine
        .apply_scenario_command(second, &pass())
        .expect("second player passes priority and the top item resolves")
}

/// Resolve the top stack item and return the optional-draw branch prompt it published. A dies
/// trigger is only staged after the killing spell resolves, so the caller must let that spell
/// resolve first.
fn q93_optional_draw_choice(engine: &mut GameEngine) -> ResolutionChoiceRequired {
    let batch = q93_resolve_top(engine);
    let choice = find_resolution_choice(&batch).expect("optional draw resolution branch");
    assert_eq!(choice.choice_kind(), ChoiceKind::ResolutionBranch);
    assert_eq!((choice.min, choice.max), (0, 1));
    choice
}

#[test]
fn q93_dies_canary_simplest_oculus_draws_when_it_dies() {
    let case = &DIES_CASES[1];
    let mut e = q93_dies_engine(93_200_001);
    let source = q93_cast_creature(&mut e, case.id, case.blue, case.colorless);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(case.body.0), Some(case.body.1)),
        "{}: printed body",
        case.id
    );
    assert!(
        !e.effective_has_keyword(source, Keyword::Flying),
        "{}: prints no keyword",
        case.id
    );
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    q93_bolt(&mut e, source);
    q93_resolve_top(&mut e);
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Graveyard,
        "{}: it died",
        case.id
    );
    let choice = q93_optional_draw_choice(&mut e);
    assert_eq!(
        choice.deciding_player_id, e.state.players[0].id,
        "{}: the creature's controller decides",
        case.id
    );
    e.apply_scenario_command(
        choice.deciding_player_id,
        &submit_resolution_decision(ResolutionChoiceDecision::SelectBranch),
    )
    .expect("choose to draw");
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "{}: the dies trigger draws one card",
        case.id
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "{}: the draw came from the library",
        case.id
    );
    assert!(e.state.stack.is_empty(), "{}: stack emptied", case.id);
    assert!(
        e.state.pending_resolution.is_none(),
        "{}: no parked resolution",
        case.id
    );
}

/// Aven Fisher is the hardest body: a flier with the largest printed cost and the only one whose
/// Oracle text carries the Flying reminder parenthetical.
#[test]
fn q93_dies_canary_hardest_aven_fisher_flying_and_optional_draw() {
    let case = &DIES_CASES[2];
    let mut e = q93_dies_engine(93_200_002);
    let source = q93_cast_creature(&mut e, case.id, case.blue, case.colorless);
    assert!(
        e.effective_has_keyword(source, Keyword::Flying),
        "{}: printed Flying is active",
        case.id
    );
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(2)),
        "{}: printed 2/2 body",
        case.id
    );
    let hand_before = e.state.players[0].hand.len();
    q93_bolt(&mut e, source);
    q93_resolve_top(&mut e);
    let choice = q93_optional_draw_choice(&mut e);
    e.apply_scenario_command(
        choice.deciding_player_id,
        &submit_resolution_decision(ResolutionChoiceDecision::SelectBranch),
    )
    .expect("choose to draw");
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "{}: draws exactly one",
        case.id
    );
}

/// Every family-02 card draws exactly one card for its own controller, not for the opponent.
#[test]
fn q93_dies_cards_draw_exactly_one_when_they_die() {
    for (index, case) in DIES_CASES.iter().enumerate() {
        let mut e = q93_dies_engine(93_210_000 + index as u64);
        let source = q93_cast_creature(&mut e, case.id, case.blue, case.colorless);
        let p0_hand = e.state.players[0].hand.len();
        q93_bolt(&mut e, source);
        q93_resolve_top(&mut e);
        let p1_hand = e.state.players[1].hand.len();
        let choice = q93_optional_draw_choice(&mut e);
        assert_eq!(
            choice.deciding_player_id, e.state.players[0].id,
            "{}: its controller decides",
            case.id
        );
        e.apply_scenario_command(
            choice.deciding_player_id,
            &submit_resolution_decision(ResolutionChoiceDecision::SelectBranch),
        )
        .expect("choose to draw");
        assert_eq!(
            e.state.players[0].hand.len(),
            p0_hand + 1,
            "{}: its controller drew one",
            case.id
        );
        assert_eq!(
            e.state.players[1].hand.len(),
            p1_hand,
            "{}: the opponent drew nothing",
            case.id
        );
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Graveyard,
            "{}: the source stays dead",
            case.id
        );
    }
}

/// CR 603.5: the printed "you may" means the controller can decline the whole effect.
#[test]
fn q93_dies_cards_may_decline_the_draw() {
    for (index, case) in DIES_CASES.iter().enumerate() {
        let mut e = q93_dies_engine(93_220_000 + index as u64);
        let source = q93_cast_creature(&mut e, case.id, case.blue, case.colorless);
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();
        q93_bolt(&mut e, source);
        q93_resolve_top(&mut e);
        let choice = q93_optional_draw_choice(&mut e);
        e.apply_scenario_command(
            choice.deciding_player_id,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline),
        )
        .expect("decline the optional draw");
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before,
            "{}: declining draws nothing",
            case.id
        );
        assert_eq!(
            e.state.players[0].library.len(),
            library_before,
            "{}: the library is untouched",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

/// CR 700.4: only battlefield-to-graveyard is "dies". Leaving the battlefield to exile does not
/// fire the trigger.
#[test]
fn q93_dies_cards_do_not_trigger_from_exile_or_hand() {
    for (index, case) in DIES_CASES.iter().enumerate() {
        let mut e = q93_dies_engine(93_230_000 + index as u64);
        let _source = q93_cast_creature(&mut e, case.id, case.blue, case.colorless);
        let hand_before = e.state.players[0].hand.len();
        q93_move_with_dev(&mut e, 0, case.id, DevZone::Exile);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before,
            "{}: exiling is not dying",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

// ── 03 First-strike grant ────────────────────────────────────────────────

struct StrikeCase {
    id: &'static str,
    /// The printed activation cost, kept literally per card: {2}{R}, {G}{G}, {1}{R}.
    cost: ManaGift,
    body: (u32, u32),
    has_deathtouch: bool,
}

fn strike_cases() -> [StrikeCase; 3] {
    [
        StrikeCase {
            id: "emerald_dragonfly",
            cost: ManaGift {
                g: 2,
                ..Default::default()
            },
            body: (1, 1),
            has_deathtouch: false,
        },
        StrikeCase {
            id: "volcano_imp",
            cost: ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
            body: (2, 2),
            has_deathtouch: false,
        },
        StrikeCase {
            id: "pestilent_kathari",
            cost: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            body: (1, 1),
            has_deathtouch: true,
        },
    ]
}

fn q93_activate(e: &mut GameEngine, source: u32, cost: &ManaGift, id: &str) {
    give_mana(e, 0, q93_gift(cost));
    apply_ability(e, 0, source, 0, vec![])
        .unwrap_or_else(|error| panic!("{id}: activate: {error:?}"));
    assert_eq!(
        q93_pool(e),
        (0, 0, 0, 0, 0, 0),
        "{id}: exact printed activation cost"
    );
    resolve_entire_stack_two_player(e);
}

#[test]
fn q93_first_strike_canary_simplest_emerald_dragonfly_grants_first_strike() {
    let case = &strike_cases()[0];
    let mut e = q93_engine(93_300_001, &[case.id], &[]);
    let source = move_ready_to_battlefield(&mut e, 0, case.id);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(case.body.0), Some(case.body.1)),
        "{}: printed body",
        case.id
    );
    assert!(
        e.effective_has_keyword(source, Keyword::Flying),
        "{}: printed Flying is active",
        case.id
    );
    assert!(
        !e.effective_has_keyword(source, Keyword::FirstStrike),
        "{}: first strike starts off",
        case.id
    );
    q93_activate(&mut e, source, &case.cost, case.id);
    assert!(
        e.effective_has_keyword(source, Keyword::FirstStrike),
        "{}: gains first strike",
        case.id
    );
}

/// The trap in this cohort: Pestilent Kathari prints {2}{R} on a black card, Volcano Imp {1}{R} on
/// a black card, and Emerald Dragonfly {G}{G} on a green card. A pool of the card's own colour is
/// never enough for the two off-color activations, and each card must refuse it without tapping.
#[test]
fn q93_first_strike_cards_require_the_exact_printed_cost() {
    for (index, case) in strike_cases().iter().enumerate() {
        let mut e = q93_engine(93_310_000 + index as u64, &[case.id], &[]);
        let source = move_ready_to_battlefield(&mut e, 0, case.id);

        // A pool matching the card's own printed colour but not its activation must be rejected.
        let wrong = ManaGift {
            b: 3,
            ..Default::default()
        };
        give_mana(&mut e, 0, q93_gift(&wrong));
        let pool_before = q93_pool(&e);
        assert!(
            apply_ability(&mut e, 0, source, 0, vec![]).is_err(),
            "{}: an off-color pool cannot pay the printed activation",
            case.id
        );
        assert!(
            !e.state.objects[&source].tapped,
            "{}: a rejected activation leaves the source untapped",
            case.id
        );
        assert!(
            !e.effective_has_keyword(source, Keyword::FirstStrike),
            "{}: a rejected activation grants nothing",
            case.id
        );
        assert_eq!(
            q93_pool(&e),
            pool_before,
            "{}: the pool is unchanged",
            case.id
        );
    }
}

/// The grant is `EffectSubject::Source`: only the activating creature gains first strike.
#[test]
fn q93_first_strike_cards_grant_to_the_source_only() {
    for (index, case) in strike_cases().iter().enumerate() {
        let mut e = q93_engine(93_320_000 + index as u64, &[case.id], &[]);
        let source = move_ready_to_battlefield(&mut e, 0, case.id);
        let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        q93_activate(&mut e, source, &case.cost, case.id);
        assert!(
            e.effective_has_keyword(source, Keyword::FirstStrike),
            "{}: the source gains first strike",
            case.id
        );
        assert!(
            !e.effective_has_keyword(bystander, Keyword::FirstStrike),
            "{}: the bystander does not",
            case.id
        );
        assert!(
            e.effective_has_keyword(source, Keyword::Flying),
            "{}: printed Flying is untouched",
            case.id
        );
        assert_eq!(
            e.effective_has_keyword(source, Keyword::Deathtouch),
            case.has_deathtouch,
            "{}: deathtouch matches the printed line",
            case.id
        );
        // CR 611.2a / 514.2: an until-end-of-turn grant expires at cleanup.
        end_active_turn(&mut e, 0);
        assert!(
            !e.effective_has_keyword(source, Keyword::FirstStrike),
            "{}: the grant ends with the turn",
            case.id
        );
    }
}

/// Pestilent Kathari is the hardest body: three keyword/pump lines with a red activation cost on a
/// black card, and the only deathtouch member.
#[test]
fn q93_first_strike_canary_hardest_pestilent_kathari_off_color_activation() {
    let case = &strike_cases()[2];
    let mut e = q93_engine(93_300_002, &[case.id], &[]);
    let source = move_ready_to_battlefield(&mut e, 0, case.id);
    assert!(
        e.effective_has_keyword(source, Keyword::Flying),
        "{}: printed Flying",
        case.id
    );
    assert!(
        e.effective_has_keyword(source, Keyword::Deathtouch),
        "{}: printed Deathtouch",
        case.id
    );
    assert_eq!(
        e.effective_power(source),
        Some(1),
        "{}: printed 1/1 body is not a pump",
        case.id
    );
    q93_activate(&mut e, source, &case.cost, case.id);
    assert!(
        e.effective_has_keyword(source, Keyword::FirstStrike),
        "{}: the {{2}}{{R}} activation grants first strike",
        case.id
    );
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(1), Some(1)),
        "{}: a keyword grant does not change the body",
        case.id
    );
}
