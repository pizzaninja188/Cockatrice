#![allow(unused_imports)]
//! Registry conformance for the queue-v198 three-family batch:
//!
//! * `q198-01-station-spacecraft`: Class-F Shuttlecraft, Enterprise NX-01,
//!   Suurok-Class Science Vessel, Oberth-Class Starship.
//! * `q198-02-warp-creatures`: Nova Hellkite, Mechanozoa, Memorial Team Leader,
//!   Weftstalker Ardent.
//! * `q198-03-split-spells`: Spite // Malice, Dead // Gone, Status // Statue.
//!
//! Every name, cost, type line, color, mana value, body, effect and fingerprint below is
//! printed data from the pinned Scryfall bulk or printed Oracle text, never a value read back
//! from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, CardResultAction, CardResultFilter,
    CardResultSource, CardTypeFilter, CastTriggerPlayer, CountExpression, CounterKind,
    CreatureScopeController, CreatureScopeFilter, EffectSubject, GameCondition, Keyword,
    ObjectCharacteristic, ObjectFilter, ObjectPaymentConstraint, PermanentEventFilter,
    PermanentTypeFilter, PlayerRecipient, RelativePlayerSet, SearchDestination, SpellEffectKind,
    StaticAbilityDef, TargetController, TargetKind, TriggerCondition, TypeLineAddition,
    ZoneCardFilter,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Layout, ManaCost,
};

fn fingerprint_rows(id: &str) -> Vec<Vec<&'static str>> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let rows: Vec<Vec<&'static str>> = fingerprints
        .lines()
        .filter(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .map(|line| line.split('\t').collect())
        .collect();
    assert!(!rows.is_empty(), "{id}: missing fingerprint rows");
    for row in &rows {
        assert_eq!(row.len(), 5, "{id}: fingerprint row shape");
    }
    rows
}

fn fingerprint_row(id: &str) -> Vec<&'static str> {
    let mut rows = fingerprint_rows(id);
    assert_eq!(rows.len(), 1, "{id}: single-face fingerprint row");
    rows.pop().expect("one row")
}

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

fn split_face(id: &str, index: usize) -> &'static CardFace {
    &definition(id).faces[index]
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
    supertypes: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "class-f_shuttlecraft",
        face_id: "class_f_shuttlecraft",
        name: "Class-F Shuttlecraft",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        types: &["Artifact", "Spacecraft"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(4),
        keywords: &[],
        fingerprint: "43380e9ba73fb8e8b08a4b75ad5af9fe46de252c1d41902fe85b5d36c40cd48f",
    },
    NormalIdentity {
        id: "enterprise_nx-01",
        face_id: "enterprise_nx_01",
        name: "Enterprise NX-01",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Artifact", "Spacecraft"],
        supertypes: &["Legendary"],
        power: Some(4),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "6bd78d22077bf0faace7ad86ce012754c39ea30f5316b60b96df1cd350325791",
    },
    NormalIdentity {
        id: "suurok-class_science_vessel",
        face_id: "suurok_class_science_vessel",
        name: "Suurok-Class Science Vessel",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Artifact", "Spacecraft"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "57ec191643acacaa8cf9151f2840a00165e48a84148f172ab76187dfde9f9bc1",
    },
    NormalIdentity {
        id: "oberth-class_starship",
        face_id: "oberth_class_starship",
        name: "Oberth-Class Starship",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Artifact", "Spacecraft"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "82a91b74b40ae32d8a454339681ce8b6f3c64662e84bfec07120e6b8afe6d4ff",
    },
    NormalIdentity {
        id: "nova_hellkite",
        face_id: "nova_hellkite",
        name: "Nova Hellkite",
        cost: "{3}{R}{R}",
        mana_value: 5,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Creature", "Dragon"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(5),
        keywords: &[Keyword::Flying, Keyword::Haste],
        fingerprint: "3dd0d2b1c1763a5528a78bc580442893bb067f648bc1cacf8e834c632b5293b8",
    },
    NormalIdentity {
        id: "mechanozoa",
        face_id: "mechanozoa",
        name: "Mechanozoa",
        cost: "{4}{U}{U}",
        mana_value: 6,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Artifact", "Creature", "Robot", "Jellyfish"],
        supertypes: &[],
        power: Some(5),
        toughness: Some(5),
        keywords: &[],
        fingerprint: "51e6842b70c7c2b2550931d58e032cb871d86a66758d5626845737fcc5499dd7",
    },
    NormalIdentity {
        id: "memorial_team_leader",
        face_id: "memorial_team_leader",
        name: "Memorial Team Leader",
        cost: "{3}{R}",
        mana_value: 4,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Creature", "Kavu", "Soldier"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "ee25f1b0c647026425b8893eddf3efdb85b8ea1cb1a79e14662c9b0565d62969",
    },
    NormalIdentity {
        id: "weftstalker_ardent",
        face_id: "weftstalker_ardent",
        name: "Weftstalker Ardent",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Creature", "Drix", "Artificer"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "c17cf5d1b1fdeafe920c0f51ae19e0f222cda491ba0dab9647a400d7eaea34e5",
    },
];

struct FaceIdentity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    fingerprint: &'static str,
}

struct SplitIdentity {
    id: &'static str,
    name: &'static str,
    color_identity: &'static [Color],
    faces: [FaceIdentity; 2],
}

const SPLITS: &[SplitIdentity] = &[
    SplitIdentity {
        id: "spite_malice",
        name: "Spite // Malice",
        color_identity: &[Color::Blue, Color::Black],
        faces: [
            FaceIdentity {
                id: "spite",
                name: "Spite",
                cost: "{3}{U}",
                mana_value: 4,
                types: &["Instant"],
                fingerprint: "36df929af71f70232a60fdc28fed53a4fbc27a97305ff744e4843c601e6a003a",
            },
            FaceIdentity {
                id: "malice",
                name: "Malice",
                cost: "{3}{B}",
                mana_value: 4,
                types: &["Instant"],
                fingerprint: "80172255f25eef58f0d7bc04c5322679084a674fea5786f8055e3e8e3e30d9b6",
            },
        ],
    },
    SplitIdentity {
        id: "dead_gone",
        name: "Dead // Gone",
        color_identity: &[Color::Red],
        faces: [
            FaceIdentity {
                id: "dead",
                name: "Dead",
                cost: "{R}",
                mana_value: 1,
                types: &["Instant"],
                fingerprint: "1773808469968b11ed019f53da161ec0efa9ea11fafaca50f4eccd5f10f4f8fe",
            },
            FaceIdentity {
                id: "gone",
                name: "Gone",
                cost: "{2}{R}",
                mana_value: 3,
                types: &["Instant"],
                fingerprint: "79c1c14ddb70bd4461bab5e5fd05fe38abec0250abeecd9018bcd84c30586841",
            },
        ],
    },
    SplitIdentity {
        id: "status_statue",
        name: "Status // Statue",
        color_identity: &[Color::Black, Color::Green],
        faces: [
            FaceIdentity {
                id: "status",
                name: "Status",
                cost: "{B/G}",
                mana_value: 1,
                types: &["Instant"],
                fingerprint: "757d2534ecd12af9240dbc3d97b40ba1449fc36b6713896cff44491568107e45",
            },
            FaceIdentity {
                id: "statue",
                name: "Statue",
                cost: "{2}{B}{G}",
                mana_value: 4,
                types: &["Instant"],
                fingerprint: "d8a9689a13f40147ef89f9a4a5127e2bc2c8951c30dc19b009b6c38fe02ca5e0",
            },
        ],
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
    assert_eq!(
        f.mana_cost,
        cost(case.cost),
        "{}: printed mana cost",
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
        card.color_identity().as_slice(),
        case.color_identity,
        "{}: color identity",
        case.id
    );
    assert_eq!(f.supertypes, case.supertypes, "{}: supertypes", case.id);
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: types",
        case.id
    );
    assert_eq!(f.power, case.power, "{}: power", case.id);
    assert_eq!(f.toughness, case.toughness, "{}: toughness", case.id);
    assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
    assert!(
        f.spell_effect.is_empty(),
        "{}: no flat spell effect",
        case.id
    );
    assert!(f.spell_program.is_none(), "{}: no spell program", case.id);
    assert!(f.custom_effect.is_none(), "{}: no custom effect", case.id);
    assert!(
        registry::global().id_for_name(case.name) == Some(case.id),
        "{}: name resolution",
        case.id
    );
}

fn assert_split_identity(case: &SplitIdentity) {
    let card = definition(case.id);
    assert_eq!(card.name, case.name, "{}: name", case.id);
    assert_eq!(card.layout, Layout::Split, "{}: layout", case.id);
    assert_eq!(card.face_count(), 2, "{}: two faces", case.id);
    assert_eq!(
        card.color_identity().as_slice(),
        case.color_identity,
        "{}: color identity",
        case.id
    );
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: RON id equals slugify(name)",
        case.id
    );
    for (index, expected) in case.faces.iter().enumerate() {
        let f = split_face(case.id, index);
        assert_eq!(f.face_id.as_str(), expected.id, "{}: face id", case.id);
        assert_eq!(f.name, expected.name, "{}: face name", case.id);
        assert_eq!(f.mana_cost, cost(expected.cost), "{}: face cost", case.id);
        assert_eq!(
            f.mana_cost.mana_value(),
            expected.mana_value,
            "{}: {} face MV",
            case.id,
            expected.name
        );
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            expected.types,
            "{}: {} type line",
            case.id,
            expected.name
        );
        assert_eq!(f.power, None, "{}: split face has no power", case.id);
        assert_eq!(
            f.toughness, None,
            "{}: split face has no toughness",
            case.id
        );
    }
    let mut rows = fingerprint_rows(case.id);
    rows.sort_by_key(|row| row[2].to_string());
    let mut expected: Vec<&FaceIdentity> = case.faces.iter().collect();
    expected.sort_by_key(|face| face.id);
    assert_eq!(rows.len(), expected.len(), "{}: fingerprint rows", case.id);
    for (row, face) in rows.iter().zip(expected) {
        assert_eq!(row[0], case.id, "{}: fingerprint card id", case.id);
        assert_eq!(row[1], case.name, "{}: fingerprint card name", case.id);
        assert_eq!(row[2], face.id, "{}: fingerprint face id", case.id);
        assert_eq!(row[3], face.name, "{}: fingerprint face name", case.id);
        assert_eq!(row[4], face.fingerprint, "{}: pinned fingerprint", case.id);
    }
}

fn assert_single_target_group(
    targeting: Option<&tricerules_cards::primitives::TargetingDef>,
    min: u32,
    max: u32,
    effect_indices: &[u32],
    id: &str,
) {
    let targeting = targeting.unwrap_or_else(|| panic!("{id}: missing targeting"));
    assert_eq!(targeting.groups.len(), 1, "{id}: one target group");
    let group = &targeting.groups[0];
    assert_eq!(
        (group.min, group.max),
        (min, max),
        "{id}: target cardinality"
    );
    assert_eq!(group.effect_indices, effect_indices, "{id}: effect indices");
}

fn produce_options(effect: &SpellEffectKind) -> Vec<(u32, u32, u32, u32, u32, u32)> {
    let SpellEffectKind::ProduceMana { options, .. } = effect else {
        panic!("expected ProduceMana, got {effect:?}");
    };
    options
        .iter()
        .map(|o| (o.w, o.u, o.b, o.r, o.g, o.c))
        .collect()
}

#[test]
fn q198_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
    for case in SPLITS {
        assert_split_identity(case);
    }
}

#[test]
fn q198_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
    for case in SPLITS {
        assert_split_identity(case);
    }
}

fn station_cost() -> AbilityCost {
    AbilityCost::TapPermanents {
        constraint: ObjectPaymentConstraint::ExactCount(1),
        filter: ObjectFilter {
            kind: TargetKind::Creature,
            controller: TargetController::You,
            ..ObjectFilter::default()
        },
        exclude_source: true,
    }
}

fn station_effect() -> SpellEffectKind {
    SpellEffectKind::PutCounters {
        counter: CounterKind::Charge,
        count: Amount::Count(CountExpression::CardResultCharacteristicSum {
            filter: CardResultFilter {
                source: CardResultSource::Payment,
                action: CardResultAction::Tap,
                players: RelativePlayerSet::Controller,
                card_type: Some(CardTypeFilter::Creature),
            },
            characteristic: ObjectCharacteristic::Power,
        }),
        subject: EffectSubject::Source,
    }
}

fn threshold_static(face: &CardFace, threshold: u32) -> &StaticAbilityDef {
    face.static_abilities
        .iter()
        .find_map(|ability| match &ability.definition {
            StaticAbilityDef::ConditionalSelfModifier {
                condition:
                    GameCondition::Quantity {
                        count:
                            CountExpression::SourceCounterCount {
                                counter: CounterKind::Charge,
                            },
                        min: Some(min),
                        max: None,
                    },
                ..
            } if *min == i64::from(threshold) => Some(&ability.definition),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{}: {threshold}+ threshold", face.name))
}

#[test]
fn q198_station_spacecraft_shapes() {
    struct StationCase {
        id: &'static str,
        mana: &'static str,
        threshold: u32,
        power: i64,
        toughness: i64,
        keywords: &'static [Keyword],
        station_index: usize,
    }
    let cases = [
        StationCase {
            id: "class-f_shuttlecraft",
            mana: "{3}",
            threshold: 6,
            power: 2,
            toughness: 4,
            keywords: &[Keyword::Flying, Keyword::Vigilance],
            station_index: 1,
        },
        StationCase {
            id: "enterprise_nx-01",
            mana: "{3}{U}",
            threshold: 6,
            power: 4,
            toughness: 3,
            keywords: &[Keyword::Flying, Keyword::Vigilance],
            station_index: 0,
        },
        StationCase {
            id: "suurok-class_science_vessel",
            mana: "{2}{U}",
            threshold: 5,
            power: 3,
            toughness: 2,
            keywords: &[Keyword::Flying],
            station_index: 0,
        },
        StationCase {
            id: "oberth-class_starship",
            mana: "{1}{W}",
            threshold: 6,
            power: 2,
            toughness: 2,
            keywords: &[Keyword::Flying],
            station_index: 0,
        },
    ];
    for case in cases {
        let f = face(case.id);
        assert_eq!(f.types, ["Artifact", "Spacecraft"], "{}", case.id);
        assert_eq!(f.mana_cost, cost(case.mana), "{}", case.id);
        assert!(f.keywords.is_empty(), "{}: no standalone keywords", case.id);
        assert_eq!(
            (f.power, f.toughness),
            (Some(case.power as i32), Some(case.toughness as i32))
        );

        let station = &f.activated_abilities[case.station_index];
        let expected_ability_id = if case.station_index == 0 {
            "activated_01"
        } else {
            "activated_02"
        };
        assert_eq!(station.ability_id.as_str(), expected_ability_id);
        assert_eq!(station.source_zone, AbilitySourceZone::Battlefield);
        assert_eq!(station.timing, ActivationTiming::SorcerySpeed);
        assert_eq!(station.costs, [station_cost()], "{}: station cost", case.id);
        assert_eq!(
            station.effect,
            [station_effect()],
            "{}: station effect",
            case.id
        );
        assert_eq!(
            station.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{}: station maps line 2",
            case.id
        );

        let StaticAbilityDef::ConditionalSelfModifier {
            condition,
            add_types,
            base_power,
            base_toughness,
            keywords,
            ..
        } = threshold_static(f, case.threshold)
        else {
            panic!("{}: threshold must be a conditional self modifier", case.id);
        };
        assert_eq!(
            condition,
            &GameCondition::Quantity {
                count: CountExpression::SourceCounterCount {
                    counter: CounterKind::Charge,
                },
                min: Some(i64::from(case.threshold)),
                max: None,
            },
            "{}: threshold",
            case.id
        );
        assert_eq!(
            add_types,
            &TypeLineAddition {
                card_types: vec![PermanentTypeFilter::Creature],
                ..TypeLineAddition::default()
            },
            "{}: animation type",
            case.id
        );
        assert_eq!(
            (*base_power, *base_toughness),
            (Some(case.power), Some(case.toughness)),
            "{}: base P/T",
            case.id
        );
        assert_eq!(keywords, case.keywords, "{}: threshold keywords", case.id);
        let threshold_line = f
            .static_abilities
            .iter()
            .find(|ability| {
                matches!(
                    ability.definition,
                    StaticAbilityDef::ConditionalSelfModifier { .. }
                )
            })
            .expect("threshold ability")
            .presentation
            .clone();
        assert_eq!(
            threshold_line,
            AbilityPresentation::OracleLines(vec![3]),
            "{}",
            case.id
        );
    }

    // Class-F: {T} five-color mana ability at line 1.
    let shuttle = face("class-f_shuttlecraft");
    let mana = &shuttle.activated_abilities[0];
    assert_eq!(mana.ability_id.as_str(), "activated_01");
    assert_eq!(mana.presentation, AbilityPresentation::OracleLines(vec![1]));
    assert_eq!(mana.costs, [AbilityCost::Tap]);
    assert_eq!(
        produce_options(&mana.effect[0]),
        vec![
            (1, 0, 0, 0, 0, 0),
            (0, 1, 0, 0, 0, 0),
            (0, 0, 1, 0, 0, 0),
            (0, 0, 0, 1, 0, 0),
            (0, 0, 0, 0, 1, 0),
        ]
    );
    assert!(mana.targeting.is_none() && mana.program.is_none());

    // Enterprise: entry tap plus stun counter on one opponent creature.
    let enterprise = face("enterprise_nx-01");
    let [entry] = enterprise.triggered_abilities.as_slice() else {
        panic!("enterprise: one entry trigger");
    };
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(entry.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        entry.effect.as_slice(),
        [
            SpellEffectKind::Tap {
                subject: EffectSubject::Chosen(tap_filter),
            },
            SpellEffectKind::PutCounters {
                counter: CounterKind::Stun,
                count: Amount::Fixed(1),
                subject: EffectSubject::Chosen(counter_filter),
            },
        ] if tap_filter.kind == TargetKind::Creature
            && tap_filter.controller == TargetController::Opponent
            && counter_filter.kind == TargetKind::Creature
            && counter_filter.controller == TargetController::Opponent
    ));
    assert_single_target_group(
        entry.targeting.as_ref(),
        1,
        1,
        &[0, 1],
        "enterprise trigger",
    );

    // Suurok: entry draw one card.
    let suurok = face("suurok-class_science_vessel");
    let [entry] = suurok.triggered_abilities.as_slice() else {
        panic!("suurok: one entry trigger");
    };
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(entry.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        entry.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    );

    // Oberth: entry basic Plains search, reveal to hand, then shuffle.
    let oberth = face("oberth-class_starship");
    let [entry] = oberth.triggered_abilities.as_slice() else {
        panic!("oberth: one entry trigger");
    };
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(entry.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    let [SpellEffectKind::SearchLibrary {
        who,
        optional,
        count,
        filter,
        destination,
        shuffle,
        reveal,
        ..
    }] = entry.effect.as_slice()
    else {
        panic!("oberth: basic Plains search");
    };
    assert_eq!(*who, PlayerRecipient::Controller);
    assert!(!optional);
    assert_eq!(*count, 1);
    let filter: &ZoneCardFilter = filter.as_ref().expect("basic Plains filter");
    assert_eq!(filter.card_type, Some(CardTypeFilter::BasicLand));
    assert_eq!(filter.required_subtypes, vec!["Plains".to_string()]);
    assert_eq!(*destination, SearchDestination::Hand);
    assert!(*shuffle && *reveal);
}

#[test]
fn q198_warp_creatures_shapes() {
    for (id, warp_cost_text) in [
        ("nova_hellkite", "{2}{R}"),
        ("mechanozoa", "{2}{U}"),
        ("memorial_team_leader", "{1}{R}"),
        ("weftstalker_ardent", "{R}"),
    ] {
        let f = face(id);
        assert_eq!(
            f.warp_cost.as_ref().map(|cost| cost.to_string()),
            Some(warp_cost_text.to_string()),
            "{id}: printed Warp cost"
        );
    }

    // Nova Hellkite: Flying, Haste; entry 1 damage to one opponent creature.
    let nova = face("nova_hellkite");
    assert_eq!(nova.keywords, [Keyword::Flying, Keyword::Haste]);
    let [entry] = nova.triggered_abilities.as_slice() else {
        panic!("nova: one entry trigger");
    };
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(entry.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        entry.effect.as_slice(),
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(1),
            target,
        }] if target.kind == TargetKind::Creature
            && target.controller == TargetController::Opponent
    ));
    assert_single_target_group(entry.targeting.as_ref(), 1, 1, &[0], "nova trigger");

    // Mechanozoa: entry tap plus stun counter on one opponent artifact or creature.
    let mech = face("mechanozoa");
    assert!(mech.keywords.is_empty());
    let [entry] = mech.triggered_abilities.as_slice() else {
        panic!("mechanozoa: one entry trigger");
    };
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(entry.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        entry.effect.as_slice(),
        [
            SpellEffectKind::Tap {
                subject: EffectSubject::Chosen(tap_filter),
            },
            SpellEffectKind::PutCounters {
                counter: CounterKind::Stun,
                count: Amount::Fixed(1),
                subject: EffectSubject::Chosen(counter_filter),
            },
        ] if tap_filter.kind == TargetKind::AnyPermanent
            && tap_filter.controller == TargetController::Opponent
            && tap_filter.permanent_types == [PermanentTypeFilter::Artifact, PermanentTypeFilter::Creature]
            && counter_filter.kind == TargetKind::AnyPermanent
            && counter_filter.controller == TargetController::Opponent
            && counter_filter.permanent_types
                == [PermanentTypeFilter::Artifact, PermanentTypeFilter::Creature]
    ));
    assert_single_target_group(
        entry.targeting.as_ref(),
        1,
        1,
        &[0, 1],
        "mechanozoa trigger",
    );

    // Memorial Team Leader: during-your-turn other controlled creatures +1/+0.
    let memorial = face("memorial_team_leader");
    assert!(memorial.triggered_abilities.is_empty());
    let [static_ability] = memorial.static_abilities.as_slice() else {
        panic!("memorial: one anthem static");
    };
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        &static_ability.definition,
        StaticAbilityDef::AnthemPt {
            filter,
            condition: Some(GameCondition::ActivePlayer {
                players: RelativePlayerSet::Controller,
            }),
            delta_power: 1,
            delta_toughness: 0,
        } if filter == &CreatureScopeFilter {
            controller: Some(CreatureScopeController::YouControl),
            exclude_self: true,
            ..CreatureScopeFilter::default()
        }
    ));

    // Weftstalker Ardent: another controlled creature or artifact enters -> each opponent
    // loses 1 life (damage).
    let weft = face("weftstalker_ardent");
    let [trigger] = weft.triggered_abilities.as_slice() else {
        panic!("weftstalker: one entry watcher");
    };
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    let TriggerCondition::WheneverPermanentEntersBattlefield {
        controller,
        filter,
        creature_filter,
    } = &trigger.trigger
    else {
        panic!("weftstalker: permanent-entry trigger");
    };
    assert_eq!(*controller, CastTriggerPlayer::Controller);
    assert!(creature_filter.is_none());
    assert!(filter.exclude_source);
    let branches = filter.any_of.as_deref().expect("weftstalker any_of filter");
    assert_eq!(branches.len(), 2);
    assert!(matches!(
        branches[0],
        PermanentEventFilter {
            permanent_type: Some(PermanentTypeFilter::Creature),
            ..
        }
    ));
    assert!(matches!(
        branches[1],
        PermanentEventFilter {
            permanent_type: Some(PermanentTypeFilter::Artifact),
            ..
        }
    ));
    assert_eq!(
        trigger.effect.as_slice(),
        [SpellEffectKind::DamagePlayer {
            amount: Amount::Fixed(1),
            who: PlayerRecipient::EachOpponent,
        }]
    );
    assert!(trigger.targeting.is_none());
}

#[test]
fn q198_split_spell_shapes() {
    // Spite: counter target noncreature spell.
    let spite = split_face("spite_malice", 0);
    assert!(matches!(
        spite.spell_effect.as_slice(),
        [SpellEffectKind::CounterTargetSpell {
            spell_filter,
            unless_controller_pays: None,
            unless_controller_pays_by_cast_cost: None, destination: tricerules_cards::primitives::SpellCardDestination::Graveyard }] if spell_filter.card_type == Some(CardTypeFilter::Noncreature)
    ));
    assert_single_target_group(spite.targeting.as_ref(), 1, 1, &[0], "spite");

    // Malice: destroy target nonblack creature; it can't be regenerated.
    let malice = split_face("spite_malice", 1);
    assert!(matches!(
        malice.spell_effect.as_slice(),
        [SpellEffectKind::DestroyPreventingRegeneration {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature && filter.not_color == Some(Color::Black)
    ));
    assert_single_target_group(malice.targeting.as_ref(), 1, 1, &[0], "malice");

    // Dead: 2 damage to target creature.
    let dead = split_face("dead_gone", 0);
    assert!(matches!(
        dead.spell_effect.as_slice(),
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(2),
            target,
        }] if target.kind == TargetKind::Creature
    ));
    assert_single_target_group(dead.targeting.as_ref(), 1, 1, &[0], "dead");

    // Gone: return target creature you don't control to its owner's hand.
    let gone = split_face("dead_gone", 1);
    assert!(matches!(
        gone.spell_effect.as_slice(),
        [SpellEffectKind::ReturnToOwnersHand {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature
            && filter.controller == TargetController::NotYou
    ));
    assert_single_target_group(gone.targeting.as_ref(), 1, 1, &[0], "gone");

    // Status: target creature gets +1/+1 and gains deathtouch until end of turn.
    let status = split_face("status_statue", 0);
    assert!(matches!(
        status.spell_effect.as_slice(),
        [
            SpellEffectKind::PumpTarget {
                power: 1,
                toughness: 1,
                subject: EffectSubject::Chosen(pump_filter),
                ..
            },
            SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Chosen(keyword_filter),
                keywords,
            },
        ] if pump_filter.kind == TargetKind::Creature
            && keyword_filter.kind == TargetKind::Creature
            && keywords.as_slice() == [Keyword::Deathtouch]
    ));
    assert_single_target_group(status.targeting.as_ref(), 1, 1, &[0, 1], "status");

    // Statue: destroy target artifact, creature, or enchantment.
    let statue = split_face("status_statue", 1);
    assert!(matches!(
        statue.spell_effect.as_slice(),
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::AnyPermanent
            && filter.permanent_types
                == [
                    PermanentTypeFilter::Artifact,
                    PermanentTypeFilter::Creature,
                    PermanentTypeFilter::Enchantment,
                ]
    ));
    assert_single_target_group(statue.targeting.as_ref(), 1, 1, &[0], "statue");
}
