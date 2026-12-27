//! Issue #558: banding (CR 702.22), and combat damage divided once per damage step by the player
//! the rules name (CR 510.1, 510.4, 702.19b). Knights of Thorn is a 2/2 with banding.
use super::helpers::*;
use tricerules_cards::primitives::{ContinuousEffectKind, CounterKind, EffectDuration, Keyword};
use tricerules_core::{AffectedScope, ContinuousEffect, EngineError, TurnStep, Zone};
use tricerules_proto::ruled::v1 as rv1;

const KNIGHTS: &str = "knights_of_thorn";

fn engine(seed: u64) -> GameEngine {
    let mut e = engine_at_main1(
        seed,
        Some([deck_with("plains", &[]), deck_with("forest", &[])]),
    );
    e.state.command_index += 1;
    e
}

fn put(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_permanent_on_battlefield(e, player, card)
}

/// Attack with every creature listed; creatures in the same inner list form one band.
fn band_attack(solo: &[u32], bands: &[&[u32]]) -> RuledCommand {
    let edge = |attacker_object_id, band| AttackAssignment {
        attacker_object_id,
        band,
        ..Default::default()
    };
    let assignments = solo
        .iter()
        .map(|&id| edge(id, 0))
        .chain(
            (1..)
                .zip(bands)
                .flat_map(|(band, ids)| ids.iter().map(move |&id| edge(id, band))),
        )
        .collect();
    RuledCommand {
        cmd: Some(Cmd::DeclareAttackers(DeclareAttackers { assignments })),
    }
}

fn to_attack(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield()).unwrap();
    pass_both_players(e);
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
}

fn attack(e: &mut GameEngine, solo: &[u32], bands: &[&[u32]]) -> RuledEventBatch {
    to_attack(e);
    let batch = e
        .apply_scenario_command(0, &band_attack(solo, bands))
        .expect("legal attack");
    pass_both_players(e);
    batch
}

fn block(e: &mut GameEngine, pairs: &[(u32, u32)]) -> Result<RuledEventBatch, EngineError> {
    let pairs = pairs
        .iter()
        .map(|&(blocker_id, attacker_id)| BlockPair {
            attacker_id,
            blocker_id,
        })
        .collect();
    e.apply_scenario_command(1, &declare_blockers(pairs))
}

/// Who is offered which sources, as (player, [source]).
fn offered(e: &mut GameEngine) -> Vec<(i32, Vec<u32>)> {
    let legal = e.initial_response_batch().legal_by_player;
    let mut out: Vec<_> = legal
        .iter()
        .filter(|(_, actions)| !actions.combat_damage_offers.is_empty())
        .map(|(&player, actions)| {
            let sources = actions.combat_damage_offers.iter();
            (player, sources.map(|offer| offer.source_id).collect())
        })
        .collect();
    out.sort();
    out
}

fn assign(
    e: &mut GameEngine,
    player: i32,
    source: u32,
    pairs: &[(u32, u32)],
    defender: u32,
) -> Result<RuledEventBatch, EngineError> {
    e.apply_scenario_command(
        player,
        &assign_combat_damage_cmd_with_player(source, pairs.to_vec(), defender),
    )
}

fn lose_keyword(e: &mut GameEngine, object: u32, keyword: Keyword) {
    affect(
        e,
        object,
        None,
        ContinuousEffectKind::Layer6RemoveKeyword(keyword),
    );
}

fn affect(e: &mut GameEngine, object: u32, source: Option<u32>, kind: ContinuousEffectKind) {
    let effect = ContinuousEffect {
        trigger_grant_origin: None,
        source_id: source,
        affected: AffectedScope::Single(object),
        kind,
        condition: None,
        duration: match source {
            Some(_) => EffectDuration::WhileSourceOnBattlefield,
            None => EffectDuration::UntilEndOfTurn,
        },
        timestamp: e.state.command_index,
    };
    e.state.continuous_effects.push(effect);
}

fn on_battlefield(e: &GameEngine, object: u32) -> bool {
    e.state.objects[&object].zone == Zone::Battlefield
}

#[test]
fn a_band_holds_at_most_one_creature_without_banding() {
    let mut e = engine(55801);
    let knights = put(&mut e, 0, KNIGHTS);
    let second = put(&mut e, 0, KNIGHTS);
    let bears = put(&mut e, 0, "grizzly_bears");
    let ox = put(&mut e, 0, "grizzly_bears");
    to_attack(&mut e);
    let mut banding = e.initial_response_batch().legal_by_player[&0]
        .banding_attacker_ids
        .clone();
    banding.sort();
    assert_eq!(banding, [knights, second]);
    assert!(e.initial_response_batch().legal_by_player[&1]
        .banding_attacker_ids
        .is_empty());

    for (why, bands) in [
        ("two without banding", vec![vec![knights, bears, ox]]),
        ("nobody with banding", vec![vec![bears, ox]]),
        ("one creature is no band", vec![vec![knights]]),
    ] {
        let bands: Vec<&[u32]> = bands.iter().map(Vec::as_slice).collect();
        assert!(
            e.apply_scenario_command(0, &band_attack(&[], &bands))
                .is_err(),
            "{why}"
        );
        assert!(!e.state.objects[&knights].tapped, "{why}: nothing changed");
    }

    let batch = e
        .apply_scenario_command(0, &band_attack(&[ox], &[&[knights, second, bears]]))
        .expect("any number with banding and one without");
    let declared = attackers_declared_in(&batch);
    let band_of = |id| {
        declared[0]
            .assignments
            .iter()
            .find(|edge| edge.attacker_object_id == id)
            .unwrap()
            .band
    };
    assert_ne!(band_of(knights), 0);
    assert_eq!(band_of(knights), band_of(second));
    assert_eq!(band_of(knights), band_of(bears));
    assert_eq!(band_of(ox), 0);
}

#[test]
fn a_band_attacks_one_defender() {
    let mut e = engine(55802);
    let knights = put(&mut e, 0, KNIGHTS);
    let bears = put(&mut e, 0, "grizzly_bears");
    let walker = put(&mut e, 1, "garruk,_cursed_huntsman");
    let garruk = e.state.objects.get_mut(&walker).unwrap();
    garruk.set_counter(CounterKind::Loyalty, 5);
    to_attack(&mut e);
    let legal = e.initial_response_batch().legal_by_player[&0]
        .legal_attack_assignments
        .clone();
    let edge = |attacker, target: Option<u32>, band| {
        let mut edge = *legal
            .iter()
            .find(|edge| {
                edge.attacker_object_id == attacker
                    && match (target, edge.defender.as_ref().unwrap()) {
                        (Some(id), defender) => {
                            defender.kind() == rv1::TargetRefKind::Permanent
                                && defender.object_id == id
                        }
                        (None, defender) => defender.kind() == rv1::TargetRefKind::Player,
                    }
            })
            .expect("published edge");
        assert_eq!(edge.band, 0, "published edges are in no band");
        edge.band = band;
        edge
    };
    let declare = |assignments| RuledCommand {
        cmd: Some(Cmd::DeclareAttackers(DeclareAttackers { assignments })),
    };
    assert!(e
        .apply_scenario_command(
            0,
            &declare(vec![edge(knights, None, 4), edge(bears, Some(walker), 4)])
        )
        .is_err());
    e.apply_scenario_command(
        0,
        &declare(vec![
            edge(knights, Some(walker), 4),
            edge(bears, Some(walker), 4),
        ]),
    )
    .expect("the whole band attacks the planeswalker");
}

#[test]
fn blocking_one_member_blocks_the_band_and_the_attacker_divides_the_blockers_damage() {
    let mut e = engine(55803);
    let knights = put(&mut e, 0, KNIGHTS);
    let flier = put(&mut e, 0, "abbey_gargoyles");
    // The 3/3 has no flying: it can block only through the Knights.
    let mammoth = put(&mut e, 1, "war_mammoth");
    attack(&mut e, &[], &[&[knights, flier]]);
    assert!(
        block(&mut e, &[(mammoth, flier)]).is_err(),
        "a band shares no abilities (CR 702.22g)"
    );
    let batch = block(&mut e, &[(mammoth, knights)]).expect("block the Knights");
    let mut pairs: Vec<_> = blockers_declared_in(&batch)[0]
        .block_pairs
        .iter()
        .map(|pair| (pair.blocker_id, pair.attacker_id))
        .collect();
    pairs.sort();
    let mut expected = vec![(mammoth, knights), (mammoth, flier)];
    expected.sort();
    assert_eq!(pairs, expected, "CR 702.22h");

    pass_both_players(&mut e);
    // CR 702.22k: the active player divides the blocker's 3 damage, not its controller.
    assert_eq!(offered(&mut e), [(0, vec![mammoth])]);
    assert!(assign(&mut e, 1, mammoth, &[(knights, 3), (flier, 0)], 0).is_err());
    assert!(assign(&mut e, 0, mammoth, &[(knights, 1), (flier, 1)], 0).is_err());
    assert!(assign(&mut e, 0, mammoth, &[(flier, 3)], 0).is_err());
    assert!(assign(&mut e, 0, mammoth, &[(knights, 0), (flier, 2)], 1).is_err());
    assign(&mut e, 0, mammoth, &[(knights, 0), (flier, 3)], 0).expect("all to the 3/4");
    assert!(on_battlefield(&e, knights));
    assert!(on_battlefield(&e, flier));
    assert!(!on_battlefield(&e, mammoth), "2 + 3 damage");
    assert_eq!(e.state.players[1].life, 20, "both attackers were blocked");
}

#[test]
fn block_restrictions_and_becomes_blocked_triggers_use_each_member() {
    let mut e = engine(55804);
    let knights = put(&mut e, 0, KNIGHTS);
    let menace = put(&mut e, 0, "goblin_trailblazer");
    let bears = put(&mut e, 1, "grizzly_bears");
    attack(&mut e, &[], &[&[knights, menace]]);
    assert!(block(&mut e, &[(bears, menace)]).is_err(), "menace needs 2");
    block(&mut e, &[(bears, knights)]).expect("the Knights have no menace");
    assert!(e.state.combat.as_ref().unwrap().is_blocked(menace));

    let mut e = engine(55805);
    let knights = put(&mut e, 0, KNIGHTS);
    // "Whenever this creature becomes blocked, it gets +1/+1 until end of turn."
    let warrior = put(&mut e, 0, "deeproot_warrior");
    let bears = put(&mut e, 1, "grizzly_bears");
    attack(&mut e, &[], &[&[knights, warrior]]);
    block(&mut e, &[(bears, knights)]).unwrap();
    assert_eq!(e.state.stack.len(), 1, "it became blocked too");
}

#[test]
fn blocking_a_band_is_blocking_once_and_blocking_each_member() {
    let mut e = engine(55815);
    let knights = put(&mut e, 0, KNIGHTS);
    let flier = put(&mut e, 0, "abbey_gargoyles");
    // "Whenever this creature blocks, it gets +0/+2": once (CR 509.3a, and its own ruling).
    let sustainer = put(&mut e, 1, "sustainer_of_the_realm");
    // "Whenever this creature blocks a creature with flying, it gets +3/+0" (CR 509.3b).
    let archers = put(&mut e, 1, "ezuris_archers");
    attack(&mut e, &[], &[&[knights, flier]]);
    block(&mut e, &[(sustainer, knights), (archers, knights)]).unwrap();
    answer_trigger_order_in_engine_order(&mut e);
    let sources: Vec<_> = e
        .state
        .stack
        .iter()
        .map(|item| item.source_permanent_id)
        .collect();
    for blocker in [sustainer, archers] {
        let count = sources.iter().filter(|id| **id == Some(blocker)).count();
        assert_eq!(count, 1);
    }
}

#[test]
fn a_blocker_with_banding_lets_the_defending_player_divide_the_attackers_damage() {
    let mut e = engine(55806);
    let dreadmaw = put(&mut e, 0, "colossal_dreadmaw");
    let knights = put(&mut e, 1, KNIGHTS);
    let wall = put(&mut e, 1, "abbey_gargoyles");
    attack(&mut e, &[dreadmaw], &[]);
    block(&mut e, &[(knights, dreadmaw), (wall, dreadmaw)]).unwrap();
    pass_both_players(&mut e);
    assert_eq!(offered(&mut e), [(1, vec![dreadmaw])], "CR 702.22j");
    assert_eq!(e.state.priority_player_id(), 1);
    let offer = e.initial_response_batch().legal_by_player[&1].combat_damage_offers[0].clone();
    assert!(!offer.may_assign_to_defender, "only among its blockers");
    assert_eq!(offer.total_damage, 6);
    // Nobody may act while damage is being divided.
    for player in [0, 1] {
        assert!(e.apply_scenario_command(player, &pass()).is_err());
    }
    assert!(assign(&mut e, 0, dreadmaw, &[(knights, 6), (wall, 0)], 0).is_err());
    assert!(assign(&mut e, 1, dreadmaw, &[(knights, 1), (wall, 1)], 4).is_err());
    assign(&mut e, 1, dreadmaw, &[(knights, 6), (wall, 0)], 0).expect("all to the Knights");
    assert!(!on_battlefield(&e, knights));
    assert!(on_battlefield(&e, wall));
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(e.state.priority_player_id(), 0, "CR 510.3");
}

#[test]
fn a_lone_blocker_with_banding_takes_all_the_damage_of_a_trampler() {
    let mut e = engine(55807);
    let dreadmaw = put(&mut e, 0, "colossal_dreadmaw");
    let knights = put(&mut e, 1, KNIGHTS);
    attack(&mut e, &[dreadmaw], &[]);
    block(&mut e, &[(knights, dreadmaw)]).unwrap();
    pass_both_players(&mut e);
    assert_eq!(e.state.turn_step, TurnStep::CombatDamage, "no choice");
    assert_eq!(e.state.players[1].life, 20);
    assert!(!on_battlefield(&e, knights));
}

#[test]
fn the_band_outlasts_banding_but_the_damage_choice_does_not() {
    let mut e = engine(55808);
    let knights = put(&mut e, 0, KNIGHTS);
    let bears = put(&mut e, 0, "grizzly_bears");
    let mammoth = put(&mut e, 1, "war_mammoth");
    attack(&mut e, &[], &[&[knights, bears]]);
    lose_keyword(&mut e, knights, Keyword::Banding);
    block(&mut e, &[(mammoth, bears)]).unwrap();
    assert!(
        e.state.combat.as_ref().unwrap().is_blocked(knights),
        "CR 702.22e"
    );
    pass_both_players(&mut e);
    // CR 510.1d: with no banding left, the blocker's controller divides.
    assert_eq!(offered(&mut e), [(1, vec![mammoth])]);
    assign(&mut e, 1, mammoth, &[(knights, 2), (bears, 1)], 0).unwrap();
    assert!(!on_battlefield(&e, knights));
    assert!(on_battlefield(&e, bears));
}

#[test]
fn a_member_that_leaves_combat_leaves_the_band() {
    let mut e = engine(55809);
    let knights = put(&mut e, 0, KNIGHTS);
    let bears = put(&mut e, 0, "grizzly_bears");
    let blocker = put(&mut e, 1, "grizzly_bears");
    attack(&mut e, &[], &[&[knights, bears]]);
    move_permanent_to_graveyard(&mut e, 0, knights);
    // The Knights are gone, so blocking the Bears is an ordinary single block.
    e.initial_response_batch();
    block(&mut e, &[(blocker, bears)]).unwrap();
    pass_both_players(&mut e);
    assert!(!on_battlefield(&e, bears));
    assert!(!on_battlefield(&e, blocker));
}

#[test]
fn a_taxed_declaration_keeps_its_band() {
    let mut e = engine(55810);
    let knights = put(&mut e, 0, KNIGHTS);
    let bears = put(&mut e, 0, "grizzly_bears");
    let blocker = put(&mut e, 1, "grizzly_bears");
    put(&mut e, 1, "propaganda");
    to_attack(&mut e);
    e.apply_scenario_command(0, &band_attack(&[], &[&[knights, bears]]))
        .expect("declaration waits for {4}");
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 4,
            ..Default::default()
        },
    );
    let pending = e.state.pending_attack_declaration.clone().expect("tax");
    let revision = e.state.command_index;
    let batch = e
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CommitAttackDeclaration(rv1::CommitAttackDeclaration {
                    transaction_id: pending.transaction_id,
                    expected_revision: pending.revision,
                    payment: Some(rv1::PaymentSelection {
                        expected_state_revision: revision,
                        mana: Some(rv1::PaymentMana {
                            c: 4,
                            ..Default::default()
                        }),
                        ..Default::default()
                    }),
                    ..Default::default()
                })),
            },
        )
        .expect("pay the tax");
    assert_ne!(attackers_declared_in(&batch)[0].assignments[0].band, 0);
    pass_both_players(&mut e);
    block(&mut e, &[(blocker, bears)]).unwrap();
    assert!(e.state.combat.as_ref().unwrap().is_blocked(knights));
}

#[test]
fn a_trampling_band_member_counts_the_damage_its_partner_assigns() {
    let mut e = engine(55811);
    let knights = put(&mut e, 0, KNIGHTS);
    let mammoth = put(&mut e, 0, "war_mammoth");
    let wall = put(&mut e, 1, "abbey_gargoyles");
    attack(&mut e, &[], &[&[knights, mammoth]]);
    block(&mut e, &[(wall, mammoth)]).unwrap();
    pass_both_players(&mut e);
    // CR 702.19b: the Knights' 2 damage leaves 2 of the 3/4's toughness for the trampler.
    let offers = e.initial_response_batch().legal_by_player[&0]
        .combat_damage_offers
        .clone();
    assert_eq!(offers[0].source_id, mammoth);
    assert_eq!(offers[0].recipients[0].lethal_damage, 2);
    assert!(assign(&mut e, 0, mammoth, &[(wall, 1)], 2).is_err());
    assign(&mut e, 0, mammoth, &[(wall, 2)], 1).expect("1 tramples over");
    assert_eq!(offered(&mut e), [(0, vec![wall])], "then the blocker's 3");
    assign(&mut e, 0, wall, &[(knights, 1), (mammoth, 2)], 0).unwrap();
    assert_eq!(e.state.players[1].life, 19);
    assert!(!on_battlefield(&e, wall));
    assert!(on_battlefield(&e, knights) && on_battlefield(&e, mammoth));
}

#[test]
fn a_trampler_too_small_to_kill_its_blockers_still_divides_its_damage() {
    let mut e = engine(55812);
    let mammoth = put(&mut e, 0, "war_mammoth");
    let first = put(&mut e, 1, "grizzly_bears");
    let second = put(&mut e, 1, "grizzly_bears");
    attack(&mut e, &[mammoth], &[]);
    block(&mut e, &[(first, mammoth), (second, mammoth)]).unwrap();
    pass_both_players(&mut e);
    assert!(assign(&mut e, 0, mammoth, &[(first, 2), (second, 0)], 1).is_err());
    assign(&mut e, 0, mammoth, &[(first, 2), (second, 1)], 0).expect("CR 702.19b");
    assert!(!on_battlefield(&e, first));
    assert!(on_battlefield(&e, second));
}

#[test]
fn each_damage_step_has_its_own_division() {
    let mut e = engine(55813);
    let crusader = put(&mut e, 0, "mirran_crusader"); // 2/2 double strike
    e.state.objects.get_mut(&crusader).unwrap().toughness = Some(20);
    let blockers = [0; 3].map(|_| put(&mut e, 1, "hill_giant"));
    let [a, b, c] = blockers;
    attack(&mut e, &[crusader], &[]);
    block(&mut e, &blockers.map(|id| (id, crusader))).unwrap();
    // A 2-damage hit kills this one in the first step, leaving two blockers.
    e.state.objects.get_mut(&a).unwrap().damage = 1;
    pass_both_players(&mut e);
    assign(&mut e, 0, crusader, &[(a, 2), (b, 0), (c, 0)], 0).unwrap();
    assert_eq!(e.state.turn_step, TurnStep::FirstStrikeDamage);
    assert!(!on_battlefield(&e, a));
    pass_both_players(&mut e);
    assert_eq!(offered(&mut e), [(0, vec![crusader])], "CR 510.4, 510.1");
    assert!(e.apply_scenario_command(0, &pass()).is_err());
    assign(&mut e, 0, crusader, &[(b, 0), (c, 2)], 0).unwrap();
    assert_eq!(e.state.turn_step, TurnStep::CombatDamage);
    assert_eq!(e.state.objects[&b].damage, 0);
    assert_eq!(e.state.objects[&c].damage, 2);
}

fn three_player_engine(seed: u64) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1, 2],
        20,
        Some(vec![vec!["forest".into(); 30]; 3]),
        true,
    )
    .unwrap();
    for _ in 0..200 {
        if e.state.turn_step == TurnStep::Main1 && e.state.active_player_id() == 0 {
            break;
        }
        let player = e.state.priority_player_id();
        e.apply_scenario_command(player, &pass()).unwrap();
    }
    assert_eq!(e.state.active_player_id(), 0);
    e
}

fn pass_round(e: &mut GameEngine) {
    for _ in 0..3 {
        let player = e.state.priority_player_id();
        e.apply_scenario_command(player, &pass()).unwrap();
    }
}

/// Player 0 attacks with each creature listed, each at the player beside it.
fn attack_players(e: &mut GameEngine, attacks: &[(u32, i32)]) {
    pass_round(e);
    pass_round(e);
    let legal = e.initial_response_batch().legal_by_player[&0]
        .legal_attack_assignments
        .clone();
    let assignments = attacks
        .iter()
        .map(|&(attacker, player)| {
            *legal
                .iter()
                .find(|edge| {
                    edge.attacker_object_id == attacker && edge.defending_player_id == player
                })
                .unwrap()
        })
        .collect();
    let command = RuledCommand {
        cmd: Some(Cmd::DeclareAttackers(DeclareAttackers { assignments })),
    };
    e.apply_scenario_command(0, &command).unwrap();
    pass_round(e);
}

#[test]
fn a_departing_player_restarts_an_open_damage_division() {
    let mut e = three_player_engine(55814);
    let at_one = put(&mut e, 0, "colossal_dreadmaw");
    let at_two = put(&mut e, 0, "hill_giant");
    let knights = put(&mut e, 1, KNIGHTS);
    let bears = put(&mut e, 1, "grizzly_bears");
    let first = put(&mut e, 2, "grizzly_bears");
    let second = put(&mut e, 2, "grizzly_bears");
    attack_players(&mut e, &[(at_one, 1), (at_two, 2)]);
    for (player, attacker, pair) in [(1, at_one, [knights, bears]), (2, at_two, [first, second])] {
        let pairs = pair.map(|blocker_id| BlockPair {
            attacker_id: attacker,
            blocker_id,
        });
        e.apply_scenario_command(player, &declare_blockers(pairs.to_vec()))
            .unwrap();
    }
    pass_round(&mut e);
    // The Giant's damage is player 0's to divide; the Dreadmaw's is player 1's.
    assign(&mut e, 0, at_two, &[(first, 3), (second, 0)], 0).unwrap();
    assert_eq!(offered(&mut e), [(1, vec![at_one])]);
    e.apply_scenario_command(1, &concede()).unwrap();
    assert_eq!(offered(&mut e), [(0, vec![at_two])], "divided afresh");
    assert_eq!(e.state.priority_player_id(), 0);
    assign(&mut e, 0, at_two, &[(first, 1), (second, 2)], 0).unwrap();
    assert!(on_battlefield(&e, first));
    assert!(!on_battlefield(&e, second));
}

#[test]
fn state_based_actions_wait_until_the_damage_is_divided() {
    // CR 704.3: nobody has priority during the division, so a blocker that loses its anthem to a
    // concession is still there to be assigned damage.
    let mut e = three_player_engine(55815);
    let bears = put(&mut e, 0, "grizzly_bears");
    let lions = put(&mut e, 1, "savannah_lions");
    let gargoyles = put(&mut e, 1, "abbey_gargoyles");
    let crusade = put(&mut e, 2, "crusade");
    let bonus = ContinuousEffectKind::PtModify {
        delta_power: 1,
        delta_toughness: 1,
    };
    affect(&mut e, lions, Some(crusade), bonus);
    e.state.objects.get_mut(&lions).unwrap().damage = 1;
    attack_players(&mut e, &[(bears, 1)]);
    let pairs = [lions, gargoyles].map(|blocker_id| BlockPair {
        attacker_id: bears,
        blocker_id,
    });
    e.apply_scenario_command(1, &declare_blockers(pairs.to_vec()))
        .unwrap();
    pass_round(&mut e);
    assert_eq!(offered(&mut e), [(0, vec![bears])]);
    e.apply_scenario_command(2, &concede()).unwrap();
    assert!(on_battlefield(&e, lions));
    assert_eq!(offered(&mut e), [(0, vec![bears])]);
    assign(&mut e, 0, bears, &[(lions, 0), (gargoyles, 2)], 0).unwrap();
    assert!(!on_battlefield(&e, lions));
    assert!(!on_battlefield(&e, bears));
    assert_eq!(e.state.objects[&gargoyles].damage, 2);
}

#[test]
fn lethal_damage_counts_marked_damage_and_deathtouch() {
    let mut e = engine(55816);
    let mammoth = put(&mut e, 0, "war_mammoth");
    let wall = put(&mut e, 1, "abbey_gargoyles");
    e.state.objects.get_mut(&wall).unwrap().damage = 2;
    attack(&mut e, &[mammoth], &[]);
    block(&mut e, &[(wall, mammoth)]).unwrap();
    pass_both_players(&mut e);
    let lethal = |e: &mut GameEngine| {
        e.initial_response_batch().legal_by_player[&0].combat_damage_offers[0].recipients[0]
            .lethal_damage
    };
    assert_eq!(lethal(&mut e), 2, "4 toughness, 2 marked");
    affect(
        &mut e,
        mammoth,
        None,
        ContinuousEffectKind::Layer6AddKeyword(Keyword::Deathtouch),
    );
    assert_eq!(lethal(&mut e), 1, "CR 702.2c");
    assign(&mut e, 0, mammoth, &[(wall, 1)], 2).unwrap();
    assert_eq!(e.state.players[1].life, 18);
    assert!(!on_battlefield(&e, wall));
}
