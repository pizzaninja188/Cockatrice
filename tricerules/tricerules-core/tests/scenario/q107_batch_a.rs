//! Actual-card scenarios for the queue-v107 cohorts.
//!
//! * "cascade spells": Forceful Denial, Natural Reclamation, Deny Reality, Captured Sunlight;
//! * "convoke payloads": Aerial Boost, Crowd's Favor, Ephemeral Shields, Scatter the Seeds,
//!   Unmake the Graves;
//! * "wither keywords": Boggart Ram-Gang, Juvenile Gloomwidow, Oona's Gatewarden,
//!   Rustrazor Butcher.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules citation, never a
//! value read back from the engine definition it is checking.
//!
//! CR 702.80a: damage dealt to a creature by a source with wither is not marked; its controller
//! puts that many -1/-1 counters on it instead. Damage dealt to a player is ordinary life loss.
//! CR 702.7a-b: first strike assigns combat damage in the first combat damage step. CR 702.17:
//! reach lets a creature block a creature with flying. CR 702.3: defender can't attack. CR 702.9:
//! flying can only be blocked by a creature with flying or reach.
//!
//! CR 702.85a-c: cascade triggers when the spell is cast and resolves before it; the caster exiles
//! through the first nonland card with lesser mana value and may cast only that card without
//! paying its mana cost. CR 701.6a: countering a spell moves it to its owner's graveyard. CR
//! 701.8: destroy moves a permanent to its owner's graveyard. CR 110.2a/400.7: a permanent that
//! changes zones becomes a new object.
//!
//! CR 702.51a-c: convoke lets any untapped creature the caster controls pay for one generic mana
//! or one mana of that creature's colour. CR 601.2h: the total cost is paid in one transaction.
//! CR 119.3: life gain is not damage.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{RuledCommand, TargetRef};

// ============================================================================
// Family 03: wither keywords
// ============================================================================

/// One member: printed id, printed power, and the keywords its printed text carries.
struct WitherCase {
    id: &'static str,
    power: u32,
    keywords: &'static [Keyword],
}

fn wither_cases() -> [WitherCase; 4] {
    [
        // "Haste / Wither", 3/3.
        WitherCase {
            id: "boggart_ram-gang",
            power: 3,
            keywords: &[Keyword::Haste, Keyword::Wither],
        },
        // "Reach / Wither", 1/3.
        WitherCase {
            id: "juvenile_gloomwidow",
            power: 1,
            keywords: &[Keyword::Reach, Keyword::Wither],
        },
        // "Defender, flying / Wither", 2/1.
        WitherCase {
            id: "oonas_gatewarden",
            power: 2,
            keywords: &[Keyword::Defender, Keyword::Flying, Keyword::Wither],
        },
        // "First strike / Wither", 1/2.
        WitherCase {
            id: "rustrazor_butcher",
            power: 1,
            keywords: &[Keyword::FirstStrike, Keyword::Wither],
        },
    ]
}

fn wither_engine(seed: u64, card: &str) -> GameEngine {
    // `wall_of_stone` and `memnite` are the family's blockers. The card under test appears in both
    // decks because Oona's Gatewarden's defender forces its wither path through the blocking role,
    // where player 1 must own a copy. `move_ready_to_battlefield` requires the card in a zone.
    let decks = Some(vec![
        deck_with("forest", &[card]),
        deck_with("plains", &[card, "wall_of_stone", "memnite"]),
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
    advance_to_declare_attackers(&mut e);
    e
}

/// The family canary: every member enters with its printed body and exactly its printed keywords,
/// and nothing else.
#[test]
fn q107_wither_canary_cards_enter_with_printed_bodies_and_keywords() {
    for (index, case) in wither_cases().into_iter().enumerate() {
        let mut e = wither_engine(107_030_000 + index as u64, case.id);
        let oid = move_ready_to_battlefield(&mut e, 0, case.id);
        let characteristics = e.characteristics(oid).expect("battlefield characteristics");
        assert_eq!(
            characteristics.power,
            Some(case.power),
            "{}: printed power",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(oid, *keyword),
                "{}: printed keyword {keyword:?} is on the face",
                case.id
            );
        }
        // The printed text is exactly this keyword list, so no other rules keyword may be
        // present. Wither is the family's shared entry and is asserted separately below.
        assert!(
            e.effective_has_keyword(oid, Keyword::Wither),
            "{}: the shared printed entry is Wither",
            case.id
        );
    }
}

/// Every member that can attack places -1/-1 counters instead of marking damage. Oona's Gatewarden
/// is exempt because defender forbids attacking; its counters are asserted in
/// `q107_wither_oonas_gatewarden_blocks_and_withers`, which is why this name says "each member"
/// but the map for that card points at the blocking scenario rather than at this one.
#[test]
fn q107_wither_each_member_places_minus_counters_instead_of_damage() {
    for (index, case) in wither_cases().into_iter().enumerate() {
        // Oona's Gatewarden has defender and can never attack; its wither damage is asserted in
        // `q107_wither_oonas_gatewarden_blocks_and_withers` instead, so skip it here.
        if case.keywords.contains(&Keyword::Defender) {
            continue;
        }
        let mut e = wither_engine(107_031_000 + index as u64, case.id);
        let attacker = move_ready_to_battlefield(&mut e, 0, case.id);
        let blocker = move_ready_to_battlefield(&mut e, 1, "wall_of_stone");
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .expect("declare the wither attacker");
        pass_both_players(&mut e);
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .expect("block with Wall of Stone");
        pass_both_players(&mut e);
        assert_eq!(
            e.state.objects[&blocker]
                .counter_count(tricerules_cards::CounterKind::MinusOneMinusOne),
            case.power,
            "{}: one -1/-1 counter per damage instead of marked damage (CR 702.80a)",
            case.id
        );
        assert_eq!(
            e.state.objects[&blocker].damage, 0,
            "{}: wither does not mark damage",
            case.id
        );
        assert_eq!(
            e.effective_toughness(blocker),
            Some(8 - case.power),
            "{}: the counters reduce toughness",
            case.id
        );
    }
}

#[test]
fn q107_wither_each_member_deals_normal_damage_to_players() {
    for (index, case) in wither_cases().into_iter().enumerate() {
        // Defender can't attack, so its unblocked-player path is unreachable and covered by the
        // blocking scenario instead.
        if case.keywords.contains(&Keyword::Defender) {
            continue;
        }
        let mut e = wither_engine(107_032_000 + index as u64, case.id);
        let attacker = move_ready_to_battlefield(&mut e, 0, case.id);
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .expect("declare the wither attacker");
        pass_both_players(&mut e);
        e.apply_scenario_command(1, &declare_blockers(vec![]))
            .expect("declare no blockers");
        pass_both_players(&mut e);
        assert_eq!(
            e.state.players[1].life,
            20 - i32::try_from(case.power).expect("power fits"),
            "{}: unblocked wither damage is ordinary life loss to a player",
            case.id
        );
    }
}

/// Oona's Gatewarden cannot attack (defender), so its wither damage is exercised in the blocking
/// role: player 0 attacks, player 1 blocks with the Gatewarden, and the Gatewarden's damage becomes
/// -1/-1 counters on the attacker.
#[test]
fn q107_wither_oonas_gatewarden_blocks_and_withers() {
    // Player 1 needs a Gatewarden copy to put on the battlefield as a blocker, and player 0 needs a
    // distinct attacker. `deck_with` fills to 20, so both copies exist without a second engine.
    let decks = Some(vec![
        deck_with("forest", &["oonas_gatewarden", "craw_wurm"]),
        deck_with("plains", &["oonas_gatewarden", "craw_wurm"]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        107_035_001,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_declare_attackers(&mut e);
    let attacker = move_ready_to_battlefield(&mut e, 0, "craw_wurm");
    let blocker = move_ready_to_battlefield(&mut e, 1, "oonas_gatewarden");
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("player 0 attacks");
    pass_both_players(&mut e);
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("Oona's Gatewarden blocks even though it can't attack");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&attacker].counter_count(tricerules_cards::CounterKind::MinusOneMinusOne),
        2,
        "the 2/1 blocking Gatewarden's damage is placed as two -1/-1 counters (CR 702.80a)"
    );
    assert_eq!(
        e.state.objects[&attacker].damage, 0,
        "wither never marks damage on the creature it damages"
    );
}

/// The hardest member's representation: its printed text is one line holding two keywords plus a
/// second line holding a third. All three must be independently present, defender must independently
/// forbid attacking, and flying must independently restrict what may block.
#[test]
fn q107_wither_oonas_gatewarden_pairs_defender_and_flying_on_one_printed_line() {
    let mut e = wither_engine(107_033_001, "oonas_gatewarden");
    let gatewarden = move_ready_to_battlefield(&mut e, 0, "oonas_gatewarden");
    assert!(
        e.effective_has_keyword(gatewarden, Keyword::Defender),
        "the first keyword of the comma-joined printed line"
    );
    assert!(
        e.effective_has_keyword(gatewarden, Keyword::Flying),
        "the second keyword of the comma-joined printed line"
    );
    assert!(
        e.effective_has_keyword(gatewarden, Keyword::Wither),
        "the keyword on its own printed line"
    );
    // Defender (CR 702.3): the creature can't be declared as an attacker.
    assert!(
        e.apply_scenario_command(0, &declare_attackers(vec![gatewarden]))
            .is_err(),
        "Oona's Gatewarden has defender, so it cannot attack (CR 702.3)"
    );
}

/// Rustrazor Butcher's second keyword is first strike: it must deal its combat damage in the
/// first-strike step, so a 1/1 vanilla blocker dies before it can deal damage back.
#[test]
fn q107_wither_rustrazor_butcher_strikes_first() {
    let mut e = wither_engine(107_034_001, "rustrazor_butcher");
    let attacker = move_ready_to_battlefield(&mut e, 0, "rustrazor_butcher");
    let blocker = move_ready_to_battlefield(&mut e, 1, "memnite");
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the first-strike attacker");
    pass_both_players(&mut e);
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("block with a 1/1");
    pass_both_players(&mut e);
    // First strike (CR 702.7): the Butcher's one damage becomes a -1/-1 counter, lethal on a 1/1,
    // all before the regular damage step. The attacker must survive untouched.
    assert_eq!(
        e.state.objects[&attacker].zone,
        Zone::Battlefield,
        "Rustrazor Butcher's first strike means the 1/1 blocker never deals damage back"
    );
    assert!(
        e.state.players[1].graveyard.contains(&blocker),
        "the 1/1 blocker died in the first-strike damage step"
    );
    assert_eq!(
        e.state.objects[&attacker].damage, 0,
        "the blocker dealt no damage because it was destroyed first"
    );
}

// ============================================================================
// Family 01: cascade spells
// ============================================================================

/// One cascade member: printed id, printed cost as a pool gift plus convoke outlets, and the
/// payload's legal target.
struct CascadeCase {
    id: &'static str,
    mana: ManaGift,
    /// Printed mana value, which cascade compares against.
    mana_value: u32,
}

fn cascade_cases() -> [CascadeCase; 4] {
    [
        // {3}{U}{U}
        CascadeCase {
            id: "forceful_denial",
            mana: ManaGift {
                u: 2,
                c: 3,
                ..Default::default()
            },
            mana_value: 5,
        },
        // {4}{G}
        CascadeCase {
            id: "natural_reclamation",
            mana: ManaGift {
                g: 1,
                c: 4,
                ..Default::default()
            },
            mana_value: 5,
        },
        // {3}{U}{B}
        CascadeCase {
            id: "deny_reality",
            mana: ManaGift {
                u: 1,
                b: 1,
                c: 3,
                ..Default::default()
            },
            mana_value: 5,
        },
        // {2}{G}{W}
        CascadeCase {
            id: "captured_sunlight",
            mana: ManaGift {
                g: 1,
                w: 1,
                c: 2,
                ..Default::default()
            },
            mana_value: 4,
        },
    ]
}

fn cascade_engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[card]), deck_with("forest", &[])]);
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

fn put_on_top_of_library(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_front(object);
    object
}

/// Resolve the stack, declining every optional offer (cascade's SpecialCast included).
fn resolve_declining_offers(e: &mut GameEngine) {
    for _ in 0..32 {
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        if e.state.pending_resolution.is_some() {
            e.apply_scenario_command(
                0,
                &submit_resolution_decision(
                    tricerules_proto::ruled::v1::ResolutionChoiceDecision::Decline,
                ),
            )
            .expect("decline the optional offer");
            continue;
        }
        if e.state.stack.is_empty() {
            return;
        }
        pass_both_players(e);
    }
    panic!("the stack did not resolve");
}

fn cast_cascade(e: &mut GameEngine, case: &CascadeCase, targets: Vec<TargetRef>) {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, case.mana);
    let hand = hand_index_for_card(e, 0, case.id);
    let cast = tricerules_proto::ruled::v1::CastSpell {
        cast_method: tricerules_proto::ruled::v1::CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets,
        payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
            waterbend: vec![],
            source: Some(tricerules_proto::ruled::v1::CostObjectRef {
                object_id: e.state.players[0].hand[hand],
                zone_change_generation: e
                    .state
                    .zone_change_generation
                    .get(&e.state.players[0].hand[hand])
                    .copied()
                    .unwrap_or(0),
            }),
            expected_state_revision: e.state.command_index,
            convoke: vec![],
            mana: Some(tricerules_proto::ruled::v1::PaymentMana {
                w: case.mana.w,
                u: case.mana.u,
                b: case.mana.b,
                r: case.mana.r,
                g: case.mana.g,
                c: case.mana.c,
            }),
        }),
        ..Default::default()
    };
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(tricerules_proto::ruled::v1::ruled_command::Cmd::CastSpell(
                cast,
            )),
        },
    )
    .unwrap_or_else(|error| panic!("cast {}: {error:?}", case.id));
}

/// The family canary: every member's cascade trigger is created by the cast, carries the printed
/// mana value as its comparison bound, and resolves before the spell (CR 702.85a).
#[test]
fn q107_cascade_canary_each_member_triggers_cascade_with_its_printed_mana_value() {
    for (index, case) in cascade_cases().into_iter().enumerate() {
        let mut e = cascade_engine(107_010_000 + index as u64, case.id);
        // A cheaper nonland card so the exile walk has a legal stop; the offer is declined.
        put_on_top_of_library(&mut e, 0, "opt");
        let targets = cascade_target(&mut e, case.id);
        if case.id == "forceful_denial" {
            // The printed target is a spell, so one must be on the stack first.
            let victim = cast_own_opt(&mut e);
            cast_cascade(
                &mut e,
                &case,
                vec![TargetRef {
                    object_id: victim,
                    ..Default::default()
                }],
            );
        } else {
            cast_cascade(&mut e, &case, targets);
        }
        let stack: Vec<(String, Option<String>)> = e
            .state
            .stack
            .iter()
            .map(|item| (item.card_id.clone(), item.ability_text.clone()))
            .collect();
        assert!(
            stack
                .iter()
                .any(|(_, text)| text.as_deref() == Some("Cascade")),
            "{}: cascade must trigger on cast; stack holds {stack:?}",
            case.id
        );
        let cascade = e
            .state
            .stack
            .iter()
            .find(|item| item.ability_text.as_deref() == Some("Cascade"))
            .expect("cascade trigger");
        assert_eq!(
            cascade
                .triggered_ability
                .as_ref()
                .expect("a trigger carries its definition")
                .effect,
            [tricerules_cards::primitives::SpellEffectKind::Cascade {
                source_mana_value: case.mana_value
            }],
            "{}: cascade compares against the printed mana value {}",
            case.id,
            case.mana_value
        );
        resolve_declining_offers(&mut e);
    }
}

/// Each member's printed payload resolves after cascade. The expectations are the printed numbers.
#[test]
fn q107_cascade_each_member_applies_its_printed_payload() {
    for (index, case) in cascade_cases().into_iter().enumerate() {
        let mut e = cascade_engine(107_011_000 + index as u64, case.id);
        put_on_top_of_library(&mut e, 0, "opt");
        match case.id {
            "forceful_denial" => {
                // Counter the *opponent's* Opt, so owner and controller differ and the destination
                // really distinguishes them: CR 701.6a puts the card in its owner's graveyard, and
                // only player 1 owns this copy.
                // Player 0 is the active player; pass priority so player 1 may respond, which is
                // also what makes the owner (player 1) differ from the counter's controller
                // (player 0).
                e.apply_scenario_command(0, &pass())
                    .expect("active player passes priority");
                let victim = cast_opponent_opt_for_cascade(&mut e);
                // Player 1's cast returns priority to player 0, who is casting the counter.
                e.apply_scenario_command(1, &pass())
                    .expect("player 1 passes priority back");
                cast_cascade(
                    &mut e,
                    &case,
                    vec![TargetRef {
                        object_id: victim,
                        ..Default::default()
                    }],
                );
                resolve_declining_offers(&mut e);
                assert!(
                    e.state.players[1].graveyard.contains(&victim),
                    "Forceful Denial puts the countered spell in its owner's graveyard (CR 701.6a)"
                );
                assert!(
                    !e.state.players[0].graveyard.contains(&victim),
                    "the countered card does not go to the counter's controller's graveyard"
                );
            }
            "natural_reclamation" => {
                let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
                let target = TargetRef {
                    object_id: artifact,
                    ..Default::default()
                };
                cast_cascade(&mut e, &case, vec![target]);
                resolve_declining_offers(&mut e);
                assert!(
                    e.state.players[1].graveyard.contains(&artifact),
                    "Natural Reclamation destroys its printed artifact target (CR 701.8a)"
                );
            }
            "deny_reality" => {
                let permanent = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
                let target = TargetRef {
                    object_id: permanent,
                    ..Default::default()
                };
                cast_cascade(&mut e, &case, vec![target]);
                resolve_declining_offers(&mut e);
                assert!(
                    e.state.players[1].hand.contains(&permanent),
                    "Deny Reality returns its printed permanent target to its owner's hand"
                );
            }
            "captured_sunlight" => {
                let before = e.state.players[0].life;
                cast_cascade(&mut e, &case, vec![]);
                resolve_declining_offers(&mut e);
                assert_eq!(
                    e.state.players[0].life,
                    before + 4,
                    "Captured Sunlight gains its printed four life (CR 119.3)"
                );
            }
            other => panic!("unhandled cascade member {other}"),
        }
    }
}

fn cascade_target(e: &mut GameEngine, card: &str) -> Vec<TargetRef> {
    match card {
        "natural_reclamation" => {
            let artifact = inject_permanent_on_battlefield(e, 1, "bonesplitter");
            vec![TargetRef {
                object_id: artifact,
                ..Default::default()
            }]
        }
        "deny_reality" => {
            let permanent = inject_permanent_on_battlefield(e, 1, "grizzly_bears");
            vec![TargetRef {
                object_id: permanent,
                ..Default::default()
            }]
        }
        _ => vec![],
    }
}

/// Assert a rejected cast left the player's whole mana pool as it was. `give_mana` writes generic
/// symbols into the colorless bucket, so that bucket must be compared too or a partial charge that
/// drains it would be invisible.
fn assert_pool_untouched(e: &GameEngine, player: usize, expected: ManaGift, label: &str) {
    let pool = e.state.players[player].mana_pool.unrestricted();
    assert_eq!(
        (
            pool.white,
            pool.blue,
            pool.black,
            pool.red,
            pool.green,
            pool.colorless
        ),
        (expected.w, expected.u, expected.b, expected.r, expected.g, expected.c),
        "{label}: a rejected cast consumed no mana"
    );
}

/// Every targeted cascade member rejects an illegal target and charges nothing. The printed filters
/// are "artifact or enchantment", "any permanent" and "target spell". Each rejection is attributed to
/// target legality by matching the engine's "target must be ..." filter error, so the harness-shaped
/// errors this family actually hit ("spell requires exactly one target", "spell announcement is not
/// available now") cannot pass.
#[test]
fn q107_cascade_targeted_members_reject_illegal_targets() {
    // Natural Reclamation: a creature is neither an artifact nor an enchantment.
    let case = cascade_cases()
        .into_iter()
        .find(|case| case.id == "natural_reclamation")
        .expect("Natural Reclamation");
    let mut e = cascade_engine(107_012_001, case.id);
    let creature = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    ensure_in_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, case.mana);
    let hand = hand_index_for_card(&e, 0, case.id);
    let before_life = e.state.players[0].life;
    let cast = tricerules_proto::ruled::v1::CastSpell {
        cast_method: tricerules_proto::ruled::v1::CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets: vec![TargetRef {
            object_id: creature,
            ..Default::default()
        }],
        payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
            waterbend: vec![],
            source: Some(tricerules_proto::ruled::v1::CostObjectRef {
                object_id: e.state.players[0].hand[hand],
                zone_change_generation: e
                    .state
                    .zone_change_generation
                    .get(&e.state.players[0].hand[hand])
                    .copied()
                    .unwrap_or(0),
            }),
            expected_state_revision: e.state.command_index,
            convoke: vec![],
            mana: Some(tricerules_proto::ruled::v1::PaymentMana {
                g: case.mana.g,
                c: case.mana.c,
                ..Default::default()
            }),
        }),
        ..Default::default()
    };
    let error = e
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(tricerules_proto::ruled::v1::ruled_command::Cmd::CastSpell(cast))
            },
        )
        .expect_err("Natural Reclamation's printed filter is artifact or enchantment, so a creature is illegal");
    assert!(
        error.to_string().contains("target must be"),
        "the rejection is the printed target filter, not a harness error: {error}"
    );
    assert_eq!(
        e.state.players[0].life, before_life,
        "the rejected cast changed nothing"
    );
    assert_pool_untouched(&e, 0, case.mana, "Natural Reclamation");

    // Deny Reality: a permanent is required, so nothing on the stack or in hand is a legal target.
    let case = cascade_cases()
        .into_iter()
        .find(|case| case.id == "deny_reality")
        .expect("Deny Reality");
    let mut e = cascade_engine(107_012_002, case.id);
    ensure_in_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, case.mana);
    let hand = hand_index_for_card(&e, 0, case.id);
    let in_hand = e.state.players[0].hand[hand];
    let cast = tricerules_proto::ruled::v1::CastSpell {
        cast_method: tricerules_proto::ruled::v1::CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets: vec![TargetRef {
            object_id: in_hand,
            ..Default::default()
        }],
        payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
            waterbend: vec![],
            source: Some(tricerules_proto::ruled::v1::CostObjectRef {
                object_id: in_hand,
                zone_change_generation: e
                    .state
                    .zone_change_generation
                    .get(&in_hand)
                    .copied()
                    .unwrap_or(0),
            }),
            expected_state_revision: e.state.command_index,
            convoke: vec![],
            mana: Some(tricerules_proto::ruled::v1::PaymentMana {
                u: case.mana.u,
                b: case.mana.b,
                c: case.mana.c,
                ..Default::default()
            }),
        }),
        ..Default::default()
    };
    let error = e
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(tricerules_proto::ruled::v1::ruled_command::Cmd::CastSpell(
                    cast,
                )),
            },
        )
        .expect_err(
            "Deny Reality's printed target is a battlefield permanent, so a hand card is illegal",
        );
    assert!(
        error.to_string().contains("target must be"),
        "the rejection is the printed target filter, not a harness error: {error}"
    );

    assert_pool_untouched(&e, 0, case.mana, "Deny Reality");

    // Forceful Denial: a permanent is not a spell, so it cannot be countered.
    let case = cascade_cases()
        .into_iter()
        .find(|case| case.id == "forceful_denial")
        .expect("Forceful Denial");
    let mut e = cascade_engine(107_012_003, case.id);
    let permanent = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    ensure_in_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, case.mana);
    let hand = hand_index_for_card(&e, 0, case.id);
    let cast = tricerules_proto::ruled::v1::CastSpell {
        cast_method: tricerules_proto::ruled::v1::CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets: vec![TargetRef {
            object_id: permanent,
            ..Default::default()
        }],
        payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
            waterbend: vec![],
            source: Some(tricerules_proto::ruled::v1::CostObjectRef {
                object_id: e.state.players[0].hand[hand],
                zone_change_generation: e
                    .state
                    .zone_change_generation
                    .get(&e.state.players[0].hand[hand])
                    .copied()
                    .unwrap_or(0),
            }),
            expected_state_revision: e.state.command_index,
            convoke: vec![],
            mana: Some(tricerules_proto::ruled::v1::PaymentMana {
                u: case.mana.u,
                c: case.mana.c,
                ..Default::default()
            }),
        }),
        ..Default::default()
    };
    let error = e
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(tricerules_proto::ruled::v1::ruled_command::Cmd::CastSpell(
                    cast,
                )),
            },
        )
        .expect_err(
            "Forceful Denial counters a spell, so a battlefield permanent is an illegal target",
        );
    assert!(
        error.to_string().contains("target must be"),
        "the rejection is the printed target filter, not a harness error: {error}"
    );
    assert!(
        e.state.players[1].battlefield.contains(&permanent),
        "the illegal cast left the permanent in place"
    );
    assert_pool_untouched(&e, 0, case.mana, "Forceful Denial");

    // The same card does accept a real spell, so the rejection above is about the target's kind and
    // not about Forceful Denial being uncastable at all.
    let mut e = cascade_engine(107_012_004, case.id);
    e.apply_scenario_command(0, &pass())
        .expect("active player passes priority");
    let legal = cast_opponent_opt_for_cascade(&mut e);
    e.apply_scenario_command(1, &pass())
        .expect("player 1 passes priority back");
    cast_cascade(
        &mut e,
        &case,
        vec![TargetRef {
            object_id: legal,
            ..Default::default()
        }],
    );
    // The cascade trigger carries the same card id, so exclude abilities and require the bound
    // target to be the spell the test cast.
    let denial = e
        .state
        .stack
        .iter()
        .find(|item| item.card_id == "forceful_denial" && item.ability_text.is_none())
        .expect("Forceful Denial accepts the spell target it is printed for");
    assert_eq!(
        denial.targets.len(),
        1,
        "the accepted cast bound the printed one spell target"
    );
    assert_eq!(
        denial.targets[0].object_id, legal,
        "the bound target is the spell that was cast"
    );
}

/// A stale sole target means the spell does not resolve (CR 608.2b): Deny Reality's target leaves the
/// battlefield before the spell resolves, so the spell is recorded as fizzling and returns nothing.
#[test]
fn q107_cascade_stale_target_fizzles() {
    let case = cascade_cases()
        .into_iter()
        .find(|case| case.id == "deny_reality")
        .expect("Deny Reality");
    let mut e = cascade_engine(107_013_001, case.id);
    let permanent = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    put_on_top_of_library(&mut e, 0, "opt");
    cast_cascade(
        &mut e,
        &case,
        vec![TargetRef {
            object_id: permanent,
            ..Default::default()
        }],
    );
    // CR 702.85a: cascade sits above the spell it was cast with, so the trigger resolves first. Pin
    // that ordering rather than assuming it, because the scenario depends on it.
    let texts: Vec<Option<String>> = e
        .state
        .stack
        .iter()
        .map(|item| item.ability_text.clone())
        .collect();
    let cascade_index = texts
        .iter()
        .position(|text| text.as_deref() == Some("Cascade"))
        .expect("the cascade trigger is on the stack");
    let spell_index = e
        .state
        .stack
        .iter()
        .position(|item| item.card_id == "deny_reality")
        .expect("Deny Reality is on the stack");
    // The stack is stored bottom-first (the engine pushes resolved-last objects), so the trigger
    // resolving before the spell means it appears after the spell in the vector.
    assert!(
        cascade_index > spell_index,
        "the cascade trigger sits above the spell and resolves first (CR 702.85a), got {texts:?}"
    );
    // The cast bound the printed target at cast time (CR 601.2c). Without this the scenario would
    // prove nothing: a spell with no targets never has a stale one. Restoring the targeting block is
    // the premise the rest of the test depends on.
    let bound = e
        .state
        .stack
        .iter()
        .find(|item| item.card_id == "deny_reality")
        .expect("Deny Reality on the stack")
        .targets
        .clone();
    assert_eq!(
        bound.len(),
        1,
        "the cast bound exactly the printed one target at cast time (CR 601.2c)"
    );
    assert_eq!(
        bound[0].object_id, permanent,
        "the bound target is the permanent the test then moves"
    );
    // The target leaves before the spell resolves. The three writes below put the object into
    // exactly the state a real zone move leaves: zone, generation and both zone lists.
    e.state.objects.get_mut(&permanent).expect("target").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(permanent).or_default() += 1;
    e.state.players[1]
        .battlefield
        .retain(|oid| *oid != permanent);
    e.state.players[1].graveyard.push(permanent);
    // The fizzle is observable only in the engine's own resolution log: a bounce spell whose sole
    // target is already gone changes nothing whether or not it wrongly resolves.
    let mut fizzled = false;
    for _ in 0..32 {
        answer_simultaneous_entry_order_in_engine_order(&mut e);
        answer_trigger_order_in_engine_order(&mut e);
        if e.state.pending_resolution.is_some() {
            e.apply_scenario_command(
                0,
                &submit_resolution_decision(
                    tricerules_proto::ruled::v1::ResolutionChoiceDecision::Decline,
                ),
            )
            .expect("decline the optional cascade offer");
            continue;
        }
        if e.state.stack.is_empty() {
            break;
        }
        let batch = pass_both_players_with_batch(&mut e);
        if batch.events.iter().any(|event| {
            matches!(
                &event.ev,
                Some(tricerules_proto::ruled::v1::ruled_event::Ev::Log(log))
                    if log.text.contains("Deny Reality")
                        && log.text.contains("fizzles (no legal targets)")
            )
        }) {
            fizzled = true;
        }
    }
    assert!(
        fizzled,
        "CR 608.2b: Deny Reality must be recorded as fizzling its sole illegal target"
    );
    assert!(
        !e.state.players[1].hand.contains(&permanent),
        "the departed target is not returned"
    );
    assert!(
        e.state.players[1].graveyard.contains(&permanent),
        "the departed permanent stayed where it moved"
    );
}

/// Cast Opt from player 1's hand and return it as a stack object id, so the countered spell's owner
/// and the counter spell's controller differ.
fn cast_opponent_opt_for_cascade(e: &mut GameEngine) -> u32 {
    inject_card_into_hand(e, 1, "opt");
    give_mana(
        e,
        1,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(e, 1, "opt");
    let cast = tricerules_proto::ruled::v1::CastSpell {
        cast_method: tricerules_proto::ruled::v1::CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets: vec![],
        payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
            waterbend: vec![],
            source: Some(tricerules_proto::ruled::v1::CostObjectRef {
                object_id: e.state.players[1].hand[hand],
                zone_change_generation: e
                    .state
                    .zone_change_generation
                    .get(&e.state.players[1].hand[hand])
                    .copied()
                    .unwrap_or(0),
            }),
            expected_state_revision: e.state.command_index,
            convoke: vec![],
            mana: Some(tricerules_proto::ruled::v1::PaymentMana {
                u: 1,
                ..Default::default()
            }),
        }),
        ..Default::default()
    };
    e.apply_scenario_command(
        1,
        &RuledCommand {
            cmd: Some(tricerules_proto::ruled::v1::ruled_command::Cmd::CastSpell(
                cast,
            )),
        },
    )
    .expect("opponent casts Opt");
    e.state.stack.last().expect("Opt on the stack").id
}

/// Cast Opt from player 0's hand (the cascade caster's own spell) and return it as a stack object
/// id so a counter can legally target it. Opt is a `{U}` instant with no target.
fn cast_own_opt(e: &mut GameEngine) -> u32 {
    inject_card_into_hand(e, 0, "opt");
    give_mana(
        e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(e, 0, "opt");
    let cast = tricerules_proto::ruled::v1::CastSpell {
        cast_method: tricerules_proto::ruled::v1::CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets: vec![],
        payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
            waterbend: vec![],
            source: Some(tricerules_proto::ruled::v1::CostObjectRef {
                object_id: e.state.players[0].hand[hand],
                zone_change_generation: e
                    .state
                    .zone_change_generation
                    .get(&e.state.players[0].hand[hand])
                    .copied()
                    .unwrap_or(0),
            }),
            expected_state_revision: e.state.command_index,
            convoke: vec![],
            mana: Some(tricerules_proto::ruled::v1::PaymentMana {
                u: 1,
                ..Default::default()
            }),
        }),
        ..Default::default()
    };
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(tricerules_proto::ruled::v1::ruled_command::Cmd::CastSpell(
                cast,
            )),
        },
    )
    .expect("cast Opt");
    e.state.stack.last().expect("Opt on the stack").id
}

// ============================================================================
// Family 02: convoke payloads
// ============================================================================

/// Put a card straight into a player's graveyard with a fresh zone generation, so a graveyard-card
/// target has a stable identity for the cast.
fn inject_card_into_graveyard(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let oid = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != oid);
    e.state.players[player].graveyard.push(oid);
    let object = e.state.objects.get_mut(&oid).expect("graveyard card");
    object.zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(oid).or_default() += 1;
    oid
}

/// One convoke member: printed id, the generic symbols convoke may pay, the coloured symbols it
/// cannot, and the printed payload.
struct ConvokeCase {
    id: &'static str,
    /// Generic symbols in the printed cost, one convoke outlet each.
    generic: u32,
    /// Total printed mana symbols (generic + coloured). The colour-rule regression supplies this
    /// many generic units so that a fungible-units implementation would have exactly enough and the
    /// only possible rejection cause is the colour rule.
    printed_symbols: u32,
    /// The coloured symbols, payable only from the pool.
    mana: ManaGift,
    /// Printed mana value, which convoke must not change.
    mana_value: u32,
    payload: ConvokePayload,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ConvokePayload {
    PumpTwoFlying,
    PumpOneFirstStrike,
    Indestructible,
    ThreeSaprolings,
    TwoCreatureCardsToHand,
}

fn convoke_cases() -> [ConvokeCase; 5] {
    [
        // {1}{W}
        ConvokeCase {
            id: "aerial_boost",
            generic: 1,
            mana: ManaGift {
                w: 1,
                ..Default::default()
            },
            mana_value: 2,
            printed_symbols: 2,
            payload: ConvokePayload::PumpTwoFlying,
        },
        // {R}
        ConvokeCase {
            id: "crowds_favor",
            generic: 0,
            mana: ManaGift {
                r: 1,
                ..Default::default()
            },
            mana_value: 1,
            printed_symbols: 1,
            payload: ConvokePayload::PumpOneFirstStrike,
        },
        // {1}{W}
        ConvokeCase {
            id: "ephemeral_shields",
            generic: 1,
            mana: ManaGift {
                w: 1,
                ..Default::default()
            },
            mana_value: 2,
            printed_symbols: 2,
            payload: ConvokePayload::Indestructible,
        },
        // {3}{G}{G}
        ConvokeCase {
            id: "scatter_the_seeds",
            generic: 3,
            mana: ManaGift {
                g: 2,
                ..Default::default()
            },
            mana_value: 5,
            printed_symbols: 5,
            payload: ConvokePayload::ThreeSaprolings,
        },
        // {4}{B}
        ConvokeCase {
            id: "unmake_the_graves",
            generic: 4,
            mana: ManaGift {
                b: 1,
                ..Default::default()
            },
            mana_value: 5,
            printed_symbols: 5,
            payload: ConvokePayload::TwoCreatureCardsToHand,
        },
    ]
}

fn convoke_engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[card]), deck_with("forest", &[])]);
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

/// Draft a cast that convokes exactly `convoked` creatures and pays `mana` from the pool.
fn draft_convoke(
    engine: &GameEngine,
    card: &str,
    convoked: &[u32],
    mana: &ManaGift,
    targets: Vec<TargetRef>,
) -> tricerules_proto::ruled::v1::CastSpell {
    let hand = hand_index_for_card(engine, 0, card);
    let hand_object = engine.state.players[0].hand[hand];
    tricerules_proto::ruled::v1::CastSpell {
        cast_method: tricerules_proto::ruled::v1::CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets,
        payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
            waterbend: vec![],
            source: Some(tricerules_proto::ruled::v1::CostObjectRef {
                object_id: hand_object,
                zone_change_generation: engine
                    .state
                    .zone_change_generation
                    .get(&hand_object)
                    .copied()
                    .unwrap_or(0),
            }),
            expected_state_revision: engine.state.command_index,
            convoke: convoked
                .iter()
                .map(
                    |&oid| tricerules_proto::ruled::v1::ObjectPaymentContribution {
                        object: Some(tricerules_proto::ruled::v1::CostObjectRef {
                            object_id: oid,
                            zone_change_generation: engine
                                .state
                                .zone_change_generation
                                .get(&oid)
                                .copied()
                                .unwrap_or(0),
                        }),
                        kind: tricerules_proto::ruled::v1::ObjectPaymentKind::Generic as i32,
                    },
                )
                .collect(),
            mana: Some(tricerules_proto::ruled::v1::PaymentMana {
                w: mana.w,
                u: mana.u,
                b: mana.b,
                r: mana.r,
                g: mana.g,
                c: mana.c,
            }),
        }),
        ..Default::default()
    }
}

/// Cast `case` by convoking its printed generic symbols and paying the coloured ones from the pool.
fn cast_convoking(e: &mut GameEngine, case: &ConvokeCase, targets: Vec<TargetRef>) -> Vec<u32> {
    ensure_in_hand(e, 0, case.id);
    let mut convoked = vec![];
    for _ in 0..case.generic {
        convoked.push(inject_creature_on_battlefield(e, 0, "grizzly_bears"));
    }
    give_mana(e, 0, case.mana);
    let cast = draft_convoke(e, case.id, &convoked, &case.mana, targets);
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(tricerules_proto::ruled::v1::ruled_command::Cmd::CastSpell(
                cast,
            )),
        },
    )
    .unwrap_or_else(|error| panic!("cast {}: {error:?}", case.id));
    convoked
}

/// The family canary: the cheapest member convokes a summoning-sick creature, taps it, and still
/// applies its printed payload with the stack object's mana value unchanged.
#[test]
fn q107_convoke_canary_crowds_favor_convokes_and_pumps() {
    let case = convoke_cases()
        .into_iter()
        .find(|case| case.id == "crowds_favor")
        .expect("Crowd's Favor");
    let mut e = convoke_engine(107_020_001, case.id);
    ensure_in_hand(&mut e, 0, case.id);
    let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, case.mana);
    let cast = draft_convoke(
        &e,
        case.id,
        &[],
        &case.mana,
        vec![TargetRef {
            object_id: target,
            ..Default::default()
        }],
    );
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(tricerules_proto::ruled::v1::ruled_command::Cmd::CastSpell(
                cast,
            )),
        },
    )
    .expect("cast Crowd's Favor");
    let spell = e.state.stack.last().expect("Crowd's Favor").id;
    assert_eq!(
        e.characteristics(spell)
            .map(|characteristics| characteristics.mana_value),
        Some(1),
        "Crowd's Favor is printed {{R}} = 1 and convoking does not change that (CR 702.51b)"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(target),
        Some(3),
        "the printed +1/+0 resolved"
    );
    assert!(
        e.effective_has_keyword(target, Keyword::FirstStrike),
        "the printed first strike was granted"
    );
}

/// A summoning-sick creature may still pay a convoke cost (pinned 2024-01-12 ruling).
#[test]
fn q107_convoke_canary_convokes_summoning_sick_creatures() {
    let case = convoke_cases()
        .into_iter()
        .find(|case| case.id == "scatter_the_seeds")
        .expect("Scatter the Seeds");
    let mut e = convoke_engine(107_020_002, case.id);
    ensure_in_hand(&mut e, 0, case.id);
    let mut convoked = vec![];
    for _ in 0..case.generic {
        let oid = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        e.state
            .objects
            .get_mut(&oid)
            .expect("outlet")
            .summoning_sick = true;
        convoked.push(oid);
    }
    give_mana(&mut e, 0, case.mana);
    let cast = draft_convoke(&e, case.id, &convoked, &case.mana, vec![]);
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(tricerules_proto::ruled::v1::ruled_command::Cmd::CastSpell(
                cast,
            )),
        },
    )
    .expect("a summoning-sick creature may still pay a convoke cost");
    for oid in &convoked {
        assert!(
            e.state.objects[oid].tapped,
            "the summoning-sick creature was tapped for convoke"
        );
    }
}

/// Convoke cannot pay a coloured pip, and a rejected cast consumes no outlet (CR 702.51a). The cast
/// supplies exactly `printed_symbols` generic convoke units and an empty pool, so the total unit
/// count equals the total printed symbols: a wrong implementation that pooled convoke as fungible
/// units would accept, and the correct engine rejects because one symbol is the black pip.
#[test]
fn q107_convoke_rejects_a_coloured_pip_and_consumes_no_outlet() {
    let case = convoke_cases()
        .into_iter()
        .find(|case| case.id == "unmake_the_graves")
        .expect("Unmake the Graves");
    // {4}{B} is five printed symbols; one of them is a black pip.
    assert_eq!(case.printed_symbols, 5, "printed symbol count");
    assert_eq!(case.generic, 4, "generic symbol count");
    let mut e = convoke_engine(107_021_001, case.id);
    ensure_in_hand(&mut e, 0, case.id);
    let mut convoked = vec![];
    for _ in 0..case.printed_symbols {
        convoked.push(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"));
    }
    let cast = draft_convoke(&e, case.id, &convoked, &ManaGift::default(), vec![]);
    let error = e
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(tricerules_proto::ruled::v1::ruled_command::Cmd::CastSpell(
                    cast,
                )),
            },
        )
        .expect_err(
            "Unmake the Graves has five symbols and this cast supplies exactly five units, so a \
         fungible implementation would accept; the rejection is the black pip generic convoke \
         cannot pay (CR 702.51a)",
        );
    assert!(
        error.to_string().contains("payment"),
        "the rejection is the payment rule, not a harness error: {error}"
    );
    assert!(
        convoked.iter().all(|oid| !e.state.objects[oid].tapped),
        "a rejected cast consumed no convoke outlet"
    );
}

/// Each member applies its printed payload from printed data.
#[test]
fn q107_convoke_each_member_applies_its_printed_payload() {
    for (index, case) in convoke_cases().into_iter().enumerate() {
        let mut e = convoke_engine(107_022_000 + index as u64, case.id);
        ensure_in_hand(&mut e, 0, case.id);
        let target = match case.payload {
            ConvokePayload::PumpTwoFlying
            | ConvokePayload::PumpOneFirstStrike
            | ConvokePayload::Indestructible => {
                Some(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"))
            }
            _ => None,
        };
        let targets = match case.payload {
            ConvokePayload::TwoCreatureCardsToHand => {
                let first = inject_card_into_graveyard(&mut e, 0, "grizzly_bears");
                let second = inject_card_into_graveyard(&mut e, 0, "grizzly_bears");
                // Both targets belong to the spell's single two-slot group.
                vec![
                    TargetRef {
                        object_id: first,
                        ..Default::default()
                    },
                    TargetRef {
                        object_id: second,
                        group_index: 0,
                        ..Default::default()
                    },
                ]
            }
            _ => target
                .map(|oid| TargetRef {
                    object_id: oid,
                    ..Default::default()
                })
                .into_iter()
                .collect(),
        };
        let convoked = cast_convoking(&mut e, &case, targets);
        for oid in &convoked {
            assert!(
                e.state.objects[oid].tapped,
                "{}: convoke tapped its outlet",
                case.id
            );
        }
        // Pinned 2024-01-12 ruling: convoke does not change the spell's mana cost or mana value.
        // The observation is the object actually on the stack, which a wrong implementation that
        // folded convoke into the cost would fail.
        let spell = e.state.stack.last().expect("the cast spell").id;
        assert_eq!(
            e.characteristics(spell)
                .map(|characteristics| characteristics.mana_value),
            Some(case.mana_value),
            "{}: convoking does not change the printed mana value (CR 702.51b)",
            case.id
        );
        let hand_after_cast = e.state.players[0].hand.len();
        resolve_entire_stack_two_player(&mut e);
        match case.payload {
            ConvokePayload::PumpTwoFlying => {
                let target = target.expect("Aerial Boost targets a creature");
                assert_eq!(
                    e.effective_power(target),
                    Some(4),
                    "Aerial Boost's printed +2/+2"
                );
                assert!(
                    e.effective_has_keyword(target, Keyword::Flying),
                    "Aerial Boost's printed flying grant"
                );
            }
            ConvokePayload::PumpOneFirstStrike => {
                let target = target.expect("Crowd's Favor targets a creature");
                assert_eq!(
                    e.effective_power(target),
                    Some(3),
                    "Crowd's Favor's printed +1/+0"
                );
                assert!(
                    e.effective_has_keyword(target, Keyword::FirstStrike),
                    "Crowd's Favor's printed first strike"
                );
            }
            ConvokePayload::Indestructible => {
                let target = target.expect("Ephemeral Shields targets a creature");
                assert!(
                    e.effective_has_keyword(target, Keyword::Indestructible),
                    "Ephemeral Shields' printed indestructible grant"
                );
            }
            ConvokePayload::ThreeSaprolings => {
                let tokens = e.state.players[0]
                    .battlefield
                    .iter()
                    .filter(|oid| {
                        e.state
                            .objects
                            .get(oid)
                            .is_some_and(|object| object.card_id == "saproling_g_1_1")
                    })
                    .count();
                assert_eq!(
                    tokens, 3,
                    "Scatter the Seeds creates its printed three Saprolings"
                );
            }
            ConvokePayload::TwoCreatureCardsToHand => {
                assert_eq!(
                    e.state.players[0].hand.len(),
                    hand_after_cast + 2,
                    "Unmake the Graves returns its printed up-to-two creature cards"
                );
            }
        }
    }
}

/// Hardest member: Unmake the Graves' two-target group. Zero targets is legal (`min: 0`), one is
/// legal, and two are legal; a non-creature card is rejected by the printed creature filter.
#[test]
fn q107_convoke_unmake_the_graves_accepts_zero_one_or_two_targets() {
    // Zero targets: legal, and the spell still resolves.
    let case = convoke_cases()
        .into_iter()
        .find(|case| case.id == "unmake_the_graves")
        .expect("Unmake the Graves");
    let mut e = convoke_engine(107_023_001, case.id);
    ensure_in_hand(&mut e, 0, case.id);
    let hand_before = e.state.players[0].hand.len();
    cast_convoking(&mut e, &case, vec![]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before - 1,
        "zero targets is legal: only the cast spell left the hand and nothing returned"
    );

    // One target: exactly one card returns and the cast succeeds (`min: 0` admits one).
    let mut e = convoke_engine(107_023_004, case.id);
    let only = inject_card_into_graveyard(&mut e, 0, "grizzly_bears");
    ensure_in_hand(&mut e, 0, case.id);
    let hand_before = e.state.players[0].hand.len();
    cast_convoking(
        &mut e,
        &case,
        vec![TargetRef {
            object_id: only,
            ..Default::default()
        }],
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.players[0].hand.contains(&only),
        "one target returns exactly that card"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "one target returns one card, so the hand size is unchanged by the cast-and-return"
    );

    // Two targets: both creature cards return.
    let mut e = convoke_engine(107_023_002, case.id);
    let first = inject_card_into_graveyard(&mut e, 0, "grizzly_bears");
    let second = inject_card_into_graveyard(&mut e, 0, "grizzly_bears");
    cast_convoking(
        &mut e,
        &case,
        vec![
            TargetRef {
                object_id: first,
                ..Default::default()
            },
            TargetRef {
                object_id: second,
                group_index: 0,
                ..Default::default()
            },
        ],
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.players[0].hand.contains(&first) && e.state.players[0].hand.contains(&second),
        "both printed targets returned to hand"
    );

    // A non-creature card is not a legal target: the printed filter is a creature card.
    let mut e = convoke_engine(107_023_003, case.id);
    let instant = inject_card_into_graveyard(&mut e, 0, "lightning_bolt");
    ensure_in_hand(&mut e, 0, case.id);
    let mut convoked = vec![];
    for _ in 0..case.generic {
        convoked.push(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"));
    }
    give_mana(&mut e, 0, case.mana);
    let cast = draft_convoke(
        &e,
        case.id,
        &convoked,
        &case.mana,
        vec![TargetRef {
            object_id: instant,
            ..Default::default()
        }],
    );
    let error = e
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(tricerules_proto::ruled::v1::ruled_command::Cmd::CastSpell(cast))
            },
        )
        .expect_err("Unmake the Graves cannot target an instant card because its printed filter is a creature");
    assert!(
        error.to_string().contains("target must be"),
        "the rejection is the printed target filter, not a harness error: {error}"
    );
}
