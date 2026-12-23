//! Actual-card scenarios for the queue-v175 three-family batch.
//!
//! * `q175-01-alliance-payoffs`: Attended Socialite, Witty Roastmaster, Raphael, Tough Turtle,
//!   Elegant Entourage, Devilish Valet.
//! * `q175-02-expend-payoffs`: Junkblade Bruiser, Roughshod Duo, Brambleguard Veteran.
//! * `q175-03-sneak-creatures`: Raphael, the Nightwatcher; Oroku Saki, Shredder Rising;
//!   Leonardo, Cutting Edge; Elektra, Daughter of the Hand; Splinter, Hamato Yoshi.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
use super::helpers::{choose_trigger_targets, first_player_mana, mana_gift};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::{GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    cost_selection, BlockPair, CastMethod, CastSpell, CostObjectRef, CostObjectRefs, CostSelection,
    HandActionKind, RuledCommand, TargetRef, TargetRefKind,
};

fn three_player_engine(seed: u64, own: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("forest", &[]),
        deck_with("forest", &[]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1, 2],
        20,
        decks,
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn advance_to_main1_for(e: &mut GameEngine, player: i32) {
    let starting_turn = e.state.turn_instance;
    for _ in 0..400 {
        if e.state.turn_instance > starting_turn
            && e.state.turn_step == TurnStep::Main1
            && e.state.active_player_id() == player
        {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let priority_player = e.state.priority_player_id();
        e.apply_scenario_command(priority_player, &pass())
            .expect("pass toward requested main phase");
    }
    panic!("game did not reach player {player}'s next main phase");
}

fn resolve_with_priority_rounds(e: &mut GameEngine) {
    for _ in 0..16 {
        if e.state.stack.is_empty() && e.state.pending_triggers.is_empty() {
            break;
        }
        pass_priority_round(e);
    }
    assert!(e.state.stack.is_empty());
}

fn enter_combat(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass())
        .expect("active pass begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass begin combat");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
}

fn counter_count(e: &GameEngine, object_id: u32) -> u32 {
    e.state.objects[&object_id].counter_count(CounterKind::PlusOnePlusOne)
}

fn player_target(player_id: i32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: player_id as u32,
        kind: TargetRefKind::Player as i32,
        ..Default::default()
    }]
}

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("forest", own), deck_with("forest", opposing)]),
    )
}

fn permanent_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Permanent as i32,
        ..Default::default()
    }]
}

fn cast_from_hand(
    e: &mut GameEngine,
    player: i32,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player as usize, card_id);
    give_mana(e, player, payment);
    let slot = hand_index_for_card(e, player as usize, card_id);
    e.apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    card
}

fn sneak_cast(e: &GameEngine, slot: usize, attacker: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            source: Some(hand_cast_source(slot)),
            cast_method: CastMethod::Sneak as i32,
            cost_selections: vec![CostSelection {
                cost_index: 0,
                selection: Some(cost_selection::Selection::BattlefieldObjects(
                    CostObjectRefs {
                        objects: vec![CostObjectRef {
                            object_id: attacker,
                            zone_change_generation: e
                                .state
                                .zone_change_generation
                                .get(&attacker)
                                .copied()
                                .unwrap_or(0),
                        }],
                    },
                )),
            }],
            ..Default::default()
        })),
    }
}

fn setup_sneak(seed: u64, sneak_card: &str, extra_attacker: bool) -> (GameEngine, Vec<u32>, usize) {
    let mut e = engine_at_attack(
        seed,
        Some([
            deck_with("forest", &[sneak_card, "grizzly_bears", "grizzly_bears"]),
            deck_with("forest", &[]),
        ]),
    );
    ensure_card_in_hand(&mut e, 0, sneak_card);
    ensure_card_in_hand(&mut e, 0, "grizzly_bears");
    let hand_attacker = put_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let injected = e.state.players[0]
        .battlefield
        .iter()
        .copied()
        .find(|oid| *oid != hand_attacker && e.state.objects[oid].card_id == "grizzly_bears")
        .expect("injected attacker");
    let mut attackers = vec![hand_attacker];
    if extra_attacker {
        attackers.push(injected);
    }
    e.apply_scenario_command(0, &declare_attackers(attackers))
        .expect("declare attackers");
    e.apply_scenario_command(0, &pass()).expect("active pass");
    e.apply_scenario_command(1, &pass()).expect("defender pass");
    assert!(
        e.state.combat.as_ref().unwrap().blockers_declared,
        "Sneak is offered only after blockers are declared"
    );
    let slot = hand_index_for_card(&e, 0, sneak_card);
    (e, vec![hand_attacker, injected], slot)
}

#[test]
fn q175_canary_alliance_simplest_attended_socialite_pumps_and_expires() {
    let mut e = engine(175_010_001, &[], &[]);
    let socialite = cast_from_hand(
        &mut e,
        0,
        "attended_socialite",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{1}}{{G}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&socialite].zone, Zone::Battlefield);
    assert_eq!(
        (
            e.effective_power(socialite),
            e.effective_toughness(socialite)
        ),
        (Some(2), Some(1)),
        "printed 2/1 body"
    );
    assert!(e.state.stack.is_empty(), "the source excludes itself");

    cast_from_hand(
        &mut e,
        0,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (
            e.effective_power(socialite),
            e.effective_toughness(socialite)
        ),
        (Some(3), Some(2)),
        "another controlled creature pumps +1/+1 until end of turn"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (
            e.effective_power(socialite),
            e.effective_toughness(socialite)
        ),
        (Some(2), Some(1)),
        "the pump expires at cleanup"
    );
}

#[test]
fn q175_canary_alliance_hardest_elegant_entourage_targets_other_creature_and_grants_trample() {
    let mut e = engine(175_010_002, &[], &[]);
    let entourage = cast_from_hand(
        &mut e,
        0,
        "elegant_entourage",
        mana_gift(0, 0, 0, 0, 1, 3),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (
            e.effective_power(entourage),
            e.effective_toughness(entourage)
        ),
        (Some(4), Some(4)),
        "printed 4/4 body"
    );

    let bears = cast_from_hand(
        &mut e,
        0,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    pass_both_players(&mut e);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(entourage)))
            .is_err(),
        "the source cannot target itself"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(bears)))
        .expect("target the other controlled creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(bears), e.effective_toughness(bears)),
        (Some(3), Some(3)),
        "+1/+1 until end of turn"
    );
    assert!(e.effective_has_keyword(bears, Keyword::Trample));
    assert_eq!(
        (
            e.effective_power(entourage),
            e.effective_toughness(entourage)
        ),
        (Some(4), Some(4)),
        "the source is not affected"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(bears), e.effective_toughness(bears)),
        (Some(2), Some(2)),
        "pump expires at cleanup"
    );
    assert!(!e.effective_has_keyword(bears, Keyword::Trample));
}

#[test]
fn q175_canary_expend_simplest_junkblade_bruiser_costs_and_expends() {
    let mut e = engine(175_020_001, &[], &[]);
    let bruiser = cast_from_hand(
        &mut e,
        0,
        "junkblade_bruiser",
        mana_gift(0, 0, 0, 2, 0, 3),
        vec![],
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{3}}{{R/G}}{{R/G}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(bruiser), e.effective_toughness(bruiser)),
        (Some(4), Some(5)),
        "printed 4/5 body"
    );
    assert!(e.effective_has_keyword(bruiser, Keyword::Trample));
    assert_eq!(
        e.effective_power(bruiser),
        Some(4),
        "spending five mana to cast it already crossed expend 4 before it entered"
    );
    end_active_turn(&mut e, 0);

    let mut t = engine(175_020_002, &["junkblade_bruiser"], &[]);
    let bruiser = relocate_to_battlefield(&mut t, 0, "junkblade_bruiser", false);
    cast_from_hand(
        &mut t,
        0,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut t);
    assert_eq!(
        t.effective_toughness(bruiser),
        Some(5),
        "only two mana spent, below the threshold"
    );
    cast_from_hand(
        &mut t,
        0,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut t);
    assert_eq!(
        (t.effective_power(bruiser), t.effective_toughness(bruiser)),
        (Some(6), Some(6)),
        "expending four grants +2/+1 until end of turn"
    );
    end_active_turn(&mut t, 0);
    assert_eq!(
        (t.effective_power(bruiser), t.effective_toughness(bruiser)),
        (Some(4), Some(5)),
        "pump expires at cleanup"
    );
}

#[test]
fn q175_canary_expend_hardest_brambleguard_veteran_pumps_raccoons_and_grants_vigilance() {
    let mut e = engine(175_020_003, &[], &[]);
    let raccoon = inject_creature_on_battlefield(&mut e, 0, "raccoon_rallier");
    let non_raccoon = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing_raccoon = inject_creature_on_battlefield(&mut e, 1, "raccoon_rallier");
    let veteran = cast_from_hand(
        &mut e,
        0,
        "brambleguard_veteran",
        mana_gift(0, 0, 0, 0, 2, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{1}}{{G}}{{G}}"
    );
    assert_eq!(
        (e.effective_power(veteran), e.effective_toughness(veteran)),
        (Some(3), Some(4)),
        "printed 3/4 body"
    );
    cast_from_hand(
        &mut e,
        0,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(veteran), e.effective_toughness(veteran)),
        (Some(4), Some(5)),
        "Raccoon you control including the source gets +1/+1"
    );
    assert!(e.effective_has_keyword(veteran, Keyword::Vigilance));
    assert_eq!(
        (e.effective_power(raccoon), e.effective_toughness(raccoon)),
        (Some(3), Some(3)),
        "another Raccoon you control gets +1/+1"
    );
    assert!(e.effective_has_keyword(raccoon, Keyword::Vigilance));
    assert_eq!(
        (
            e.effective_power(opposing_raccoon),
            e.effective_toughness(opposing_raccoon)
        ),
        (Some(2), Some(2)),
        "opponent's Raccoon is unaffected"
    );
    assert!(
        !e.effective_has_keyword(opposing_raccoon, Keyword::Vigilance),
        "opponent's Raccoon does not gain vigilance"
    );
    assert_eq!(
        (
            e.effective_power(non_raccoon),
            e.effective_toughness(non_raccoon)
        ),
        (Some(2), Some(2)),
        "non-Raccoon creature is unaffected"
    );
    assert!(!e.effective_has_keyword(non_raccoon, Keyword::Vigilance));
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(veteran), e.effective_toughness(veteran)),
        (Some(3), Some(4)),
        "pump expires at cleanup"
    );
    assert!(!e.effective_has_keyword(veteran, Keyword::Vigilance));
    assert_eq!(
        (e.effective_power(raccoon), e.effective_toughness(raccoon)),
        (Some(2), Some(2)),
        "other Raccoon pump expires at cleanup"
    );
    assert!(!e.effective_has_keyword(raccoon, Keyword::Vigilance));
}

#[test]
fn q175_canary_sneak_simplest_raphael_the_nightwatcher_sneaks_and_grants_double_strike() {
    let (mut e, attackers, slot) = setup_sneak(175_030_001, "raphael,_the_nightwatcher", true);
    let returned = attackers[0];
    let other_attacker = attackers[1];
    let defender = e.state.combat.as_ref().unwrap().attack_assignments[&returned].defender;
    let raphael = e.state.players[0].hand[slot];
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 2, 0, 1));
    let command = sneak_cast(&e, slot, returned);
    e.apply_scenario_command(0, &command)
        .expect("cast Raphael for its Sneak cost");
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{1}}{{R}}{{R}}"
    );
    assert_eq!(e.state.objects[&returned].zone, Zone::Hand);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&raphael].zone, Zone::Battlefield);
    assert!(e.state.objects[&raphael].tapped, "Sneak enters tapped");
    let combat = e.state.combat.as_ref().unwrap();
    assert!(combat.attacking.contains(&raphael));
    assert_eq!(combat.attack_assignments[&raphael].defender, defender);
    assert!(e.effective_has_keyword(raphael, Keyword::DoubleStrike));
    assert!(e.effective_has_keyword(other_attacker, Keyword::DoubleStrike));
    let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(!e.effective_has_keyword(bystander, Keyword::DoubleStrike));
}

#[test]
fn q175_canary_sneak_hardest_elektra_sneaks_and_destroys_small_creature() {
    let (mut e, attackers, slot) = setup_sneak(175_030_002, "elektra,_daughter_of_the_hand", false);
    let returned = attackers[0];
    let small = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let large = inject_creature_with_stats(&mut e, 1, "colossal_dreadmaw", 6, 6);
    let defender = e.state.combat.as_ref().unwrap().attack_assignments[&returned].defender;
    let offered = e.initial_response_batch();
    let action = offered.legal_by_player[&0]
        .hand_actions
        .iter()
        .find(|action| {
            action.hand_index == slot as u32
                && action.kind == HandActionKind::HandActionCastSpell as i32
                && action.cast_method == CastMethod::Sneak as i32
        })
        .expect("Elektra Sneak action offered after blockers");
    assert_eq!(action.cost, "{1}{B}{B}");
    let elektra = e.state.players[0].hand[slot];
    give_mana(&mut e, 0, mana_gift(0, 0, 2, 0, 0, 1));
    let command = sneak_cast(&e, slot, returned);
    e.apply_scenario_command(0, &command)
        .expect("cast Elektra for its Sneak cost");
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{1}}{{B}}{{B}}"
    );
    assert_eq!(e.state.objects[&returned].zone, Zone::Hand);
    pass_both_players(&mut e);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(large)))
            .is_err(),
        "power 6 is not a legal target"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(small)))
        .expect("target the power-2 creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&small].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&large].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&elektra].zone, Zone::Battlefield);
    assert!(e.state.objects[&elektra].tapped);
    let combat = e.state.combat.as_ref().unwrap();
    assert!(combat.attacking.contains(&elektra));
    assert_eq!(combat.attack_assignments[&elektra].defender, defender);
}

// ============================================================================
// Family 01: alliance payoffs
// ============================================================================

struct AllianceCase {
    id: &'static str,
    gift: ManaGift,
    body: (u32, u32),
    keywords: &'static [Keyword],
}

fn alliance_cases() -> [AllianceCase; 5] {
    [
        AllianceCase {
            id: "attended_socialite",
            gift: mana_gift(0, 0, 0, 0, 1, 1),
            body: (2, 1),
            keywords: &[],
        },
        AllianceCase {
            id: "witty_roastmaster",
            gift: mana_gift(0, 0, 0, 1, 0, 2),
            body: (3, 2),
            keywords: &[],
        },
        AllianceCase {
            id: "raphael,_tough_turtle",
            gift: mana_gift(0, 0, 0, 1, 0, 1),
            body: (1, 3),
            keywords: &[],
        },
        AllianceCase {
            id: "elegant_entourage",
            gift: mana_gift(0, 0, 0, 0, 1, 3),
            body: (4, 4),
            keywords: &[],
        },
        AllianceCase {
            id: "devilish_valet",
            gift: mana_gift(0, 0, 0, 1, 0, 2),
            body: (1, 3),
            keywords: &[Keyword::Trample, Keyword::Haste],
        },
    ]
}

#[test]
fn q175_alliance_cards_cast_at_exact_costs_and_ignore_self_and_opponent_entries() {
    for (index, case) in alliance_cases().into_iter().enumerate() {
        let mut e = engine(175_011_000 + index as u64, &[], &[]);
        let card = cast_from_hand(&mut e, 0, case.id, case.gift, vec![]);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: exact printed cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(card, *keyword),
                "{}: {keyword:?}",
                case.id
            );
        }
        assert!(
            e.state.stack.is_empty() && e.state.pending_triggers.is_empty(),
            "{}: the source entering is excluded from its own Alliance trigger",
            case.id
        );

        advance_to_main1_for(&mut e, 1);
        cast_from_hand(
            &mut e,
            1,
            "grizzly_bears",
            mana_gift(0, 0, 0, 0, 1, 1),
            vec![],
        );
        resolve_entire_stack_two_player(&mut e);
        assert!(
            e.state.stack.is_empty() && e.state.pending_triggers.is_empty(),
            "{}: an opponent's creature entering does not trigger Alliance",
            case.id
        );
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: unchanged by the opponent's creature",
            case.id
        );
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
    }
}

#[test]
fn q175_witty_roastmaster_damages_each_opponent_and_ignores_its_controller() {
    let mut e = three_player_engine(175_011_100, &["witty_roastmaster"]);
    move_ready_to_battlefield(&mut e, 0, "witty_roastmaster");
    cast_from_hand(
        &mut e,
        0,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_with_priority_rounds(&mut e);
    assert_eq!(e.state.players[1].life, 19, "opponent one takes 1");
    assert_eq!(e.state.players[2].life, 19, "opponent two takes 1");
    assert_eq!(e.state.players[0].life, 20, "controller takes no damage");

    let life_before = e.state.players.iter().map(|p| p.life).collect::<Vec<_>>();
    advance_to_main1_for(&mut e, 1);
    cast_from_hand(
        &mut e,
        1,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_with_priority_rounds(&mut e);
    assert_eq!(
        e.state.players.iter().map(|p| p.life).collect::<Vec<_>>(),
        life_before,
        "an opponent's creature entering does not trigger the Alliance ability"
    );
}

#[test]
fn q175_raphael_tough_turtle_targets_only_an_opponent() {
    let mut e = engine(175_011_200, &[], &[]);
    cast_from_hand(
        &mut e,
        0,
        "raphael,_tough_turtle",
        mana_gift(0, 0, 0, 1, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    cast_from_hand(
        &mut e,
        0,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    pass_both_players(&mut e);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(player_target(0)))
            .is_err(),
        "the controller is not a legal target opponent"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(player_target(1)))
        .expect("target the opponent");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life, 19,
        "target opponent takes 1 damage"
    );
    assert_eq!(e.state.players[0].life, 20, "controller takes no damage");
    assert_eq!(
        e.state
            .objects
            .values()
            .filter(|o| o.zone == Zone::Battlefield)
            .count(),
        2,
        "target selection is a player, not a permanent"
    );
}

#[test]
fn q175_devilish_valet_doubles_power_on_each_trigger_and_expires() {
    let mut e = engine(175_011_300, &[], &[]);
    let valet = cast_from_hand(
        &mut e,
        0,
        "devilish_valet",
        mana_gift(0, 0, 0, 1, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(valet), e.effective_toughness(valet)),
        (Some(1), Some(3)),
        "printed 1/3 body"
    );
    assert!(e.effective_has_keyword(valet, Keyword::Trample));
    assert!(e.effective_has_keyword(valet, Keyword::Haste));

    cast_from_hand(
        &mut e,
        0,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(valet), e.effective_toughness(valet)),
        (Some(2), Some(3)),
        "first trigger doubles the current power 1 to 2"
    );

    cast_from_hand(
        &mut e,
        0,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(valet), e.effective_toughness(valet)),
        (Some(4), Some(3)),
        "second trigger doubles the current power 2 to 4 as it resolves"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(valet), e.effective_toughness(valet)),
        (Some(1), Some(3)),
        "the doubling effects expire at cleanup"
    );
}

#[test]
fn q175_elegant_entourage_can_target_an_opposing_creature() {
    let mut e = engine(175_011_400, &[], &[]);
    let entourage = cast_from_hand(
        &mut e,
        0,
        "elegant_entourage",
        mana_gift(0, 0, 0, 0, 1, 3),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    let opposing_bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_from_hand(
        &mut e,
        0,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(opposing_bear)))
        .expect("target an opposing creature other than the source");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (
            e.effective_power(opposing_bear),
            e.effective_toughness(opposing_bear)
        ),
        (Some(3), Some(3)),
        "the opposing creature gets +1/+1"
    );
    assert!(e.effective_has_keyword(opposing_bear, Keyword::Trample));
    assert_eq!(
        (
            e.effective_power(entourage),
            e.effective_toughness(entourage)
        ),
        (Some(4), Some(4)),
        "the source does not pump itself"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (
            e.effective_power(opposing_bear),
            e.effective_toughness(opposing_bear)
        ),
        (Some(2), Some(2))
    );
    assert!(!e.effective_has_keyword(opposing_bear, Keyword::Trample));
}

#[test]
fn q175_elegant_entourage_stale_target_does_nothing() {
    let mut e = engine(175_011_410, &[], &[]);
    cast_from_hand(
        &mut e,
        0,
        "elegant_entourage",
        mana_gift(0, 0, 0, 0, 1, 3),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_from_hand(
        &mut e,
        0,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(target)))
        .expect("target the other creature");
    move_permanent_to_graveyard(&mut e, 0, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&target].damage, 0);
}

// ============================================================================
// Family 02: expend payoffs
// ============================================================================

#[test]
fn q175_junkblade_bruiser_pays_hybrid_with_either_color_and_rejects_colorless() {
    for (index, gift) in [
        mana_gift(0, 0, 0, 1, 1, 3),
        mana_gift(0, 0, 0, 0, 2, 3),
        mana_gift(0, 0, 0, 2, 0, 3),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(175_021_000 + index as u64, &[], &[]);
        cast_from_hand(&mut e, 0, "junkblade_bruiser", gift, vec![]);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "hybrid paid with either color"
        );
    }

    let mut e = engine(175_021_010, &[], &[]);
    let card = inject_card_into_hand(&mut e, 0, "junkblade_bruiser");
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 5));
    let slot = hand_index_for_card(&e, 0, "junkblade_bruiser");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "colorless mana cannot pay the hybrid symbols"
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 5),
        "failed cast preserves the pool"
    );
    assert!(
        e.state.players[0].hand.contains(&card),
        "failed cast leaves the card in hand"
    );
}

#[test]
fn q175_junkblade_bruiser_expends_only_once_and_honors_the_printed_rulings() {
    let mut e = engine(175_021_100, &["junkblade_bruiser"], &[]);
    let bruiser = relocate_to_battlefield(&mut e, 0, "junkblade_bruiser", false);
    for _ in 0..3 {
        cast_from_hand(
            &mut e,
            0,
            "grizzly_bears",
            mana_gift(0, 0, 0, 0, 1, 1),
            vec![],
        );
        resolve_entire_stack_two_player(&mut e);
    }
    assert_eq!(
        (e.effective_power(bruiser), e.effective_toughness(bruiser)),
        (Some(6), Some(6)),
        "one expenditure crossing gives exactly +2/+1 even after more mana is spent"
    );
}

#[test]
fn q175_roughshod_duo_expends_for_a_controlled_creature_and_grants_trample() {
    let mut e = engine(175_021_200, &[], &[]);
    let duo = cast_from_hand(
        &mut e,
        0,
        "roughshod_duo",
        mana_gift(0, 0, 0, 1, 0, 2),
        vec![],
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{2}}{{R}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(duo), e.effective_toughness(duo)),
        (Some(3), Some(2)),
        "printed 3/2 body"
    );
    assert!(e.effective_has_keyword(duo, Keyword::Trample));
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_from_hand(
        &mut e,
        0,
        "lightning_bolt",
        mana_gift(0, 0, 0, 1, 0, 0),
        player_target(1),
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "expending the fourth mana triggers once"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(opposing)))
            .is_err(),
        "the target must be a creature you control"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(own)))
        .expect("target a controlled creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(3), Some(3)),
        "+1/+1 until end of turn"
    );
    assert!(e.effective_has_keyword(own, Keyword::Trample));
    assert_eq!(
        (e.effective_power(duo), e.effective_toughness(duo)),
        (Some(3), Some(2)),
        "the unselected source is unchanged"
    );
    assert_eq!(e.state.players[1].life, 17, "Lightning Bolt resolves");
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(2))
    );
    assert!(!e.effective_has_keyword(own, Keyword::Trample));
}

#[test]
fn q175_roughshod_duo_stale_target_does_nothing() {
    let mut e = engine(175_021_210, &[], &[]);
    cast_from_hand(
        &mut e,
        0,
        "roughshod_duo",
        mana_gift(0, 0, 0, 1, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_from_hand(
        &mut e,
        0,
        "lightning_bolt",
        mana_gift(0, 0, 0, 1, 0, 0),
        player_target(1),
    );
    e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(target)))
        .expect("target the controlled creature");
    move_permanent_to_graveyard(&mut e, 0, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].life, 17);
}

#[test]
fn q175_brambleguard_veteran_affects_only_raccoons_present_when_it_resolves() {
    let mut e = engine(175_021_300, &["raccoon_rallier"], &[]);
    let veteran = cast_from_hand(
        &mut e,
        0,
        "brambleguard_veteran",
        mana_gift(0, 0, 0, 0, 2, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    cast_from_hand(
        &mut e,
        0,
        "raccoon_rallier",
        mana_gift(0, 0, 0, 1, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(veteran), e.effective_toughness(veteran)),
        (Some(4), Some(5)),
        "the source is pumped by the trigger it created at four mana spent"
    );
    let late_raccoon = battlefield_object_for_card(&e, 0, "raccoon_rallier");
    assert_eq!(
        (
            e.effective_power(late_raccoon),
            e.effective_toughness(late_raccoon)
        ),
        (Some(2), Some(2)),
        "a Raccoon that enters after the trigger resolves is not affected"
    );
    assert!(
        !e.effective_has_keyword(late_raccoon, Keyword::Vigilance),
        "a later-entering Raccoon does not gain vigilance"
    );
}

// ============================================================================
// Family 03: sneak creatures
// ============================================================================

struct SneakCase {
    id: &'static str,
    normal_cost: ManaGift,
    body: (u32, u32),
    keywords: &'static [Keyword],
}

fn sneak_cases() -> [SneakCase; 5] {
    [
        SneakCase {
            id: "raphael,_the_nightwatcher",
            normal_cost: mana_gift(0, 0, 0, 2, 0, 2),
            body: (2, 3),
            keywords: &[],
        },
        SneakCase {
            id: "oroku_saki,_shredder_rising",
            normal_cost: mana_gift(0, 0, 1, 0, 0, 2),
            body: (3, 1),
            keywords: &[],
        },
        SneakCase {
            id: "leonardo,_cutting_edge",
            normal_cost: mana_gift(1, 0, 0, 0, 0, 1),
            body: (1, 1),
            keywords: &[Keyword::Lifelink],
        },
        SneakCase {
            id: "elektra,_daughter_of_the_hand",
            normal_cost: mana_gift(0, 0, 2, 0, 0, 2),
            body: (3, 3),
            keywords: &[],
        },
        SneakCase {
            id: "splinter,_hamato_yoshi",
            normal_cost: mana_gift(0, 0, 1, 0, 0, 1),
            body: (1, 3),
            keywords: &[Keyword::Menace],
        },
    ]
}

#[test]
fn q175_sneak_cards_cast_normally_at_printed_costs_and_enter_ready() {
    for (index, case) in sneak_cases().into_iter().enumerate() {
        if case.id == "elektra,_daughter_of_the_hand" {
            continue;
        }
        let mut e = engine(175_032_000 + index as u64, &[], &[]);
        let card = cast_from_hand(&mut e, 0, case.id, case.normal_cost, vec![]);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: exact printed cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
        assert!(
            !e.state.objects[&card].tapped,
            "{}: normal cast enters untapped",
            case.id
        );
        assert!(
            e.state
                .combat
                .as_ref()
                .is_none_or(|c| !c.attacking.contains(&card)),
            "{}: normal cast is not attacking",
            case.id
        );
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(card, *keyword),
                "{}: {keyword:?}",
                case.id
            );
        }
    }
}

#[test]
fn q175_sneak_cards_pay_sneak_costs_return_attacker_and_enter_tapped_attacking() {
    let cases = [
        (
            "raphael,_the_nightwatcher",
            "{1}{R}{R}",
            mana_gift(0, 0, 0, 2, 0, 1),
        ),
        (
            "oroku_saki,_shredder_rising",
            "{1}{B}",
            mana_gift(0, 0, 1, 0, 0, 1),
        ),
        ("leonardo,_cutting_edge", "{W}", mana_gift(1, 0, 0, 0, 0, 0)),
        ("splinter,_hamato_yoshi", "{B}", mana_gift(0, 0, 1, 0, 0, 0)),
    ];
    for (index, (id, sneak_cost, gift)) in cases.into_iter().enumerate() {
        let (mut e, attackers, slot) = setup_sneak(175_032_100 + index as u64, id, false);
        let returned = attackers[0];
        let defender = e.state.combat.as_ref().unwrap().attack_assignments[&returned].defender;
        let offered = e.initial_response_batch();
        let action = offered.legal_by_player[&0]
            .hand_actions
            .iter()
            .find(|action| {
                action.hand_index == slot as u32
                    && action.kind == HandActionKind::HandActionCastSpell as i32
                    && action.cast_method == CastMethod::Sneak as i32
            })
            .expect("Sneak action offered after blockers");
        assert_eq!(action.cost, sneak_cost, "{id}: printed sneak cost");
        let card = e.state.players[0].hand[slot];
        give_mana(&mut e, 0, gift);
        let command = sneak_cast(&e, slot, returned);
        e.apply_scenario_command(0, &command)
            .unwrap_or_else(|error| panic!("{id}: sneak cast failed: {error:?}"));
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact sneak cost"
        );
        assert_eq!(
            e.state.objects[&returned].zone,
            Zone::Hand,
            "{id}: attacker returned"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield, "{id}");
        assert!(e.state.objects[&card].tapped, "{id}: enters tapped");
        let combat = e.state.combat.as_ref().unwrap();
        assert!(combat.attacking.contains(&card), "{id}: enters attacking");
        assert_eq!(
            combat.attack_assignments[&card].defender, defender,
            "{id}: attacks the returned attacker's defender"
        );
    }
}

#[test]
fn q175_oroku_saki_combat_damage_draws_and_loses_life_only_on_player_damage() {
    let mut e = engine(175_033_001, &["oroku_saki,_shredder_rising"], &[]);
    let saki = move_ready_to_battlefield(&mut e, 0, "oroku_saki,_shredder_rising");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    enter_combat(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![saki]))
        .expect("declare Oroku Saki");
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(e.state.players[1].life, 17, "3 combat damage");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 19, "controller loses 1 life");
    assert_eq!(
        e.state.players[1].life, 17,
        "only the controller loses life"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "draws one card"
    );
    assert_eq!(e.state.players[0].library.len(), library_before - 1);

    let mut blocked = engine(
        175_033_002,
        &["oroku_saki,_shredder_rising"],
        &["grizzly_bears"],
    );
    let saki = move_ready_to_battlefield(&mut blocked, 0, "oroku_saki,_shredder_rising");
    let blocker = move_ready_to_battlefield(&mut blocked, 1, "grizzly_bears");
    let hand_before = blocked.state.players[0].hand.len();
    let opponent_hand_before = blocked.state.players[1].hand.len();
    enter_combat(&mut blocked);
    blocked
        .apply_scenario_command(0, &declare_attackers(vec![saki]))
        .expect("declare Oroku Saki");
    pass_both_players(&mut blocked);
    blocked
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: saki,
                blocker_id: blocker,
            }]),
        )
        .expect("declare blocker");
    pass_both_players(&mut blocked);
    assert!(
        blocked.state.stack.is_empty(),
        "a blocked creature dealing no player damage does not trigger"
    );
    assert_eq!(blocked.state.players[0].life, 20);
    assert_eq!(blocked.state.players[1].life, 20);
    assert_eq!(blocked.state.players[0].hand.len(), hand_before);
    assert_eq!(blocked.state.players[1].hand.len(), opponent_hand_before);
}

#[test]
fn q175_leonardo_cutting_edge_lifelink_and_one_counter_per_life_gain_event() {
    let mut e = engine(175_033_010, &["leonardo,_cutting_edge"], &[]);
    let leonardo = move_ready_to_battlefield(&mut e, 0, "leonardo,_cutting_edge");
    assert!(e.effective_has_keyword(leonardo, Keyword::Lifelink));
    enter_combat(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![leonardo]))
        .expect("declare Leonardo");
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(e.state.players[1].life, 19, "1 combat damage");
    assert_eq!(e.state.players[0].life, 21, "lifelink gains 1 life");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(counter_count(&e, leonardo), 1);
    assert_eq!(
        (e.effective_power(leonardo), e.effective_toughness(leonardo)),
        (Some(2), Some(2)),
        "one +1/+1 counter"
    );

    let mut gain = engine(175_033_011, &["leonardo,_cutting_edge"], &[]);
    let leonardo = move_ready_to_battlefield(&mut gain, 0, "leonardo,_cutting_edge");
    for _ in 0..2 {
        cast_from_hand(
            &mut gain,
            0,
            "revitalize",
            mana_gift(1, 0, 0, 0, 0, 1),
            vec![],
        );
        resolve_entire_stack_two_player(&mut gain);
    }
    assert_eq!(gain.state.players[0].life, 26, "two 3-life events");
    assert_eq!(
        counter_count(&gain, leonardo),
        2,
        "one counter per life-gain event, not per life gained"
    );
    advance_to_main1_for(&mut gain, 1);
    cast_from_hand(
        &mut gain,
        1,
        "revitalize",
        mana_gift(1, 0, 0, 0, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut gain);
    assert_eq!(gain.state.players[1].life, 23);
    assert_eq!(
        counter_count(&gain, leonardo),
        2,
        "an opponent's life gain does not trigger Leonardo"
    );
}

#[test]
fn q175_elektra_restricts_targets_and_stale_target_stays_dead() {
    let mut e = engine(175_033_020, &[], &[]);
    let elektra = cast_from_hand(
        &mut e,
        0,
        "elektra,_daughter_of_the_hand",
        mana_gift(0, 0, 2, 0, 0, 2),
        vec![],
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{B}}{{B}}"
    );
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let big = inject_creature_with_stats(&mut e, 1, "colossal_dreadmaw", 4, 4);
    let exactly_three = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    pass_both_players(&mut e);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(own)))
            .is_err(),
        "own creature is not controlled by an opponent"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(big)))
            .is_err(),
        "power 4 exceeds the restriction"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(exactly_three)))
        .expect("power exactly 3 is legal");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&exactly_three].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&own].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&big].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&elektra].zone, Zone::Battlefield);
    assert!(
        !e.state.objects[&elektra].tapped,
        "normal cast enters untapped"
    );
    assert!(
        e.state
            .combat
            .as_ref()
            .is_none_or(|c| !c.attacking.contains(&elektra)),
        "normal cast enters not attacking"
    );
    assert_eq!(
        (e.effective_power(elektra), e.effective_toughness(elektra)),
        (Some(3), Some(3)),
        "printed 3/3 body on the normal cast"
    );

    let mut stale = engine(175_033_021, &[], &[]);
    cast_from_hand(
        &mut stale,
        0,
        "elektra,_daughter_of_the_hand",
        mana_gift(0, 0, 2, 0, 0, 2),
        vec![],
    );
    let target = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    pass_both_players(&mut stale);
    stale
        .apply_scenario_command(0, &choose_trigger_targets(permanent_target(target)))
        .expect("target the small opposing creature");
    move_permanent_to_graveyard(&mut stale, 1, target);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&target].zone, Zone::Graveyard);
    assert_eq!(stale.state.players[0].life, 20);
    assert_eq!(stale.state.players[1].life, 20);
}

#[test]
fn q175_splinter_pumps_only_other_controlled_ninjas() {
    let mut e = engine(
        175_033_030,
        &[
            "splinter,_hamato_yoshi",
            "oroku_saki,_shredder_rising",
            "grizzly_bears",
        ],
        &["oroku_saki,_shredder_rising"],
    );
    let splinter = move_ready_to_battlefield(&mut e, 0, "splinter,_hamato_yoshi");
    let own_ninja = move_ready_to_battlefield(&mut e, 0, "oroku_saki,_shredder_rising");
    let non_ninja = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");
    let opposing_ninja = move_ready_to_battlefield(&mut e, 1, "oroku_saki,_shredder_rising");
    assert!(e.effective_has_keyword(splinter, Keyword::Menace));
    assert_eq!(
        (e.effective_power(splinter), e.effective_toughness(splinter)),
        (Some(1), Some(3)),
        "Splinter excludes itself from the other-Ninjas anthem"
    );
    assert_eq!(
        (
            e.effective_power(own_ninja),
            e.effective_toughness(own_ninja)
        ),
        (Some(4), Some(2)),
        "another controlled Ninja gets +1/+1 on its printed 3/1 body"
    );
    assert_eq!(
        (
            e.effective_power(non_ninja),
            e.effective_toughness(non_ninja)
        ),
        (Some(2), Some(2)),
        "a non-Ninja is unaffected"
    );
    assert_eq!(
        (
            e.effective_power(opposing_ninja),
            e.effective_toughness(opposing_ninja)
        ),
        (Some(3), Some(1)),
        "an opponent's Ninja is unaffected"
    );
}
