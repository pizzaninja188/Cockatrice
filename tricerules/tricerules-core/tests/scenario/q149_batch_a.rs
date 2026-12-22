//! Actual-card scenarios for the queue-v149 eternalize cohort.
//!
//! Proven Combatant, Adorned Pouncer and Steadfast Sentinel each print one graveyard activated
//! ability whose cost exiles the card and whose resolution creates a modified-copy token.
//! Expectations are printed Oracle values. CR 702.129a-c (eternalize), 601.2h (cost payment),
//! 707.2 (copy values), 602.5d (activate only as a sorcery), 608.2b (stale target) and 514.2
//! (cleanup) govern. The pinned 2017-07-14 rulings require immediate exile, an exact 4/4 black
//! Zombie token with no mana cost, and no carry-over of counters, pump or tap state.
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::CounterKind;
use tricerules_core::{TurnStep, Zone};

use super::helpers::*;

struct Case {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    eternalize: &'static str,
    keyword: Option<tricerules_cards::Keyword>,
    token: &'static str,
    token_types: &'static [&'static str],
}

const CASES: [Case; 3] = [
    Case {
        id: "proven_combatant",
        name: "Proven Combatant",
        mana: "{U}",
        eternalize: "{4}{U}{U}",
        keyword: None,
        token: "proven_combatant_b_4_4_zombie_eternalized",
        token_types: &["Creature", "Human", "Warrior", "Zombie"],
    },
    Case {
        id: "adorned_pouncer",
        name: "Adorned Pouncer",
        mana: "{1}{W}",
        eternalize: "{3}{W}{W}",
        keyword: Some(tricerules_cards::Keyword::DoubleStrike),
        token: "adorned_pouncer_b_4_4_zombie_eternalized",
        token_types: &["Creature", "Cat", "Zombie"],
    },
    Case {
        id: "steadfast_sentinel",
        name: "Steadfast Sentinel",
        mana: "{3}{W}",
        eternalize: "{4}{W}{W}",
        keyword: Some(tricerules_cards::Keyword::Vigilance),
        token: "steadfast_sentinel_b_4_4_zombie_eternalized",
        token_types: &["Creature", "Human", "Cleric", "Zombie"],
    },
];

fn engine(seed: u64) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck_with("island", &[]), deck_with("plains", &[])]),
        true,
    )
    .unwrap();
    advance_to_main1_from_game_start(&mut e);
    e
}

fn gift_for(cost: &str) -> ManaGift {
    let mut m = ManaGift::default();
    for symbol in cost.split('}') {
        let Some(inner) = symbol.split('{').nth(1) else {
            continue;
        };
        for color in inner.chars() {
            match color {
                'W' => m.w += 1,
                'U' => m.u += 1,
                'B' => m.b += 1,
                'R' => m.r += 1,
                'G' => m.g += 1,
                _ => {}
            }
        }
        if let Ok(count) = inner.parse::<u32>() {
            m.c += count;
        }
    }
    m
}

fn cast(e: &mut GameEngine, id: &str, mana: &str, targets: Vec<TargetRef>) -> u32 {
    let object = inject_card_into_hand(e, 0, id);
    give_mana(e, 0, gift_for(mana));
    let slot = hand_index_for_card(e, 0, id);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {id}: {error:?}"));
    resolve_entire_stack_two_player(e);
    object
}

fn eternalize_command(e: &GameEngine, source: u32) -> RuledCommand {
    let mut command = activate_ability_for(e, source, 0, vec![]);
    let Some(tricerules_proto::ruled::v1::ruled_command::Cmd::ActivateAbility(ability)) =
        command.cmd.as_mut()
    else {
        unreachable!()
    };
    ability.source_zone = tricerules_proto::ruled::v1::AbilitySourceZone::Graveyard as i32;
    command
}

fn reject(e: &mut GameEngine, actor: i32, cmd: &RuledCommand) {
    let before = format!("{:?}", e.state);
    e.apply_scenario_command(actor, cmd)
        .expect_err("illegal eternalize activation rejects");
    assert_eq!(format!("{:?}", e.state), before);
}

fn dead(e: &mut GameEngine, case: &Case) -> (u32, RuledCommand) {
    let source = cast(e, case.id, case.mana, vec![]);
    let stale = eternalize_command(e, source);
    e.state
        .objects
        .get_mut(&source)
        .unwrap()
        .set_counter(CounterKind::PlusOnePlusOne, 2);
    e.state.objects.get_mut(&source).unwrap().tapped = true;
    cast(e, "giant_growth", "{G}", target_object(source));
    cast(e, "murder", "{1}{B}{B}", target_object(source));
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert_eq!(e.state.priority_player_id(), 0);
    (source, stale)
}

fn pay(e: &mut GameEngine, cost: &str) {
    let gift = gift_for(cost);
    give_mana(e, 0, gift);
}

fn eternalize(e: &mut GameEngine, case: &Case, source: u32) -> u32 {
    pay(e, case.eternalize);
    e.apply_scenario_command(0, &eternalize_command(e, source))
        .unwrap_or_else(|error| panic!("{}: eternalize: {error:?}", case.id));
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Exile,
        "{}: the card is exiled as a cost",
        case.id
    );
    assert!(
        e.state.stack.len() == 1,
        "{}: ability on the stack",
        case.id
    );
    assert!(
        battlefield_token_oids(e, 0, case.token).is_empty(),
        "{}: no token before resolution",
        case.id
    );
    resolve_entire_stack_two_player(e);
    let tokens = battlefield_token_oids(e, 0, case.token);
    assert_eq!(tokens.len(), 1, "{}: exactly one token", case.id);
    tokens[0]
}

fn assert_token(e: &GameEngine, case: &Case, id: u32) {
    let c = e.characteristics(id).expect("token characteristics");
    assert_eq!(c.names, [case.name], "{}: token name", case.id);
    assert_eq!(
        c.colors,
        [tricerules_cards::Color::Black],
        "{}: token is black",
        case.id
    );
    let mut types = c.types.clone();
    types.sort();
    let mut expected_types = case.token_types.to_vec();
    expected_types.sort();
    assert_eq!(types, expected_types, "{}: token types", case.id);
    assert_eq!(c.mana_value, 0, "{}: token MV 0", case.id);
    assert_eq!(c.power, Some(4), "{}: token power", case.id);
    assert_eq!(c.toughness, Some(4), "{}: token toughness", case.id);
    if let Some(keyword) = case.keyword {
        assert!(
            c.has_keyword(keyword),
            "{}: token keeps {keyword:?}",
            case.id
        );
    }
    assert!(
        e.state.objects[&id].counters.is_empty(),
        "{}: old counters are not copied",
        case.id
    );
    assert!(
        !e.state.objects[&id].tapped,
        "{}: tap is not copied",
        case.id
    );
    assert!(
        e.state.objects[&id].summoning_sick,
        "{}: the new token has summoning sickness",
        case.id
    );
}

#[test]
fn q149_eternalize_canary_simplest_proven_combatant_exiles_and_makes_exact_token() {
    let mut e = engine(149_010_001);
    let case = &CASES[0];
    let (source, stale) = dead(&mut e, case);
    pay(&mut e, case.eternalize);
    reject(&mut e, 0, &stale);
    e.state.players[0].mana_pool = Default::default();
    let token = eternalize(&mut e, case, source);
    assert_token(&e, case, token);
    assert_eq!(case.keyword, None);
}

#[test]
fn q149_eternalize_canary_hardest_adorned_pouncer_keeps_double_strike() {
    let mut e = engine(149_010_002);
    let case = &CASES[1];
    let (source, stale) = dead(&mut e, case);
    pay(&mut e, case.eternalize);
    reject(&mut e, 0, &stale);
    e.state.players[0].mana_pool = Default::default();
    let token = eternalize(&mut e, case, source);
    assert_token(&e, case, token);
}

#[test]
fn q149_eternalize_cards_create_exact_tokens_for_each_printed_body() {
    for (index, case) in CASES.iter().enumerate() {
        let mut e = engine(149_011_000 + index as u64);
        let (source, _) = dead(&mut e, case);
        let token = eternalize(&mut e, case, source);
        assert_token(&e, case, token);
    }
}

#[test]
fn q149_eternalize_requires_own_main_priority_and_an_empty_stack() {
    let mut e = engine(149_012_001);
    let case = &CASES[0];
    let (source, _) = dead(&mut e, case);
    // Occupy the stack with a legal spell; the source is still in the graveyard.
    inject_card_into_hand(&mut e, 0, "sol_ring");
    e.state.players[0].mana_pool.ordinary_mut().colorless = 1;
    let slot = hand_index_for_card(&e, 0, "sol_ring");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Sol Ring");
    pay(&mut e, case.eternalize);
    let cmd = eternalize_command(&e, source);
    reject(&mut e, 0, &cmd);
    resolve_entire_stack_two_player(&mut e);
    pass_both_players(&mut e);
    assert_eq!(e.state.turn_step, TurnStep::BeginCombat);
    pay(&mut e, case.eternalize);
    reject(&mut e, 0, &cmd);
    for _ in 0..8 {
        if e.state.active_player_id() != 0 {
            break;
        }
        e.apply_scenario_command(0, &primitive_yield()).unwrap();
    }
    advance_to_main1_from_game_start(&mut e);
    assert_ne!(e.state.active_player_id(), 0);
    pay(&mut e, case.eternalize);
    reject(&mut e, 0, &cmd);
    // Return to the owner's own main phase and activate legally.
    end_active_turn(&mut e, 1);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    pay(&mut e, case.eternalize);
    let legal = eternalize_command(&e, source);
    e.apply_scenario_command(0, &legal)
        .expect("own main phase is legal");
    assert_eq!(e.state.stack.len(), 1, "the ability waits on the stack");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(battlefield_token_oids(&e, 0, case.token).len(), 1);
}

#[test]
fn q149_eternalize_rejects_wrong_actor_and_insufficient_payment_without_mutation() {
    let mut e = engine(149_012_002);
    let case = &CASES[0];
    let (source, _) = dead(&mut e, case);
    let cmd = eternalize_command(&e, source);
    reject(&mut e, 1, &cmd);
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    e.state.players[0].mana_pool = Default::default();
    e.state.players[0].mana_pool.ordinary_mut().blue = 1;
    e.state.players[0].mana_pool.ordinary_mut().colorless = 4;
    let cmd = eternalize_command(&e, source);
    reject(&mut e, 0, &cmd);
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
    e.state.players[0].mana_pool = Default::default();
    let token = eternalize(&mut e, case, source);
    assert_token(&e, case, token);
}
