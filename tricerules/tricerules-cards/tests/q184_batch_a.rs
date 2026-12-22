#![allow(unused_imports)]
//! Registry conformance for the queue-v184 three-family batch:
//!
//! * `q184-01-attack-flying-grant`: Trained Condor, Heavenly Qilin, Trusted Pegasus,
//!   Roc Charger.
//! * `q184-02-dies-simple-effects`: Tattered Mummy, Blistergrub, Sell-Sword Brute,
//!   Smoldering Efreet, Youthful Scholar, Bogardan Firefiend, Infectious Host.
//! * `q184-03-etb-team-pump-and-keywords`: Viashino Firstblade, Minotaur Skullcleaver,
//!   Dawnfeather Eagle, Angel of the Dawn, Drogskol Shieldmate, Loxodon Sergeant,
//!   Thundering Ceratok.
//!
//! Every name, cost, type line, color, mana value and fingerprint below is printed data from the
//! pinned Scryfall bulk or the printed Oracle text, never a value read back from the definition
//! under test.
use tricerules_cards::primitives::{
    Amount, CombatRole, CreatureScopeController, EffectSubject, Evasion, LifeAmount,
    PlayerRecipient, SpellEffectKind, TargetController, TargetKind, TargetObjectExclusion,
    TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Keyword, Layout, ManaCost,
};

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

struct NormalIdentity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    colors: &'static [Color],
    color_identity: &'static [Color],
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    triggers: usize,
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "trained_condor",
        face_id: "trained_condor",
        name: "Trained Condor",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Creature", "Bird"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[Keyword::Flying],
        triggers: 1,
        fingerprint: "6aeb86c052cdb49e700fc06082a3aa43ddfd398bdc868074b65264db837aff7b",
    },
    NormalIdentity {
        id: "heavenly_qilin",
        face_id: "heavenly_qilin",
        name: "Heavenly Qilin",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Kirin"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Flying],
        triggers: 1,
        fingerprint: "c8c32aa9ff3a6d2ee81fa632da1494529b044d1ea5e4981c12e5c8934a259e41",
    },
    NormalIdentity {
        id: "trusted_pegasus",
        face_id: "trusted_pegasus",
        name: "Trusted Pegasus",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Pegasus"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Flying],
        triggers: 1,
        fingerprint: "4b4c21c1ceec915ad5f68a97f0459f9a54a8a76491c19b26c36cf373050e4a35",
    },
    NormalIdentity {
        id: "roc_charger",
        face_id: "roc_charger",
        name: "Roc Charger",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Bird"],
        power: Some(1),
        toughness: Some(3),
        keywords: &[Keyword::Flying],
        triggers: 1,
        fingerprint: "39e8e3cdb96977c054d8d5a5bc7638cc253d72e455343fb9e8c77b6b50d88dee",
    },
    NormalIdentity {
        id: "tattered_mummy",
        face_id: "tattered_mummy",
        name: "Tattered Mummy",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Zombie", "Jackal"],
        power: Some(1),
        toughness: Some(2),
        keywords: &[],
        triggers: 1,
        fingerprint: "d2e5cc27711f9171f4cc29caf2b25cd10c479fb569288ff2a9fbd619ca38b5d7",
    },
    NormalIdentity {
        id: "blistergrub",
        face_id: "blistergrub",
        name: "Blistergrub",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Phyrexian", "Horror"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        triggers: 1,
        fingerprint: "4fb1607d82ddc613e25d642cb02b61422c73e38fe00b61c2f20f0596824a9746",
    },
    NormalIdentity {
        id: "sell-sword_brute",
        face_id: "sell_sword_brute",
        name: "Sell-Sword Brute",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Creature", "Human", "Mercenary"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        triggers: 1,
        fingerprint: "8da8e1a65688a4e30d3a017a0dedbf5b548b7c531901974d66a96b832c55f691",
    },
    NormalIdentity {
        id: "smoldering_efreet",
        face_id: "smoldering_efreet",
        name: "Smoldering Efreet",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Creature", "Efreet", "Monk"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        triggers: 1,
        fingerprint: "8da8e1a65688a4e30d3a017a0dedbf5b548b7c531901974d66a96b832c55f691",
    },
    NormalIdentity {
        id: "youthful_scholar",
        face_id: "youthful_scholar",
        name: "Youthful Scholar",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Creature", "Human", "Wizard"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        triggers: 1,
        fingerprint: "a0368119fd0dfbc0ba70bb686291e2ca67e3477390291baf85e165f8cb6ac2d7",
    },
    NormalIdentity {
        id: "bogardan_firefiend",
        face_id: "bogardan_firefiend",
        name: "Bogardan Firefiend",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Creature", "Elemental", "Spirit"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[],
        triggers: 1,
        fingerprint: "193e62a6e28a4d4f2612373d5f203583d4633a5d57f859bffc331cb635aa1165",
    },
    NormalIdentity {
        id: "infectious_host",
        face_id: "infectious_host",
        name: "Infectious Host",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Zombie"],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        triggers: 1,
        fingerprint: "a55e1bbeb478e8bcba5735622c26fa9a83816ff5f5328c14116cee0c174917bc",
    },
    NormalIdentity {
        id: "viashino_firstblade",
        face_id: "viashino_firstblade",
        name: "Viashino Firstblade",
        cost: "{1}{R}{W}",
        mana_value: 3,
        colors: &[Color::Red, Color::White],
        color_identity: &[Color::White, Color::Red],
        types: &["Creature", "Lizard", "Soldier"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Haste],
        triggers: 1,
        fingerprint: "4aebe3f17e888cf69e7bd9bc77976451b4560742f481aa6366d7a92665df5fcf",
    },
    NormalIdentity {
        id: "minotaur_skullcleaver",
        face_id: "minotaur_skullcleaver",
        name: "Minotaur Skullcleaver",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Creature", "Minotaur", "Berserker"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Haste],
        triggers: 1,
        fingerprint: "f5137cb1e0dd9df65dea83a3a93f07ae110f6f5eabb8727d753cf3172550e969",
    },
    NormalIdentity {
        id: "dawnfeather_eagle",
        face_id: "dawnfeather_eagle",
        name: "Dawnfeather Eagle",
        cost: "{4}{W}",
        mana_value: 5,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Bird"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[Keyword::Flying],
        triggers: 1,
        fingerprint: "53a7cb87e8979d0d3c73818e57fc53bdb8de0787617c5a70a00a182bce5887af",
    },
    NormalIdentity {
        id: "angel_of_the_dawn",
        face_id: "angel_of_the_dawn",
        name: "Angel of the Dawn",
        cost: "{4}{W}",
        mana_value: 5,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Angel"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[Keyword::Flying],
        triggers: 1,
        fingerprint: "53a7cb87e8979d0d3c73818e57fc53bdb8de0787617c5a70a00a182bce5887af",
    },
    NormalIdentity {
        id: "drogskol_shieldmate",
        face_id: "drogskol_shieldmate",
        name: "Drogskol Shieldmate",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Spirit", "Soldier"],
        power: Some(2),
        toughness: Some(3),
        keywords: &[Keyword::Flash],
        triggers: 1,
        fingerprint: "a299aa255550ab5792c3facc902e050525078cdc570976a9e1f06177a855aa90",
    },
    NormalIdentity {
        id: "loxodon_sergeant",
        face_id: "loxodon_sergeant",
        name: "Loxodon Sergeant",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Elephant", "Soldier"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[Keyword::Vigilance],
        triggers: 1,
        fingerprint: "cd9ca02db52b1668595101ed8aa191c259c33b41fb1da368558fa8cfbfc392a1",
    },
    NormalIdentity {
        id: "thundering_ceratok",
        face_id: "thundering_ceratok",
        name: "Thundering Ceratok",
        cost: "{4}{G}",
        mana_value: 5,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Rhino"],
        power: Some(4),
        toughness: Some(5),
        keywords: &[Keyword::Trample],
        triggers: 1,
        fingerprint: "2f5b3453db5949ec051c1f4d267842e0b80f2bbf1f5b0fd7c915c7ce6cedda9b",
    },
];

fn assert_identity(case: &NormalIdentity) {
    let card = definition(case.id);
    assert_eq!(card.name, case.name, "{}: name", case.id);
    assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
    assert_eq!(card.face_count(), 1, "{}: single face", case.id);
    let f = face(case.id);
    assert_eq!(f.face_id.as_str(), case.face_id, "{}: face id", case.id);
    assert_eq!(f.name, case.name, "{}: face name", case.id);
    assert_eq!(f.mana_cost, cost(case.cost), "{}: printed cost", case.id);
    assert_eq!(
        f.mana_cost.mana_value(),
        case.mana_value,
        "{}: mana value",
        case.id
    );
    assert_eq!(f.colors(), case.colors, "{}: colors", case.id);
    assert_eq!(
        card.color_identity(),
        case.color_identity,
        "{}: color identity",
        case.id
    );
    assert!(f.supertypes.is_empty(), "{}: no supertypes", case.id);
    assert_eq!(f.types, case.types, "{}: types", case.id);
    assert_eq!(f.power, case.power, "{}: power", case.id);
    assert_eq!(f.toughness, case.toughness, "{}: toughness", case.id);
    assert_eq!(f.keywords, case.keywords, "{}: keywords", case.id);
    assert_eq!(
        f.triggered_abilities.len(),
        case.triggers,
        "{}: triggers",
        case.id
    );
    assert!(
        f.activated_abilities.is_empty(),
        "{}: no activated abilities",
        case.id
    );
    assert!(
        f.static_abilities.is_empty(),
        "{}: no static abilities",
        case.id
    );
    assert!(
        f.characteristic_defining_abilities.is_empty(),
        "{}: no CDA",
        case.id
    );
    assert!(f.spell_effect.is_empty(), "{}: no spell effect", case.id);
    assert!(f.spell_program.is_none(), "{}: no spell program", case.id);
    assert!(f.modal_spell.is_none(), "{}: no modal spell", case.id);
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: name resolution",
        case.id
    );
}

#[test]
fn q184_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

struct AttackFlyingShape {
    id: &'static str,
    another_controlled: bool,
}

const ATTACK_FLYING: &[AttackFlyingShape] = &[
    AttackFlyingShape {
        id: "trained_condor",
        another_controlled: true,
    },
    AttackFlyingShape {
        id: "heavenly_qilin",
        another_controlled: true,
    },
    AttackFlyingShape {
        id: "trusted_pegasus",
        another_controlled: false,
    },
    AttackFlyingShape {
        id: "roc_charger",
        another_controlled: false,
    },
];

#[test]
fn q184_attack_flying_cards_match_printed_shapes() {
    for case in ATTACK_FLYING {
        let f = face(case.id);
        assert_eq!(f.keywords, [Keyword::Flying], "{}: printed flying", case.id);
        let [ability] = f.triggered_abilities.as_slice() else {
            panic!("{}: one triggered ability", case.id);
        };
        assert_eq!(ability.ability_id.as_str(), "triggered_01", "{}", case.id);
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{}",
            case.id
        );
        assert_eq!(
            ability.trigger,
            TriggerCondition::WheneverSelfAttacks {
                minimum_other_attackers: 0,
                first_time_each_turn: false
            },
            "{}: printed attack trigger",
            case.id
        );
        assert!(!ability.may, "{}", case.id);
        let [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Chosen(filter),
            keywords,
        }] = ability.effect.as_slice()
        else {
            panic!("{}: one chosen keyword grant", case.id);
        };
        assert_eq!(keywords, &[Keyword::Flying], "{}: grants flying", case.id);
        assert_eq!(filter.kind, TargetKind::Creature, "{}", case.id);
        if case.another_controlled {
            assert_eq!(filter.controller, TargetController::You, "{}", case.id);
            assert_eq!(filter.combat_role, None, "{}", case.id);
            assert!(filter.excluded_keywords.is_empty(), "{}", case.id);
            assert!(
                filter
                    .excluded_objects
                    .contains(&TargetObjectExclusion::Source),
                "{}: another excludes the source",
                case.id
            );
        } else {
            assert_eq!(
                filter.combat_role,
                Some(CombatRole::Attacking),
                "{}: target must be attacking",
                case.id
            );
            assert_eq!(
                filter.excluded_keywords,
                vec![Keyword::Flying],
                "{}: target must lack flying",
                case.id
            );
            assert_eq!(filter.controller, TargetController::Any, "{}", case.id);
        }
        let targeting = ability.targeting.as_ref().expect("one target group");
        let [group] = targeting.groups.as_slice() else {
            panic!("{}: one group", case.id);
        };
        assert_eq!((group.min, group.max), (1, 1), "{}", case.id);
        assert_eq!(group.effect_indices, [0], "{}", case.id);
    }
}

#[test]
fn q184_dies_simple_cards_match_printed_shapes() {
    for (id, line, expected) in [
        ("tattered_mummy", 1, "opponents"),
        ("blistergrub", 2, "opponents"),
        ("sell-sword_brute", 1, "you"),
        ("smoldering_efreet", 1, "you"),
        ("youthful_scholar", 1, "draw"),
        ("bogardan_firefiend", 1, "creature"),
        ("infectious_host", 1, "player"),
    ] {
        let f = face(id);
        assert!(f.keywords.is_empty(), "{id}: no Keyword entries");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.spell_effect.is_empty(), "{id}");
        let [ability] = f.triggered_abilities.as_slice() else {
            panic!("{id}: one triggered ability");
        };
        assert_eq!(ability.ability_id.as_str(), "triggered_01", "{id}");
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![line]),
            "{id}"
        );
        assert_eq!(ability.trigger, TriggerCondition::WhenSelfDies, "{id}");
        assert!(!ability.may, "{id}");
        match expected {
            "opponents" => {
                assert!(
                    matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::LoseLife {
                            amount: LifeAmount::Fixed(2),
                            who: PlayerRecipient::EachOpponent,
                        }]
                    ),
                    "{id}: each opponent loses 2"
                );
                assert!(ability.targeting.is_none(), "{id}: untargeted");
            }
            "you" => {
                assert!(
                    matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::DamagePlayer {
                            amount: Amount::Fixed(2),
                            who: PlayerRecipient::Controller,
                        }]
                    ),
                    "{id}: deals 2 damage to its controller"
                );
                assert!(ability.targeting.is_none(), "{id}: untargeted");
            }
            "draw" => {
                assert!(
                    matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::Draw {
                            who: PlayerRecipient::Controller,
                            count: Amount::Fixed(2),
                        }]
                    ),
                    "{id}: controller draws two"
                );
                assert!(ability.targeting.is_none(), "{id}: untargeted");
            }
            "creature" => {
                assert!(
                    matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::DamageTarget { amount: Amount::Fixed(2), target }]
                            if target.kind == TargetKind::Creature
                    ),
                    "{id}: deals 2 damage to target creature"
                );
                assert_targeting_one_group(ability, id);
            }
            "player" => {
                assert!(
                    matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::TargetPlayerLosesLife { amount: 2, target }]
                            if target.kind == TargetKind::AnyPlayer
                    ),
                    "{id}: target player loses 2"
                );
                assert_targeting_one_group(ability, id);
            }
            _ => unreachable!(),
        }
    }
    assert_eq!(
        face("blistergrub").evasions,
        vec![Evasion::Landwalk {
            land_subtype: "Swamp".into()
        }],
        "blistergrub: printed Swampwalk"
    );
}

fn assert_targeting_one_group(ability: &tricerules_cards::TriggeredAbilityDef, id: &str) {
    let targeting = ability
        .targeting
        .as_ref()
        .unwrap_or_else(|| panic!("{id}: targeting"));
    let [group] = targeting.groups.as_slice() else {
        panic!("{id}: one target group");
    };
    assert_eq!((group.min, group.max), (1, 1), "{id}");
    assert_eq!(group.effect_indices, [0], "{id}");
}

#[test]
fn q184_etb_team_cards_match_printed_shapes() {
    for (id, line) in [
        ("viashino_firstblade", 2),
        ("minotaur_skullcleaver", 2),
        ("dawnfeather_eagle", 2),
        ("angel_of_the_dawn", 2),
        ("drogskol_shieldmate", 2),
        ("loxodon_sergeant", 2),
        ("thundering_ceratok", 2),
    ] {
        let f = face(id);
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.spell_effect.is_empty(), "{id}");
        let [ability] = f.triggered_abilities.as_slice() else {
            panic!("{id}: one triggered ability");
        };
        assert_eq!(ability.ability_id.as_str(), "triggered_01", "{id}");
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![line]),
            "{id}"
        );
        assert_eq!(
            ability.trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{id}"
        );
        assert!(!ability.may, "{id}");
        assert!(ability.targeting.is_none(), "{id}: untargeted");
        match id {
            "viashino_firstblade" | "minotaur_skullcleaver" => {
                let expected = if id == "viashino_firstblade" {
                    (2, 2)
                } else {
                    (2, 0)
                };
                assert!(
                    matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::PumpTarget {
                            power: p,
                            toughness: t,
                            scale: None,
                            subject: EffectSubject::Source,
                        }] if (*p, *t) == expected
                    ),
                    "{id}: self pump {expected:?}"
                );
            }
            "dawnfeather_eagle" | "angel_of_the_dawn" => {
                assert_eq!(ability.effect.len(), 2, "{id}");
                let SpellEffectKind::PumpAll {
                    filter,
                    power,
                    toughness,
                    ..
                } = &ability.effect[0]
                else {
                    panic!("{id}: team pump");
                };
                assert_eq!((*power, *toughness), (1, 1), "{id}");
                assert_eq!(
                    filter.controller,
                    Some(CreatureScopeController::YouControl),
                    "{id}"
                );
                assert!(!filter.exclude_self, "{id}: includes the source");
                let SpellEffectKind::GrantKeywordsAll {
                    filter: keyword_filter,
                    keywords,
                } = &ability.effect[1]
                else {
                    panic!("{id}: team keyword grant");
                };
                assert_eq!(keywords, &[Keyword::Vigilance], "{id}");
                assert_eq!(
                    keyword_filter.controller,
                    Some(CreatureScopeController::YouControl),
                    "{id}"
                );
                assert!(!keyword_filter.exclude_self, "{id}");
            }
            "drogskol_shieldmate" => {
                assert!(
                    matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::PumpAll { filter, power: 0, toughness: 1, .. }]
                            if filter.controller == Some(CreatureScopeController::YouControl)
                                && filter.exclude_self
                    ),
                    "{id}: other controlled creatures get +0/+1"
                );
            }
            "loxodon_sergeant" | "thundering_ceratok" => {
                let expected = if id == "loxodon_sergeant" {
                    Keyword::Vigilance
                } else {
                    Keyword::Trample
                };
                assert!(
                    matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::GrantKeywordsAll { filter, keywords }]
                            if filter.controller == Some(CreatureScopeController::YouControl)
                                && filter.exclude_self
                                && keywords == &[expected]
                    ),
                    "{id}: other controlled creatures gain {expected:?}"
                );
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn q184_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
