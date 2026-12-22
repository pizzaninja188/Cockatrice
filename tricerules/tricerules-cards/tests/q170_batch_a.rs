//! Registry conformance for the queue-v170 cohorts.
//!
//! * `q170-01-kicked-entry-counters`: Urborg Skeleton, Kavu Aggressor, Ardent Soldier,
//!   Pincer Spider.
//! * `q170-02-converge-entry-counters`: Rancorous Archaic, Tajuru Stalwart, Skyrider Elf,
//!   Woodland Wanderer.
//! * `q170-03-cycle-discard-pump`: Flameblade Adept, Grisly Survivor, Hekma Sentinels,
//!   Shadowstorm Vizier.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CastCostOptionDef, CastTriggerPlayer, CountExpression, CounterKind,
    EffectSubject, EntersWithCountersAffected, Keyword, ManaCostChoiceKind, SpellEffectKind,
    StaticAbilityDef, TriggerCondition,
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
        id: "urborg_skeleton",
        face_id: "urborg_skeleton",
        name: "Urborg Skeleton",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Skeleton"],
        power: Some(0),
        toughness: Some(1),
        fingerprint: "69ad4f11af98ddc33c0ca59a9a5c82b50090b6e7ba9556df073421f1ea201cc8",
    },
    NormalIdentity {
        id: "kavu_aggressor",
        face_id: "kavu_aggressor",
        name: "Kavu Aggressor",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Kavu"],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "daa7c6cae6b6c18b17336b40dd49a990caca54787e8856613e5c8dae98e28bb4",
    },
    NormalIdentity {
        id: "ardent_soldier",
        face_id: "ardent_soldier",
        name: "Ardent Soldier",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Soldier"],
        power: Some(1),
        toughness: Some(2),
        fingerprint: "be73b738ca7f81f25f74b43d9c70f692c874d4c2ad250adf244b7d8a32488386",
    },
    NormalIdentity {
        id: "pincer_spider",
        face_id: "pincer_spider",
        name: "Pincer Spider",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Spider"],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "7a68cb966d965c4028cfe144a22dd6ce330bce4e5b68935fd0ef676d67a31144",
    },
    NormalIdentity {
        id: "rancorous_archaic",
        face_id: "rancorous_archaic",
        name: "Rancorous Archaic",
        cost: "{5}",
        mana_value: 5,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Creature", "Avatar"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "1d290bc0aa07df906bc0740fd899967767d5fc29c2bc145f755474e8c26f51b5",
    },
    NormalIdentity {
        id: "tajuru_stalwart",
        face_id: "tajuru_stalwart",
        name: "Tajuru Stalwart",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Elf", "Scout", "Ally"],
        power: Some(0),
        toughness: Some(1),
        fingerprint: "87583dbc178dadc43baefdcf2ad365d59ec319812fa4dd71706cde341bc278fb",
    },
    NormalIdentity {
        id: "skyrider_elf",
        face_id: "skyrider_elf",
        name: "Skyrider Elf",
        cost: "{X}{G}{U}",
        mana_value: 2,
        colors: &[Color::Green, Color::Blue],
        color_identity: &[Color::Blue, Color::Green],
        supertypes: &[],
        types: &["Creature", "Elf", "Warrior", "Ally"],
        power: Some(0),
        toughness: Some(0),
        fingerprint: "610e325d3fdcd20e3f7399e8fc38607e5b13eef37a5923ba97cf10025039859f",
    },
    NormalIdentity {
        id: "woodland_wanderer",
        face_id: "woodland_wanderer",
        name: "Woodland Wanderer",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Elemental"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "da91429c88b2fff7a161fe7c2e4f78cf87a053bc894f23ec58f631506667ae24",
    },
    NormalIdentity {
        id: "flameblade_adept",
        face_id: "flameblade_adept",
        name: "Flameblade Adept",
        cost: "{R}",
        mana_value: 1,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Jackal", "Warrior"],
        power: Some(1),
        toughness: Some(2),
        fingerprint: "6356bd40cd636e6a503004ed0f63482fa965aae10a0648e299c927151d39c13c",
    },
    NormalIdentity {
        id: "grisly_survivor",
        face_id: "grisly_survivor",
        name: "Grisly Survivor",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Minotaur", "Warrior"],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "b58cabb5af51965b3fb6a93b12d8ea993d21bd3a18593850ba25970a6e2f4caf",
    },
    NormalIdentity {
        id: "hekma_sentinels",
        face_id: "hekma_sentinels",
        name: "Hekma Sentinels",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Human", "Cleric"],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "f85a68db3244ce88bc81a62b7a0483081cb2d8cc60a3a34319ce4fd0fd5fce01",
    },
    NormalIdentity {
        id: "shadowstorm_vizier",
        face_id: "shadowstorm_vizier",
        name: "Shadowstorm Vizier",
        cost: "{U}{B}",
        mana_value: 2,
        colors: &[Color::Blue, Color::Black],
        color_identity: &[Color::Blue, Color::Black],
        supertypes: &[],
        types: &["Creature", "Human", "Cleric"],
        power: Some(1),
        toughness: Some(3),
        fingerprint: "7ecd84c4678dd5bb094d85bafe9b51432bec06f8ca3bb4621e6fe5b8ca711804",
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
fn q170_batch_identities_match_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q170_kicked_entry_counters_match_printed_shape() {
    struct Case {
        id: &'static str,
        kicker: &'static str,
        keywords: &'static [Keyword],
        line: u16,
    }
    let cases = [
        Case {
            id: "urborg_skeleton",
            kicker: "{3}",
            keywords: &[],
            line: 3,
        },
        Case {
            id: "kavu_aggressor",
            kicker: "{4}",
            keywords: &[],
            line: 3,
        },
        Case {
            id: "ardent_soldier",
            kicker: "{2}",
            keywords: &[Keyword::Vigilance],
            line: 3,
        },
        Case {
            id: "pincer_spider",
            kicker: "{3}",
            keywords: &[Keyword::Reach],
            line: 3,
        },
    ];
    for case in cases {
        let identity = NORMALS
            .iter()
            .find(|normal| normal.id == case.id)
            .unwrap_or_else(|| panic!("{}: identity", case.id));
        assert_identity(identity);
        let f = face(case.id);
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.targeting.is_none(), "{}", case.id);
        assert!(f.evasions.is_empty(), "{}", case.id);
        assert!(f.protections.is_empty(), "{}", case.id);
        assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
        let [group] = f.cast_cost_groups.as_slice() else {
            panic!("{}: exactly one cast-cost group", case.id);
        };
        assert_eq!(group.group_id.as_str(), "kicker", "{}", case.id);
        assert_eq!(
            group.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{}: kicker line",
            case.id
        );
        let [CastCostOptionDef::Mana {
            option_id,
            kind,
            cost,
            ..
        }] = group.options.as_slice()
        else {
            panic!("{}: one mana kicker option", case.id);
        };
        assert_eq!(option_id.as_str(), "kicker", "{}", case.id);
        assert_eq!(*kind, ManaCostChoiceKind::Kicker, "{}", case.id);
        assert_eq!(cost.to_string(), case.kicker, "{}: kicker fee", case.id);
        assert!(
            f.static_abilities.iter().any(|ability| {
                matches!(
                    &ability.definition,
                    StaticAbilityDef::EntersWithCounters {
                        affected: EntersWithCountersAffected::Self_,
                        counter: CounterKind::PlusOnePlusOne,
                        amount: Amount::Fixed(1),
                        cast_cost_condition: Some(receipt),
                        ..
                    } if receipt.group_id.as_str() == "kicker"
                        && receipt.option_id.as_str() == "kicker"
                        && ability.presentation
                            == AbilityPresentation::OracleLines(vec![case.line])
                )
            }),
            "{}: kicker-linked +1/+1 entry replacement",
            case.id
        );
    }

    let urborg = face("urborg_skeleton");
    assert!(urborg.static_abilities.iter().any(|ability| matches!(
        &ability.definition,
        StaticAbilityDef::EntersWithCounters {
            amount: Amount::Fixed(1),
            ..
        }
    )));
    let [regen] = urborg.activated_abilities.as_slice() else {
        panic!("Urborg Skeleton: one regenerate ability");
    };
    assert_eq!(
        regen.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        regen.costs.as_slice(),
        [AbilityCost::Mana(cost)] if cost.to_string() == "{B}"
    ));
    assert_eq!(
        regen.effect,
        [SpellEffectKind::Regenerate {
            subject: EffectSubject::Source,
        }]
    );
    assert!(regen.targeting.is_none());

    let kavu = face("kavu_aggressor");
    assert_eq!(kavu.static_abilities.len(), 2);
    assert!(kavu.static_abilities.iter().any(|ability| matches!(
        &ability.definition,
        StaticAbilityDef::SelfCombatRestriction { restriction, .. }
            if restriction.cant_block
                && ability.presentation == AbilityPresentation::OracleLines(vec![2])
    )));
}

#[test]
fn q170_converge_entry_counters_match_printed_shape() {
    struct Case {
        id: &'static str,
        keywords: &'static [Keyword],
        line: u16,
    }
    let cases = [
        Case {
            id: "rancorous_archaic",
            keywords: &[Keyword::Reach, Keyword::Trample],
            line: 2,
        },
        Case {
            id: "tajuru_stalwart",
            keywords: &[],
            line: 1,
        },
        Case {
            id: "skyrider_elf",
            keywords: &[Keyword::Flying],
            line: 2,
        },
        Case {
            id: "woodland_wanderer",
            keywords: &[Keyword::Vigilance, Keyword::Trample],
            line: 2,
        },
    ];
    for case in cases {
        let identity = NORMALS
            .iter()
            .find(|normal| normal.id == case.id)
            .unwrap_or_else(|| panic!("{}: identity", case.id));
        assert_identity(identity);
        let f = face(case.id);
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.targeting.is_none(), "{}", case.id);
        assert!(f.evasions.is_empty(), "{}", case.id);
        assert!(f.protections.is_empty(), "{}", case.id);
        assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
        let [entry] = f.static_abilities.as_slice() else {
            panic!("{}: one converge entry replacement", case.id);
        };
        assert_eq!(
            entry.presentation,
            AbilityPresentation::OracleLines(vec![case.line]),
            "{}: converge line",
            case.id
        );
        assert_eq!(
            entry.definition,
            StaticAbilityDef::EntersWithCounters {
                affected: EntersWithCountersAffected::Self_,
                counter: CounterKind::PlusOnePlusOne,
                amount: Amount::Count(CountExpression::ManaColorsSpentToCast),
                cast_cost_condition: None,
            },
            "{}: converge counter shape",
            case.id
        );
    }
}

#[test]
fn q170_cycle_discard_pump_matches_printed_shape() {
    struct Case {
        id: &'static str,
        line: u16,
        power: i32,
        toughness: i32,
        keywords: &'static [Keyword],
    }
    let cases = [
        Case {
            id: "flameblade_adept",
            line: 2,
            power: 1,
            toughness: 0,
            keywords: &[Keyword::Menace],
        },
        Case {
            id: "grisly_survivor",
            line: 1,
            power: 2,
            toughness: 0,
            keywords: &[],
        },
        Case {
            id: "hekma_sentinels",
            line: 1,
            power: 1,
            toughness: 1,
            keywords: &[],
        },
        Case {
            id: "shadowstorm_vizier",
            line: 2,
            power: 1,
            toughness: 1,
            keywords: &[Keyword::Flying],
        },
    ];
    for case in cases {
        let identity = NORMALS
            .iter()
            .find(|normal| normal.id == case.id)
            .unwrap_or_else(|| panic!("{}: identity", case.id));
        assert_identity(identity);
        let f = face(case.id);
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.targeting.is_none(), "{}", case.id);
        assert!(f.evasions.is_empty(), "{}", case.id);
        assert!(f.protections.is_empty(), "{}", case.id);
        assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("{}: one discard trigger", case.id);
        };
        assert_eq!(trigger.ability_id.as_str(), "triggered_01", "{}", case.id);
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![case.line]),
            "{}: trigger line",
            case.id
        );
        assert_eq!(
            trigger.trigger,
            TriggerCondition::WheneverPlayerDiscardsCard {
                player: CastTriggerPlayer::Controller,
                filter: None,
            },
            "{}: controller discard trigger",
            case.id
        );
        assert!(trigger.targeting.is_none(), "{}", case.id);
        assert!(!trigger.may, "{}", case.id);
        assert!(trigger.program.is_none(), "{}", case.id);
        assert_eq!(
            trigger.effect,
            [SpellEffectKind::PumpTarget {
                power: case.power,
                toughness: case.toughness,
                scale: None,
                subject: EffectSubject::Source,
            }],
            "{}: printed self pump",
            case.id
        );
    }
}

#[test]
fn q170_cards_fingerprint_match_pinned_oracle_text() {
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
