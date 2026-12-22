//! Registry conformance for the queue-v166 cohorts.
//!
//! * `q166-01-land-mana-permanents`: Guildless Commons, Savage Lands, Joiner Adept.
//! * `q166-02-tap-utility-creatures`: Cathartic Adept, Samite Archer, Sigardian Priest,
//!   Magus of the Arena, Magus of the Disk.
//! * `q166-03-single-target-removal`: Despark, Eliminate, Multiply by Zero, Scar.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, BasePowerToughnessValue, CounterKind, EffectSubject, EntersTappedAffected,
    ManaAmount, ObjectFilter, PermanentTypeFilter, SpellEffectKind, StaticAbilityDef,
    TargetChooser, TargetController, TargetKind, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Layout, ManaCost,
};

fn fingerprint_rows(id: &str) -> Vec<Vec<&'static str>> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    fingerprints
        .lines()
        .filter(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .map(|line| line.split('\t').collect())
        .collect()
}

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

struct NormalIdentity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    colors: &'static [Color],
    color_identity: &'static [Color],
    supertypes: &'static [&'static str],
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "guildless_commons",
        face_id: "guildless_commons",
        name: "Guildless Commons",
        cost: "",
        mana_value: 0,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Land"],
        power: None,
        toughness: None,
        fingerprint: "786d4d522be53c6dfa981057306edee282a55c6e850436ccc12865e062465e76",
    },
    NormalIdentity {
        id: "savage_lands",
        face_id: "savage_lands",
        name: "Savage Lands",
        cost: "",
        mana_value: 0,
        colors: &[],
        color_identity: &[Color::Black, Color::Red, Color::Green],
        supertypes: &[],
        types: &["Land"],
        power: None,
        toughness: None,
        fingerprint: "1458a54493a8cab8a6de80d9acdc7c849fa768b03d1a89e1d8df6dd3e241eb4a",
    },
    NormalIdentity {
        id: "joiner_adept",
        face_id: "joiner_adept",
        name: "Joiner Adept",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Elf", "Druid"],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "299a8522e629cdb9b9c87ec9c9303011155c690fcac29e679052d8a910eac694",
    },
    NormalIdentity {
        id: "cathartic_adept",
        face_id: "cathartic_adept",
        name: "Cathartic Adept",
        cost: "{U}",
        mana_value: 1,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Human", "Wizard"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "4d9fb0d38cd9f6bcd31cd8fc543c5eb42ad14aef75d417b93c5d669dd3f68f6b",
    },
    NormalIdentity {
        id: "samite_archer",
        face_id: "samite_archer",
        name: "Samite Archer",
        cost: "{1}{W}{U}",
        mana_value: 3,
        colors: &[Color::White, Color::Blue],
        color_identity: &[Color::White, Color::Blue],
        supertypes: &[],
        types: &["Creature", "Human", "Cleric", "Archer"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "a3812fe5feb18c531c83e8cbe1553502f3101d070cb7b7528828471b921ed0df",
    },
    NormalIdentity {
        id: "sigardian_priest",
        face_id: "sigardian_priest",
        name: "Sigardian Priest",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Cleric"],
        power: Some(1),
        toughness: Some(2),
        fingerprint: "7403e38efc12052f5ee927174456e815ac7acfc6c205f17e56192b0f55953c73",
    },
    NormalIdentity {
        id: "magus_of_the_arena",
        face_id: "magus_of_the_arena",
        name: "Magus of the Arena",
        cost: "{4}{R}{R}",
        mana_value: 6,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Human", "Wizard"],
        power: Some(5),
        toughness: Some(5),
        fingerprint: "1bad2272ae216a3c28e0f9ce12f120d5a52feccbebf59440e8334cc3ad748345",
    },
    NormalIdentity {
        id: "magus_of_the_disk",
        face_id: "magus_of_the_disk",
        name: "Magus of the Disk",
        cost: "{2}{W}{W}",
        mana_value: 4,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Wizard"],
        power: Some(2),
        toughness: Some(4),
        fingerprint: "5e29957aeed34e42ef6b36d1b089d39d532befcb003925f3aecc33f8db3b9d09",
    },
    NormalIdentity {
        id: "despark",
        face_id: "despark",
        name: "Despark",
        cost: "{W}{B}",
        mana_value: 2,
        colors: &[Color::White, Color::Black],
        color_identity: &[Color::White, Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "71372958226e0ea10877c99b77862f54afcf6d5eb3e7e01156af0b3a672a2c32",
    },
    NormalIdentity {
        id: "eliminate",
        face_id: "eliminate",
        name: "Eliminate",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "b962f807c098c12602e10fb45c3cfe99129bbdbe016bbdd85380e7479aa0cdb2",
    },
    NormalIdentity {
        id: "multiply_by_zero",
        face_id: "multiply_by_zero",
        name: "Multiply by Zero",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "10588bbc4549b21b507ae18155647342f5bcb63ecd6c45fb3ef9a2b5965002ad",
    },
    NormalIdentity {
        id: "scar",
        face_id: "scar",
        name: "Scar",
        cost: "{B/R}",
        mana_value: 1,
        colors: &[Color::Black, Color::Red],
        color_identity: &[Color::Black, Color::Red],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "f7d35b8695cbe005ed8c26c4c33932b9120de669909213c05f1050b64332a4b0",
    },
];

fn assert_identity(case: &NormalIdentity) {
    let card = definition(case.id);
    assert_eq!(card.name, case.name, "{}: name", case.id);
    assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
    assert_eq!(card.face_count(), 1, "{}: single face", case.id);
    assert_eq!(
        card.color_identity().as_slice(),
        case.color_identity,
        "{}: color identity",
        case.id
    );
    let f = face(case.id);
    assert_eq!(f.face_id.as_str(), case.face_id, "{}: face id", case.id);
    assert_eq!(f.name, case.name, "{}: face name", case.id);
    assert_eq!(
        f.mana_cost,
        ManaCost::parse(case.cost).expect("printed mana cost"),
        "{}: mana cost",
        case.id
    );
    assert_eq!(
        f.mana_cost.mana_value(),
        case.mana_value,
        "{}: mana value",
        case.id
    );
    assert_eq!(f.colors(), case.colors, "{}: colors", case.id);
    assert_eq!(
        f.supertypes.iter().map(String::as_str).collect::<Vec<_>>(),
        case.supertypes,
        "{}: supertypes",
        case.id
    );
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: types",
        case.id
    );
    assert_eq!(f.power, case.power, "{}: power", case.id);
    assert_eq!(f.toughness, case.toughness, "{}: toughness", case.id);
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: registry resolves printed name to canonical id",
        case.id
    );
}

#[test]
fn q166_batch_identities_match_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

fn single_group(face: &CardFace, id: &str) -> (u32, u32, Vec<u32>) {
    let targeting = face
        .targeting
        .as_ref()
        .unwrap_or_else(|| panic!("{id}: explicit targeting"));
    assert_eq!(targeting.groups.len(), 1, "{id}: one target group");
    let group = &targeting.groups[0];
    (group.min, group.max, group.effect_indices.clone())
}

#[test]
fn q166_land_mana_permanents_match_printed_shape() {
    for case in &NORMALS[0..3] {
        assert_identity(case);
    }

    let commons = face("guildless_commons");
    assert!(commons.spell_effect.is_empty());
    assert!(commons.keywords.is_empty());
    let [enters] = commons.static_abilities.as_slice() else {
        panic!("Guildless Commons: one enters-tapped static");
    };
    assert_eq!(
        enters.definition,
        StaticAbilityDef::EntersTapped {
            affected: EntersTappedAffected::Self_,
            condition: None,
            unless_cost: None,
        }
    );
    let [trigger] = commons.triggered_abilities.as_slice() else {
        panic!("Guildless Commons: one enter trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(trigger.effect.is_empty());
    assert!(
        trigger.program.is_some(),
        "the land choice runs in a program"
    );
    let [mana] = commons.activated_abilities.as_slice() else {
        panic!("Guildless Commons: one mana ability");
    };
    assert_eq!(mana.ability_id.as_str(), "activated_01");
    assert_eq!(mana.presentation, AbilityPresentation::OracleLines(vec![3]));
    assert_eq!(mana.costs, [AbilityCost::Tap]);
    assert_eq!(
        mana.effect,
        [SpellEffectKind::ProduceMana {
            options: vec![ManaAmount {
                c: 2,
                ..Default::default()
            }],
            commander_color_identity: false,
            restriction: None,
            conditional: None,
        }]
    );

    let savage = face("savage_lands");
    assert!(savage.spell_effect.is_empty());
    assert!(savage.triggered_abilities.is_empty());
    assert!(savage.keywords.is_empty());
    let [enters] = savage.static_abilities.as_slice() else {
        panic!("Savage Lands: one enters-tapped static");
    };
    assert_eq!(
        enters.definition,
        StaticAbilityDef::EntersTapped {
            affected: EntersTappedAffected::Self_,
            condition: None,
            unless_cost: None,
        }
    );
    let [mana] = savage.activated_abilities.as_slice() else {
        panic!("Savage Lands: one mana ability");
    };
    assert_eq!(mana.ability_id.as_str(), "activated_01");
    assert_eq!(mana.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(mana.costs, [AbilityCost::Tap]);
    assert_eq!(
        mana.effect,
        [SpellEffectKind::ProduceMana {
            options: vec![
                ManaAmount {
                    b: 1,
                    ..Default::default()
                },
                ManaAmount {
                    r: 1,
                    ..Default::default()
                },
                ManaAmount {
                    g: 1,
                    ..Default::default()
                },
            ],
            commander_color_identity: false,
            restriction: None,
            conditional: None,
        }]
    );

    let joiner = face("joiner_adept");
    assert!(joiner.activated_abilities.is_empty());
    assert!(joiner.triggered_abilities.is_empty());
    assert!(joiner.spell_effect.is_empty());
    assert!(joiner.keywords.is_empty());
    let [grant] = joiner.static_abilities.as_slice() else {
        panic!("Joiner Adept: one static grant");
    };
    assert_eq!(
        grant.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    let StaticAbilityDef::GrantActivatedAbilityToPermanents {
        filter,
        activated_abilities,
    } = &grant.definition
    else {
        panic!("Joiner Adept: land mana grant");
    };
    assert_eq!(filter.kind, TargetKind::AnyPermanent);
    assert_eq!(filter.controller, TargetController::You);
    assert_eq!(filter.permanent_types, [PermanentTypeFilter::Land]);
    let [granted] = activated_abilities.as_slice() else {
        panic!("Joiner Adept: one granted ability");
    };
    assert_eq!(granted.ability_id.as_str(), "activated_01");
    assert_eq!(granted.costs, [AbilityCost::Tap]);
    assert_eq!(
        granted.effect,
        [SpellEffectKind::ProduceMana {
            options: vec![
                ManaAmount {
                    w: 1,
                    ..Default::default()
                },
                ManaAmount {
                    u: 1,
                    ..Default::default()
                },
                ManaAmount {
                    b: 1,
                    ..Default::default()
                },
                ManaAmount {
                    r: 1,
                    ..Default::default()
                },
                ManaAmount {
                    g: 1,
                    ..Default::default()
                },
            ],
            commander_color_identity: false,
            restriction: None,
            conditional: None,
        }]
    );
}

#[test]
fn q166_tap_utility_creatures_match_printed_shape() {
    for case in &NORMALS[3..8] {
        assert_identity(case);
    }

    let adept = face("cathartic_adept");
    let [mill] = adept.activated_abilities.as_slice() else {
        panic!("Cathartic Adept: one activated ability");
    };
    assert_eq!(mill.ability_id.as_str(), "activated_01");
    assert_eq!(mill.presentation, AbilityPresentation::OracleLines(vec![1]));
    assert_eq!(mill.costs, [AbilityCost::Tap]);
    assert!(matches!(
        mill.effect.as_slice(),
        [SpellEffectKind::MillTargetPlayer { count: 1, target }]
            if target.kind == TargetKind::AnyPlayer
    ));
    assert!(mill.targeting.is_none());

    let archer = face("samite_archer");
    let [prevention, damage] = archer.activated_abilities.as_slice() else {
        panic!("Samite Archer: two activated abilities");
    };
    assert_eq!(prevention.ability_id.as_str(), "activated_01");
    assert_eq!(
        prevention.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(prevention.costs, [AbilityCost::Tap]);
    assert!(matches!(
        prevention.effect.as_slice(),
        [SpellEffectKind::PreventNextDamage { amount: 1, target }]
            if target.kind == TargetKind::AnyTarget
    ));
    assert_eq!(damage.ability_id.as_str(), "activated_02");
    assert_eq!(
        damage.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(damage.costs, [AbilityCost::Tap]);
    assert!(matches!(
        damage.effect.as_slice(),
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(1),
            target
        }] if target.kind == TargetKind::AnyTarget
    ));
    assert!(prevention.targeting.is_none());
    assert!(damage.targeting.is_none());

    let priest = face("sigardian_priest");
    let [tap] = priest.activated_abilities.as_slice() else {
        panic!("Sigardian Priest: one activated ability");
    };
    assert_eq!(tap.ability_id.as_str(), "activated_01");
    assert_eq!(tap.presentation, AbilityPresentation::OracleLines(vec![1]));
    assert!(matches!(
        tap.costs.as_slice(),
        [AbilityCost::Mana(cost), AbilityCost::Tap] if cost.to_string() == "{1}"
    ));
    assert!(matches!(
        tap.effect.as_slice(),
        [SpellEffectKind::Tap {
            subject: EffectSubject::Chosen(filter)
        }] if filter.kind == TargetKind::Creature
            && filter.excluded_subtypes == ["Human"]
            && filter.controller == TargetController::Any
    ));
    assert!(tap.targeting.is_none());

    let arena = face("magus_of_the_arena");
    assert!(arena.keywords.is_empty());
    let [fight] = arena.activated_abilities.as_slice() else {
        panic!("Magus of the Arena: one activated ability");
    };
    assert_eq!(fight.ability_id.as_str(), "activated_01");
    assert_eq!(
        fight.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        fight.costs.as_slice(),
        [AbilityCost::Mana(cost), AbilityCost::Tap] if cost.to_string() == "{3}"
    ));
    assert_eq!(fight.effect.len(), 3);
    assert!(matches!(
        &fight.effect[0],
        SpellEffectKind::Tap {
            subject: EffectSubject::Chosen(filter)
        } if filter.kind == TargetKind::Creature && filter.controller == TargetController::You
    ));
    assert!(matches!(
        &fight.effect[1],
        SpellEffectKind::Tap {
            subject: EffectSubject::Chosen(filter)
        } if filter.kind == TargetKind::Creature && filter.controller == TargetController::Opponent
    ));
    assert!(matches!(
        &fight.effect[2],
        SpellEffectKind::Fight {
            first: EffectSubject::Chosen(first),
            second: EffectSubject::Chosen(second),
        } if first.kind == TargetKind::Creature
            && first.controller == TargetController::You
            && second.kind == TargetKind::Creature
            && second.controller == TargetController::Opponent
    ));
    let targeting = fight
        .targeting
        .as_ref()
        .expect("Magus of the Arena: two target groups");
    assert_eq!(targeting.groups.len(), 2);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
    assert_eq!(targeting.groups[0].effect_indices, [0, 2]);
    assert_eq!(targeting.groups[0].chooser, TargetChooser::Controller);
    assert!(!targeting.groups[0].controlled_by_chooser);
    assert_eq!((targeting.groups[1].min, targeting.groups[1].max), (1, 1));
    assert_eq!(targeting.groups[1].effect_indices, [1, 2]);
    assert_eq!(targeting.groups[1].chooser, TargetChooser::ChosenOpponent);
    assert!(targeting.groups[1].controlled_by_chooser);

    let disk = face("magus_of_the_disk");
    let [enters] = disk.static_abilities.as_slice() else {
        panic!("Magus of the Disk: one enters-tapped static");
    };
    assert_eq!(
        enters.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        enters.definition,
        StaticAbilityDef::EntersTapped {
            affected: EntersTappedAffected::Self_,
            condition: None,
            unless_cost: None,
        }
    );
    let [sweep] = disk.activated_abilities.as_slice() else {
        panic!("Magus of the Disk: one activated ability");
    };
    assert_eq!(sweep.ability_id.as_str(), "activated_01");
    assert_eq!(
        sweep.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        sweep.costs.as_slice(),
        [AbilityCost::Mana(cost), AbilityCost::Tap] if cost.to_string() == "{1}"
    ));
    assert_eq!(
        sweep.effect,
        [SpellEffectKind::DestroyAll {
            kind: ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![
                    PermanentTypeFilter::Artifact,
                    PermanentTypeFilter::Creature,
                    PermanentTypeFilter::Enchantment,
                ],
                ..ObjectFilter::default()
            },
            prevent_regeneration: false,
        }]
    );
    assert!(sweep.targeting.is_none());
}

#[test]
fn q166_single_target_removal_match_printed_shape() {
    for case in &NORMALS[8..12] {
        assert_identity(case);
    }

    let despark = face("despark");
    assert!(matches!(
        despark.spell_effect.as_slice(),
        [SpellEffectKind::Exile {
            subject: EffectSubject::Chosen(filter),
            ..
        }] if filter.kind == TargetKind::AnyPermanent
            && filter.min_mana_value == Some(4)
            && filter.max_mana_value.is_none()
    ));
    let (min, max, effects) = single_group(despark, "despark");
    assert_eq!((min, max, effects), (1, 1, vec![0]));

    let eliminate = face("eliminate");
    assert!(matches!(
        eliminate.spell_effect.as_slice(),
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter)
        }] if filter.kind == TargetKind::AnyPermanent
            && filter.permanent_types == [PermanentTypeFilter::Creature, PermanentTypeFilter::Planeswalker]
            && filter.max_mana_value == Some(3)
            && filter.min_mana_value.is_none()
    ));
    let (min, max, effects) = single_group(eliminate, "eliminate");
    assert_eq!((min, max, effects), (1, 1, vec![0]));

    let multiply = face("multiply_by_zero");
    assert!(matches!(
        multiply.spell_effect.as_slice(),
        [SpellEffectKind::SetBasePowerToughness {
            target,
            power: BasePowerToughnessValue::Fixed(0),
            toughness: BasePowerToughnessValue::Fixed(0),
        }] if target.kind == TargetKind::Creature
    ));
    let (min, max, effects) = single_group(multiply, "multiply_by_zero");
    assert_eq!((min, max, effects), (1, 1, vec![0]));

    let scar = face("scar");
    assert!(matches!(
        scar.spell_effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature
    ));
    let (min, max, effects) = single_group(scar, "scar");
    assert_eq!((min, max, effects), (1, 1, vec![0]));
}

#[test]
fn q166_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let rows = fingerprint_rows(case.id);
        assert_eq!(rows.len(), 1, "{}: one fingerprint row", case.id);
        let row = &rows[0];
        assert_eq!(row.len(), 5, "{}: fingerprint row shape", case.id);
        assert_eq!(row[1], case.name, "{}: fingerprint name", case.id);
        assert_eq!(row[2], case.face_id, "{}: fingerprint face id", case.id);
        assert_eq!(row[3], case.name, "{}: fingerprint face name", case.id);
        assert_eq!(
            row[4], case.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            case.id
        );
    }
}
