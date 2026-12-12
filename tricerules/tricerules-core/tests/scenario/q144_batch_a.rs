//! Actual-card scenarios for the queue-v144 three-family batch:
//!
//! * `q144-01-power-threshold-block`: Brassclaw Orcs, Ironclaw Buzzardiers, Ironclaw Orcs;
//! * `q144-02-linked-exile-etb`: Alabaster Host Intercessor, Banisher Priest, Fairgrounds Warden;
//! * `q144-03-aura-shrink-strip`: Duskmourn's Domination, Fresh Start, Mystic Subdual.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.

use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::ruled_event::Ev;
use tricerules_proto::ruled::v1::{
    dev_command, AbilitySourceZone, ActivateAbility, DevCommand, DevMoveCard, DevZone, RuledCommand,
};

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

// ── 01 can't block creatures with power 2 or greater ──────────────────────

fn power_engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("mountain", &[card, "grizzly_bears"]),
        deck_with("mountain", &[card, "grizzly_bears"]),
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

fn attack_and_reach_blockers_for(e: &mut GameEngine, active: i32, attackers: Vec<u32>) {
    e.apply_scenario_command(active, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(active, &declare_attackers(attackers))
        .expect("declare attackers");
    pass_both_players(e);
}

fn attack_and_reach_blockers(e: &mut GameEngine, attackers: Vec<u32>) {
    attack_and_reach_blockers_for(e, 0, attackers);
}

#[test]
fn q144_power_canary_simplest_ironclaw_orcs_blocks_only_below_two() {
    let mut e = power_engine(144_010_001, "ironclaw_orcs");
    let blocker = move_ready_to_battlefield(&mut e, 1, "ironclaw_orcs");
    assert_eq!(
        (e.effective_power(blocker), e.effective_toughness(blocker)),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 1, blocker),
        vec!["Can't block creatures with power 2 or more"],
        "the printed restriction is published"
    );

    let big = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let small = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 1, 1);
    let ordinary = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    attack_and_reach_blockers(&mut e, vec![big, small]);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == small && pair.blocker_id == blocker),
        "a power-1 attacker is legally blockable"
    );
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == big && pair.blocker_id == blocker),
        "a power-2 attacker is not offered to this blocker"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == big && pair.blocker_id == ordinary),
        "the restriction is source-only: an ordinary blocker is still offered"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: big,
                blocker_id: blocker,
            }]),
        )
        .is_err(),
        "the engine rejects blocking the power-2 attacker"
    );
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: small,
            blocker_id: blocker,
        }]),
    )
    .expect("the power-1 block is accepted");

    let growth = inject_card_into_hand(&mut e, 0, "giant_growth");
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            g: 1,
            ..Default::default()
        }),
    );
    let hand_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == growth)
        .expect("Giant Growth is in hand");
    e.apply_scenario_command(0, &cast_spell(hand_slot, target_object(small)))
        .expect("pump the already-blocked attacker");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(small),
        Some(4),
        "the printed +3/+3 pump applies"
    );
    let blockers = &e.state.combat.as_ref().expect("combat state").blockers;
    assert_eq!(
        blockers.get(&small),
        Some(&vec![blocker]),
        "CR 509.1b: raising the attacker's power after the block does not unblock it"
    );
}

#[test]
fn q144_power_canary_hardest_ironclaw_buzzardiers_grants_flying_for_red() {
    let mut e = power_engine(144_010_002, "ironclaw_buzzardiers");
    let source = move_ready_to_battlefield(&mut e, 0, "ironclaw_buzzardiers");
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 0, source),
        vec!["Can't block creatures with power 2 or more"],
        "the restriction annotation is published"
    );
    assert!(
        !e.effective_has_keyword(source, Keyword::Flying),
        "flying is not printed"
    );

    end_active_turn(&mut e, 0);
    pass_priority_round(&mut e);
    pass_priority_round(&mut e);
    e.apply_scenario_command(1, &pass())
        .expect("player 1 passes priority in main1");
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            r: 1,
            ..Default::default()
        }),
    );
    apply_ability(&mut e, 0, source, 0, vec![]).expect("activate the printed {R} ability");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "the exact printed {{R}} cost is spent"
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.effective_has_keyword(source, Keyword::Flying),
        "the ability grants flying until end of turn"
    );
    assert!(
        !e.state.objects[&source].tapped,
        "the ability has no tap cost"
    );

    let big = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 1, 1);
    attack_and_reach_blockers_for(&mut e, 1, vec![big, small]);
    let legal = &e.initial_response_batch().legal_by_player[&0];
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == small && pair.blocker_id == source),
        "the power-1 attacker remains blockable while the source has flying"
    );
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == big && pair.blocker_id == source),
        "gaining flying does not lift the power restriction"
    );
    assert!(
        e.apply_scenario_command(
            0,
            &declare_blockers(vec![BlockPair {
                attacker_id: big,
                blocker_id: source,
            }]),
        )
        .is_err(),
        "the engine still rejects the power-2 block while the source has flying"
    );
    e.apply_scenario_command(
        0,
        &declare_blockers(vec![BlockPair {
            attacker_id: small,
            blocker_id: source,
        }]),
    )
    .expect("the power-1 block is accepted");

    let mut e = power_engine(144_010_003, "ironclaw_buzzardiers");
    let source = move_ready_to_battlefield(&mut e, 0, "ironclaw_buzzardiers");
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            r: 1,
            ..Default::default()
        }),
    );
    apply_ability(&mut e, 0, source, 0, vec![]).expect("activate the printed {R} ability");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(source, Keyword::Flying));
    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(source, Keyword::Flying),
        "CR 514.2: the until-end-of-turn grant expires in cleanup"
    );
}

#[test]
fn q144_power_cards_share_the_printed_restriction_and_bodies() {
    for (index, (id, power, toughness)) in [
        ("brassclaw_orcs", 3, 2),
        ("ironclaw_buzzardiers", 2, 2),
        ("ironclaw_orcs", 2, 2),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = power_engine(144_011_000 + index as u64, id);
        let source = move_ready_to_battlefield(&mut e, 1, id);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(power), Some(toughness)),
            "{id}: printed body"
        );
        assert_eq!(
            zone_view_rules_annotation_labels(&mut e, 1, source),
            vec!["Can't block creatures with power 2 or more"],
            "{id}: the same printed restriction"
        );
    }
}

// ── 02 exile target creature until this creature leaves ───────────────────

fn exile_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("plains", &[]), deck_with("plains", &[])]);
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

fn choose_trigger_target(object_id: u32) -> RuledCommand {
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

fn move_card_with_dev(e: &mut GameEngine, owner: i32, card: &str, zone: DevZone) {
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

fn exile_cast_mana(id: &str) -> ManaGift {
    match id {
        "alabaster_host_intercessor" => ManaGift {
            w: 1,
            c: 5,
            ..Default::default()
        },
        "banisher_priest" => ManaGift {
            w: 2,
            c: 1,
            ..Default::default()
        },
        "fairgrounds_warden" => ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
        other => panic!("not an exile creature: {other}"),
    }
}

fn cast_exile_creature(e: &mut GameEngine, id: &str, mana: ManaGift) -> u32 {
    give_mana(e, 0, gift(&mana));
    let _slot = inject_card_into_hand(e, 0, id);
    let hand_slot = hand_index_for_card(e, 0, id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {id}: {error:?}"));
    assert_eq!(pool(e), (0, 0, 0, 0, 0, 0), "{id}: exact printed cost");
    pass_priority_round(e);
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "{id}: the entry trigger waits"
    );
    battlefield_object_for_card(e, 0, id)
}

fn leave_exile_creature(e: &mut GameEngine, source: u32, target: u32, id: &str) {
    let generation = e
        .state
        .zone_change_generation
        .get(&target)
        .copied()
        .unwrap_or(0);
    move_card_with_dev(e, 0, id, DevZone::Graveyard);
    let _ = source;
    pass_priority_round(e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "{id}: returned"
    );
    assert!(
        e.state.zone_change_generation[&target] > generation,
        "{id}: the returned card is a new object"
    );
    assert_eq!(
        e.state.objects[&target].controller, e.state.players[1].id,
        "{id}: the owner controls the returned card"
    );
    assert!(e.state.players[1].battlefield.contains(&target), "{id}");
}

#[test]
fn q144_exile_canary_simplest_banisher_priest_exiles_and_returns() {
    let mut e = exile_engine(144_020_001);
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let bystander = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let source = cast_exile_creature(
        &mut e,
        "banisher_priest",
        ManaGift {
            w: 2,
            c: 1,
            ..Default::default()
        },
    );
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );
    e.apply_scenario_command(0, &choose_trigger_target(target))
        .expect("choose the opponent's creature");
    pass_priority_round(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Exile, "target exiled");
    assert_eq!(
        e.state.objects[&bystander].zone,
        Zone::Battlefield,
        "the other creature is untouched"
    );
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Battlefield,
        "the source stays"
    );

    leave_exile_creature(&mut e, source, target, "banisher_priest");
    assert_eq!(
        e.state.objects[&bystander].zone,
        Zone::Battlefield,
        "the bystander is still untouched"
    );
}

#[test]
fn q144_exile_canary_hardest_alabaster_host_intercessor_cycles_for_a_plains() {
    let mut e = exile_engine(144_020_002);
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let source = cast_exile_creature(
        &mut e,
        "alabaster_host_intercessor",
        ManaGift {
            w: 1,
            c: 5,
            ..Default::default()
        },
    );
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(3), Some(4)),
        "printed 3/4 body"
    );
    e.apply_scenario_command(0, &choose_trigger_target(target))
        .expect("choose the opponent's creature");
    pass_priority_round(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Exile, "target exiled");
    leave_exile_creature(&mut e, source, target, "alabaster_host_intercessor");

    let decks = Some(vec![
        vec!["forest".to_string(); 20],
        vec!["forest".to_string(); 20],
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        144_020_004,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    let source = inject_card_into_hand(&mut e, 0, "alabaster_host_intercessor");
    let plains = inject_library_card(&mut e, 0, "plains");
    let forest = inject_library_card(&mut e, 0, "forest");
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            c: 2,
            ..Default::default()
        }),
    );
    e.apply_scenario_command(0, &hand_ability(&e, source, 0))
        .expect("activate Plainscycling");
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Graveyard,
        "discarding the card is the cost"
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed {{2}} cost");
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    let search = e
        .apply_scenario_command(1, &pass())
        .expect("Plainscycling resolves to a private search");
    let choice = find_resolution_choice(&search).expect("private library search");
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!(
        choice.candidate_object_ids,
        vec![plains],
        "only the Plains is a legal cycling find"
    );
    assert!(!choice.candidate_object_ids.contains(&forest));
    let completed = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![plains]))
        .expect("choose the Plains");
    assert_eq!(e.state.objects[&plains].zone, Zone::Hand);
    assert_eq!(e.state.objects[&forest].zone, Zone::Library);
    assert!(completed.events.iter().any(|event| matches!(
        &event.ev,
        Some(Ev::CardsRevealed(reveal))
            if reveal.cards.len() == 1 && reveal.cards[0].object_id == plains
    )));
    assert!(completed.events.iter().any(|event| matches!(
        &event.ev,
        Some(Ev::Log(log)) if log.text == "P0 shuffles their library."
    )));
}

#[test]
fn q144_exile_fairgrounds_warden_returns_the_chosen_creature() {
    let mut e = exile_engine(144_021_001);
    let target = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
    let source = cast_exile_creature(
        &mut e,
        "fairgrounds_warden",
        ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
    );
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(1), Some(3)),
        "printed 1/3 body"
    );
    e.apply_scenario_command(0, &choose_trigger_target(target))
        .expect("choose the opponent's creature");
    pass_priority_round(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Exile);
    leave_exile_creature(&mut e, source, target, "fairgrounds_warden");
}

#[test]
fn q144_exile_cards_reject_own_creatures_and_lands_as_targets() {
    for (index, id) in [
        "alabaster_host_intercessor",
        "banisher_priest",
        "fairgrounds_warden",
    ]
    .into_iter()
    .enumerate()
    {
        for (kind, owner, card) in [
            ("own creature", 0usize, "grizzly_bears"),
            ("land", 1usize, "forest"),
        ] {
            let mut e = exile_engine(144_022_000 + index as u64 * 10 + u64::from(owner as u32));
            let _decoy = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
            let target = if owner == 0 {
                inject_creature_on_battlefield(&mut e, 0, card)
            } else {
                inject_permanent_on_battlefield(&mut e, 1, card)
            };
            let _source = cast_exile_creature(&mut e, id, exile_cast_mana(id));
            assert!(
                e.apply_scenario_command(0, &choose_trigger_target(target))
                    .is_err(),
                "{id}: {kind} is not a legal trigger target"
            );
            assert_eq!(
                e.state.objects[&target].zone,
                Zone::Battlefield,
                "{id}: {kind} stays"
            );
            assert_eq!(e.state.pending_triggers.len(), 1, "{id}: trigger remains");
        }
    }
}

#[test]
fn q144_exile_cards_do_not_exile_when_the_source_left_first() {
    for (index, id) in [
        "alabaster_host_intercessor",
        "banisher_priest",
        "fairgrounds_warden",
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = exile_engine(144_023_000 + index as u64);
        let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let _source = cast_exile_creature(&mut e, id, exile_cast_mana(id));
        e.apply_scenario_command(0, &choose_trigger_target(target))
            .expect("the creature is still a legal target");
        let generation = e
            .state
            .zone_change_generation
            .get(&target)
            .copied()
            .unwrap_or(0);
        move_card_with_dev(&mut e, 0, id, DevZone::Graveyard);
        pass_priority_round(&mut e);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Battlefield,
            "{id}: the 2013-07-01 ruling keeps the target in place"
        );
        assert_eq!(
            e.state
                .zone_change_generation
                .get(&target)
                .copied()
                .unwrap_or(0),
            generation,
            "{id}: a source that left first never exiles, so the target never changes zones"
        );
    }
}

// ── 03 Aura shrink and remove abilities ───────────────────────────────────

fn aura_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[]), deck_with("forest", &[])]);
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

fn cast_aura(e: &mut GameEngine, id: &str, mana: ManaGift, target: u32) -> u32 {
    give_mana(e, 0, gift(&mana));
    let _slot = inject_card_into_hand(e, 0, id);
    let hand_slot = hand_index_for_card(e, 0, id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, target_object(target)))
        .unwrap_or_else(|error| panic!("cast {id}: {error:?}"));
    assert_eq!(pool(e), (0, 0, 0, 0, 0, 0), "{id}: exact printed cost");
    resolve_entire_stack_two_player(e);
    let aura = battlefield_object_for_card(e, 0, id);
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(target)),
        "{id}: the Aura is attached"
    );
    aura
}

#[test]
fn q144_aura_canary_simplest_fresh_start_shrinks_and_strips() {
    let mut e = aura_engine(144_030_001);
    let target = inject_creature_with_stats(&mut e, 1, "cloud_spirit", 3, 1);
    let bystander = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(3), Some(1)),
        "printed 3/1 body"
    );
    assert!(e.effective_has_keyword(target, Keyword::Flying));

    let aura = cast_aura(
        &mut e,
        "fresh_start",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        target,
    );
    let characteristics = e.characteristics(target).expect("characteristics");
    assert_eq!(
        (
            characteristics.signed_power(),
            characteristics.signed_toughness()
        ),
        (Some(-2), Some(1)),
        "printed -5/-0 applied to the 3/1"
    );
    assert!(
        !e.effective_has_keyword(target, Keyword::Flying),
        "the enchanted creature loses all abilities"
    );
    assert_eq!(
        (
            e.effective_power(bystander),
            e.effective_toughness(bystander)
        ),
        (Some(3), Some(3)),
        "another creature is untouched"
    );
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(target))
    );

    move_card_with_dev(&mut e, 0, "fresh_start", DevZone::Graveyard);
    e.initial_response_batch();
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(3), Some(1)),
        "the printed body returns when the Aura leaves"
    );
    assert!(
        e.effective_has_keyword(target, Keyword::Flying),
        "the printed flying returns when the Aura leaves"
    );
}

#[test]
fn q144_aura_canary_hardest_duskmourns_domination_controls_and_strips() {
    let mut e = aura_engine(144_030_002);
    let target = inject_creature_with_stats(&mut e, 1, "cloud_spirit", 3, 1);
    let _aura = cast_aura(
        &mut e,
        "duskmourns_domination",
        ManaGift {
            u: 2,
            c: 4,
            ..Default::default()
        },
        target,
    );
    assert_eq!(
        e.state.objects[&target].controller, e.state.players[0].id,
        "CR 613.1b: the Aura's controller controls the creature"
    );
    assert_eq!(e.state.objects[&target].owner, e.state.players[1].id);
    assert!(e.state.players[0].battlefield.contains(&target));
    assert!(!e.state.players[1].battlefield.contains(&target));
    let characteristics = e.characteristics(target).expect("characteristics");
    assert_eq!(
        (
            characteristics.signed_power(),
            characteristics.signed_toughness()
        ),
        (Some(0), Some(1)),
        "printed -3/-0 applied to the 3/1"
    );
    assert!(
        !e.effective_has_keyword(target, Keyword::Flying),
        "the enchanted creature loses all abilities"
    );

    move_card_with_dev(&mut e, 0, "duskmourns_domination", DevZone::Graveyard);
    e.initial_response_batch();
    assert_eq!(
        e.state.objects[&target].controller, e.state.players[1].id,
        "control returns when the Aura leaves"
    );
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(3), Some(1)),
        "the printed body returns"
    );
    assert!(e.effective_has_keyword(target, Keyword::Flying));
}

#[test]
fn q144_aura_mystic_subdual_shrinks_and_strips() {
    let mut e = aura_engine(144_031_001);
    let target = inject_creature_with_stats(&mut e, 1, "cloud_spirit", 3, 1);
    let _aura = cast_aura(
        &mut e,
        "mystic_subdual",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        target,
    );
    let characteristics = e.characteristics(target).expect("characteristics");
    assert_eq!(
        (
            characteristics.signed_power(),
            characteristics.signed_toughness()
        ),
        (Some(1), Some(1)),
        "printed -2/-0 applied to the 3/1"
    );
    assert!(
        !e.effective_has_keyword(target, Keyword::Flying),
        "the enchanted creature loses all abilities"
    );
}

#[test]
fn q144_aura_fresh_start_keeps_an_ability_gained_after_attachment() {
    let mut e = aura_engine(144_031_002);
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let _aura = cast_aura(
        &mut e,
        "fresh_start",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        target,
    );
    assert!(!e.effective_has_keyword(target, Keyword::Flying));

    let jump = inject_card_into_hand(&mut e, 0, "jump");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let hand_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == jump)
        .expect("Jump is in hand");
    e.apply_scenario_command(0, &cast_spell(hand_slot, target_object(target)))
        .expect("cast Jump");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.effective_has_keyword(target, Keyword::Flying),
        "the 2025-04-04 ruling: an ability gained after attachment is kept"
    );
}

#[test]
fn q144_aura_cards_reject_noncreature_targets_without_spending_mana() {
    for (index, id) in ["duskmourns_domination", "fresh_start", "mystic_subdual"]
        .into_iter()
        .enumerate()
    {
        let mut e = aura_engine(144_032_000 + index as u64);
        let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
        let mana = match id {
            "duskmourns_domination" => ManaGift {
                u: 2,
                c: 4,
                ..Default::default()
            },
            _ => ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
        };
        give_mana(&mut e, 0, gift(&mana));
        let slot = inject_card_into_hand(&mut e, 0, id);
        let hand_slot = hand_index_for_card(&e, 0, id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(hand_slot, target_object(land)))
                .is_err(),
            "{id}: a land is not an enchant-creature target"
        );
        assert_eq!(
            e.state.objects[&slot].zone,
            Zone::Hand,
            "{id}: stays in hand"
        );
        assert_eq!(
            e.state.objects[&land].zone,
            Zone::Battlefield,
            "{id}: the land is unchanged"
        );
        assert_eq!(
            pool(&e),
            (mana.w, mana.u, mana.b, mana.r, mana.g, mana.c),
            "{id}: the failed cast spends nothing"
        );
    }
}

#[test]
fn q144_aura_fresh_start_may_enchant_the_controllers_own_creature() {
    let mut e = aura_engine(144_033_001);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let _aura = cast_aura(
        &mut e,
        "fresh_start",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        own,
    );
    let characteristics = e.characteristics(own).expect("characteristics");
    assert_eq!(
        (
            characteristics.signed_power(),
            characteristics.signed_toughness()
        ),
        (Some(-3), Some(2)),
        "printed -5/-0 applied to the controller's own 2/2"
    );
}

#[test]
fn q144_aura_fresh_start_fizzles_when_its_target_left_before_resolution() {
    let mut e = aura_engine(144_033_002);
    let target = inject_creature_with_stats(&mut e, 1, "cloud_spirit", 3, 1);
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        }),
    );
    let _slot = inject_card_into_hand(&mut e, 0, "fresh_start");
    let hand_slot = hand_index_for_card(&e, 0, "fresh_start");
    e.apply_scenario_command(0, &cast_spell(hand_slot, target_object(target)))
        .expect("cast Fresh Start");
    move_card_with_dev(&mut e, 1, "cloud_spirit", DevZone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Graveyard,
        "the target stays where it moved"
    );
    let aura = e.state.players[0]
        .graveyard
        .iter()
        .copied()
        .find(|oid| e.state.objects[oid].card_id == "fresh_start")
        .expect("the fizzled Aura is in its owner's graveyard");
    assert_eq!(e.state.objects[&aura].zone, Zone::Graveyard);
}
