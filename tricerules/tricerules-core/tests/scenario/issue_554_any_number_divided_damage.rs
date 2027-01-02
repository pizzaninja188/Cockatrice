//! Issue #554: a fixed amount of damage "divided as you choose among any number of targets".
//!
//! CR 107.1c lets "any number" be zero. CR 601.2d divides the damage only among chosen targets:
//! each chosen target gets at least 1 and the shares sum to the printed amount. With no targets
//! nothing is divided and the spell deals no damage. CR 608.2b skips a target that became illegal
//! while the legal ones keep their announced shares. Expectations are the printed Oracle values of
//! Pyrotechnics, Boulderfall, Violent Eruption and Volley of Boulders, not engine output.

use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    CastMethod, CastSpell, ResolutionChoiceDecision, RuledCommand, SubmitResolutionChoice,
    TargetRef, TargetRefKind,
};

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([
            deck_with("mountain", &["mind_rot"]),
            deck_with("mountain", &["violent_eruption"]),
        ]),
    )
}

fn creature_share(object_id: u32, damage_amount: u32) -> TargetRef {
    TargetRef {
        object_id,
        damage_amount,
        kind: TargetRefKind::Permanent as i32,
        ..Default::default()
    }
}

fn player_share(player: i32, damage_amount: u32) -> TargetRef {
    TargetRef {
        object_id: player as u32,
        damage_amount,
        kind: TargetRefKind::Player as i32,
        ..Default::default()
    }
}

struct Card {
    id: &'static str,
    mana: ManaGift,
    damage: u32,
}

fn cards() -> [Card; 4] {
    [
        Card {
            id: "pyrotechnics",
            mana: ManaGift {
                r: 1,
                c: 4,
                ..Default::default()
            },
            damage: 4,
        },
        Card {
            id: "boulderfall",
            mana: ManaGift {
                r: 2,
                c: 6,
                ..Default::default()
            },
            damage: 5,
        },
        Card {
            id: "violent_eruption",
            mana: ManaGift {
                r: 3,
                c: 1,
                ..Default::default()
            },
            damage: 4,
        },
        Card {
            id: "volley_of_boulders",
            mana: ManaGift {
                r: 1,
                c: 8,
                ..Default::default()
            },
            damage: 6,
        },
    ]
}

/// Inject the card, pay its printed cost and cast it with the given shares.
fn cast_from_hand(
    e: &mut GameEngine,
    card: &Card,
    targets: Vec<TargetRef>,
) -> Result<u32, tricerules_core::EngineError> {
    let spell = inject_card_into_hand(e, 0, card.id);
    give_mana(e, 0, card.mana);
    let slot = hand_index_for_card(e, 0, card.id);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .map(|_| spell)
}

fn total_damage_marked(e: &GameEngine) -> u32 {
    e.state.objects.values().map(|object| object.damage).sum()
}

#[test]
fn issue_554_each_card_casts_with_zero_targets_and_deals_no_damage() {
    for (index, card) in cards().iter().enumerate() {
        let mut e = engine(554_000 + index as u64);
        let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let life = (e.state.players[0].life, e.state.players[1].life);

        let spell = cast_from_hand(&mut e, card, vec![])
            .unwrap_or_else(|error| panic!("{} casts with no targets: {error:?}", card.id));
        assert!(
            e.state
                .stack
                .iter()
                .any(|item| item.id == spell && item.targets.is_empty()),
            "{} is on the stack with no targets",
            card.id
        );
        resolve_entire_stack_two_player(&mut e);

        assert_eq!(
            (e.state.players[0].life, e.state.players[1].life),
            life,
            "{}: no player is dealt damage",
            card.id
        );
        assert_eq!(e.state.objects[&bear].damage, 0, "{}", card.id);
        assert_eq!(total_damage_marked(&e), 0, "{}", card.id);
        assert_eq!(
            e.state.objects[&spell].zone,
            Zone::Graveyard,
            "{} resolves and goes to its owner's graveyard",
            card.id
        );
    }
}

#[test]
fn issue_554_each_card_divides_its_printed_amount_among_creatures_and_a_player() {
    for (index, card) in cards().iter().enumerate() {
        let mut e = engine(554_100 + index as u64);
        let first = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
        let second = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 9, 9);
        let opponent_life = e.state.players[1].life;
        // One to each creature and the rest to the opponent.
        let to_player = card.damage - 2;

        cast_from_hand(
            &mut e,
            card,
            vec![
                creature_share(first, 1),
                creature_share(second, 1),
                player_share(1, to_player),
            ],
        )
        .unwrap_or_else(|error| panic!("{} divides its damage: {error:?}", card.id));
        resolve_entire_stack_two_player(&mut e);

        assert_eq!(e.state.objects[&first].damage, 1, "{}", card.id);
        assert_eq!(e.state.objects[&second].damage, 1, "{}", card.id);
        assert_eq!(
            e.state.players[1].life,
            opponent_life - to_player as i32,
            "{}",
            card.id
        );
    }
}

#[test]
fn issue_554_rejects_divisions_that_do_not_give_each_target_at_least_one_of_the_printed_total() {
    let pyrotechnics = &cards()[0];
    let mut e = engine(554_200);
    let bears: Vec<u32> = (0..5)
        .map(|_| inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2))
        .collect();
    let spell = inject_card_into_hand(&mut e, 0, pyrotechnics.id);
    give_mana(&mut e, 0, pyrotechnics.mana);
    let slot = hand_index_for_card(&e, 0, pyrotechnics.id);
    let hand = e.state.players[0].hand.clone();
    let pool = e.state.players[0].mana_pool.unrestricted();

    let illegal = [
        ("short of the total", vec![creature_share(bears[0], 3)]),
        ("over the total", vec![creature_share(bears[0], 5)]),
        (
            "a chosen target gets 0",
            vec![creature_share(bears[0], 4), creature_share(bears[1], 0)],
        ),
        (
            "more targets than damage",
            bears.iter().map(|&bear| creature_share(bear, 1)).collect(),
        ),
        ("no announced share", vec![creature_share(bears[0], 0)]),
    ];
    for (label, targets) in illegal {
        let error = e
            .apply_scenario_command(0, &cast_spell(slot, targets))
            .expect_err(label);
        assert!(
            format!("{error:?}").contains("damage"),
            "{label}: rejected for its division, got {error:?}"
        );
        assert!(e.state.stack.is_empty(), "{label}: nothing was cast");
        assert_eq!(e.state.players[0].hand, hand, "{label}: hand unchanged");
        assert_eq!(
            e.state.players[0].mana_pool.unrestricted(),
            pool,
            "{label}: no mana was spent"
        );
        assert_eq!(e.state.objects[&spell].zone, Zone::Hand, "{label}");
    }
}

#[test]
fn issue_554_an_illegal_target_is_skipped_and_the_others_keep_their_shares() {
    let boulderfall = &cards()[1];
    let mut e = engine(554_400);
    let doomed = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    let survivor = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    let opponent_life = e.state.players[1].life;
    cast_from_hand(
        &mut e,
        boulderfall,
        vec![
            creature_share(doomed, 3),
            creature_share(survivor, 1),
            player_share(1, 1),
        ],
    )
    .expect("cast Boulderfall");
    e.apply_scenario_command(0, &pass()).expect("p0 passes");
    inject_card_into_hand(&mut e, 1, "murder");
    give_mana(
        &mut e,
        1,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 1, "murder");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(doomed)))
        .expect("respond with Murder");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&doomed].zone, Zone::Graveyard);
    // The 3 announced for the destroyed creature are not redistributed.
    assert_eq!(e.state.objects[&survivor].damage, 1);
    assert_eq!(e.state.players[1].life, opponent_life - 1);
}

fn move_to_graveyard(e: &mut GameEngine, object: u32) {
    e.state.players[0]
        .hand
        .retain(|candidate| *candidate != object);
    e.state.players[0].graveyard.push(object);
    e.state.objects.get_mut(&object).expect("object").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(object).or_default() += 1;
}

#[test]
fn issue_554_volley_of_boulders_flashback_casts_with_zero_targets_and_is_exiled() {
    let mut e = engine(554_500);
    let spell = inject_card_into_hand(&mut e, 0, "volley_of_boulders");
    move_to_graveyard(&mut e, spell);
    let life = (e.state.players[0].life, e.state.players[1].life);
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 6,
            ..Default::default()
        },
    );
    let generation = e.state.zone_change_generation[&spell];
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(CastSpell {
                cast_method: CastMethod::Flashback as i32,
                source: Some(graveyard_cast_source(spell, generation)),
                ..Default::default()
            })),
        },
    )
    .expect("flashback for {R}{R}{R}{R}{R}{R} with no targets");
    assert_eq!(e.state.players[0].mana_pool.unrestricted().red, 0);
    resolve_entire_stack_two_player(&mut e);

    assert_eq!((e.state.players[0].life, e.state.players[1].life), life);
    assert_eq!(total_damage_marked(&e), 0);
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Exile,
        "CR 702.34c: a flashback spell is exiled as it leaves the stack"
    );
}

#[test]
fn issue_554_violent_eruption_divides_its_damage_when_cast_for_its_madness_cost() {
    // Player 1 discards Violent Eruption to Mind Rot, then casts it from exile for {1}{R}{R}
    // during player 0's turn, splitting 4 damage between a creature and player 0.
    let mut e = engine(554_600);
    relocate_to_hand(&mut e, 0, "mind_rot");
    let card = relocate_to_hand(&mut e, 1, "violent_eruption");
    let spare = inject_card_into_hand(&mut e, 1, "forest");
    e.state.players[1]
        .hand
        .retain(|&oid| oid == card || oid == spare);
    let victim = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 9, 9);
    let caster_life = e.state.players[0].life;
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "mind_rot");
    e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
        .expect("cast Mind Rot");
    e.apply_scenario_command(0, &pass()).expect("p0 passes");
    e.apply_scenario_command(1, &pass()).expect("p1 passes");
    e.apply_scenario_command(1, &submit_resolution_choice(vec![card, spare]))
        .expect("discard Violent Eruption and the filler");
    e.apply_scenario_command(0, &pass()).expect("p0 passes");
    e.apply_scenario_command(1, &pass())
        .expect("the madness trigger resolves to its cast offer");
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    let permission = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the madness trigger offers a cast")
        .continuation
        .stack()
        .expect("stack ability")
        .item
        .id as u64;
    give_mana(
        &mut e,
        1,
        ManaGift {
            r: 2,
            c: 1,
            ..Default::default()
        },
    );
    let cast = CastSpell {
        source: Some(tricerules_proto::ruled::v1::CastSource {
            location: Some(tricerules_proto::ruled::v1::cast_source::Location::ExileObjectId(card)),
            expected_zone_change_generation: Some(e.state.zone_change_generation[&card]),
        }),
        cast_method: CastMethod::Madness as i32,
        casting_permission_id: Some(permission),
        targets: vec![creature_share(victim, 3), player_share(0, 1)],
        ..Default::default()
    };
    e.apply_scenario_command(
        1,
        &RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
                resolution_prompt_id: 0,
                decision: ResolutionChoiceDecision::CastSpell as i32,
                cast_spell: Some(cast),
                ..Default::default()
            })),
        },
    )
    .expect("cast for the madness cost {1}{R}{R}");
    let pool = e.state.players[1].mana_pool.unrestricted();
    assert_eq!(
        (pool.red, pool.colorless),
        (0, 0),
        "exactly {{1}}{{R}}{{R}} paid"
    );
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&victim].damage, 3);
    assert_eq!(e.state.players[0].life, caster_life - 1);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
}

#[test]
fn rolling_thunder_divides_the_announced_x_among_its_targets() {
    let mut e = engine(554_500);
    let doomed = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    let survivor = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    let opponent_life = e.state.players[1].life;
    let spell = inject_card_into_hand(&mut e, 0, "rolling_thunder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 2,
            c: 5,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "rolling_thunder");

    for targets in [
        vec![creature_share(doomed, 4)],
        vec![creature_share(doomed, 6)],
        vec![creature_share(doomed, 5), creature_share(survivor, 0)],
    ] {
        assert!(e
            .apply_scenario_command(0, &cast_spell_x(slot, targets, 5))
            .is_err());
        assert_eq!(e.state.objects[&spell].zone, Zone::Hand);
    }
    e.apply_scenario_command(
        0,
        &cast_spell_x(
            slot,
            vec![
                creature_share(doomed, 2),
                creature_share(survivor, 2),
                player_share(1, 1),
            ],
            5,
        ),
    )
    .expect("X = 5 divided as 2, 2 and 1");
    // Ruling: the division stands, and an illegal target's share is not dealt or moved.
    e.state.players[1].battlefield.retain(|&id| id != doomed);
    e.state.objects.get_mut(&doomed).unwrap().zone = Zone::Graveyard;
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&survivor].damage, 2);
    assert_eq!(e.state.players[1].life, opponent_life - 1);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
}
