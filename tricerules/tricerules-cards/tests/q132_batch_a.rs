#![allow(unused_imports)]
//! Registry conformance for the queue-v132 three-family batch:
//!
//! * `q132-01-combat-triggers`: Luminarch Aspirant, Combat Professor, Training Regimen;
//! * `q132-02-etb-triggers`: Vexing Drone, Goretusk Firebeast, Fathom Fleet Cutthroat,
//!   Somberwald Stag;
//! * `q132-03-keyword-pump`: Cavern Crawler, Ruins Recluse, Viashino Branchrider.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CastCostOptionDef, CastTriggerPlayer, CounterKind, EffectSubject, Evasion,
    Keyword, ManaCostChoiceKind, PermanentTypeFilter, SpellEffectKind, StaticAbilityDef,
    TargetController, TargetKind, TriggerCondition,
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
        id: "luminarch_aspirant",
        name: "Luminarch Aspirant",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Creature", "Human", "Cleric"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "d81ea7ca5860dec4f18989db10b15768ba04e3ac85bb8fa54e0ff357da208837",
    },
    Identity {
        id: "combat_professor",
        name: "Combat Professor",
        cost: "{3}{W}",
        mana_value: 4,
        types: &["Creature", "Bird", "Cleric"],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "b9d501cea27525c0c1924003f2ab0e04dd753c2c542c74033c321c9b07074fe5",
    },
    Identity {
        id: "training_regimen",
        name: "Training Regimen",
        cost: "{3}{G}",
        mana_value: 4,
        types: &["Enchantment"],
        power: None,
        toughness: None,
        fingerprint: "7b2bac3b3ecb5cf4b3dfab6b8b88e3a2a0d490bf6e715c19383f1e174dec7f43",
    },
    Identity {
        id: "vexing_drone",
        name: "Vexing Drone",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Artifact", "Creature", "Borg"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "d5255b9a744ae8a32f300268eda9efb940d67a812e9607edd94cf37e7a436a7b",
    },
    Identity {
        id: "goretusk_firebeast",
        name: "Goretusk Firebeast",
        cost: "{5}{R}",
        mana_value: 6,
        types: &["Creature", "Elemental", "Boar", "Beast"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "24ac2adbf444652d4dde5d9ed985729bc835a2d662893166abda7e7110c8ff3e",
    },
    Identity {
        id: "fathom_fleet_cutthroat",
        name: "Fathom Fleet Cutthroat",
        cost: "{3}{B}",
        mana_value: 4,
        types: &["Creature", "Human", "Pirate"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "75f5a58ae9c90b4306965ab1517e06843822cbbcaa3f65566d1f648f392110be",
    },
    Identity {
        id: "somberwald_stag",
        name: "Somberwald Stag",
        cost: "{3}{G}{G}",
        mana_value: 5,
        types: &["Creature", "Elk"],
        power: Some(4),
        toughness: Some(3),
        fingerprint: "40b86870e0e10a7499f9621a861b95a48245a008c6c6670f6c46e0f2e13d482f",
    },
    Identity {
        id: "cavern_crawler",
        name: "Cavern Crawler",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Creature", "Insect"],
        power: Some(0),
        toughness: Some(3),
        fingerprint: "1162cbb59cd9c7177d1c2c2be71412dcfb39f2aea67e71328472d2a8ff1a0fcd",
    },
    Identity {
        id: "ruins_recluse",
        name: "Ruins Recluse",
        cost: "{1}{G}",
        mana_value: 2,
        types: &["Creature", "Spider"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "1735e08ef443c98bdb5daa125850118d1f3ca60c0b47a5eedc778ac40799d0bc",
    },
    Identity {
        id: "viashino_branchrider",
        name: "Viashino Branchrider",
        cost: "{R}",
        mana_value: 1,
        types: &["Creature", "Lizard", "Warrior"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "39008a60009a222464d5df857a573ff583e40891699a1984a55350c25cfbfa1c",
    },
];

#[test]
fn q132_batch_identity_matches_the_pinned_bulk() {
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
fn q132_batch_fingerprints_match_the_pinned_oracle_text() {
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

fn chosen_creature(subject: &EffectSubject, controller: TargetController, id: &str) {
    let EffectSubject::Chosen(filter) = subject else {
        panic!("{id}: expected a chosen creature");
    };
    assert_eq!(filter.kind, TargetKind::Creature, "{id}: creature target");
    assert_eq!(filter.controller, controller, "{id}: controller scope");
}

#[test]
fn q132_combat_triggers_match_the_printed_events_and_effects() {
    let aspirant = face("luminarch_aspirant");
    let [aspirant_trigger] = aspirant.triggered_abilities.as_slice() else {
        panic!("Luminarch Aspirant: one printed triggered ability");
    };
    assert_eq!(
        aspirant_trigger.trigger,
        TriggerCondition::AtBeginningOfCombat {
            player: CastTriggerPlayer::Controller,
        }
    );
    assert!(matches!(
        aspirant_trigger.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject,
        }] if matches!(subject, EffectSubject::Chosen(filter)
            if filter.kind == TargetKind::Creature && filter.controller == TargetController::You)
    ));

    let professor = face("combat_professor");
    assert_eq!(professor.keywords, [Keyword::Flying]);
    let [professor_trigger] = professor.triggered_abilities.as_slice() else {
        panic!("Combat Professor: one printed triggered ability");
    };
    assert_eq!(
        professor_trigger.trigger,
        TriggerCondition::AtBeginningOfCombat {
            player: CastTriggerPlayer::Controller,
        }
    );
    match professor_trigger.effect.as_slice() {
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 0,
            subject,
            ..
        }, SpellEffectKind::GrantKeywords {
            subject: grant,
            keywords,
        }] => {
            chosen_creature(subject, TargetController::You, "combat_professor/pump");
            chosen_creature(grant, TargetController::You, "combat_professor/grant");
            assert_eq!(keywords, &[Keyword::Vigilance]);
        }
        other => panic!("unexpected Combat Professor effects: {other:?}"),
    }

    let regimen = face("training_regimen");
    let [regimen_static] = regimen.static_abilities.as_slice() else {
        panic!("Training Regimen: one printed static ability");
    };
    match &regimen_static.definition {
        StaticAbilityDef::AnthemKeyword {
            filter,
            condition,
            keyword,
        } => {
            assert_eq!(*keyword, Keyword::Trample);
            assert_eq!(condition, &None);
            assert_eq!(
                filter.controller,
                Some(tricerules_cards::primitives::CreatureScopeController::YouControl)
            );
            assert_eq!(
                filter.matching.required_counter,
                Some(CounterKind::PlusOnePlusOne)
            );
            assert!(!filter.exclude_self, "the source is not a creature");
        }
        other => panic!("unexpected Training Regimen static: {other:?}"),
    }
    let [regimen_trigger] = regimen.triggered_abilities.as_slice() else {
        panic!("Training Regimen: one printed triggered ability");
    };
    assert_eq!(
        regimen_trigger.trigger,
        TriggerCondition::AtBeginningOfCombat {
            player: CastTriggerPlayer::Controller,
        }
    );
    assert!(matches!(
        regimen_trigger.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject,
        }] if matches!(subject, EffectSubject::Chosen(filter)
            if filter.kind == TargetKind::Creature && filter.controller == TargetController::You)
    ));
}

#[test]
fn q132_etb_triggers_match_the_printed_events_and_effects() {
    let drone = face("vexing_drone");
    let [drone_trigger] = drone.triggered_abilities.as_slice() else {
        panic!("Vexing Drone: one printed triggered ability");
    };
    assert_eq!(
        drone_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(matches!(
        drone_trigger.effect.as_slice(),
        [SpellEffectKind::Tap { subject }] if matches!(subject, EffectSubject::Chosen(filter)
            if filter.kind == TargetKind::Creature && filter.controller == TargetController::Opponent)
    ));

    let firebeast = face("goretusk_firebeast");
    let [firebeast_trigger] = firebeast.triggered_abilities.as_slice() else {
        panic!("Goretusk Firebeast: one printed triggered ability");
    };
    assert_eq!(
        firebeast_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    match firebeast_trigger.effect.as_slice() {
        [SpellEffectKind::DamageTarget { amount, target }] => {
            assert_eq!(*amount, Amount::Fixed(4));
            let any_of = target
                .any_of
                .as_ref()
                .expect("player or planeswalker disjunction");
            assert_eq!(any_of.len(), 2);
            assert_eq!(any_of[0].kind, TargetKind::AnyPlayer);
            assert_eq!(any_of[1].kind, TargetKind::AnyPermanent);
            assert_eq!(
                any_of[1].permanent_types,
                [PermanentTypeFilter::Planeswalker]
            );
        }
        other => panic!("unexpected Goretusk Firebeast effects: {other:?}"),
    }

    let cutthroat = face("fathom_fleet_cutthroat");
    let [cutthroat_trigger] = cutthroat.triggered_abilities.as_slice() else {
        panic!("Fathom Fleet Cutthroat: one printed triggered ability");
    };
    assert_eq!(
        cutthroat_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(matches!(
        cutthroat_trigger.effect.as_slice(),
        [SpellEffectKind::Destroy { subject }] if matches!(subject, EffectSubject::Chosen(filter)
            if filter.kind == TargetKind::Creature
                && filter.controller == TargetController::Opponent
                && filter.was_dealt_damage_this_turn == Some(true))
    ));

    let stag = face("somberwald_stag");
    let [stag_trigger] = stag.triggered_abilities.as_slice() else {
        panic!("Somberwald Stag: one printed triggered ability");
    };
    assert_eq!(
        stag_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(stag_trigger.may, "the fight is optional");
    match stag_trigger.effect.as_slice() {
        [SpellEffectKind::Fight { first, second }] => {
            assert_eq!(first, &EffectSubject::Source);
            chosen_creature(second, TargetController::NotYou, "somberwald_stag/fight");
        }
        other => panic!("unexpected Somberwald Stag effects: {other:?}"),
    }
}

#[test]
fn q132_keyword_pump_matches_the_printed_keywords_and_activations() {
    let crawler = face("cavern_crawler");
    assert_eq!(
        crawler.evasions,
        [Evasion::Landwalk {
            land_subtype: "Mountain".to_string()
        }]
    );
    let [crawler_activation] = crawler.activated_abilities.as_slice() else {
        panic!("Cavern Crawler: one printed activated ability");
    };
    assert_eq!(crawler_activation.costs, [AbilityCost::Mana(cost("{R}"))]);
    assert!(matches!(
        crawler_activation.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: -1,
            subject: EffectSubject::Source,
            ..
        }]
    ));

    let recluse = face("ruins_recluse");
    assert_eq!(recluse.keywords, [Keyword::Reach, Keyword::Deathtouch]);
    let [recluse_activation] = recluse.activated_abilities.as_slice() else {
        panic!("Ruins Recluse: one printed activated ability");
    };
    assert_eq!(
        recluse_activation.costs,
        [AbilityCost::Mana(cost("{3}{G}"))]
    );
    assert!(matches!(
        recluse_activation.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }]
    ));

    let branchrider = face("viashino_branchrider");
    assert_eq!(branchrider.keywords, [Keyword::Haste]);
    let [kicker] = branchrider.cast_cost_groups.as_slice() else {
        panic!("Viashino Branchrider: one printed kicker group");
    };
    assert_eq!(kicker.group_id.as_str(), "kicker");
    let [CastCostOptionDef::Mana {
        kind, cost: fee, ..
    }] = kicker.options.as_slice()
    else {
        panic!("Viashino Branchrider: one mana kicker option");
    };
    assert_eq!(*kind, ManaCostChoiceKind::Kicker);
    assert_eq!(*fee, cost("{2}{G}"));
    let [kicked] = branchrider.static_abilities.as_slice() else {
        panic!("Viashino Branchrider: one kicker-linked entry replacement");
    };
    match &kicked.definition {
        StaticAbilityDef::EntersWithCounters {
            counter,
            amount,
            cast_cost_condition,
            ..
        } => {
            assert_eq!(*counter, CounterKind::PlusOnePlusOne);
            assert_eq!(*amount, Amount::Fixed(2));
            let condition = cast_cost_condition.as_ref().expect("kicker condition");
            assert_eq!(condition.group_id.as_str(), "kicker");
            assert_eq!(condition.option_id.as_str(), "kicker");
        }
        other => panic!("unexpected Viashino Branchrider static: {other:?}"),
    }
    let [branchrider_activation] = branchrider.activated_abilities.as_slice() else {
        panic!("Viashino Branchrider: one printed activated ability");
    };
    assert_eq!(
        branchrider_activation.costs,
        [AbilityCost::Mana(cost("{2}{R}"))]
    );
    assert!(matches!(
        branchrider_activation.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 0,
            subject: EffectSubject::Source,
            ..
        }]
    ));
}
