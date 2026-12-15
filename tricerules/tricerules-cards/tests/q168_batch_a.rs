//! Registry conformance for the queue-v168 cohorts.
//!
//! * `q168-01-graveyard-creature-reduction`: Ghoultree, Writhing Necromass, Overwhelming Remorse.
//! * `q168-02-threshold-mystics`: Mystic Zealot, Mystic Crusader, Mystic Enforcer, Mystic Penitent.
//! * `q168-03-team-pump-trample`: Overcome, Spectral Hunt-Caller, Earthshaker Giant.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, Cohort, CohortAggregate, CountExpression, CreatureScopeController,
    EffectSubject, GameCondition, Keyword, PermanentTypeFilter, ProtectionQuality,
    RelativePlayerSet, SpellCostModifier, SpellEffectKind, StaticAbilityDef, TargetKind,
    TriggerCondition,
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
        id: "ghoultree",
        face_id: "ghoultree",
        name: "Ghoultree",
        cost: "{7}{G}",
        mana_value: 8,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Zombie", "Treefolk"],
        power: Some(10),
        toughness: Some(10),
        fingerprint: "95c1ffec0322b7dc9659ea14d9b500194e5a151baea21af3406c59d82a709e99",
    },
    NormalIdentity {
        id: "writhing_necromass",
        face_id: "writhing_necromass",
        name: "Writhing Necromass",
        cost: "{6}{B}",
        mana_value: 7,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Zombie", "Giant"],
        power: Some(5),
        toughness: Some(5),
        fingerprint: "089f9b2881fd0c1c2f98a6c006f7df34383757a8f6f9fde260c3410a621c987d",
    },
    NormalIdentity {
        id: "overwhelming_remorse",
        face_id: "overwhelming_remorse",
        name: "Overwhelming Remorse",
        cost: "{4}{B}",
        mana_value: 5,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "17bf5da645a8d5aec07af2fc635ef4f1bcc1f1f3edf8a78c38e26742e9af7c0c",
    },
    NormalIdentity {
        id: "mystic_zealot",
        face_id: "mystic_zealot",
        name: "Mystic Zealot",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Nomad", "Mystic"],
        power: Some(2),
        toughness: Some(4),
        fingerprint: "e97e416f27a0b2a0c137d1f0717faab6bb3f0728f55a15179d304f1cdb51efa6",
    },
    NormalIdentity {
        id: "mystic_crusader",
        face_id: "mystic_crusader",
        name: "Mystic Crusader",
        cost: "{1}{W}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Nomad", "Mystic"],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "b776ea37c4cda373919484be67a0869ec1157308662321a77300f745fe24a4ae",
    },
    NormalIdentity {
        id: "mystic_enforcer",
        face_id: "mystic_enforcer",
        name: "Mystic Enforcer",
        cost: "{2}{G}{W}",
        mana_value: 4,
        colors: &[Color::Green, Color::White],
        color_identity: &[Color::White, Color::Green],
        supertypes: &[],
        types: &["Creature", "Human", "Nomad", "Mystic"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "d39838237b973d5ec860db319c48d34f94b14d474e64421694cb53cf7d63c826",
    },
    NormalIdentity {
        id: "mystic_penitent",
        face_id: "mystic_penitent",
        name: "Mystic Penitent",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Nomad", "Mystic"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "cff2cd4dba9cee9244e9f7406a7ed8b8c3aec2df8f0220ccd40dd52b8371678e",
    },
    NormalIdentity {
        id: "overcome",
        face_id: "overcome",
        name: "Overcome",
        cost: "{3}{G}{G}",
        mana_value: 5,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "8561e53f6355a6ddb526124fee67f08593ed8d5ee43cbd27a204124cc87ba608",
    },
    NormalIdentity {
        id: "spectral_hunt-caller",
        face_id: "spectral_hunt_caller",
        name: "Spectral Hunt-Caller",
        cost: "{4}{G}",
        mana_value: 5,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Wolf", "Spirit"],
        power: Some(4),
        toughness: Some(4),
        fingerprint: "1b35ed989cee4f76dcb3261e3aa786909363044383e5a7a833b3fd71e42f713a",
    },
    NormalIdentity {
        id: "earthshaker_giant",
        face_id: "earthshaker_giant",
        name: "Earthshaker Giant",
        cost: "{4}{G}{G}",
        mana_value: 6,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Giant", "Druid"],
        power: Some(6),
        toughness: Some(6),
        fingerprint: "5c5da258a7eda508720c2889633c0d95098de81fef4a85c213964425c8159fb0",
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
fn q168_batch_identities_match_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q168_graveyard_creature_reduction_matches_printed_shape() {
    for case in &NORMALS[0..3] {
        assert_identity(case);
        let f = face(case.id);
        assert!(matches!(
            f.cost_modifiers.as_slice(),
            [SpellCostModifier::GenericReduction { amount: Amount::Count(count) }]
                if format!("{count:?}").contains("Graveyard")
                    && format!("{count:?}").contains("Creature")
                    && format!("{count:?}").contains("owners: Controller")
                    && !format!("{count:?}").contains("owners: All")
        ));
        assert!(f.keywords.contains(&Keyword::Deathtouch) == (case.id == "writhing_necromass"));
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.spell_program.is_none(), "{}", case.id);
    }

    let ghoultree = face("ghoultree");
    assert!(ghoultree.spell_effect.is_empty());
    assert!(ghoultree.targeting.is_none());
    assert_eq!((ghoultree.power, ghoultree.toughness), (Some(10), Some(10)));

    let necromass = face("writhing_necromass");
    assert_eq!(necromass.keywords, [Keyword::Deathtouch]);
    assert_eq!((necromass.power, necromass.toughness), (Some(5), Some(5)));
    assert!(necromass.spell_effect.is_empty());

    let remorse = face("overwhelming_remorse");
    assert!(remorse.keywords.is_empty());
    assert!(matches!(
        remorse.spell_effect.as_slice(),
        [SpellEffectKind::Exile {
            subject: EffectSubject::Chosen(filter),
            ..
        }] if filter.kind == TargetKind::AnyPermanent
            && filter.permanent_types
                == [
                    PermanentTypeFilter::Creature,
                    PermanentTypeFilter::Planeswalker,
                ]
    ));
    let targeting = remorse.targeting.as_ref().expect("targeting");
    let [group] = targeting.groups.as_slice() else {
        panic!("overwhelming_remorse: one target group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(group.effect_indices, [0]);
}

#[test]
fn q168_threshold_mystics_match_printed_shape() {
    const BLACK: ProtectionQuality = ProtectionQuality::Color(Color::Black);
    const RED: ProtectionQuality = ProtectionQuality::Color(Color::Red);
    struct Case {
        id: &'static str,
        static_line: u16,
        delta: i32,
        protections: &'static [ProtectionQuality],
        vigilance: bool,
    }
    let cases = [
        Case {
            id: "mystic_zealot",
            static_line: 1,
            delta: 1,
            protections: &[],
            vigilance: false,
        },
        Case {
            id: "mystic_crusader",
            static_line: 2,
            delta: 1,
            protections: &[BLACK, RED],
            vigilance: false,
        },
        Case {
            id: "mystic_enforcer",
            static_line: 2,
            delta: 3,
            protections: &[BLACK],
            vigilance: false,
        },
        Case {
            id: "mystic_penitent",
            static_line: 2,
            delta: 1,
            protections: &[],
            vigilance: true,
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
        assert_eq!(
            f.keywords.contains(&Keyword::Vigilance),
            case.vigilance,
            "{}: printed Vigilance",
            case.id
        );
        assert!(!f.keywords.contains(&Keyword::Flying), "{}", case.id);
        assert_eq!(f.protections.as_slice(), case.protections, "{}", case.id);
        let [ability] = f.static_abilities.as_slice() else {
            panic!("{}: one static ability", case.id);
        };
        assert_eq!(ability.ability_id.as_str(), "static_01", "{}", case.id);
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![case.static_line]),
            "{}",
            case.id
        );
        assert!(ability.condition.is_none(), "{}", case.id);
        match &ability.definition {
            StaticAbilityDef::ConditionalSelfModifier {
                condition:
                    GameCondition::Quantity {
                        count:
                            CountExpression::Cohort {
                                cohort: Cohort::Graveyard { owners, filter },
                                aggregate: CohortAggregate::Count,
                            },
                        min: Some(7),
                        max: None,
                    },
                delta_power,
                delta_toughness,
                base_power: None,
                base_toughness: None,
                keywords,
                ..
            } => {
                assert_eq!(*owners, RelativePlayerSet::Controller, "{}", case.id);
                assert!(filter.is_none(), "{}", case.id);
                assert_eq!(
                    (*delta_power, *delta_toughness),
                    (case.delta, case.delta),
                    "{}: printed threshold bonus",
                    case.id
                );
                assert_eq!(
                    keywords.as_slice(),
                    [Keyword::Flying],
                    "{}: threshold grants flying",
                    case.id
                );
            }
            other => panic!(
                "{}: expected threshold self modifier, got {other:?}",
                case.id
            ),
        }
    }
}

fn assert_team_pump_filter(
    filter: &tricerules_cards::primitives::CreatureScopeFilter,
    exclude_self: bool,
    label: &str,
) {
    assert_eq!(
        filter.controller,
        Some(CreatureScopeController::YouControl),
        "{label}: creatures you control"
    );
    assert_eq!(filter.exclude_self, exclude_self, "{label}: self scope");
}

#[test]
fn q168_team_pump_trample_matches_printed_shape() {
    for case in &NORMALS[7..10] {
        assert_identity(case);
        let f = face(case.id);
        assert_eq!(
            f.keywords.contains(&Keyword::Trample),
            case.id == "earthshaker_giant",
            "{}: printed Trample",
            case.id
        );
        assert!(f.targeting.is_none(), "{}: no targets", case.id);
        assert!(f.spell_program.is_none(), "{}", case.id);
    }

    let overcome = face("overcome");
    assert!(overcome.activated_abilities.is_empty());
    assert!(overcome.triggered_abilities.is_empty());
    assert!(overcome.static_abilities.is_empty());
    assert_eq!(overcome.spell_effect.len(), 2);
    assert!(matches!(
        overcome.spell_effect[0],
        SpellEffectKind::PumpAll {
            power: 2,
            toughness: 2,
            scale: None,
            ref filter,
        } if {
            assert_team_pump_filter(filter, false, "overcome pump");
            true
        }
    ));
    assert!(matches!(
        overcome.spell_effect[1],
        SpellEffectKind::GrantKeywordsAll {
            ref filter,
            ref keywords,
        } if {
            assert_team_pump_filter(filter, false, "overcome trample");
            keywords == &vec![Keyword::Trample]
        }
    ));

    let caller = face("spectral_hunt-caller");
    assert!(caller.spell_effect.is_empty());
    assert!(caller.triggered_abilities.is_empty());
    assert!(caller.static_abilities.is_empty());
    let [ability] = caller.activated_abilities.as_slice() else {
        panic!("spectral_hunt-caller: one activated ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(
        matches!(ability.costs.as_slice(), [AbilityCost::Mana(cost)] if cost.to_string() == "{5}{G}"),
        "spectral_hunt-caller: {{5}}{{G}}"
    );
    assert_eq!(ability.effect.len(), 2);
    assert!(matches!(
        ability.effect[0],
        SpellEffectKind::PumpAll {
            power: 1,
            toughness: 1,
            scale: None,
            ref filter,
        } if {
            assert_team_pump_filter(filter, false, "spectral_hunt-caller pump");
            true
        }
    ));
    assert!(matches!(
        ability.effect[1],
        SpellEffectKind::GrantKeywordsAll {
            ref filter,
            ref keywords,
        } if {
            assert_team_pump_filter(filter, false, "spectral_hunt-caller trample");
            keywords == &vec![Keyword::Trample]
        }
    ));

    let giant = face("earthshaker_giant");
    assert_eq!(giant.keywords, [Keyword::Trample]);
    assert!(giant.spell_effect.is_empty());
    assert!(giant.activated_abilities.is_empty());
    assert!(giant.static_abilities.is_empty());
    let [trigger] = giant.triggered_abilities.as_slice() else {
        panic!("earthshaker_giant: one trigger");
    };
    assert_eq!(trigger.ability_id.as_str(), "triggered_01");
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(trigger.targeting.is_none());
    assert_eq!(trigger.effect.len(), 2);
    assert!(matches!(
        trigger.effect[0],
        SpellEffectKind::PumpAll {
            power: 3,
            toughness: 3,
            scale: None,
            ref filter,
        } if {
            assert_team_pump_filter(filter, true, "earthshaker_giant pump");
            true
        }
    ));
    assert!(matches!(
        trigger.effect[1],
        SpellEffectKind::GrantKeywordsAll {
            ref filter,
            ref keywords,
        } if {
            assert_team_pump_filter(filter, true, "earthshaker_giant trample");
            keywords == &vec![Keyword::Trample]
        }
    ));
}

#[test]
fn q168_cards_fingerprint_match_pinned_oracle_text() {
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
