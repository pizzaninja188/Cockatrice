//! Registry conformance for the queue-v136 three-family batch:
//!
//! * `q136-01-etb-return-permanent`: Dream Stalker, Emancipation Angel, Kor Skyfisher;
//! * `q136-02-aura-return`: Rancor, Brilliant Halo, Aspect of Mongoose, Despondency,
//!   Fiery Mantle, Launch;
//! * `q136-03-next-upkeep-draw`: Blessed Wine, Feral Instinct, Fevered Strength,
//!   Swift Maneuver, Updraft.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, EffectSubject, EventZone, InstructionKind, Keyword, SpellEffectKind,
    StaticAbilityDef, TargetController, TargetKind, TriggerCondition, TriggeredCardDestination,
    TriggeredCardReference,
};
use tricerules_cards::{registry, CardDefinition, CardFace, Layout, ManaCost};

fn fingerprint_row(id: &str) -> Vec<&'static str> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let row = fingerprints
        .lines()
        .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .unwrap_or_else(|| panic!("{id}: missing fingerprint row"));
    let fields: Vec<&str> = row.split('\t').collect();
    assert_eq!(fields.len(), 5, "{id}: fingerprint row shape");
    fields
}

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

fn cost(text: &str) -> ManaCost {
    ManaCost::parse(text).expect("printed mana cost")
}

struct Identity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "dream_stalker",
        name: "Dream Stalker",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Creature", "Illusion"],
        power: Some(1),
        toughness: Some(5),
        fingerprint: "76c59aad65986ad69de9e4a0ed9b2e3cc7c6f0e0fd3c6c96cb802d3078295143",
    },
    Identity {
        id: "emancipation_angel",
        name: "Emancipation Angel",
        cost: "{1}{W}{W}",
        mana_value: 3,
        types: &["Creature", "Angel"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "3529d022da5a14a5b6a44b0921109e22a8373ca22580526a0113593171df2bb4",
    },
    Identity {
        id: "kor_skyfisher",
        name: "Kor Skyfisher",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Creature", "Kor", "Soldier"],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "3529d022da5a14a5b6a44b0921109e22a8373ca22580526a0113593171df2bb4",
    },
    Identity {
        id: "rancor",
        name: "Rancor",
        cost: "{G}",
        mana_value: 1,
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "1fc4464b4ff53a872674008149e59b2809d304757be2cbb65d5893f7ce419dbc",
    },
    Identity {
        id: "brilliant_halo",
        name: "Brilliant Halo",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "8f5c761bce04ea451140bfeb2620ac594583ef8f366a03190ffd6f1a872a753b",
    },
    Identity {
        id: "aspect_of_mongoose",
        name: "Aspect of Mongoose",
        cost: "{1}{G}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "eea22541af969c7b2fedbb58843d3f2543c4d0112c10b925985507edc9960bed",
    },
    Identity {
        id: "despondency",
        name: "Despondency",
        cost: "{1}{B}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "3696c3b5c698d656da8612a781c050a94695c2660e24a990281c8846d2a1d6fe",
    },
    Identity {
        id: "fiery_mantle",
        name: "Fiery Mantle",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "a103a7110b6a87b9729b867b534a35652df7083623b407cd491ab5a21fb7a62a",
    },
    Identity {
        id: "launch",
        name: "Launch",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "0b9b221f65a4630ffc4cf30fc9978503e64fd5523daedbded01c21c160243447",
    },
    Identity {
        id: "blessed_wine",
        name: "Blessed Wine",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "844dcabb89aeef0d10ad7e061a071ea02896cc59a62539031b086fb7ed0b120e",
    },
    Identity {
        id: "feral_instinct",
        name: "Feral Instinct",
        cost: "{1}{G}",
        mana_value: 2,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "b358f91791fdb84ec94c2530b0a3dcbf55ce2ac8c83eeb95548a52a5ea8b2696",
    },
    Identity {
        id: "fevered_strength",
        name: "Fevered Strength",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "ecace9e42828e9d5c3ba109c674404bc4ae2fab0776cee4ff7fb5c29e8785c39",
    },
    Identity {
        id: "swift_maneuver",
        name: "Swift Maneuver",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "4206152345ac1b8913ddbd08aa9dea3fd79c3a5c563423ade10964ca37e569ab",
    },
    Identity {
        id: "updraft",
        name: "Updraft",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "2cf31ce93e86a4077f7e4d4ff728ed2a688befeaad6093d89f192f94188f8838",
    },
];

#[test]
fn q136_batch_identity_matches_the_pinned_bulk() {
    for expected in CARDS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}: name", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
        let card = face(expected.id);
        assert_eq!(
            card.face_id.as_str(),
            expected.id,
            "{}: face id",
            expected.id
        );
        assert_eq!(
            card.mana_cost,
            cost(expected.cost),
            "{}: printed mana cost",
            expected.id
        );
        assert_eq!(
            card.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        let types: Vec<&str> = card.types.iter().map(String::as_str).collect();
        assert_eq!(types, expected.types, "{}: printed types", expected.id);
        assert!(card.supertypes.is_empty(), "{}: no supertypes", expected.id);
        assert_eq!(card.power, expected.power, "{}: printed power", expected.id);
        assert_eq!(
            card.toughness, expected.toughness,
            "{}: printed toughness",
            expected.id
        );
    }
}

#[test]
fn q136_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(row[2], expected.id, "{}: fingerprint face id", expected.id);
        assert_eq!(
            row[3], expected.name,
            "{}: fingerprint face name",
            expected.id
        );
        assert_eq!(
            row[4], expected.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}

#[test]
fn q136_etb_return_permanent_matches_the_printed_choose_and_return_program() {
    for id in ["dream_stalker", "emancipation_angel", "kor_skyfisher"] {
        let card = face(id);
        let [trigger] = card.triggered_abilities.as_slice() else {
            panic!("{id}: one printed triggered ability");
        };
        assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
        assert!(
            trigger.effect.is_empty(),
            "{id}: the return is an authored program"
        );
        assert!(trigger.targeting.is_none(), "{id}: not a target");
        let program = trigger
            .program
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: program"));
        let [choose, return_step] = program.body.steps.as_slice() else {
            panic!("{id}: exactly the choose-and-return instructions");
        };
        let InstructionKind::Perform(choose) = &choose.kind else {
            panic!("{id}: the first instruction is the choice");
        };
        let SpellEffectKind::ChoosePermanents {
            min, max, filter, ..
        } = choose.as_ref()
        else {
            panic!("{id}: expected ChoosePermanents, got {choose:?}");
        };
        assert_eq!((*min, *max), (1, 1), "{id}: mandatory singleton choice");
        assert_eq!(
            filter.kind,
            TargetKind::AnyPermanent,
            "{id}: any permanent filter"
        );
        assert_eq!(
            filter.controller,
            TargetController::You,
            "{id}: only permanents you control"
        );
        let InstructionKind::Perform(return_step) = &return_step.kind else {
            panic!("{id}: the second instruction returns the choice");
        };
        assert!(
            matches!(
                return_step.as_ref(),
                SpellEffectKind::ReturnToOwnersHand {
                    subject: EffectSubject::PreviousEffectObject
                }
            ),
            "{id}: returns the chosen permanent, got {return_step:?}"
        );
    }
    assert!(face("dream_stalker").keywords.is_empty());
    assert_eq!(face("emancipation_angel").keywords, [Keyword::Flying]);
    assert_eq!(face("kor_skyfisher").keywords, [Keyword::Flying]);
}

#[test]
fn q136_aura_return_matches_the_printed_modifier_and_self_return_trigger() {
    struct Rider {
        id: &'static str,
        power: i32,
        toughness: i32,
        keywords: &'static [Keyword],
    }
    let riders = [
        Rider {
            id: "rancor",
            power: 2,
            toughness: 0,
            keywords: &[Keyword::Trample],
        },
        Rider {
            id: "brilliant_halo",
            power: 1,
            toughness: 2,
            keywords: &[],
        },
        Rider {
            id: "aspect_of_mongoose",
            power: 0,
            toughness: 0,
            keywords: &[Keyword::Shroud],
        },
        Rider {
            id: "despondency",
            power: -2,
            toughness: 0,
            keywords: &[],
        },
        Rider {
            id: "launch",
            power: 0,
            toughness: 0,
            keywords: &[Keyword::Flying],
        },
    ];
    for rider in riders {
        let card = face(rider.id);
        assert_eq!(
            card.types,
            ["Enchantment", "Aura"],
            "{}: Aura types",
            rider.id
        );
        assert!(
            matches!(
                card.spell_effect.as_slice(),
                [SpellEffectKind::AuraAttach { .. }]
            ),
            "{}: printed Aura attach",
            rider.id
        );
        let [static_ability] = card.static_abilities.as_slice() else {
            panic!("{}: one static modifier", rider.id);
        };
        let StaticAbilityDef::AttachedModifier {
            delta_power,
            delta_toughness,
            keywords,
            ..
        } = &static_ability.definition
        else {
            panic!("{}: expected AttachedModifier", rider.id);
        };
        assert_eq!(*delta_power, rider.power, "{}: power delta", rider.id);
        assert_eq!(
            *delta_toughness, rider.toughness,
            "{}: toughness delta",
            rider.id
        );
        assert_eq!(keywords, rider.keywords, "{}: keyword grant", rider.id);
        let [trigger] = card.triggered_abilities.as_slice() else {
            panic!("{}: one self-return trigger", rider.id);
        };
        assert_eq!(trigger.trigger, TriggerCondition::WhenSelfDies);
        let [SpellEffectKind::ReturnTriggeredCard {
            reference,
            from,
            destination,
            ..
        }] = trigger.effect.as_slice()
        else {
            panic!("{}: expected the self-return effect", rider.id);
        };
        assert_eq!(
            *reference,
            TriggeredCardReference::AbilitySource,
            "{}: follows the Aura's own card",
            rider.id
        );
        assert_eq!(
            from.as_slice(),
            [EventZone::Graveyard],
            "{}: only from the graveyard",
            rider.id
        );
        assert_eq!(
            *destination,
            TriggeredCardDestination::Hand,
            "{}: to its owner's hand",
            rider.id
        );
    }

    let mantle = face("fiery_mantle");
    assert!(
        mantle.static_abilities.is_empty(),
        "Fiery Mantle has no static pump"
    );
    let [activated] = mantle.activated_abilities.as_slice() else {
        panic!("Fiery Mantle: one printed activated ability");
    };
    let [AbilityCost::Mana(cost)] = activated.costs.as_slice() else {
        panic!("Fiery Mantle: exactly the printed mana cost");
    };
    assert_eq!(cost.to_string(), "{R}", "Fiery Mantle: exact {{R}} cost");
    assert!(
        matches!(
            activated.effect.as_slice(),
            [SpellEffectKind::PumpTarget {
                power: 1,
                toughness: 0,
                subject: EffectSubject::AttachedObject,
                ..
            }]
        ),
        "Fiery Mantle: exact {{R}} attached pump, got {:?}",
        activated.effect
    );
    let [trigger] = mantle.triggered_abilities.as_slice() else {
        panic!("Fiery Mantle: one self-return trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfDies);
    assert!(
        matches!(
            trigger.effect.as_slice(),
            [SpellEffectKind::ReturnTriggeredCard {
                reference: TriggeredCardReference::AbilitySource,
                from,
                destination: TriggeredCardDestination::Hand,
                ..
            }] if from.as_slice() == [EventZone::Graveyard]
        ),
        "Fiery Mantle: exact graveyard self-return, got {:?}",
        trigger.effect
    );
}

#[test]
fn q136_next_upkeep_draw_matches_the_printed_rider_and_delayed_draw() {
    for id in [
        "blessed_wine",
        "feral_instinct",
        "fevered_strength",
        "swift_maneuver",
        "updraft",
    ] {
        let card = face(id);
        assert_eq!(card.types, ["Instant"], "{id}: printed type");
        let [rider, delayed] = card.spell_effect.as_slice() else {
            panic!("{id}: exactly the rider and the delayed draw");
        };
        match id {
            "blessed_wine" => assert!(
                matches!(
                    rider,
                    SpellEffectKind::GainLife {
                        amount: Amount::Fixed(1),
                        ..
                    }
                ),
                "{id}: printed one life"
            ),
            "feral_instinct" | "fevered_strength" => {
                let (power, toughness) = if id == "feral_instinct" {
                    (1, 1)
                } else {
                    (2, 0)
                };
                assert!(
                    matches!(
                        rider,
                        SpellEffectKind::PumpTarget {
                            power: actual_power,
                            toughness: actual_toughness,
                            subject: EffectSubject::Chosen(_),
                            ..
                        } if *actual_power == power && *actual_toughness == toughness
                    ),
                    "{id}: exact printed pump, got {rider:?}"
                );
            }
            "swift_maneuver" => assert!(
                matches!(
                    rider,
                    SpellEffectKind::PreventNextDamage {
                        amount: 2,
                        target,
                    } if target.kind == TargetKind::AnyTarget
                ),
                "{id}: printed two-point any-target shield"
            ),
            "updraft" => assert!(
                matches!(
                    rider,
                    SpellEffectKind::GrantKeywords {
                        subject: EffectSubject::Chosen(_),
                        keywords,
                    } if keywords == &[Keyword::Flying]
                ),
                "{id}: printed flying grant"
            ),
            _ => unreachable!(),
        }
        let SpellEffectKind::CreateDelayedTrigger {
            subject, ability, ..
        } = delayed
        else {
            panic!("{id}: expected the delayed draw, got {delayed:?}");
        };
        assert!(subject.is_none(), "{id}: subjectless temporal observer");
        assert_eq!(
            ability.trigger,
            TriggerCondition::AtBeginningOfNextTurnUpkeep,
            "{id}: the next turn's upkeep"
        );
        assert!(
            matches!(
                ability.effect.as_slice(),
                [SpellEffectKind::Draw {
                    count: Amount::Fixed(1),
                    ..
                }]
            ),
            "{id}: exactly one card, got {:?}",
            ability.effect
        );
        assert!(
            ability.program.is_none(),
            "{id}: the delayed draw is a legacy effect list"
        );
        if id == "blessed_wine" {
            assert!(card.targeting.is_none(), "{id}: untargeted spell");
        } else {
            let targeting = card
                .targeting
                .as_ref()
                .unwrap_or_else(|| panic!("{id}: targeted spell"));
            let [group] = targeting.groups.as_slice() else {
                panic!("{id}: exactly one target group");
            };
            assert_eq!((group.min, group.max), (1, 1), "{id}: one required target");
            assert_eq!(group.effect_indices, [0], "{id}: only the rider");
        }
    }
}
