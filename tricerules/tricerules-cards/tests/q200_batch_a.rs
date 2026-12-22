//! Registry conformance for the queue-v200 three-family batch.
//!
//! * `q200-01-flashback-riders`: Strangling Soot, Gnaw to the Bone, Chill of Foreboding,
//!   Volcanic Spray, Howling Gale.
//! * `q200-02-etb-destroy-cohort`: Angel of Despair, Dakmor Lancer, Indrik Stomphowler,
//!   Ravenous Chupacabra.
//! * `q200-03-spell-cost-reduction`: Dragonspeaker Shaman, Stinkdrinker Daredevil,
//!   Kinjalli's Caller, Knight of the Stampede, Starnheim Aspirant.
//!
//! Expected values are printed source data from the pinned bulk or printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    Amount, CardTypeFilter, Cohort, CohortAggregate, CountExpression, EffectSubject, Keyword,
    MassPlayerSet, ObjectFilter, PermanentTypeFilter, PlayerRecipient, PowerComparison,
    QuantityTerm, RelativePlayerSet, SpellCostFilter, SpellEffectKind, StaticAbilityDef,
    TargetController, TargetKind, TriggerCondition, ZoneCardFilter,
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
    supertypes: &'static [&'static str],
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "strangling_soot",
        face_id: "strangling_soot",
        name: "Strangling Soot",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black, Color::Red],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "949e5b3b82fd9ffa66024da9ea7eda771c55103d58bed5f10126cc6d5cf78940",
    },
    NormalIdentity {
        id: "gnaw_to_the_bone",
        face_id: "gnaw_to_the_bone",
        name: "Gnaw to the Bone",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "ba4823bcfe095ba69e143a6d773bb3c24aae5fe7e7eb1df44682d1248bcac9fb",
    },
    NormalIdentity {
        id: "chill_of_foreboding",
        face_id: "chill_of_foreboding",
        name: "Chill of Foreboding",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "fc2808ef8de2490838f088ff2f68d9e2d9d53c9b31f2d911810d1afee42bb74f",
    },
    NormalIdentity {
        id: "volcanic_spray",
        face_id: "volcanic_spray",
        name: "Volcanic Spray",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "5d522a1d7e9bad4bf67cdcaf7e9f2fd7b7400e4a1493e8c74192ece6228b004b",
    },
    NormalIdentity {
        id: "howling_gale",
        face_id: "howling_gale",
        name: "Howling Gale",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "ba2c1f87603c08fd50d09413411b8379582f68f0337f5b6a7ac4ca67fdf0c3d3",
    },
    NormalIdentity {
        id: "angel_of_despair",
        face_id: "angel_of_despair",
        name: "Angel of Despair",
        cost: "{3}{W}{W}{B}{B}",
        mana_value: 7,
        colors: &[Color::White, Color::Black],
        color_identity: &[Color::White, Color::Black],
        supertypes: &[],
        types: &["Creature", "Angel"],
        power: Some(5),
        toughness: Some(5),
        keywords: &[Keyword::Flying],
        fingerprint: "2fa190d99e8832720102435bd5ab97d0af22bf0127fe750ec00b32a2752b0080",
    },
    NormalIdentity {
        id: "dakmor_lancer",
        face_id: "dakmor_lancer",
        name: "Dakmor Lancer",
        cost: "{4}{B}{B}",
        mana_value: 6,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Human", "Knight"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "2aa33070ea279e71622731d3cbb93371d2e53faeccf45c2ff8a61958fa534fcb",
    },
    NormalIdentity {
        id: "indrik_stomphowler",
        face_id: "indrik_stomphowler",
        name: "Indrik Stomphowler",
        cost: "{4}{G}",
        mana_value: 5,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Beast"],
        power: Some(4),
        toughness: Some(4),
        keywords: &[],
        fingerprint: "009b74dfcbe5a927a9292ea03636b10339b6784df448d34a7e361f8cb2c9a8ea",
    },
    NormalIdentity {
        id: "ravenous_chupacabra",
        face_id: "ravenous_chupacabra",
        name: "Ravenous Chupacabra",
        cost: "{2}{B}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Beast", "Horror"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "e51d85301a2db4509ded5e25e07a13c5a753d49ee3fb0f7f0659ebf810a52a28",
    },
    NormalIdentity {
        id: "dragonspeaker_shaman",
        face_id: "dragonspeaker_shaman",
        name: "Dragonspeaker Shaman",
        cost: "{1}{R}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Human", "Barbarian", "Shaman"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "bf9e58529e930101f3636512f1276438d0edc1b6457a38c91b1bdab86f4ed86d",
    },
    NormalIdentity {
        id: "stinkdrinker_daredevil",
        face_id: "stinkdrinker_daredevil",
        name: "Stinkdrinker Daredevil",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Goblin", "Rogue"],
        power: Some(1),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "71e8351f2d48a437383457e0efdc49911ac400a5faa56a42f4cf7fdd82dfb937",
    },
    NormalIdentity {
        id: "kinjallis_caller",
        face_id: "kinjallis_caller",
        name: "Kinjalli's Caller",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Cleric"],
        power: Some(0),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "f8302386beb627c8d80b077fc65bb7028daf07a174cd060b88abf34b81665948",
    },
    NormalIdentity {
        id: "knight_of_the_stampede",
        face_id: "knight_of_the_stampede",
        name: "Knight of the Stampede",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Human", "Knight"],
        power: Some(2),
        toughness: Some(4),
        keywords: &[],
        fingerprint: "fbe880954e0a2c2aab2187c7d375a3860201edcb41b37c4dec418f150d6f5dad",
    },
    NormalIdentity {
        id: "starnheim_aspirant",
        face_id: "starnheim_aspirant",
        name: "Starnheim Aspirant",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Cleric"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "05829585a170eae416699ada8ade0022f8336e13d0cac26d8e5bd687d94b334c",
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
        "{}: printed mana value",
        case.id
    );
    assert_eq!(f.colors(), case.colors, "{}: printed colors", case.id);
    assert_eq!(
        card.color_identity(),
        case.color_identity,
        "{}: color identity includes printed alternative cost symbols",
        case.id
    );
    assert_eq!(
        f.supertypes.iter().map(String::as_str).collect::<Vec<_>>(),
        case.supertypes,
        "{}: printed supertypes",
        case.id
    );
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: printed types",
        case.id
    );
    assert_eq!(f.power, case.power, "{}: printed power", case.id);
    assert_eq!(
        f.toughness, case.toughness,
        "{}: printed toughness",
        case.id
    );
    assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: registry resolves printed name to canonical id",
        case.id
    );
}

#[test]
fn q200_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q200_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let rows = fingerprint_rows(case.id);
        assert_eq!(rows.len(), 1, "{}: one fingerprint row", case.id);
        let row = &rows[0];
        assert_eq!(row.len(), 5, "{}: fingerprint row shape", case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(
            row[4], case.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            case.id
        );
    }
}

fn assert_single_target_group(e: &CardFace, label: &str, effect_indices: &[u32]) {
    let groups = &e
        .targeting
        .as_ref()
        .unwrap_or_else(|| panic!("{label}: explicit targeting"))
        .groups;
    assert_eq!(groups.len(), 1, "{label}: one target group");
    assert_eq!((groups[0].min, groups[0].max), (1, 1), "{label}");
    assert_eq!(groups[0].effect_indices, effect_indices, "{label}");
}

fn assert_chosen_destroy(e: &CardFace, expected: ObjectFilter, label: &str) {
    let [effect] = e.spell_effect.as_slice() else {
        panic!("{label}: exactly one spell effect");
    };
    let SpellEffectKind::Destroy { subject } = effect else {
        panic!("{label}: expected Destroy, got {effect:?}");
    };
    let EffectSubject::Chosen(filter) = subject else {
        panic!("{label}: expected a chosen target");
    };
    assert_eq!(**filter, expected, "{label}: destructible filter");
}

#[test]
fn q200_flashback_riders_match_printed_shapes() {
    for (id, flashback) in [
        ("strangling_soot", "{5}{R}"),
        ("gnaw_to_the_bone", "{2}{G}"),
        ("chill_of_foreboding", "{7}{U}"),
        ("volcanic_spray", "{1}{R}"),
        ("howling_gale", "{1}{G}"),
    ] {
        let f = face(id);
        assert_eq!(
            f.flashback_cost,
            Some(cost(flashback)),
            "{id}: printed flashback cost"
        );
        assert!(f.spell_keywords.is_empty(), "{id}: no spell keyword");
        assert!(f.keywords.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.spell_program.is_none(), "{id}: direct legacy effects");
    }

    let soot = face("strangling_soot");
    assert_chosen_destroy(
        soot,
        ObjectFilter {
            kind: TargetKind::Creature,
            toughness: Some(PowerComparison::AtMost(3)),
            ..ObjectFilter::default()
        },
        "strangling_soot",
    );
    assert_single_target_group(soot, "strangling_soot", &[0]);

    let gnaw = face("gnaw_to_the_bone");
    let [SpellEffectKind::GainLife { amount, who }] = gnaw.spell_effect.as_slice() else {
        panic!("gnaw_to_the_bone: one GainLife effect");
    };
    assert_eq!(who, &PlayerRecipient::Controller);
    let Amount::Count(CountExpression::Affine { constant, terms }) = amount else {
        panic!("gnaw_to_the_bone: counted GainLife amount");
    };
    assert_eq!(*constant, 0);
    assert_eq!(
        terms,
        &[QuantityTerm {
            coefficient: 2,
            quantity: CountExpression::Cohort {
                cohort: Cohort::Graveyard {
                    owners: RelativePlayerSet::Controller,
                    filter: Some(ZoneCardFilter {
                        card_type: Some(CardTypeFilter::Creature),
                        ..ZoneCardFilter::default()
                    }),
                },
                aggregate: CohortAggregate::Count,
            },
        }]
    );
    assert!(gnaw.targeting.is_none());

    let chill = face("chill_of_foreboding");
    assert_eq!(
        chill.spell_effect,
        [SpellEffectKind::Mill {
            count: Amount::Fixed(5),
            who: PlayerRecipient::EachPlayer,
        }]
    );
    assert!(chill.targeting.is_none());

    let spray = face("volcanic_spray");
    let [SpellEffectKind::DamageAll {
        amount,
        players,
        kind,
        and_players: None,
    }, SpellEffectKind::DamagePlayer {
        amount: player_amount,
        who,
    }] = spray.spell_effect.as_slice()
    else {
        panic!("volcanic_spray: DamageAll then DamagePlayer");
    };
    assert_eq!(amount, &Amount::Fixed(1));
    assert_eq!(*players, MassPlayerSet::All);
    assert_eq!(
        kind,
        &ObjectFilter {
            kind: TargetKind::Creature,
            excluded_keywords: vec![Keyword::Flying],
            ..ObjectFilter::default()
        }
    );
    assert_eq!(player_amount, &Amount::Fixed(1));
    assert_eq!(who, &PlayerRecipient::EachPlayer);
    assert!(spray.targeting.is_none());

    let gale = face("howling_gale");
    let [SpellEffectKind::DamageAll {
        amount,
        players,
        kind,
        and_players: None,
    }, SpellEffectKind::DamagePlayer {
        amount: player_amount,
        who,
    }] = gale.spell_effect.as_slice()
    else {
        panic!("howling_gale: DamageAll then DamagePlayer");
    };
    assert_eq!(amount, &Amount::Fixed(1));
    assert_eq!(*players, MassPlayerSet::All);
    assert_eq!(
        kind,
        &ObjectFilter {
            kind: TargetKind::Creature,
            required_keywords: vec![Keyword::Flying],
            ..ObjectFilter::default()
        }
    );
    assert_eq!(player_amount, &Amount::Fixed(1));
    assert_eq!(who, &PlayerRecipient::EachPlayer);
    assert!(gale.targeting.is_none());
}

#[test]
fn q200_etb_destroy_cohort_matches_printed_shapes() {
    let cases = [
        (
            "angel_of_despair",
            Some((2, &[Keyword::Flying][..])),
            ObjectFilter {
                kind: TargetKind::AnyPermanent,
                ..ObjectFilter::default()
            },
        ),
        (
            "dakmor_lancer",
            None,
            ObjectFilter {
                kind: TargetKind::Creature,
                not_color: Some(Color::Black),
                ..ObjectFilter::default()
            },
        ),
        (
            "indrik_stomphowler",
            None,
            ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![
                    PermanentTypeFilter::Artifact,
                    PermanentTypeFilter::Enchantment,
                ],
                ..ObjectFilter::default()
            },
        ),
        (
            "ravenous_chupacabra",
            None,
            ObjectFilter {
                kind: TargetKind::Creature,
                controller: TargetController::Opponent,
                ..ObjectFilter::default()
            },
        ),
    ];
    for (id, keywords, expected_filter) in cases {
        let f = face(id);
        assert!(f.spell_effect.is_empty(), "{id}: no spell effect");
        assert!(
            f.targeting.is_none(),
            "{id}: targeting belongs to the trigger"
        );
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        if let Some((oracle_line, expected_keywords)) = keywords {
            assert_eq!(f.keywords, expected_keywords, "{id}: printed keyword");
            assert_eq!(f.triggered_abilities.len(), 1);
            let trigger = &f.triggered_abilities[0];
            assert_eq!(
                trigger.presentation,
                AbilityPresentation::OracleLines(vec![oracle_line]),
                "{id}: trigger presentation line"
            );
            assert_eq!(
                trigger.trigger,
                TriggerCondition::WhenSelfEntersBattlefield,
                "{id}: entry trigger"
            );
            assert!(!trigger.may, "{id}: mandatory trigger");
            let [effect] = trigger.effect.as_slice() else {
                panic!("{id}: exactly one trigger effect");
            };
            let SpellEffectKind::Destroy { subject } = effect else {
                panic!("{id}: expected Destroy, got {effect:?}");
            };
            let EffectSubject::Chosen(filter) = subject else {
                panic!("{id}: chosen target");
            };
            assert_eq!(**filter, expected_filter, "{id}: destructible filter");
            let groups = &trigger
                .targeting
                .as_ref()
                .unwrap_or_else(|| panic!("{id}: trigger targeting"))
                .groups;
            assert_eq!(groups.len(), 1, "{id}");
            assert_eq!((groups[0].min, groups[0].max), (1, 1), "{id}");
            assert_eq!(groups[0].effect_indices, [0], "{id}");
        } else {
            assert!(f.keywords.is_empty(), "{id}: no printed keywords");
            assert_eq!(f.triggered_abilities.len(), 1);
            let trigger = &f.triggered_abilities[0];
            assert_eq!(
                trigger.presentation,
                AbilityPresentation::OracleLines(vec![1]),
                "{id}: trigger presentation line"
            );
            assert_eq!(
                trigger.trigger,
                TriggerCondition::WhenSelfEntersBattlefield,
                "{id}: entry trigger"
            );
            assert!(!trigger.may, "{id}: mandatory trigger");
            let [effect] = trigger.effect.as_slice() else {
                panic!("{id}: exactly one trigger effect");
            };
            let SpellEffectKind::Destroy { subject } = effect else {
                panic!("{id}: expected Destroy, got {effect:?}");
            };
            let EffectSubject::Chosen(filter) = subject else {
                panic!("{id}: chosen target");
            };
            assert_eq!(**filter, expected_filter, "{id}: destructible filter");
            let groups = &trigger
                .targeting
                .as_ref()
                .unwrap_or_else(|| panic!("{id}: trigger targeting"))
                .groups;
            assert_eq!(groups.len(), 1, "{id}");
            assert_eq!((groups[0].min, groups[0].max), (1, 1), "{id}");
            assert_eq!(groups[0].effect_indices, [0], "{id}");
        }
    }
}

#[test]
fn q200_spell_cost_reduction_statics_match_printed_shapes() {
    for (id, subtype, amount) in [
        ("dragonspeaker_shaman", "Dragon", 2),
        ("stinkdrinker_daredevil", "Giant", 2),
        ("kinjallis_caller", "Dinosaur", 1),
        ("knight_of_the_stampede", "Dinosaur", 2),
        ("starnheim_aspirant", "Angel", 2),
    ] {
        let f = face(id);
        assert!(f.spell_effect.is_empty(), "{id}: no spell effect");
        assert!(f.targeting.is_none(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.keywords.is_empty(), "{id}");
        let [static_ability] = f.static_abilities.as_slice() else {
            panic!("{id}: exactly one printed static ability");
        };
        assert_eq!(static_ability.ability_id.as_str(), "static_01");
        assert_eq!(static_ability.condition, None);
        assert_eq!(
            static_ability.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{id}: presentation line"
        );
        match &static_ability.definition {
            StaticAbilityDef::SpellGenericReduction {
                casters,
                spell_filter,
                amount: actual_amount,
            } => {
                assert_eq!(
                    *casters,
                    RelativePlayerSet::Controller,
                    "{id}: only its controller's spells"
                );
                assert_eq!(*actual_amount, Amount::Fixed(amount), "{id}");
                assert_eq!(
                    spell_filter,
                    &Some(SpellCostFilter {
                        required_subtypes: vec![subtype.into()],
                        ..SpellCostFilter::default()
                    }),
                    "{id}: printed subtype filter"
                );
            }
            other => panic!("{id}: unexpected static ability {other:?}"),
        }
    }
}
