//! Actual-card scenarios for the queue-v169 cohorts.
//!
//! * `q169-01-heroic-target-team-pump`: Hero of the Nyxborn, Hero of the Winds,
//!   Hero of the Pride, Hero of the Games.
//! * `q169-02-noncreature-cast-team-pump`: Strongarm Monk, Soulblade Djinn,
//!   Winter, Team Player.
//! * `q169-03-sacrifice-land-spells`: Raze, Magma Rift, Shard Volley.
//!
//! Every expected value comes from the pinned printed Oracle text or the Comprehensive Rules.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, CastMethod, RuledCommand, TargetRef, TargetRefKind,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(engine: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let plain = engine.state.players[0].mana_pool.unrestricted();
    (
        plain.white,
        plain.blue,
        plain.black,
        plain.red,
        plain.green,
        plain.colorless,
    )
}

fn game(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("forest", &[])]);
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

fn cast_card(
    engine: &mut GameEngine,
    player: i32,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(engine, player as usize, card_id);
    give_mana(engine, player, payment);
    let slot = hand_index_for_card(engine, player as usize, card_id);
    engine
        .apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    card
}

fn stack_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Stack as i32,
        ..Default::default()
    }]
}

fn sacrifice(permanent: u32) -> Vec<rv1::CostSelection> {
    vec![permanent_cost_selection(0, permanent)]
}

fn object_ref(engine: &GameEngine, oid: u32) -> rv1::CostObjectRef {
    rv1::CostObjectRef {
        object_id: oid,
        zone_change_generation: engine
            .state
            .zone_change_generation
            .get(&oid)
            .copied()
            .unwrap_or(0),
    }
}

fn convoke_cast(
    engine: &mut GameEngine,
    card_id: &str,
    convoked: &[u32],
    payment: ManaGift,
) -> u32 {
    let card = inject_card_into_hand(engine, 0, card_id);
    let hand = hand_index_for_card(engine, 0, card_id);
    let cast = rv1::CastSpell {
        cast_method: CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        payment: Some(rv1::PaymentSelection {
            waterbend: vec![],
            source: Some(object_ref(engine, engine.state.players[0].hand[hand])),
            expected_state_revision: engine.state.command_index,
            convoke: convoked
                .iter()
                .map(|&oid| rv1::ObjectPaymentContribution {
                    object: Some(object_ref(engine, oid)),
                    kind: rv1::ObjectPaymentKind::Generic as i32,
                })
                .collect(),
            mana: Some(rv1::PaymentMana {
                w: payment.w,
                u: payment.u,
                b: payment.b,
                r: payment.r,
                g: payment.g,
                c: payment.c,
            }),
        }),
        ..Default::default()
    };
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CastSpell(cast)),
            },
        )
        .expect("cast with exact convoke and colored mana");
    card
}

fn resolve_to_choice(
    engine: &mut GameEngine,
    mut batch: tricerules_proto::ruled::v1::RuledEventBatch,
) -> tricerules_proto::ruled::v1::ResolutionChoiceRequired {
    for _ in 0..12 {
        if let Some(choice) = find_resolution_choice(&batch) {
            return choice;
        }
        batch = pass_both_players_with_batch(engine);
    }
    panic!("resolution choice never parked");
}

// ---------------------------------------------------------------------------
// Simplest canaries of each family.

#[test]
fn q169_canary_simplest_hero_of_the_pride_pumps_team_when_targeted() {
    let mut e = game(169_001_001);
    cast_card(
        &mut e,
        0,
        "hero_of_the_pride",
        mana(1, 0, 0, 0, 0, 1),
        vec![],
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact {{1}}{{W}}");
    resolve_entire_stack_two_player(&mut e);
    let hero = battlefield_object_for_card(&e, 0, "hero_of_the_pride");
    assert_eq!(
        (e.effective_power(hero), e.effective_toughness(hero)),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_card(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(hero),
    );
    assert_eq!(
        e.state.stack.len(),
        2,
        "Giant Growth plus its heroic trigger"
    );
    assert!(
        e.state.stack.last().expect("top of stack").is_triggered,
        "the heroic trigger is put above the spell that caused it"
    );
    assert_eq!(
        e.state.stack[0].card_id, "giant_growth",
        "Giant Growth remains below the trigger"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(hero), e.effective_toughness(hero)),
        (Some(6), Some(5)),
        "heroic +1/+0 resolves before Giant Growth's +3/+3"
    );
    assert_eq!(
        (e.effective_power(own_bear), e.effective_toughness(own_bear)),
        (Some(3), Some(2)),
        "the controller's other creature gets +1/+0"
    );
    assert_eq!(
        (e.effective_power(opposing), e.effective_toughness(opposing)),
        (Some(2), Some(2)),
        "the opponent's creature is unaffected"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(hero), e.effective_toughness(hero)),
        (Some(2), Some(2)),
        "the printed 2/2 body returns at cleanup"
    );
    assert_eq!(
        (e.effective_power(own_bear), e.effective_toughness(own_bear)),
        (Some(2), Some(2)),
        "the +1/+0 ends at cleanup"
    );
}

#[test]
fn q169_canary_simplest_strongarm_monk_pumps_team_on_noncreature_cast() {
    let mut e = game(169_002_001);
    cast_card(&mut e, 0, "strongarm_monk", mana(1, 0, 0, 0, 0, 4), vec![]);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact {{4}}{{W}}");
    resolve_entire_stack_two_player(&mut e);
    let monk = battlefield_object_for_card(&e, 0, "strongarm_monk");
    assert_eq!(
        (e.effective_power(monk), e.effective_toughness(monk)),
        (Some(3), Some(3)),
        "printed 3/3 body"
    );
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_card(
        &mut e,
        0,
        "lightning_bolt",
        mana(0, 0, 0, 1, 0, 0),
        target_player(1),
    );
    assert_eq!(
        e.state.stack.len(),
        2,
        "Lightning Bolt plus its cast trigger"
    );
    assert!(
        e.state.stack.last().expect("top of stack").is_triggered,
        "the cast trigger is put above the spell that caused it"
    );
    assert_eq!(
        e.state.stack[0].card_id, "lightning_bolt",
        "Lightning Bolt remains below the trigger"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17, "Lightning Bolt resolves");
    assert_eq!(
        (e.effective_power(monk), e.effective_toughness(monk)),
        (Some(4), Some(4)),
        "Strongarm Monk pumps itself +1/+1"
    );
    assert_eq!(
        (e.effective_power(own_bear), e.effective_toughness(own_bear)),
        (Some(3), Some(3)),
        "another controlled creature gets +1/+1"
    );
    assert_eq!(
        (e.effective_power(opposing), e.effective_toughness(opposing)),
        (Some(2), Some(2)),
        "an opponent's creature is unaffected"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(monk), e.effective_toughness(monk)),
        (Some(3), Some(3)),
        "the pump ends at cleanup"
    );
    assert_eq!(
        (e.effective_power(own_bear), e.effective_toughness(own_bear)),
        (Some(2), Some(2)),
        "the printed body returns at cleanup"
    );
}

#[test]
fn q169_canary_simplest_raze_sacrifices_land_and_destroys_land() {
    let mut e = game(169_003_001);
    let own_land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let target_land = inject_permanent_on_battlefield(&mut e, 1, "island");
    inject_card_into_hand(&mut e, 0, "raze");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "raze");
    e.apply_scenario_command(
        0,
        &cast_spell_with_costs(slot, target_object(target_land), sacrifice(own_land)),
    )
    .expect("cast Raze");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact {{R}}");
    assert!(
        e.state.players[0].graveyard.contains(&own_land),
        "the additional cost is paid with the chosen land"
    );
    assert!(
        !e.state.players[0].battlefield.contains(&own_land),
        "the sacrificed land left the battlefield"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target_land].zone, Zone::Graveyard);
    assert!(
        e.state.players[1].graveyard.contains(&target_land),
        "the target land is destroyed into its owner's graveyard"
    );
    assert_eq!(
        e.state.players[0]
            .graveyard
            .iter()
            .filter(|&&oid| oid == own_land)
            .count(),
        1,
        "the sacrificed land stays in the graveyard"
    );
    assert_eq!(
        count_card_id_in_graveyard(&e, 0, "raze"),
        1,
        "Raze goes to its owner's graveyard after resolving"
    );
}

// ---------------------------------------------------------------------------
// Hardest canaries of each family.

#[test]
fn q169_canary_hardest_hero_of_the_nyxborn_creates_token_and_pumps_team() {
    let mut e = game(169_011_001);
    cast_card(
        &mut e,
        0,
        "hero_of_the_nyxborn",
        mana(1, 0, 0, 1, 0, 1),
        vec![],
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact {{1}}{{R}}{{W}}");
    resolve_entire_stack_two_player(&mut e);
    let hero = battlefield_object_for_card(&e, 0, "hero_of_the_nyxborn");
    assert_eq!(
        (e.effective_power(hero), e.effective_toughness(hero)),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );
    let tokens = battlefield_token_oids(&e, 0, "human_soldier_w_1_1");
    assert_eq!(tokens.len(), 1, "the entry trigger creates one Soldier");
    let token = tokens[0];
    assert_eq!(
        (e.effective_power(token), e.effective_toughness(token)),
        (Some(1), Some(1)),
        "printed 1/1 Human Soldier token"
    );
    assert!(
        battlefield_token_oids(&e, 1, "human_soldier_w_1_1").is_empty(),
        "no token enters under the opponent"
    );
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_card(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(hero),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(hero), e.effective_toughness(hero)),
        (Some(6), Some(5)),
        "heroic +1/+0 plus Giant Growth +3/+3"
    );
    assert_eq!(
        (e.effective_power(token), e.effective_toughness(token)),
        (Some(2), Some(1)),
        "the Soldier token gets the team +1/+0"
    );
    assert_eq!(
        (e.effective_power(own_bear), e.effective_toughness(own_bear)),
        (Some(3), Some(2)),
        "the other controlled creature gets +1/+0"
    );
    assert_eq!(
        (e.effective_power(opposing), e.effective_toughness(opposing)),
        (Some(2), Some(2)),
        "an opponent's creature is unaffected"
    );
    let late = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert_eq!(
        (e.effective_power(late), e.effective_toughness(late)),
        (Some(2), Some(2)),
        "a creature controlled later is unaffected by the resolved ability"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(hero), e.effective_toughness(hero)),
        (Some(2), Some(2)),
        "the printed body returns at cleanup"
    );
    assert_eq!(
        (e.effective_power(token), e.effective_toughness(token)),
        (Some(1), Some(1)),
        "the token returns to its printed 1/1 body at cleanup"
    );
}

#[test]
fn q169_canary_hardest_winter_team_player_convokes_and_pumps_team() {
    let mut e = game(169_021_001);
    let mut convoked = vec![];
    for _ in 0..4 {
        convoked.push(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"));
    }
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    convoke_cast(
        &mut e,
        "winter,_team_player",
        &convoked,
        mana(0, 0, 0, 1, 0, 0),
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "convoke paid {{4}} and the red pip was paid with mana"
    );
    for oid in &convoked {
        assert!(
            e.state.objects[oid].tapped,
            "each convoking creature is tapped to pay the generic cost"
        );
    }
    resolve_entire_stack_two_player(&mut e);
    let winter = battlefield_object_for_card(&e, 0, "winter,_team_player");
    assert_eq!(
        (e.effective_power(winter), e.effective_toughness(winter)),
        (Some(3), Some(3)),
        "printed 3/3 body"
    );
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_card(
        &mut e,
        0,
        "lightning_bolt",
        mana(0, 0, 0, 1, 0, 0),
        target_player(1),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17, "Lightning Bolt resolves");
    assert_eq!(
        (e.effective_power(winter), e.effective_toughness(winter)),
        (Some(4), Some(3)),
        "Winter gives creatures you control +1/+0 only"
    );
    assert_eq!(
        (
            e.effective_power(convoked[0]),
            e.effective_toughness(convoked[0])
        ),
        (Some(3), Some(2)),
        "tapped controlled creatures still receive the +1/+0"
    );
    assert_eq!(
        (e.effective_power(opposing), e.effective_toughness(opposing)),
        (Some(2), Some(2)),
        "an opponent's creature is unaffected"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(winter), e.effective_toughness(winter)),
        (Some(3), Some(3)),
        "the pump ends at cleanup"
    );
    assert_eq!(
        (
            e.effective_power(convoked[0]),
            e.effective_toughness(convoked[0])
        ),
        (Some(2), Some(2)),
        "the printed 2/2 body returns at cleanup"
    );
}

#[test]
fn q169_canary_hardest_shard_volley_sacrifices_land_and_damages_any_target() {
    let mut e = game(169_031_001);
    let own_land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "shard_volley");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "shard_volley");
    e.apply_scenario_command(
        0,
        &cast_spell_with_costs(slot, target_object(victim), sacrifice(own_land)),
    )
    .expect("cast Shard Volley at a creature");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact {{R}}");
    assert!(
        e.state.players[0].graveyard.contains(&own_land),
        "the land is sacrificed as an additional cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&victim].zone,
        Zone::Graveyard,
        "three damage destroys a 2/2 creature"
    );
    assert_eq!(
        count_card_id_in_graveyard(&e, 0, "shard_volley"),
        1,
        "Shard Volley is in its owner's graveyard after resolving"
    );

    let mut player_engine = game(169_031_002);
    let own_land = inject_permanent_on_battlefield(&mut player_engine, 0, "forest");
    inject_card_into_hand(&mut player_engine, 0, "shard_volley");
    give_mana(&mut player_engine, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&player_engine, 0, "shard_volley");
    player_engine
        .apply_scenario_command(
            0,
            &cast_spell_with_costs(slot, target_player(1), sacrifice(own_land)),
        )
        .expect("cast Shard Volley at a player");
    resolve_entire_stack_two_player(&mut player_engine);
    assert_eq!(
        player_engine.state.players[1].life, 17,
        "three damage to the targeted player"
    );
    assert!(player_engine.state.players[0].graveyard.contains(&own_land));

    let mut walker_engine = game(169_031_003);
    let own_land = inject_permanent_on_battlefield(&mut walker_engine, 0, "forest");
    let walker = inject_permanent_on_battlefield(&mut walker_engine, 1, "jace_beleren");
    walker_engine
        .state
        .objects
        .get_mut(&walker)
        .expect("planeswalker")
        .set_counter(CounterKind::Loyalty, 3);
    inject_card_into_hand(&mut walker_engine, 0, "shard_volley");
    give_mana(&mut walker_engine, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&walker_engine, 0, "shard_volley");
    walker_engine
        .apply_scenario_command(
            0,
            &cast_spell_with_costs(slot, target_object(walker), sacrifice(own_land)),
        )
        .expect("cast Shard Volley at a planeswalker");
    resolve_entire_stack_two_player(&mut walker_engine);
    assert_eq!(
        walker_engine.state.objects[&walker].zone,
        Zone::Graveyard,
        "three damage removes a three-loyalty planeswalker"
    );
}

// ---------------------------------------------------------------------------
// Remaining cards and distinguishing paths.

#[test]
fn q169_heroic_cards_keep_printed_bodies_keywords_and_team_pump() {
    struct Case {
        id: &'static str,
        mana: ManaGift,
        body: (u32, u32),
        flying: bool,
        token: bool,
    }
    let cases = [
        Case {
            id: "hero_of_the_nyxborn",
            mana: mana(1, 0, 0, 1, 0, 1),
            body: (2, 2),
            flying: false,
            token: true,
        },
        Case {
            id: "hero_of_the_winds",
            mana: mana(1, 0, 0, 0, 0, 3),
            body: (1, 4),
            flying: true,
            token: false,
        },
        Case {
            id: "hero_of_the_pride",
            mana: mana(1, 0, 0, 0, 0, 1),
            body: (2, 2),
            flying: false,
            token: false,
        },
        Case {
            id: "hero_of_the_games",
            mana: mana(0, 0, 0, 1, 0, 2),
            body: (3, 2),
            flying: false,
            token: false,
        },
    ];
    for (index, case) in cases.iter().enumerate() {
        let mut e = game(169_040_000 + index as u64);
        cast_card(&mut e, 0, case.id, gift(&case.mana), vec![]);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        resolve_entire_stack_two_player(&mut e);
        let hero = battlefield_object_for_card(&e, 0, case.id);
        assert_eq!(
            (e.effective_power(hero), e.effective_toughness(hero)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            e.effective_has_keyword(hero, Keyword::Flying),
            case.flying,
            "{}: printed flying",
            case.id
        );
        assert_eq!(
            battlefield_token_oids(&e, 0, "human_soldier_w_1_1").len(),
            usize::from(case.token),
            "{}: printed entry token",
            case.id
        );
        let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        cast_card(
            &mut e,
            0,
            "giant_growth",
            mana(0, 0, 0, 0, 1, 0),
            target_object(hero),
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(hero), e.effective_toughness(hero)),
            (Some(case.body.0 + 1 + 3), Some(case.body.1 + 3)),
            "{}: heroic +1/+0 then Giant Growth +3/+3",
            case.id
        );
        assert_eq!(
            (e.effective_power(own_bear), e.effective_toughness(own_bear)),
            (Some(3), Some(2)),
            "{}: other controlled creature receives +1/+0",
            case.id
        );
        assert_eq!(
            (e.effective_power(opposing), e.effective_toughness(opposing)),
            (Some(2), Some(2)),
            "{}: opponent's creature is unaffected",
            case.id
        );
        end_active_turn(&mut e, 0);
        assert_eq!(
            (e.effective_power(hero), e.effective_toughness(hero)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: pump ends at cleanup",
            case.id
        );
    }
}

#[test]
fn q169_heroic_trigger_ignores_opponent_nontarget_spells_and_copies() {
    // An opponent's targeting spell does not trigger the heroic ability.
    let mut e = game(169_041_001);
    cast_card(
        &mut e,
        0,
        "hero_of_the_pride",
        mana(1, 0, 0, 0, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    let hero = battlefield_object_for_card(&e, 0, "hero_of_the_pride");
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &pass())
        .expect("pass to opponent");
    cast_card(
        &mut e,
        1,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(hero),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(hero), e.effective_toughness(hero)),
        (Some(5), Some(5)),
        "only the opponent's Giant Growth resolves; no heroic pump"
    );
    assert_eq!(
        (e.effective_power(own_bear), e.effective_toughness(own_bear)),
        (Some(2), Some(2)),
        "the team is not pumped by an opponent's cast"
    );

    // A spell that does not target the creature does not trigger.
    let mut e = game(169_041_002);
    cast_card(
        &mut e,
        0,
        "hero_of_the_games",
        mana(0, 0, 0, 1, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    let hero = battlefield_object_for_card(&e, 0, "hero_of_the_games");
    cast_card(
        &mut e,
        0,
        "lightning_bolt",
        mana(0, 0, 0, 1, 0, 0),
        target_player(1),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(hero), e.effective_toughness(hero)),
        (Some(3), Some(2)),
        "a spell aimed elsewhere leaves the Hero unpumped"
    );

    // Copying a spell that targets the Hero does not trigger the ability again.
    let mut e = game(169_041_003);
    cast_card(
        &mut e,
        0,
        "hero_of_the_pride",
        mana(1, 0, 0, 0, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    let hero = battlefield_object_for_card(&e, 0, "hero_of_the_pride");
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_card(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(hero),
    );
    let growth = e
        .state
        .stack
        .iter()
        .find(|item| item.card_id == "giant_growth")
        .expect("Giant Growth on stack")
        .id;
    cast_card(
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
    e.apply_scenario_command(0, &submit_resolution_choice(vec![hero]))
        .expect("copy keeps targeting the Hero");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(hero), e.effective_toughness(hero)),
        (Some(9), Some(8)),
        "one heroic +1/+0 plus both Giant Growth resolutions; the copy adds no trigger"
    );
    assert_eq!(
        (e.effective_power(own_bear), e.effective_toughness(own_bear)),
        (Some(3), Some(2)),
        "the team is pumped exactly once by the original cast"
    );
}

#[test]
fn q169_heroic_trigger_resolves_even_if_targeting_spell_is_countered() {
    let mut e = game(169_042_001);
    cast_card(
        &mut e,
        0,
        "hero_of_the_winds",
        mana(1, 0, 0, 0, 0, 3),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    let hero = battlefield_object_for_card(&e, 0, "hero_of_the_winds");
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_card(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(hero),
    );
    e.apply_scenario_command(0, &pass())
        .expect("pass to opponent");
    let growth = e
        .state
        .stack
        .iter()
        .find(|item| item.card_id == "giant_growth")
        .expect("Giant Growth on stack")
        .id;
    cast_card(
        &mut e,
        1,
        "counterspell",
        mana(0, 2, 0, 0, 0, 0),
        stack_target(growth),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        count_card_id_in_graveyard(&e, 0, "giant_growth"),
        1,
        "Giant Growth was countered"
    );
    assert_eq!(
        (e.effective_power(hero), e.effective_toughness(hero)),
        (Some(2), Some(4)),
        "the heroic +1/+0 still resolved even though Giant Growth was countered"
    );
    assert_eq!(
        (e.effective_power(own_bear), e.effective_toughness(own_bear)),
        (Some(3), Some(2)),
        "the whole team receives the heroic pump"
    );
}

#[test]
fn q169_heroic_trigger_fires_once_for_multiple_target_references() {
    let mut e = game(169_043_001);
    cast_card(
        &mut e,
        0,
        "hero_of_the_pride",
        mana(1, 0, 0, 0, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    let hero = battlefield_object_for_card(&e, 0, "hero_of_the_pride");
    // Seeds of Strength has three separate target-creature instances; all three may name the Hero.
    let seeds = inject_card_into_hand(&mut e, 0, "seeds_of_strength");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 1, 0));
    let slot = hand_index_for_card(&e, 0, "seeds_of_strength");
    let targets = (0..3)
        .map(|group_index| TargetRef {
            object_id: hero,
            group_index,
            ..Default::default()
        })
        .collect();
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .expect("cast Seeds of Strength naming the Hero three times");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(hero), e.effective_toughness(hero)),
        (Some(6), Some(5)),
        "one heroic +1/+0 plus three +1/+1 instances"
    );
    assert_eq!(
        e.state.objects[&seeds].zone,
        Zone::Graveyard,
        "Seeds of Strength resolved"
    );
}

#[test]
fn q169_soulblade_djinn_ignores_artifact_creature_spell_but_pumps_for_artifact() {
    let mut e = game(169_052_001);
    cast_card(&mut e, 0, "soulblade_djinn", mana(0, 2, 0, 0, 0, 3), vec![]);
    resolve_entire_stack_two_player(&mut e);
    let djinn = battlefield_object_for_card(&e, 0, "soulblade_djinn");
    let myr = cast_card(&mut e, 0, "alloy_myr", mana(0, 0, 0, 0, 0, 3), vec![]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(djinn), e.effective_toughness(djinn)),
        (Some(4), Some(3)),
        "an artifact creature spell does not trigger the ability"
    );
    assert_eq!(
        (e.effective_power(myr), e.effective_toughness(myr)),
        (Some(2), Some(2))
    );
    cast_card(&mut e, 0, "bone_saw", mana(0, 0, 0, 0, 0, 0), vec![]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(djinn), e.effective_toughness(djinn)),
        (Some(5), Some(4)),
        "a noncreature artifact spell triggers the +1/+1 team pump"
    );
    assert_eq!(
        (e.effective_power(myr), e.effective_toughness(myr)),
        (Some(3), Some(3)),
        "the artifact creature already on the battlefield is pumped"
    );
}

#[test]
fn q169_noncreature_cast_cards_pump_only_for_noncreature_spells() {
    struct Case {
        id: &'static str,
        mana: ManaGift,
        body: (u32, u32),
        flying: bool,
        delta_power: u32,
        delta_toughness: u32,
    }
    let cases = [
        Case {
            id: "strongarm_monk",
            mana: mana(1, 0, 0, 0, 0, 4),
            body: (3, 3),
            flying: false,
            delta_power: 1,
            delta_toughness: 1,
        },
        Case {
            id: "soulblade_djinn",
            mana: mana(0, 2, 0, 0, 0, 3),
            body: (4, 3),
            flying: true,
            delta_power: 1,
            delta_toughness: 1,
        },
        Case {
            id: "winter,_team_player",
            mana: mana(0, 0, 0, 1, 0, 4),
            body: (3, 3),
            flying: false,
            delta_power: 1,
            delta_toughness: 0,
        },
    ];
    for (index, case) in cases.iter().enumerate() {
        let mut e = game(169_050_000 + index as u64);
        cast_card(&mut e, 0, case.id, gift(&case.mana), vec![]);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        resolve_entire_stack_two_player(&mut e);
        let creature = battlefield_object_for_card(&e, 0, case.id);
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            e.effective_has_keyword(creature, Keyword::Flying),
            case.flying,
            "{}: printed flying",
            case.id
        );
        let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        cast_card(
            &mut e,
            0,
            "lightning_bolt",
            mana(0, 0, 0, 1, 0, 0),
            target_player(1),
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.players[1].life, 17, "{}: Bolt resolves", case.id);
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (
                Some(case.body.0 + case.delta_power),
                Some(case.body.1 + case.delta_toughness)
            ),
            "{}: printed team pump",
            case.id
        );
        assert_eq!(
            (e.effective_power(own_bear), e.effective_toughness(own_bear)),
            (Some(2 + case.delta_power), Some(2 + case.delta_toughness)),
            "{}: pump applies to controlled creatures",
            case.id
        );
        assert_eq!(
            (e.effective_power(opposing), e.effective_toughness(opposing)),
            (Some(2), Some(2)),
            "{}: opponent's creature unaffected",
            case.id
        );
        // Creature spells and land plays do not trigger the ability. The first Lightning Bolt's
        // +pump is still active, so a second trigger would stack on top of it.
        let new_bear = cast_card(&mut e, 0, "grizzly_bears", mana(0, 0, 0, 0, 1, 1), vec![]);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (
                Some(case.body.0 + case.delta_power),
                Some(case.body.1 + case.delta_toughness)
            ),
            "{}: a creature spell does not trigger a second pump",
            case.id
        );
        assert_eq!(
            (e.effective_power(new_bear), e.effective_toughness(new_bear)),
            (Some(2), Some(2)),
            "{}: the new creature spell resolves without a pump",
            case.id
        );
        inject_card_into_hand(&mut e, 0, "forest");
        let land = hand_index_for_card(&e, 0, "forest");
        e.apply_scenario_command(0, &play_land(land))
            .expect("play a land");
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (
                Some(case.body.0 + case.delta_power),
                Some(case.body.1 + case.delta_toughness)
            ),
            "{}: playing a land does not trigger a second pump",
            case.id
        );
        end_active_turn(&mut e, 0);
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: pump ends at cleanup",
            case.id
        );
    }
}

#[test]
fn q169_noncreature_cast_trigger_resolves_even_if_spell_is_countered() {
    let mut e = game(169_051_001);
    cast_card(
        &mut e,
        0,
        "winter,_team_player",
        mana(0, 0, 0, 1, 0, 4),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    let winter = battlefield_object_for_card(&e, 0, "winter,_team_player");
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_card(
        &mut e,
        0,
        "lightning_bolt",
        mana(0, 0, 0, 1, 0, 0),
        target_player(1),
    );
    e.apply_scenario_command(0, &pass())
        .expect("pass to opponent");
    let bolt = e
        .state
        .stack
        .iter()
        .find(|item| item.card_id == "lightning_bolt")
        .expect("Lightning Bolt on stack")
        .id;
    cast_card(
        &mut e,
        1,
        "counterspell",
        mana(0, 2, 0, 0, 0, 0),
        stack_target(bolt),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life, 20,
        "Lightning Bolt was countered so no damage was dealt"
    );
    assert_eq!(
        (e.effective_power(winter), e.effective_toughness(winter)),
        (Some(4), Some(3)),
        "Winter's trigger still resolved and pumped the team"
    );
    assert_eq!(
        (e.effective_power(own_bear), e.effective_toughness(own_bear)),
        (Some(3), Some(2)),
        "the whole team received the +1/+0"
    );
}

#[test]
fn q169_sacrifice_land_spells_require_one_land_and_reject_other_payments() {
    struct Case {
        id: &'static str,
        mana: ManaGift,
    }
    let cases = [
        Case {
            id: "raze",
            mana: mana(0, 0, 0, 1, 0, 0),
        },
        Case {
            id: "magma_rift",
            mana: mana(0, 0, 0, 1, 0, 2),
        },
        Case {
            id: "shard_volley",
            mana: mana(0, 0, 0, 1, 0, 0),
        },
    ];
    for (index, case) in cases.iter().enumerate() {
        let mut e = game(169_060_000 + index as u64);
        let target = match case.id {
            "raze" => {
                let land = inject_permanent_on_battlefield(&mut e, 1, "island");
                target_object(land)
            }
            "magma_rift" => {
                let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
                target_object(creature)
            }
            _ => target_player(1),
        };
        let card = inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, gift(&case.mana));
        let slot = hand_index_for_card(&e, 0, case.id);
        let expected_pool = (
            case.mana.w,
            case.mana.u,
            case.mana.b,
            case.mana.r,
            case.mana.g,
            case.mana.c,
        );

        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, target.clone()))
                .is_err(),
            "{}: cannot be cast without sacrificing a land",
            case.id
        );
        assert_eq!(
            pool(&e),
            expected_pool,
            "{}: failed cast spends nothing",
            case.id
        );
        assert!(e.state.players[0].hand.contains(&card));

        let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        assert!(
            e.apply_scenario_command(
                0,
                &cast_spell_with_costs(slot, target.clone(), sacrifice(bear))
            )
            .is_err(),
            "{}: a nonland permanent cannot pay the land sacrifice",
            case.id
        );
        assert!(e.state.players[0].battlefield.contains(&bear));
        assert_eq!(pool(&e), expected_pool);
        assert!(e.state.players[0].hand.contains(&card));

        let first = inject_permanent_on_battlefield(&mut e, 0, "forest");
        let second = inject_permanent_on_battlefield(&mut e, 0, "forest");
        let two = vec![
            permanent_cost_selection(0, first),
            permanent_cost_selection(1, second),
        ];
        assert!(
            e.apply_scenario_command(0, &cast_spell_with_costs(slot, target.clone(), two))
                .is_err(),
            "{}: exactly one land must be sacrificed",
            case.id
        );
        assert!(
            e.state.players[0].battlefield.contains(&first)
                && e.state.players[0].battlefield.contains(&second),
            "{}: rejected casts sacrifice nothing",
            case.id
        );
        assert_eq!(pool(&e), expected_pool);

        e.apply_scenario_command(0, &cast_spell_with_costs(slot, target, sacrifice(first)))
            .unwrap_or_else(|error| panic!("{}: valid cast: {error:?}", case.id));
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        assert!(e.state.players[0].graveyard.contains(&first));
        assert!(!e.state.players[0].battlefield.contains(&first));
        assert!(e.state.players[0].battlefield.contains(&second));
        assert_eq!(e.state.stack.len(), 1, "{}: spell on stack", case.id);
    }
}

#[test]
fn q169_magma_rift_deals_five_to_target_creature_only() {
    let mut lethal = game(169_061_001);
    let own_land = inject_permanent_on_battlefield(&mut lethal, 0, "forest");
    let dies = inject_creature_with_stats(&mut lethal, 1, "grizzly_bears", 2, 5);
    inject_card_into_hand(&mut lethal, 0, "magma_rift");
    give_mana(&mut lethal, 0, mana(0, 0, 0, 1, 0, 2));
    let slot = hand_index_for_card(&lethal, 0, "magma_rift");
    lethal
        .apply_scenario_command(
            0,
            &cast_spell_with_costs(slot, target_object(dies), sacrifice(own_land)),
        )
        .expect("cast Magma Rift at the 2/5");
    assert_eq!(pool(&lethal), (0, 0, 0, 0, 0, 0), "exact {{2}}{{R}}");
    assert!(lethal.state.players[0].graveyard.contains(&own_land));
    resolve_entire_stack_two_player(&mut lethal);
    assert_eq!(
        lethal.state.objects[&dies].zone,
        Zone::Graveyard,
        "five damage destroys a 2/5 creature"
    );
    assert_eq!(lethal.state.players[1].life, 20, "no player was targeted");

    let mut survives = game(169_061_002);
    let own_land = inject_permanent_on_battlefield(&mut survives, 0, "forest");
    let durable = inject_creature_with_stats(&mut survives, 1, "grizzly_bears", 2, 6);
    inject_card_into_hand(&mut survives, 0, "magma_rift");
    give_mana(&mut survives, 0, mana(0, 0, 0, 1, 0, 2));
    let slot = hand_index_for_card(&survives, 0, "magma_rift");
    survives
        .apply_scenario_command(
            0,
            &cast_spell_with_costs(slot, target_object(durable), sacrifice(own_land)),
        )
        .expect("cast Magma Rift at the 2/6");
    resolve_entire_stack_two_player(&mut survives);
    assert!(
        survives.state.players[1].battlefield.contains(&durable),
        "five damage does not destroy a 2/6 creature"
    );
    assert_eq!(
        survives.state.objects[&durable].damage, 5,
        "five damage is marked on the surviving creature"
    );

    let mut illegal = game(169_061_003);
    let own_land = inject_permanent_on_battlefield(&mut illegal, 0, "forest");
    let rift = inject_card_into_hand(&mut illegal, 0, "magma_rift");
    give_mana(&mut illegal, 0, mana(0, 0, 0, 1, 0, 2));
    let slot = hand_index_for_card(&illegal, 0, "magma_rift");
    assert!(
        illegal
            .apply_scenario_command(
                0,
                &cast_spell_with_costs(slot, target_player(1), sacrifice(own_land),),
            )
            .is_err(),
        "Magma Rift cannot target a player"
    );
    assert_eq!(pool(&illegal), (0, 0, 0, 1, 0, 2));
    assert!(illegal.state.players[0].battlefield.contains(&own_land));
    assert!(illegal.state.players[0].hand.contains(&rift));
}

#[test]
fn q169_raze_and_magma_rift_reject_illegal_targets_without_paying_costs() {
    let mut raze_engine = game(169_062_001);
    let own_land = inject_permanent_on_battlefield(&mut raze_engine, 0, "forest");
    let creature = inject_creature_on_battlefield(&mut raze_engine, 1, "grizzly_bears");
    let raze = inject_card_into_hand(&mut raze_engine, 0, "raze");
    give_mana(&mut raze_engine, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&raze_engine, 0, "raze");
    assert!(
        raze_engine
            .apply_scenario_command(
                0,
                &cast_spell_with_costs(slot, target_object(creature), sacrifice(own_land),),
            )
            .is_err(),
        "Raze cannot target a creature"
    );
    assert_eq!(pool(&raze_engine), (0, 0, 0, 1, 0, 0));
    assert!(raze_engine.state.players[0].battlefield.contains(&own_land));
    assert!(raze_engine.state.players[1].battlefield.contains(&creature));
    assert!(raze_engine.state.players[0].hand.contains(&raze));

    let mut rift_engine = game(169_062_002);
    let own_land = inject_permanent_on_battlefield(&mut rift_engine, 0, "forest");
    let rift = inject_card_into_hand(&mut rift_engine, 0, "magma_rift");
    give_mana(&mut rift_engine, 0, mana(0, 0, 0, 1, 0, 2));
    let slot = hand_index_for_card(&rift_engine, 0, "magma_rift");
    assert!(
        rift_engine
            .apply_scenario_command(
                0,
                &cast_spell_with_costs(slot, target_player(1), sacrifice(own_land),),
            )
            .is_err(),
        "Magma Rift cannot target a player"
    );
    assert_eq!(pool(&rift_engine), (0, 0, 0, 1, 0, 2));
    assert!(rift_engine.state.players[0].battlefield.contains(&own_land));
    assert!(rift_engine.state.players[0].hand.contains(&rift));
}

#[test]
fn q169_sacrifice_land_spells_fizzle_stale_target_but_keep_paid_land() {
    struct Case {
        id: &'static str,
        mana: ManaGift,
        target_card: &'static str,
        target_is_land: bool,
        target_power_toughness: Option<(u32, u32)>,
    }
    let cases = [
        Case {
            id: "raze",
            mana: mana(0, 0, 0, 1, 0, 0),
            target_card: "island",
            target_is_land: true,
            target_power_toughness: None,
        },
        Case {
            id: "magma_rift",
            mana: mana(0, 0, 0, 1, 0, 2),
            target_card: "grizzly_bears",
            target_is_land: false,
            target_power_toughness: Some((2, 6)),
        },
        Case {
            id: "shard_volley",
            mana: mana(0, 0, 0, 1, 0, 0),
            target_card: "grizzly_bears",
            target_is_land: false,
            target_power_toughness: Some((2, 2)),
        },
    ];
    for (index, case) in cases.iter().enumerate() {
        let mut e = game(169_063_000 + index as u64);
        let own_land = inject_permanent_on_battlefield(&mut e, 0, "forest");
        let target_oid = if case.target_is_land {
            inject_permanent_on_battlefield(&mut e, 1, case.target_card)
        } else {
            let (p, t) = case.target_power_toughness.expect("stats");
            inject_creature_with_stats(&mut e, 1, case.target_card, p, t)
        };
        let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 6);
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, gift(&case.mana));
        let slot = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(
            0,
            &cast_spell_with_costs(slot, target_object(target_oid), sacrifice(own_land)),
        )
        .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        move_permanent_to_graveyard(&mut e, 1, target_oid);
        resolve_entire_stack_two_player(&mut e);
        assert!(
            e.state.players[0].graveyard.contains(&own_land),
            "{}: the paid sacrifice stays paid when the target is gone",
            case.id
        );
        assert!(
            e.state.objects[&target_oid].zone == Zone::Graveyard,
            "{}: the departed target remains gone",
            case.id
        );
        assert!(
            e.state.players[1].battlefield.contains(&bystander),
            "{}: an unrelated permanent is unaffected",
            case.id
        );
        assert_eq!(e.state.objects[&bystander].damage, 0, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert_eq!(
            count_card_id_in_graveyard(&e, 0, case.id),
            1,
            "{}: the fizzled spell is in its owner's graveyard",
            case.id
        );
    }
}
