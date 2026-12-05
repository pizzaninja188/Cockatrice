//! Actual-card scenarios for the queue-v100 "destroy target creature or planeswalker" cohort:
//! Powerstone Fracture, Annihilating Glare and Spark Harvest.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 118.8 and 601.2f-h: an announced additional cost is paid during the casting process, before
//! the spell becomes a stack object players may respond to. CR 601.2b: an announced cost records
//! its receipt, so exactly one alternative is paid and never more than once. CR 701.21: sacrificing
//! a permanent moves it to its owner's graveyard. CR 119.4: paying life is not damage. CR 115.1 and
//! 601.2c: the creature-or-planeswalker target is chosen as the spell is cast. CR 306.2: a
//! planeswalker is a permanent with loyalty. CR 701.8: destroy moves the permanent to its owner's
//! graveyard. CR 608.2b: a spell whose only target is gone by resolution does nothing, and the paid
//! cost is not refunded.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::{ruled_command::Cmd, CastCostGroupSelection, CastMethod};

/// One cohort member: printed id, printed mana gift for the base cost, and which announced-cost
/// option this scenario drives.
struct Case {
    id: &'static str,
    /// The base mana cost, as a pool gift.
    mana: ManaGift,
    /// Printed mana value of the base cost (the announced cost is additional, not part of it).
    mana_value: u32,
    /// The announced options, in printed order, with the mana surcharge each carries.
    options: &'static [OptionKind],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum OptionKind {
    /// Sacrifice an artifact or creature you control.
    SacrificeArtifactOrCreature,
    /// Sacrifice a creature you control.
    SacrificeCreature,
    /// Pay the printed fixed additional mana amount.
    PayMana,
}

impl OptionKind {
    /// The mana surcharge the printed option carries, as a pool gift.
    fn surcharge(self, case: &Case) -> ManaGift {
        match self {
            OptionKind::SacrificeArtifactOrCreature | OptionKind::SacrificeCreature => {
                ManaGift::default()
            }
            OptionKind::PayMana => match case.id {
                // Annihilating Glare prints "pay {4}".
                "annihilating_glare" => ManaGift {
                    c: 4,
                    ..Default::default()
                },
                // Spark Harvest prints "pay {3}{B}".
                "spark_harvest" => ManaGift {
                    b: 1,
                    c: 3,
                    ..Default::default()
                },
                other => panic!("{other}: no printed mana surcharge"),
            },
        }
    }
}

fn cases() -> [Case; 3] {
    [
        Case {
            // {1}{B}, "sacrifice an artifact or creature"
            id: "powerstone_fracture",
            mana: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
            mana_value: 2,
            options: &[OptionKind::SacrificeArtifactOrCreature],
        },
        Case {
            // {B}, "pay {4} or sacrifice an artifact or creature" - the mana leg first, as printed.
            id: "annihilating_glare",
            mana: ManaGift {
                b: 1,
                ..Default::default()
            },
            mana_value: 1,
            options: &[OptionKind::PayMana, OptionKind::SacrificeArtifactOrCreature],
        },
        Case {
            // {B}, "sacrifice a creature or pay {3}{B}" - the sacrifice leg first, as printed.
            id: "spark_harvest",
            mana: ManaGift {
                b: 1,
                ..Default::default()
            },
            mana_value: 1,
            options: &[OptionKind::SacrificeCreature, OptionKind::PayMana],
        },
    ]
}

fn engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("swamp", &[card]),
        deck_with("forest", &["grizzly_bears"]),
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

fn generation(engine: &GameEngine, oid: u32) -> u64 {
    engine
        .state
        .zone_change_generation
        .get(&oid)
        .copied()
        .unwrap_or(0)
}

/// Build the announced-cost selection for option `option_index`, paying with `fodder` when the
/// option is a sacrifice.
fn announced(
    engine: &GameEngine,
    option_index: u32,
    option: OptionKind,
    fodder: Option<u32>,
) -> CastCostGroupSelection {
    match option {
        OptionKind::SacrificeArtifactOrCreature | OptionKind::SacrificeCreature => {
            let permanent = fodder.expect("a sacrifice option");
            CastCostGroupSelection {
                group_index: 0,
                option_index,
                battlefield_objects: Some(rv1::CostObjectRefs {
                    objects: vec![rv1::CostObjectRef {
                        object_id: permanent,
                        zone_change_generation: generation(engine, permanent),
                    }],
                }),
                ..Default::default()
            }
        }
        OptionKind::PayMana => CastCostGroupSelection {
            group_index: 0,
            option_index,
            ..Default::default()
        },
    }
}

fn target_of(oid: u32) -> Vec<rv1::TargetRef> {
    vec![rv1::TargetRef {
        object_id: oid,
        ..Default::default()
    }]
}

/// Cast `case` with the announced option `option_index`, paying `fodder` for a sacrifice leg and
/// the option's own mana surcharge from the pool on top of `case.mana`.
fn cast_with_option(
    e: &mut GameEngine,
    case: &Case,
    option_index: u32,
    fodder: Option<u32>,
    target: u32,
) -> Result<(), tricerules_core::EngineError> {
    let option = case.options[option_index as usize];
    give_mana(e, 0, option.surcharge(case));
    give_mana(e, 0, case.mana);
    inject_card_into_hand(e, 0, case.id);
    let hand = hand_index_for_card(e, 0, case.id);
    let selection = announced(e, option_index, option, fodder);
    let cast = rv1::CastSpell {
        cast_method: CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets: target_of(target),
        cast_cost_group_selections: vec![selection],
        ..Default::default()
    };
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(cast)),
        },
    )
    .map(|_| ())
}

#[test]
fn q100_destroy_planeswalker_canary_powerstone_fracture_sacrifices_then_destroys() {
    let case = &cases()[0];
    let mut e = engine(100_030_001, case.id);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    cast_with_option(&mut e, case, 0, Some(fodder), victim).expect("cast Powerstone Fracture");
    // The announced cost is already paid: the creature is in the graveyard while the spell is on
    // the stack (CR 601.2f-h).
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the announced sacrifice is paid as a cast cost"
    );
    assert!(
        e.state.players[1].battlefield.contains(&victim),
        "the target is still on the battlefield before the spell resolves"
    );
    pass_both_players(&mut e);
    assert!(
        e.state.players[1].graveyard.contains(&victim),
        "the printed destroy resolves (CR 701.8)"
    );
}

#[test]
fn q100_destroy_planeswalker_each_member_destroys_a_creature_or_planeswalker() {
    for (index, case) in cases().iter().enumerate() {
        // The simplest announced option is used for the shared leg; each member's own test drives
        // the others.
        let at = case
            .options
            .iter()
            .position(|option| matches!(option, OptionKind::SacrificeArtifactOrCreature))
            .unwrap_or(0) as u32;
        let option = (at, case.options[at as usize]);
        let definition = tricerules_cards::registry::global()
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id));
        assert_eq!(
            definition.primary_face().mana_cost.mana_value(),
            case.mana_value,
            "{}: printed mana value",
            case.id
        );
        for (bearer, is_creature) in [(0usize, true), (1usize, false)] {
            let mut e = engine(100_031_000 + (index * 10 + bearer) as u64, case.id);
            let target = if is_creature {
                inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6)
            } else {
                // Direct injection bypasses the entry replacement that materializes printed
                // loyalty, so a walker with no counters would be binned by CR 704.5i before the
                // assertion and the leg would pass without the spell. Set the printed loyalty and
                // require the walker to be alive immediately before the cast.
                let walker = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
                e.state
                    .objects
                    .get_mut(&walker)
                    .expect("planeswalker")
                    .set_counter(tricerules_cards::CounterKind::Loyalty, 3);
                assert_eq!(
                    e.state
                        .objects
                        .get(&walker)
                        .expect("planeswalker")
                        .counter_count(tricerules_cards::CounterKind::Loyalty),
                    3,
                    "{}: the planeswalker holds its printed loyalty, so CR 704.5i cannot bin it",
                    case.id
                );
                assert!(
                    e.state.players[1].battlefield.contains(&walker),
                    "{}: the planeswalker is on the battlefield before the cast",
                    case.id
                );
                walker
            };
            let fodder = match option.1 {
                OptionKind::SacrificeArtifactOrCreature | OptionKind::SacrificeCreature => {
                    Some(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"))
                }
                OptionKind::PayMana => None,
            };
            cast_with_option(&mut e, case, option.0, fodder, target).unwrap_or_else(|error| {
                panic!(
                    "{}: the printed filter accepts {}: {error}",
                    case.id,
                    if is_creature {
                        "a creature"
                    } else {
                        "a planeswalker"
                    }
                )
            });
            pass_both_players(&mut e);
            assert!(
                e.state.players[1].graveyard.contains(&target),
                "{}: the {} target is destroyed",
                case.id,
                if is_creature {
                    "creature"
                } else {
                    "planeswalker"
                }
            );
        }
    }
}

#[test]
fn q100_destroy_planeswalker_powerstone_fracture_accepts_an_artifact_fodder() {
    // The printed filter is a disjunction: an artifact is a legal sacrifice even though no creature
    // is. A filter that collapsed to the creature branch would fail here.
    let case = &cases()[0];
    let mut e = engine(100_032_001, case.id);
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "bonesplitter");
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    cast_with_option(&mut e, case, 0, Some(artifact), victim).expect("sacrifice an artifact");
    assert!(
        e.state.players[0].graveyard.contains(&artifact),
        "the artifact is the sacrificed permanent"
    );
    pass_both_players(&mut e);
    assert!(
        e.state.players[1].graveyard.contains(&victim),
        "the destroy still resolves after the artifact sacrifice"
    );
}

#[test]
fn q100_destroy_planeswalker_annihilating_glare_accepts_both_announced_options() {
    // The hardest structure: two announced alternatives where one is a mana surcharge and the other
    // a disjunctive sacrifice. Both must cast, and the mana leg must charge exactly {4}.
    let case = &cases()[1];
    for (index, option_index) in [0u32, 1u32].into_iter().enumerate() {
        let mut e = engine(100_033_000 + index as u64, case.id);
        let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
        let fodder = match case.options[option_index as usize] {
            OptionKind::SacrificeArtifactOrCreature | OptionKind::SacrificeCreature => {
                Some(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"))
            }
            OptionKind::PayMana => None,
        };
        cast_with_option(&mut e, case, option_index, fodder, victim)
            .unwrap_or_else(|error| panic!("Annihilating Glare option {option_index}: {error}"));
        let pool = e.state.players[0].mana_pool.unrestricted();
        assert_eq!(
            (
                pool.white,
                pool.blue,
                pool.black,
                pool.red,
                pool.green,
                pool.colorless
            ),
            (0, 0, 0, 0, 0, 0),
            "Annihilating Glare option {option_index}: the full cost was paid exactly"
        );
        pass_both_players(&mut e);
        assert!(
            e.state.players[1].graveyard.contains(&victim),
            "Annihilating Glare option {option_index}: the destroy resolves"
        );
    }
}

#[test]
fn q100_destroy_planeswalker_hardest_spark_harvest_requires_one_announced_cost() {
    // The pinned 2020-11-10 ruling: exactly one alternative, never none, never twice.
    let case = &cases()[2];
    let mut e = engine(100_034_001, case.id);
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, case.mana);
    inject_card_into_hand(&mut e, 0, case.id);
    let hand = hand_index_for_card(&e, 0, case.id);
    // Neither announced option selected.
    let unpaid = rv1::CastSpell {
        cast_method: CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets: target_of(victim),
        ..Default::default()
    };
    assert!(
        e.apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CastSpell(unpaid))
            }
        )
        .is_err(),
        "Spark Harvest cannot be cast without announcing one of its printed costs"
    );
    assert!(
        e.state.players[1].battlefield.contains(&victim)
            && e.state.players[0].battlefield.contains(&fodder),
        "the rejected cast changed nothing"
    );
    // Two announced selections, which the group's max of one rejects.
    let twice = rv1::CastSpell {
        cast_method: CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets: target_of(victim),
        cast_cost_group_selections: vec![
            announced(&e, 0, OptionKind::SacrificeCreature, Some(fodder)),
            announced(&e, 1, OptionKind::PayMana, None),
        ],
        ..Default::default()
    };
    assert!(
        e.apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CastSpell(twice))
            }
        )
        .is_err(),
        "the printed cost is paid once, so two selections are rejected"
    );
    // The mana leg costs exactly {B} plus the printed {3}{B} surcharge.
    let mut e = engine(100_034_002, case.id);
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    cast_with_option(&mut e, case, 1, None, victim).expect("pay the printed {{3}}{{B}}");
    let pool = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (pool.black, pool.colorless),
        (0, 0),
        "the mana leg consumes {{B}} plus exactly {{3}}{{B}}"
    );
    pass_both_players(&mut e);
    assert!(
        e.state.players[1].graveyard.contains(&victim),
        "the destroy resolves after the mana alternative"
    );
}

#[test]
fn q100_destroy_planeswalker_stale_target_keeps_the_paid_cost() {
    // CR 608.2b: an illegal sole target means the spell does nothing, and the announced cost is not
    // refunded.
    let case = &cases()[2];
    let mut e = engine(100_035_001, case.id);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_with_option(&mut e, case, 0, Some(fodder), victim).expect("cast Spark Harvest");
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the sacrifice is paid while the spell is on the stack"
    );
    // Remove the target before the spell resolves.
    e.state.players[1].battlefield.retain(|oid| *oid != victim);
    e.state.objects.get_mut(&victim).expect("object").zone = Zone::Graveyard;
    e.state.players[1].graveyard.push(victim);
    pass_both_players(&mut e);
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the sacrifice was paid and is not refunded"
    );
    assert_eq!(
        e.state.players[0].battlefield.len(),
        0,
        "nothing was destroyed and nothing came back"
    );
}
