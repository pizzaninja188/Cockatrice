//! Actual-card scenarios for the queue-v160 cohorts.
//!
//! * `q160-01-magecraft-cast-copy`: Witherbloom Apprentice, Lorehold Pledgemage,
//!   Eager First-Year, Clever Lumimancer;
//! * `q160-02-aura-death-return`: False Demise, Minion's Return, Fool's Demise,
//!   Unhallowed Pact;
//! * `q160-03-additional-exile-creature`: Makeshift Mauler, Stitched Drake,
//!   Headless Skaab, Weigh Down.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 118.8/601.2f-h (additional costs), 303.4a (Aura attach), 400.7 (new object), 603.6a
//! (entry triggers), 603.6c/603.10a (dies triggers), 608.2b (stale targets), 611.2a/514.2
//! (until-end-of-turn effects), 702.8 (flash), 702.9 (flying), 702.34 (flashback) and
//! 707.10 (spell copies).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::cost_selection::Selection;
use tricerules_proto::ruled::v1::{CostObjectRef, CostObjectRefs, CostSelection, TargetRef};

fn target(object_id: u32) -> Vec<TargetRef> {
    target_object(object_id)
}

fn game(seed: u64, ours: &[&str], theirs: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("island", ours), deck_with("forest", theirs)]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn graveyard_object_ref(engine: &GameEngine, object_id: u32) -> CostObjectRef {
    CostObjectRef {
        object_id,
        zone_change_generation: engine
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0),
    }
}

fn graveyard_cost_selection(
    cost_index: u32,
    engine: &GameEngine,
    objects: &[u32],
) -> CostSelection {
    CostSelection {
        cost_index,
        selection: Some(Selection::GraveyardObjects(CostObjectRefs {
            objects: objects
                .iter()
                .map(|&object_id| graveyard_object_ref(engine, object_id))
                .collect(),
        })),
    }
}

fn resolve_top(engine: &mut GameEngine) {
    answer_trigger_order_in_engine_order(engine);
    let live = engine.state.players.iter().filter(|p| !p.has_lost).count();
    for _ in 0..live {
        let actor = engine.state.priority_player_id();
        engine
            .apply_scenario_command(actor, &pass())
            .expect("priority pass");
    }
}

// ── Simplicity canaries ────────────────────────────────────────────────────

#[test]
fn q160_canary_simplest_eager_first_year_pumps_on_instant_or_sorcery() {
    let mut engine = game(160_010_001, &["eager_first-year"], &[]);
    let eager = move_ready_to_battlefield(&mut engine, 0, "eager_first-year");
    assert_eq!(
        (
            engine.effective_power(eager),
            engine.effective_toughness(eager)
        ),
        (Some(2), Some(2)),
        "Eager First-Year is a 2/2 before any trigger"
    );

    let divination = inject_card_into_hand(&mut engine, 0, "divination");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "divination");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast the sorcery Divination");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        (
            engine.effective_power(eager),
            engine.effective_toughness(eager)
        ),
        (Some(3), Some(2)),
        "casting an instant or sorcery spell gives Eager First-Year +1/+0 until end of turn"
    );
    assert_eq!(engine.state.objects[&divination].zone, Zone::Graveyard);

    let bear = inject_card_into_hand(&mut engine, 0, "grizzly_bears");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast the creature spell Grizzly Bears");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        (
            engine.effective_power(eager),
            engine.effective_toughness(eager)
        ),
        (Some(3), Some(2)),
        "a creature spell does not trigger magecraft"
    );
    assert_eq!(engine.state.objects[&bear].zone, Zone::Battlefield);

    end_active_turn(&mut engine, 0);
    assert_eq!(
        (
            engine.effective_power(eager),
            engine.effective_toughness(eager)
        ),
        (Some(2), Some(2)),
        "the +1/+0 ends with the turn"
    );
}

#[test]
fn q160_canary_simplest_false_demise_returns_the_enchanted_creature() {
    let mut engine = game(160_020_001, &[], &[]);
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let demise = inject_card_into_hand(&mut engine, 0, "false_demise");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "false_demise");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target(bear)))
        .expect("cast False Demise on Grizzly Bears");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&demise].zone, Zone::Battlefield);
    assert_eq!(
        engine.state.objects[&demise].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(bear))
    );

    give_mana(
        &mut engine,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut engine, 0, "murder");
    let slot = hand_index_for_card(&engine, 0, "murder");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target(bear)))
        .expect("destroy the enchanted creature");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&bear].zone,
        Zone::Battlefield,
        "the dead enchanted creature returns to the battlefield"
    );
    assert_eq!(
        engine.state.objects[&bear].controller, 0,
        "it returns under False Demise's controller's control"
    );
    assert_eq!(engine.state.objects[&bear].damage, 0);
    assert_eq!(
        engine.state.objects[&demise].zone,
        Zone::Graveyard,
        "the Aura itself stays in the graveyard"
    );
}

#[test]
fn q160_canary_simplest_makeshift_mauler_exiles_one_creature_card_as_cost() {
    let mut engine = game(160_030_001, &[], &[]);
    let creature_card = inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    let other_creature = inject_graveyard_card(&mut engine, 0, "llanowar_elves");
    let noncreature = inject_graveyard_card(&mut engine, 0, "divination");
    let mauler = inject_card_into_hand(&mut engine, 0, "makeshift_mauler");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "makeshift_mauler");
    let costs = vec![graveyard_cost_selection(0, &engine, &[creature_card])];
    engine
        .apply_scenario_command(0, &cast_spell_with_costs(slot, vec![], costs))
        .expect("cast Makeshift Mauler exiling one creature card");
    assert_eq!(
        engine.state.objects[&creature_card].zone,
        Zone::Exile,
        "the chosen creature card is exiled as an additional cost before resolution"
    );
    assert_eq!(
        engine.state.objects[&other_creature].zone,
        Zone::Graveyard,
        "exactly one creature card is exiled"
    );
    assert_eq!(
        engine.state.objects[&noncreature].zone,
        Zone::Graveyard,
        "a noncreature card is not a legal payment"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&mauler].zone, Zone::Battlefield);
    assert_eq!(engine.effective_power(mauler), Some(4));
    assert_eq!(engine.effective_toughness(mauler), Some(5));
}

// ── Hardest canaries ───────────────────────────────────────────────────────

#[test]
fn q160_canary_hardest_witherbloom_apprentice_drains_each_opponent_once_on_cast_and_copy() {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        160_010_002,
        &[0, 1, 2],
        20,
        Some(vec![deck_with("island", &["witherbloom_apprentice"]); 3]),
        true,
    )
    .expect("three-player game");
    advance_to_main1_from_game_start(&mut engine);
    move_ready_to_battlefield(&mut engine, 0, "witherbloom_apprentice");

    inject_card_into_hand(&mut engine, 0, "divination");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "divination");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Divination");
    resolve_top(&mut engine);
    assert_eq!(
        engine
            .state
            .players
            .iter()
            .map(|player| player.life)
            .collect::<Vec<_>>(),
        [21, 19, 19],
        "each opponent loses 1 life and the controller gains only 1 life"
    );
    resolve_top(&mut engine);
    assert_eq!(engine.state.stack.len(), 0);

    let bear = inject_card_into_hand(&mut engine, 0, "grizzly_bears");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast a creature spell");
    assert_eq!(
        engine.state.stack.len(),
        1,
        "a creature spell does not add a magecraft trigger"
    );
    resolve_top(&mut engine);
    assert_eq!(
        engine
            .state
            .players
            .iter()
            .map(|player| player.life)
            .collect::<Vec<_>>(),
        [21, 19, 19],
        "a creature spell does not trigger magecraft"
    );
    assert_eq!(engine.state.objects[&bear].zone, Zone::Battlefield);

    inject_card_into_hand(&mut engine, 1, "lightning_bolt");
    give_mana(
        &mut engine,
        1,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let bolt_slot = hand_index_for_card(&engine, 1, "lightning_bolt");
    let victim_player = TargetRef {
        object_id: engine.state.players[0].id as u32,
        ..Default::default()
    };
    engine
        .apply_scenario_command(0, &pass())
        .expect("give the opponent priority");
    engine
        .apply_scenario_command(1, &cast_spell(bolt_slot, vec![victim_player]))
        .expect("opponent casts Lightning Bolt");
    assert_eq!(
        engine.state.stack.len(),
        1,
        "the opponent's instant spell does not add a magecraft trigger"
    );
    resolve_top(&mut engine);
    assert_eq!(
        engine
            .state
            .players
            .iter()
            .map(|player| player.life)
            .collect::<Vec<_>>(),
        [18, 19, 19],
        "the opponent's instant spell does not trigger this controller's magecraft"
    );

    let mut copy_engine = GameEngine::new(
        tricerules_cards::registry::global(),
        160_010_003,
        &[0, 1, 2],
        20,
        Some(vec![deck_with("island", &["witherbloom_apprentice"]); 3]),
        true,
    )
    .expect("copy game");
    advance_to_main1_from_game_start(&mut copy_engine);
    let copy_apprentice = move_ready_to_battlefield(&mut copy_engine, 0, "witherbloom_apprentice");
    assert_eq!(
        copy_engine
            .state
            .players
            .iter()
            .map(|player| player.life)
            .collect::<Vec<_>>(),
        [20, 20, 20]
    );
    inject_card_into_hand(&mut copy_engine, 0, "divination");
    inject_card_into_hand(&mut copy_engine, 0, "twincast");
    give_mana(
        &mut copy_engine,
        0,
        ManaGift {
            u: 3,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&copy_engine, 0, "divination");
    copy_engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Divination");
    resolve_top(&mut copy_engine);
    let spell = copy_engine.state.stack[0].id;
    let twincast_slot = hand_index_for_card(&copy_engine, 0, "twincast");
    copy_engine
        .apply_scenario_command(0, &cast_spell(twincast_slot, target_object(spell)))
        .expect("cast Twincast targeting Divination");
    resolve_top(&mut copy_engine);
    assert_eq!(
        copy_engine
            .state
            .players
            .iter()
            .map(|player| player.life)
            .collect::<Vec<_>>(),
        [22, 18, 18],
        "casting Twincast itself triggers magecraft once"
    );
    resolve_top(&mut copy_engine);
    assert_eq!(
        copy_engine
            .state
            .stack
            .iter()
            .filter(|item| item.is_copy)
            .count(),
        1,
        "Twincast puts one copy of Divination on the stack"
    );
    resolve_top(&mut copy_engine);
    assert_eq!(
        copy_engine
            .state
            .players
            .iter()
            .map(|player| player.life)
            .collect::<Vec<_>>(),
        [23, 17, 17],
        "the copied instant or sorcery spell triggers magecraft without being cast"
    );
    resolve_top(&mut copy_engine);
    resolve_top(&mut copy_engine);
    assert_eq!(copy_engine.state.stack.len(), 0);
    assert_eq!(
        copy_engine
            .state
            .players
            .iter()
            .map(|player| player.life)
            .collect::<Vec<_>>(),
        [23, 17, 17],
        "resolving the original and copied Divination does not add more triggers"
    );
    assert_eq!(
        (
            copy_engine.effective_power(copy_apprentice),
            copy_engine.effective_toughness(copy_apprentice)
        ),
        (Some(2), Some(2)),
        "Witherbloom Apprentice is not a pump card"
    );
}

#[test]
fn q160_canary_hardest_fools_demise_both_triggers_fire_on_simultaneous_destruction() {
    let mut engine = game(160_020_002, &[], &[]);
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let demise = inject_card_into_hand(&mut engine, 0, "fools_demise");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 4,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "fools_demise");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target(bear)))
        .expect("cast Fool's Demise");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&demise].zone, Zone::Battlefield);
    assert_eq!(
        engine.state.objects[&demise].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(bear))
    );

    let disk = inject_permanent_on_battlefield(&mut engine, 0, "nevinyrrals_disk");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut engine, 0, disk, 0, vec![]).expect("activate Nevinyrral's Disk");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&bear].zone,
        Zone::Battlefield,
        "the enchanted creature returns after the simultaneous destruction"
    );
    assert_eq!(
        engine.state.objects[&bear].controller, 0,
        "the creature returns under Fool's Demise's controller's control"
    );
    assert_eq!(
        engine.state.objects[&demise].zone,
        Zone::Hand,
        "Fool's Demise returns itself to its owner's hand"
    );
    assert!(engine.state.players[0].hand.contains(&demise));
    assert_eq!(engine.state.objects[&disk].zone, Zone::Graveyard);
}

#[test]
fn q160_canary_hardest_weigh_down_pays_the_exile_cost_and_shrinks_then_fizzles_on_a_stale_target() {
    let mut engine = game(160_030_002, &[], &[]);
    let victim = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 4, 4);
    let payment = inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    let other_creature = inject_graveyard_card(&mut engine, 0, "llanowar_elves");
    let weigh_down = inject_card_into_hand(&mut engine, 0, "weigh_down");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "weigh_down");
    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_costs(
                slot,
                target(victim),
                vec![graveyard_cost_selection(0, &engine, &[payment])],
            ),
        )
        .expect("cast Weigh Down exiling one creature card");
    assert_eq!(
        engine.state.objects[&payment].zone,
        Zone::Exile,
        "the additional cost is paid before players can respond"
    );
    assert_eq!(
        engine.state.objects[&other_creature].zone,
        Zone::Graveyard,
        "exactly one creature card is exiled"
    );
    assert_eq!(
        (
            engine.effective_power(victim),
            engine.effective_toughness(victim)
        ),
        (Some(4), Some(4)),
        "the target is unaffected while Weigh Down is on the stack"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        (
            engine.effective_power(victim),
            engine.effective_toughness(victim)
        ),
        (Some(1), Some(1)),
        "the target gets -3/-3 until end of turn"
    );
    end_active_turn(&mut engine, 0);
    assert_eq!(
        (
            engine.effective_power(victim),
            engine.effective_toughness(victim)
        ),
        (Some(4), Some(4)),
        "the -3/-3 ends with the turn"
    );

    let mut stale = game(160_030_003, &[], &[]);
    let victim = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 4, 4);
    let payment = inject_graveyard_card(&mut stale, 0, "grizzly_bears");
    inject_card_into_hand(&mut stale, 0, "weigh_down");
    give_mana(
        &mut stale,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let weigh_slot = hand_index_for_card(&stale, 0, "weigh_down");
    stale
        .apply_scenario_command(
            0,
            &cast_spell_with_costs(
                weigh_slot,
                target(victim),
                vec![graveyard_cost_selection(0, &stale, &[payment])],
            ),
        )
        .expect("cast Weigh Down");
    inject_card_into_hand(&mut stale, 0, "murder");
    give_mana(
        &mut stale,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let murder_slot = hand_index_for_card(&stale, 0, "murder");
    stale
        .apply_scenario_command(0, &cast_spell(murder_slot, target(victim)))
        .expect("destroy the target in response");
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(
        stale.state.objects[&victim].zone,
        Zone::Graveyard,
        "Murder destroys the target before Weigh Down resolves"
    );
    assert_eq!(
        stale.state.objects[&weigh_down].zone,
        Zone::Graveyard,
        "Weigh Down finishes in the graveyard without affecting the departed target"
    );
    assert_eq!(
        stale.state.objects[&payment].zone,
        Zone::Exile,
        "the additional cost is not refunded when the target becomes illegal"
    );
}

// ── Remaining cards ────────────────────────────────────────────────────────

fn cast_from_hand(
    engine: &mut GameEngine,
    player: usize,
    card_id: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(engine, player, card_id);
    give_mana(engine, player as i32, mana);
    let slot = hand_index_for_card(engine, player, card_id);
    engine
        .apply_scenario_command(player as i32, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error}"));
    card
}

#[test]
fn q160_magecraft_cards_apply_printed_values_and_expire() {
    struct Case {
        id: &'static str,
        power: u32,
        toughness: u32,
        after_power: u32,
        after_toughness: u32,
        drains: bool,
        first_strike: bool,
    }
    let cases = [
        Case {
            id: "witherbloom_apprentice",
            power: 2,
            toughness: 2,
            after_power: 2,
            after_toughness: 2,
            drains: true,
            first_strike: false,
        },
        Case {
            id: "lorehold_pledgemage",
            power: 2,
            toughness: 2,
            after_power: 3,
            after_toughness: 2,
            drains: false,
            first_strike: true,
        },
        Case {
            id: "eager_first-year",
            power: 2,
            toughness: 2,
            after_power: 3,
            after_toughness: 2,
            drains: false,
            first_strike: false,
        },
        Case {
            id: "clever_lumimancer",
            power: 0,
            toughness: 1,
            after_power: 2,
            after_toughness: 3,
            drains: false,
            first_strike: false,
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut engine = game(160_010_100 + index as u64, &[case.id], &[]);
        let card = move_ready_to_battlefield(&mut engine, 0, case.id);
        assert_eq!(
            (
                engine.effective_power(card),
                engine.effective_toughness(card)
            ),
            (Some(case.power), Some(case.toughness)),
            "{}: printed base P/T",
            case.id
        );
        assert_eq!(
            engine.effective_has_keyword(card, Keyword::FirstStrike),
            case.first_strike,
            "{}: first strike only on Lorehold Pledgemage",
            case.id
        );

        let divination = inject_card_into_hand(&mut engine, 0, "divination");
        give_mana(
            &mut engine,
            0,
            ManaGift {
                u: 1,
                c: 2,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&engine, 0, "divination");
        engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect("cast Divination");
        assert_eq!(
            engine.state.stack.len(),
            2,
            "{}: the cast trigger is added above Divination",
            case.id
        );
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            (
                engine.effective_power(card),
                engine.effective_toughness(card)
            ),
            (Some(case.after_power), Some(case.after_toughness)),
            "{}: printed magecraft bonus applies",
            case.id
        );
        assert_eq!(
            (engine.state.players[0].life, engine.state.players[1].life),
            if case.drains { (21, 19) } else { (20, 20) },
            "{}: drain 1/1 only for Witherbloom Apprentice",
            case.id
        );
        assert_eq!(engine.state.objects[&divination].zone, Zone::Graveyard);

        let bear = inject_card_into_hand(&mut engine, 0, "grizzly_bears");
        give_mana(
            &mut engine,
            0,
            ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&engine, 0, "grizzly_bears");
        engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect("cast a creature spell");
        assert_eq!(
            engine.state.stack.len(),
            1,
            "{}: creature spells do not trigger magecraft",
            case.id
        );
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            (
                engine.effective_power(card),
                engine.effective_toughness(card)
            ),
            (Some(case.after_power), Some(case.after_toughness)),
            "{}: the pump still lasts through the same turn",
            case.id
        );
        assert_eq!(
            (engine.state.players[0].life, engine.state.players[1].life),
            if case.drains { (21, 19) } else { (20, 20) },
            "{}: creature spells do not drain",
            case.id
        );
        assert_eq!(engine.state.objects[&bear].zone, Zone::Battlefield);

        end_active_turn(&mut engine, 0);
        assert_eq!(
            (
                engine.effective_power(card),
                engine.effective_toughness(card)
            ),
            (Some(case.power), Some(case.toughness)),
            "{}: until-end-of-turn pump expires",
            case.id
        );
    }
}

#[test]
fn q160_lorehold_pledgemage_casts_with_its_hybrid_cost() {
    let mut engine = game(160_010_200, &[], &[]);
    let card = inject_card_into_hand(&mut engine, 0, "lorehold_pledgemage");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "lorehold_pledgemage");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("pay {1}{R/W}{R/W} with white and red mana");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&card].zone, Zone::Battlefield);
    assert!(engine.effective_has_keyword(card, Keyword::FirstStrike));

    let mut rejected = game(160_010_201, &[], &[]);
    let card = inject_card_into_hand(&mut rejected, 0, "lorehold_pledgemage");
    give_mana(
        &mut rejected,
        0,
        ManaGift {
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&rejected, 0, "lorehold_pledgemage");
    let before = rejected.diagnostic_snapshot().unwrap();
    assert!(
        rejected
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "the two hybrid symbols cannot be paid with three colorless mana"
    );
    assert_eq!(rejected.diagnostic_snapshot().unwrap(), before);
    assert_eq!(rejected.state.objects[&card].zone, Zone::Hand);
}

#[test]
fn q160_aura_return_cards_return_an_opponent_owned_creature_under_the_aura_controllers_control() {
    let cases = [
        (
            "false_demise",
            ManaGift {
                u: 2,
                c: 1,
                ..Default::default()
            },
            false,
        ),
        (
            "minions_return",
            ManaGift {
                b: 2,
                c: 1,
                ..Default::default()
            },
            false,
        ),
        (
            "fools_demise",
            ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
            true,
        ),
        (
            "unhallowed_pact",
            ManaGift {
                b: 2,
                c: 1,
                ..Default::default()
            },
            false,
        ),
    ];
    for (index, (id, mana, self_returns)) in cases.into_iter().enumerate() {
        let mut engine = game(160_020_100 + index as u64, &[], &[]);
        let creature = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
        let aura = cast_from_hand(&mut engine, 0, id, mana, target(creature));
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(engine.state.objects[&aura].zone, Zone::Battlefield, "{id}");
        assert_eq!(
            engine.state.objects[&aura].attached_to,
            Some(tricerules_core::AttachmentRecipient::Object(creature)),
            "{id}: Aura attached"
        );
        inject_card_into_hand(&mut engine, 0, "murder");
        give_mana(
            &mut engine,
            0,
            ManaGift {
                b: 2,
                c: 1,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&engine, 0, "murder");
        engine
            .apply_scenario_command(0, &cast_spell(slot, target(creature)))
            .expect("destroy the enchanted creature");
        resolve_entire_stack_two_player(&mut engine);
        let returned = &engine.state.objects[&creature];
        assert_eq!(returned.zone, Zone::Battlefield, "{id}: creature returns");
        assert_eq!(returned.owner, 1, "{id}: owner remains the opponent");
        assert_eq!(
            returned.controller, 0,
            "{id}: returns under the Aura controller's control"
        );
        assert_eq!(returned.damage, 0, "{id}: fresh object has no damage");
        if self_returns {
            assert_eq!(
                engine.state.objects[&aura].zone,
                Zone::Hand,
                "{id}: Aura returns itself to its owner's hand"
            );
            assert!(engine.state.players[0].hand.contains(&aura));
        } else {
            assert_eq!(
                engine.state.objects[&aura].zone,
                Zone::Graveyard,
                "{id}: Aura stays in the graveyard"
            );
        }
    }
}

#[test]
fn q160_aura_return_cards_reject_noncreature_targets_and_fizzle_on_stale_targets() {
    let cases = [
        (
            "false_demise",
            ManaGift {
                u: 2,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "minions_return",
            ManaGift {
                b: 2,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "fools_demise",
            ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
        ),
        (
            "unhallowed_pact",
            ManaGift {
                b: 2,
                c: 1,
                ..Default::default()
            },
        ),
    ];
    for (index, (id, mana)) in cases.into_iter().enumerate() {
        let mut rejected = game(160_020_200 + index as u64, &[], &[]);
        let land = inject_permanent_on_battlefield(&mut rejected, 0, "forest");
        let aura = inject_card_into_hand(&mut rejected, 0, id);
        give_mana(&mut rejected, 0, mana);
        let slot = hand_index_for_card(&rejected, 0, id);
        let before = rejected.diagnostic_snapshot().unwrap();
        assert!(
            rejected
                .apply_scenario_command(0, &cast_spell(slot, target(land)))
                .is_err(),
            "{id}: enchant creature cannot target a land"
        );
        assert_eq!(rejected.diagnostic_snapshot().unwrap(), before);
        assert_eq!(rejected.state.objects[&aura].zone, Zone::Hand);

        let mut stale = game(160_020_300 + index as u64, &[], &[]);
        let creature = inject_creature_on_battlefield(&mut stale, 0, "grizzly_bears");
        let aura = inject_card_into_hand(&mut stale, 0, id);
        give_mana(&mut stale, 0, mana);
        let slot = hand_index_for_card(&stale, 0, id);
        stale
            .apply_scenario_command(0, &cast_spell(slot, target(creature)))
            .expect("cast Aura spell");
        move_permanent_to_graveyard(&mut stale, 0, creature);
        resolve_entire_stack_two_player(&mut stale);
        assert_eq!(
            stale.state.objects[&aura].zone,
            Zone::Graveyard,
            "{id}: Aura spell fizzles when its target left"
        );
        assert!(stale.state.players[0].hand.iter().all(|&oid| oid != aura));
        assert!(stale.state.pending_resolution.is_none());
    }
}

#[test]
fn q160_minions_return_flashes_in_on_the_opponents_turn() {
    let mut engine = game(160_020_400, &[], &[]);
    end_active_turn(&mut engine, 0);
    pass_both_players(&mut engine);
    pass_both_players(&mut engine);
    engine
        .apply_scenario_command(1, &pass())
        .expect("opponent passes priority in their main phase");
    let creature = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let aura = inject_card_into_hand(&mut engine, 0, "minions_return");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "minions_return");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target(creature)))
        .expect("Flash permits Minion's Return on the opponent's turn");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&aura].zone, Zone::Battlefield);
    assert_eq!(
        engine.state.objects[&aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(creature))
    );
}

#[test]
fn q160_aura_return_tokens_and_fools_demise_self_return_and_stale_graveyard() {
    for (index, id) in ["unhallowed_pact", "minions_return"]
        .into_iter()
        .enumerate()
    {
        let mut token_engine = game(160_020_500 + index as u64, &[], &[]);
        let token = inject_creature_on_battlefield(&mut token_engine, 1, "zombie_b_2_2");
        assert!(token_engine.state.objects[&token].is_token());
        let mana = ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        };
        let aura = cast_from_hand(&mut token_engine, 0, id, mana, target(token));
        resolve_entire_stack_two_player(&mut token_engine);
        assert_eq!(token_engine.state.objects[&aura].zone, Zone::Battlefield);
        token_engine.state.objects.get_mut(&token).unwrap().damage = 2;
        let priority = token_engine.state.priority_player_id();
        token_engine
            .apply_scenario_command(priority, &pass())
            .expect("apply lethal-damage state-based actions");
        resolve_entire_stack_two_player(&mut token_engine);
        assert!(
            !token_engine.state.objects.contains_key(&token),
            "{id}: a token creature ceases to exist and cannot return"
        );
        assert_eq!(
            token_engine.state.objects[&aura].zone,
            Zone::Graveyard,
            "{id}: the Aura stays in the graveyard"
        );
    }

    let mut stale = game(160_020_502, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut stale, 0, "grizzly_bears");
    cast_from_hand(
        &mut stale,
        0,
        "unhallowed_pact",
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
        target(creature),
    );
    resolve_entire_stack_two_player(&mut stale);
    inject_card_into_hand(&mut stale, 0, "murder");
    give_mana(
        &mut stale,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&stale, 0, "murder");
    stale
        .apply_scenario_command(0, &cast_spell(slot, target(creature)))
        .expect("destroy the enchanted creature");
    pass_both_players(&mut stale);
    assert_eq!(stale.state.objects[&creature].zone, Zone::Graveyard);
    assert!(
        !stale.state.stack.is_empty(),
        "the Aura's dies trigger is on the stack"
    );
    inject_card_into_hand(&mut stale, 0, "cremate");
    give_mana(
        &mut stale,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&stale, 0, "cremate");
    stale
        .apply_scenario_command(0, &cast_spell(slot, target(creature)))
        .expect("cast Cremate in response to the return trigger");
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(
        stale.state.objects[&creature].zone,
        Zone::Exile,
        "the card left the graveyard before the trigger resolved, so it is not returned"
    );

    let mut fool = game(160_020_503, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut fool, 0, "grizzly_bears");
    let aura = cast_from_hand(
        &mut fool,
        0,
        "fools_demise",
        ManaGift {
            u: 1,
            c: 4,
            ..Default::default()
        },
        target(creature),
    );
    resolve_entire_stack_two_player(&mut fool);
    inject_card_into_hand(&mut fool, 0, "disenchant");
    give_mana(
        &mut fool,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&fool, 0, "disenchant");
    fool.apply_scenario_command(0, &cast_spell(slot, target(aura)))
        .expect("destroy Fool's Demise alone");
    resolve_entire_stack_two_player(&mut fool);
    assert_eq!(fool.state.objects[&aura].zone, Zone::Hand);
    assert_eq!(fool.state.objects[&creature].zone, Zone::Battlefield);
}

#[test]
fn q160_additional_exile_creature_cards_resolve_with_printed_characteristics() {
    struct Case {
        id: &'static str,
        mana: ManaGift,
        power: u32,
        toughness: u32,
        flying: bool,
        tapped: bool,
    }
    let cases = [
        Case {
            id: "makeshift_mauler",
            mana: ManaGift {
                u: 1,
                c: 3,
                ..Default::default()
            },
            power: 4,
            toughness: 5,
            flying: false,
            tapped: false,
        },
        Case {
            id: "stitched_drake",
            mana: ManaGift {
                u: 2,
                c: 1,
                ..Default::default()
            },
            power: 3,
            toughness: 4,
            flying: true,
            tapped: false,
        },
        Case {
            id: "headless_skaab",
            mana: ManaGift {
                u: 1,
                c: 2,
                ..Default::default()
            },
            power: 3,
            toughness: 6,
            flying: false,
            tapped: true,
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut engine = game(160_030_100 + index as u64, &[], &[]);
        let payment = inject_graveyard_card(&mut engine, 0, "grizzly_bears");
        let other = inject_graveyard_card(&mut engine, 0, "llanowar_elves");
        let noncreature = inject_graveyard_card(&mut engine, 0, "divination");
        let card = inject_card_into_hand(&mut engine, 0, case.id);
        give_mana(&mut engine, 0, case.mana);
        let slot = hand_index_for_card(&engine, 0, case.id);
        engine
            .apply_scenario_command(
                0,
                &cast_spell_with_costs(
                    slot,
                    vec![],
                    vec![graveyard_cost_selection(0, &engine, &[payment])],
                ),
            )
            .unwrap_or_else(|error| panic!("{}: cast: {error}", case.id));
        assert_eq!(
            engine.state.objects[&payment].zone,
            Zone::Exile,
            "{}: chosen creature card is exiled as cost",
            case.id
        );
        assert_eq!(engine.state.objects[&other].zone, Zone::Graveyard);
        assert_eq!(engine.state.objects[&noncreature].zone, Zone::Graveyard);
        resolve_entire_stack_two_player(&mut engine);
        let object = &engine.state.objects[&card];
        assert_eq!(object.zone, Zone::Battlefield, "{}: resolves", case.id);
        assert_eq!(object.controller, 0, "{}: caster controls it", case.id);
        assert_eq!(
            object.tapped, case.tapped,
            "{}: entry tapped state",
            case.id
        );
        assert_eq!(
            engine.effective_power(card),
            Some(case.power),
            "{}",
            case.id
        );
        assert_eq!(
            engine.effective_toughness(card),
            Some(case.toughness),
            "{}",
            case.id
        );
        assert_eq!(
            engine.effective_has_keyword(card, Keyword::Flying),
            case.flying,
            "{}: printed flying",
            case.id
        );
    }
}

#[test]
fn q160_additional_exile_creature_cards_reject_missing_wrong_stale_or_extra_payments() {
    let cases = [
        (
            "makeshift_mauler",
            ManaGift {
                u: 1,
                c: 3,
                ..Default::default()
            },
        ),
        (
            "stitched_drake",
            ManaGift {
                u: 2,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "headless_skaab",
            ManaGift {
                u: 1,
                c: 2,
                ..Default::default()
            },
        ),
        (
            "weigh_down",
            ManaGift {
                b: 1,
                ..Default::default()
            },
        ),
    ];
    for (index, (id, mana)) in cases.into_iter().enumerate() {
        let mut empty = game(160_030_200 + index as u64, &[], &[]);
        let targets = if id == "weigh_down" {
            let victim = inject_creature_with_stats(&mut empty, 1, "grizzly_bears", 4, 4);
            target(victim)
        } else {
            vec![]
        };
        let card = inject_card_into_hand(&mut empty, 0, id);
        give_mana(&mut empty, 0, mana);
        let slot = hand_index_for_card(&empty, 0, id);
        let before = empty.diagnostic_snapshot().unwrap();
        assert!(
            empty
                .apply_scenario_command(0, &cast_spell(slot, targets))
                .is_err(),
            "{id}: cannot cast with no creature card in the graveyard"
        );
        assert_eq!(empty.diagnostic_snapshot().unwrap(), before);
        assert_eq!(empty.state.objects[&card].zone, Zone::Hand);

        let mut wrong_kind = game(160_030_300 + index as u64, &[], &[]);
        let targets = if id == "weigh_down" {
            let victim = inject_creature_with_stats(&mut wrong_kind, 1, "grizzly_bears", 4, 4);
            target(victim)
        } else {
            vec![]
        };
        let noncreature = inject_graveyard_card(&mut wrong_kind, 0, "divination");
        inject_card_into_hand(&mut wrong_kind, 0, id);
        give_mana(&mut wrong_kind, 0, mana);
        let slot = hand_index_for_card(&wrong_kind, 0, id);
        let before = wrong_kind.diagnostic_snapshot().unwrap();
        assert!(
            wrong_kind
                .apply_scenario_command(
                    0,
                    &cast_spell_with_costs(
                        slot,
                        targets,
                        vec![graveyard_cost_selection(0, &wrong_kind, &[noncreature])],
                    ),
                )
                .is_err(),
            "{id}: a noncreature card cannot pay the cost"
        );
        assert_eq!(wrong_kind.diagnostic_snapshot().unwrap(), before);
        assert_eq!(wrong_kind.state.objects[&noncreature].zone, Zone::Graveyard);

        let mut stale = game(160_030_400 + index as u64, &[], &[]);
        let targets = if id == "weigh_down" {
            let victim = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 4, 4);
            target(victim)
        } else {
            vec![]
        };
        let creature = inject_graveyard_card(&mut stale, 0, "grizzly_bears");
        inject_card_into_hand(&mut stale, 0, id);
        give_mana(&mut stale, 0, mana);
        let slot = hand_index_for_card(&stale, 0, id);
        let generation = stale
            .state
            .zone_change_generation
            .get(&creature)
            .copied()
            .unwrap_or(0);
        let stale_selection = CostSelection {
            cost_index: 0,
            selection: Some(Selection::GraveyardObjects(CostObjectRefs {
                objects: vec![CostObjectRef {
                    object_id: creature,
                    zone_change_generation: generation + 1,
                }],
            })),
        };
        let before = stale.diagnostic_snapshot().unwrap();
        assert!(
            stale
                .apply_scenario_command(
                    0,
                    &cast_spell_with_costs(slot, targets, vec![stale_selection]),
                )
                .is_err(),
            "{id}: a stale graveyard selection is rejected atomically"
        );
        assert_eq!(stale.diagnostic_snapshot().unwrap(), before);
        assert_eq!(stale.state.objects[&creature].zone, Zone::Graveyard);

        let mut extra = game(160_030_500 + index as u64, &[], &[]);
        let targets = if id == "weigh_down" {
            let victim = inject_creature_with_stats(&mut extra, 1, "grizzly_bears", 4, 4);
            target(victim)
        } else {
            vec![]
        };
        let first = inject_graveyard_card(&mut extra, 0, "grizzly_bears");
        let second = inject_graveyard_card(&mut extra, 0, "llanowar_elves");
        inject_card_into_hand(&mut extra, 0, id);
        give_mana(&mut extra, 0, mana);
        let slot = hand_index_for_card(&extra, 0, id);
        let before = extra.diagnostic_snapshot().unwrap();
        assert!(
            extra
                .apply_scenario_command(
                    0,
                    &cast_spell_with_costs(
                        slot,
                        targets,
                        vec![graveyard_cost_selection(0, &extra, &[first, second])],
                    ),
                )
                .is_err(),
            "{id}: exactly one creature card must be exiled"
        );
        assert_eq!(extra.diagnostic_snapshot().unwrap(), before);
        assert_eq!(extra.state.objects[&first].zone, Zone::Graveyard);
        assert_eq!(extra.state.objects[&second].zone, Zone::Graveyard);
    }

    let mut illegal_target = game(160_030_600, &[], &[]);
    let land = inject_permanent_on_battlefield(&mut illegal_target, 0, "forest");
    let payment = inject_graveyard_card(&mut illegal_target, 0, "grizzly_bears");
    inject_card_into_hand(&mut illegal_target, 0, "weigh_down");
    give_mana(
        &mut illegal_target,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&illegal_target, 0, "weigh_down");
    let before = illegal_target.diagnostic_snapshot().unwrap();
    assert!(
        illegal_target
            .apply_scenario_command(
                0,
                &cast_spell_with_costs(
                    slot,
                    target(land),
                    vec![graveyard_cost_selection(0, &illegal_target, &[payment])],
                ),
            )
            .is_err(),
        "Weigh Down targets a creature, not a land"
    );
    assert_eq!(illegal_target.diagnostic_snapshot().unwrap(), before);
    assert_eq!(illegal_target.state.objects[&payment].zone, Zone::Graveyard);
}
