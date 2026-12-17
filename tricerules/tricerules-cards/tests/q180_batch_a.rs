//! Registry conformance for the queue-v180 cohorts.
//!
//! * `q180-01-etb-gain-life-per-controlled`: Speakeasy Server, Goldnight Redeemer,
//!   Filigree Angel, Aven Gagglemaster, Archway Angel.
//! * `q180-02-etb-graveyard-return`: Eternal Witness, Sanctum Gargoyle, Treasure Hunter,
//!   Cartographer, Stoic Builder, Mnemonic Wall.
//! * `q180-03-etb-untap`: Sparring Mummy, Hyrax Tower Scout, Breaching Hippocamp,
//!   Corridor Monitor.
//!
//! Expected values are printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
#![allow(unused_imports)]
use tricerules_cards::primitives::{
    Amount, CardTypeFilter, Cohort, CohortAggregate, Color, CountExpression, EffectSubject,
    GraveyardDestination, GraveyardOwner, Keyword, ObjectFilter, PermanentTypeFilter,
    PlayerRecipient, RelativePlayerSet, SpellEffectKind, TargetController, TargetKind,
    TargetObjectExclusion, TriggerCondition, ZoneCardFilter,
};
use tricerules_cards::{registry, AbilityPresentation, CardDefinition, CardFace, Layout, ManaCost};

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
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    triggers: usize,
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "speakeasy_server",
        face_id: "speakeasy_server",
        name: "Speakeasy Server",
        cost: "{4}{W}",
        mana_value: 5,
        colors: &[Color::White],
        types: &["Creature", "Bird", "Citizen"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[Keyword::Flying],
        triggers: 1,
        fingerprint: "94c02156740b625777c02c5fce7b3b9d30e7292061eb7085a76c19447224c9a7",
    },
    NormalIdentity {
        id: "goldnight_redeemer",
        face_id: "goldnight_redeemer",
        name: "Goldnight Redeemer",
        cost: "{4}{W}{W}",
        mana_value: 6,
        colors: &[Color::White],
        types: &["Creature", "Angel"],
        power: Some(4),
        toughness: Some(4),
        keywords: &[Keyword::Flying],
        triggers: 1,
        fingerprint: "3cc89c4c1382d679716aa225114b845cf4d8a529d9e8721608574d85bb0e554e",
    },
    NormalIdentity {
        id: "filigree_angel",
        face_id: "filigree_angel",
        name: "Filigree Angel",
        cost: "{5}{W}{W}{U}",
        mana_value: 8,
        colors: &[Color::White, Color::Blue],
        types: &["Artifact", "Creature", "Angel"],
        power: Some(4),
        toughness: Some(4),
        keywords: &[Keyword::Flying],
        triggers: 1,
        fingerprint: "c585fafab2969fbe2ecbb77b2c2a9f1cff7239de4117db727790d0bc9cedc022",
    },
    NormalIdentity {
        id: "aven_gagglemaster",
        face_id: "aven_gagglemaster",
        name: "Aven Gagglemaster",
        cost: "{3}{W}{W}",
        mana_value: 5,
        colors: &[Color::White],
        types: &["Creature", "Bird", "Warrior"],
        power: Some(4),
        toughness: Some(3),
        keywords: &[Keyword::Flying],
        triggers: 1,
        fingerprint: "0578a5554b6ada97c6c41c7f42ee2cea3ad41c042d1e03eb0bc90974bc6307a4",
    },
    NormalIdentity {
        id: "archway_angel",
        face_id: "archway_angel",
        name: "Archway Angel",
        cost: "{5}{W}",
        mana_value: 6,
        colors: &[Color::White],
        types: &["Creature", "Angel"],
        power: Some(3),
        toughness: Some(4),
        keywords: &[Keyword::Flying],
        triggers: 1,
        fingerprint: "2bb8fa3857fdc34ec0e6f1cc9b38f34b039f5f829a9c7a3e1f981576d4d589e4",
    },
    NormalIdentity {
        id: "eternal_witness",
        face_id: "eternal_witness",
        name: "Eternal Witness",
        cost: "{1}{G}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        types: &["Creature", "Human", "Shaman"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[],
        triggers: 1,
        fingerprint: "e53f79c5553b801dfe23c2fdc4496175d5a87f0b2cf0fcca7ec992cf915979bb",
    },
    NormalIdentity {
        id: "sanctum_gargoyle",
        face_id: "sanctum_gargoyle",
        name: "Sanctum Gargoyle",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        types: &["Artifact", "Creature", "Gargoyle"],
        power: Some(2),
        toughness: Some(3),
        keywords: &[Keyword::Flying],
        triggers: 1,
        fingerprint: "a875f6a4fed1a61367708a61c89b817109c229b0dfc3fedb682954e6f39b9122",
    },
    NormalIdentity {
        id: "treasure_hunter",
        face_id: "treasure_hunter",
        name: "Treasure Hunter",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        types: &["Creature", "Human"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        triggers: 1,
        fingerprint: "74b34c5474249d06d6e0135fd36056a19b573143fe3b408ef418c49e85e8bae5",
    },
    NormalIdentity {
        id: "cartographer",
        face_id: "cartographer",
        name: "Cartographer",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        types: &["Creature", "Human"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        triggers: 1,
        fingerprint: "42bc7f677f22345cb0a714f30e11f08f7106be7f35f3ec95d1d63af391d56042",
    },
    NormalIdentity {
        id: "stoic_builder",
        face_id: "stoic_builder",
        name: "Stoic Builder",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        types: &["Creature", "Human"],
        power: Some(2),
        toughness: Some(3),
        keywords: &[],
        triggers: 1,
        fingerprint: "42bc7f677f22345cb0a714f30e11f08f7106be7f35f3ec95d1d63af391d56042",
    },
    NormalIdentity {
        id: "mnemonic_wall",
        face_id: "mnemonic_wall",
        name: "Mnemonic Wall",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        types: &["Creature", "Wall"],
        power: Some(0),
        toughness: Some(4),
        keywords: &[Keyword::Defender],
        triggers: 1,
        fingerprint: "72261597a73537c6f8b6cd0016668e27dbe9c084d655ae3f6e7514927e93192e",
    },
    NormalIdentity {
        id: "sparring_mummy",
        face_id: "sparring_mummy",
        name: "Sparring Mummy",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        types: &["Creature", "Zombie"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        triggers: 1,
        fingerprint: "6b4287e0eb882bdbc28b151372cc67ca767a82887d9da6c962c195daa2c7a4b6",
    },
    NormalIdentity {
        id: "hyrax_tower_scout",
        face_id: "hyrax_tower_scout",
        name: "Hyrax Tower Scout",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        types: &["Creature", "Human", "Scout"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        triggers: 1,
        fingerprint: "6b4287e0eb882bdbc28b151372cc67ca767a82887d9da6c962c195daa2c7a4b6",
    },
    NormalIdentity {
        id: "breaching_hippocamp",
        face_id: "breaching_hippocamp",
        name: "Breaching Hippocamp",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        types: &["Creature", "Horse", "Fish"],
        power: Some(3),
        toughness: Some(2),
        keywords: &[Keyword::Flash],
        triggers: 1,
        fingerprint: "cd06117e760d6b2ac39b6aee91d2f6aa57a98722ec08218a844366fa8d25df09",
    },
    NormalIdentity {
        id: "corridor_monitor",
        face_id: "corridor_monitor",
        name: "Corridor Monitor",
        cost: "{1}{U}",
        mana_value: 2,
        colors: &[Color::Blue],
        types: &["Artifact", "Creature", "Construct"],
        power: Some(1),
        toughness: Some(4),
        keywords: &[],
        triggers: 1,
        fingerprint: "85f25e3650e0f07f42e168ecaa714c19f0f7949c2abfbb6121f18b47ed355e4d",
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
    assert_eq!(f.colors(), case.colors, "{}: printed colors", case.id);
    assert_eq!(
        card.color_identity(),
        case.colors,
        "{}: color identity",
        case.id
    );
    assert!(f.supertypes.is_empty(), "{}: supertypes", case.id);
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
    assert!(
        f.activated_abilities.is_empty(),
        "{}: no activated abilities",
        case.id
    );
    assert_eq!(
        f.triggered_abilities.len(),
        case.triggers,
        "{}: trigger count",
        case.id
    );
    assert!(
        f.static_abilities.is_empty(),
        "{}: no static abilities",
        case.id
    );
    assert!(f.spell_effect.is_empty(), "{}: no spell effect", case.id);
    assert!(f.spell_program.is_none(), "{}: no spell program", case.id);
    assert!(f.modal_spell.is_none(), "{}: no modal spell", case.id);
    assert!(
        registry::global().id_for_name(case.name) == Some(case.id),
        "{}: registry resolves printed name",
        case.id
    );
}

#[test]
fn q180_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[derive(Clone, Copy)]
enum GainCount {
    OtherCreatures,
    Artifacts,
    FlyingCreatures,
    Gates,
}

struct GainLifeShape {
    id: &'static str,
    line: u16,
    per: i32,
    count: GainCount,
}

const GAIN_LIFE: &[GainLifeShape] = &[
    GainLifeShape {
        id: "speakeasy_server",
        line: 2,
        per: 1,
        count: GainCount::OtherCreatures,
    },
    GainLifeShape {
        id: "goldnight_redeemer",
        line: 2,
        per: 2,
        count: GainCount::OtherCreatures,
    },
    GainLifeShape {
        id: "filigree_angel",
        line: 2,
        per: 3,
        count: GainCount::Artifacts,
    },
    GainLifeShape {
        id: "aven_gagglemaster",
        line: 2,
        per: 2,
        count: GainCount::FlyingCreatures,
    },
    GainLifeShape {
        id: "archway_angel",
        line: 2,
        per: 2,
        count: GainCount::Gates,
    },
];

fn assert_other_creatures_count(expr: &CountExpression, id: &str) {
    match expr {
        CountExpression::BattlefieldCreatures { filter } => {
            assert_eq!(
                filter.controllers,
                RelativePlayerSet::Controller,
                "{id}: controller scope"
            );
            assert!(filter.exclude_source, "{id}: other excludes source");
            assert_eq!(filter.matching.kind, TargetKind::Creature, "{id}");
            assert!(filter.matching.required_subtypes.is_empty(), "{id}");
            assert!(filter.matching.required_keywords.is_empty(), "{id}");
        }
        other => panic!("{id}: expected BattlefieldCreatures, got {other:?}"),
    }
}

fn assert_artifact_count(expr: &CountExpression, id: &str) {
    match expr {
        CountExpression::Cohort {
            cohort: Cohort::Battlefield(filter),
            aggregate: CohortAggregate::Count,
        } => {
            assert_eq!(filter.controllers, RelativePlayerSet::Controller, "{id}");
            assert!(!filter.exclude_source, "{id}: includes the source artifact");
            assert_eq!(filter.any_of, None, "{id}");
            assert_eq!(filter.matching.kind, TargetKind::AnyPermanent, "{id}");
            assert_eq!(
                filter.matching.permanent_types,
                vec![PermanentTypeFilter::Artifact],
                "{id}"
            );
        }
        other => panic!("{id}: expected battlefield permanent count, got {other:?}"),
    }
}

fn assert_flying_creature_count(expr: &CountExpression, id: &str) {
    match expr {
        CountExpression::BattlefieldCreatures { filter } => {
            assert_eq!(filter.controllers, RelativePlayerSet::Controller, "{id}");
            assert!(
                !filter.exclude_source,
                "{id}: includes the source flying creature"
            );
            assert_eq!(filter.matching.kind, TargetKind::Creature, "{id}");
            assert_eq!(
                filter.matching.required_keywords,
                vec![Keyword::Flying],
                "{id}"
            );
        }
        other => panic!("{id}: expected BattlefieldCreatures, got {other:?}"),
    }
}

fn assert_gate_count(expr: &CountExpression, id: &str) {
    match expr {
        CountExpression::Cohort {
            cohort: Cohort::Battlefield(filter),
            aggregate: CohortAggregate::Count,
        } => {
            assert_eq!(filter.controllers, RelativePlayerSet::Controller, "{id}");
            assert!(!filter.exclude_source, "{id}");
            assert_eq!(filter.matching.kind, TargetKind::AnyPermanent, "{id}");
            assert_eq!(
                filter.matching.required_subtypes,
                vec!["Gate".to_string()],
                "{id}"
            );
        }
        other => panic!("{id}: expected battlefield permanent count, got {other:?}"),
    }
}

fn assert_gain_life_amount(amount: &Amount, case: &GainLifeShape) {
    if case.per == 1 {
        match amount {
            Amount::Count(expr) => match case.count {
                GainCount::OtherCreatures => assert_other_creatures_count(expr, case.id),
                _ => panic!(
                    "{}: coefficient one applies only to other creatures",
                    case.id
                ),
            },
            other => panic!("{}: expected counted amount, got {other:?}", case.id),
        }
        return;
    }
    match amount {
        Amount::Count(CountExpression::Affine { constant, terms }) => {
            assert_eq!(*constant, 0, "{}: no constant", case.id);
            assert_eq!(terms.len(), 1, "{}: one term", case.id);
            assert_eq!(terms[0].coefficient, case.per, "{}: coefficient", case.id);
            match case.count {
                GainCount::OtherCreatures => {
                    assert_other_creatures_count(&terms[0].quantity, case.id)
                }
                GainCount::Artifacts => assert_artifact_count(&terms[0].quantity, case.id),
                GainCount::FlyingCreatures => {
                    assert_flying_creature_count(&terms[0].quantity, case.id)
                }
                GainCount::Gates => assert_gate_count(&terms[0].quantity, case.id),
            }
        }
        other => panic!("{}: expected Affine coefficient, got {other:?}", case.id),
    }
}

#[test]
fn q180_gain_life_creatures_match_printed_shapes() {
    for case in GAIN_LIFE {
        let f = face(case.id);
        assert_eq!(f.keywords, vec![Keyword::Flying], "{}", case.id);
        assert_eq!(f.triggered_abilities.len(), 1, "{}", case.id);
        let trigger = &f.triggered_abilities[0];
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![case.line]),
            "{}: printed ability line",
            case.id
        );
        assert!(
            matches!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield),
            "{}: entry trigger",
            case.id
        );
        assert!(trigger.targeting.is_none(), "{}: untargeted", case.id);
        assert!(!trigger.may, "{}: mandatory trigger", case.id);
        assert!(trigger.intervening_if.is_none(), "{}", case.id);
        assert!(
            matches!(
                trigger.effect.as_slice(),
                [SpellEffectKind::GainLife { who, .. }] if *who == PlayerRecipient::Controller
            ),
            "{}: one controller GainLife effect",
            case.id
        );
        let SpellEffectKind::GainLife { amount, .. } = &trigger.effect[0] else {
            unreachable!()
        };
        assert_gain_life_amount(amount, case);
        assert!(f.spell_effect.is_empty(), "{}", case.id);
    }
}

struct ReturnShape {
    id: &'static str,
    line: u16,
    keywords: &'static [Keyword],
    card_type: Option<CardTypeFilter>,
}

const GRAVEYARD_RETURN: &[ReturnShape] = &[
    ReturnShape {
        id: "eternal_witness",
        line: 1,
        keywords: &[],
        card_type: None,
    },
    ReturnShape {
        id: "sanctum_gargoyle",
        line: 2,
        keywords: &[Keyword::Flying],
        card_type: Some(CardTypeFilter::Artifact),
    },
    ReturnShape {
        id: "treasure_hunter",
        line: 1,
        keywords: &[],
        card_type: Some(CardTypeFilter::Artifact),
    },
    ReturnShape {
        id: "cartographer",
        line: 1,
        keywords: &[],
        card_type: Some(CardTypeFilter::Land),
    },
    ReturnShape {
        id: "stoic_builder",
        line: 1,
        keywords: &[],
        card_type: Some(CardTypeFilter::Land),
    },
    ReturnShape {
        id: "mnemonic_wall",
        line: 2,
        keywords: &[Keyword::Defender],
        card_type: Some(CardTypeFilter::InstantOrSorcery),
    },
];

#[test]
fn q180_graveyard_return_creatures_match_printed_shapes() {
    for case in GRAVEYARD_RETURN {
        let f = face(case.id);
        assert_eq!(f.keywords, case.keywords, "{}", case.id);
        assert_eq!(f.triggered_abilities.len(), 1, "{}", case.id);
        let trigger = &f.triggered_abilities[0];
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![case.line]),
            "{}: printed ability line",
            case.id
        );
        assert!(
            matches!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield),
            "{}: entry trigger",
            case.id
        );
        assert!(
            trigger.targeting.is_none(),
            "{}: legacy graveyard target derived from effect",
            case.id
        );
        assert!(trigger.may, "{}: optional trigger", case.id);
        assert!(trigger.intervening_if.is_none(), "{}", case.id);
        let expected_card = case.card_type.map(|kind| ZoneCardFilter {
            card_type: Some(kind),
            ..ZoneCardFilter::default()
        });
        let shape_ok = matches!(
            trigger.effect.as_slice(),
            [SpellEffectKind::MoveGraveyardCards {
                filter,
                destination: GraveyardDestination::Hand,
                linked_exile_id: None,
                entry_modifiers,
            }] if filter.owner == GraveyardOwner::Controller
                && filter.excluded_objects.is_empty()
                && !filter.mana_value_less_than_trigger_object
                && entry_modifiers.is_empty()
                && filter.card == expected_card
        );
        assert!(
            shape_ok,
            "{}: one optional own-graveyard card return to hand",
            case.id
        );
        assert!(f.spell_effect.is_empty(), "{}", case.id);
    }
}

struct UntapShape {
    id: &'static str,
    line: u16,
    keywords: &'static [Keyword],
    kind: TargetKind,
    controller: TargetController,
    excluded_source: bool,
    permanent_types: &'static [PermanentTypeFilter],
}

const UNTAP: &[UntapShape] = &[
    UntapShape {
        id: "sparring_mummy",
        line: 1,
        keywords: &[],
        kind: TargetKind::Creature,
        controller: TargetController::Any,
        excluded_source: false,
        permanent_types: &[],
    },
    UntapShape {
        id: "hyrax_tower_scout",
        line: 1,
        keywords: &[],
        kind: TargetKind::Creature,
        controller: TargetController::Any,
        excluded_source: false,
        permanent_types: &[],
    },
    UntapShape {
        id: "breaching_hippocamp",
        line: 2,
        keywords: &[Keyword::Flash],
        kind: TargetKind::Creature,
        controller: TargetController::You,
        excluded_source: true,
        permanent_types: &[],
    },
    UntapShape {
        id: "corridor_monitor",
        line: 1,
        keywords: &[],
        kind: TargetKind::AnyPermanent,
        controller: TargetController::You,
        excluded_source: false,
        permanent_types: &[PermanentTypeFilter::Artifact, PermanentTypeFilter::Creature],
    },
];

#[test]
fn q180_untap_creatures_match_printed_shapes() {
    for case in UNTAP {
        let f = face(case.id);
        assert_eq!(f.keywords, case.keywords, "{}", case.id);
        assert_eq!(f.triggered_abilities.len(), 1, "{}", case.id);
        let trigger = &f.triggered_abilities[0];
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![case.line]),
            "{}: printed ability line",
            case.id
        );
        assert!(
            matches!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield),
            "{}: entry trigger",
            case.id
        );
        assert!(
            trigger.targeting.is_none(),
            "{}: legacy target derived from effect",
            case.id
        );
        assert!(!trigger.may, "{}: mandatory trigger", case.id);
        assert!(trigger.intervening_if.is_none(), "{}", case.id);
        match trigger.effect.as_slice() {
            [SpellEffectKind::Untap {
                subject: EffectSubject::Chosen(filter),
            }] => {
                assert_eq!(filter.kind, case.kind, "{}: target kind", case.id);
                assert_eq!(
                    filter.controller, case.controller,
                    "{}: target controller",
                    case.id
                );
                assert_eq!(
                    filter.excluded_objects,
                    if case.excluded_source {
                        vec![TargetObjectExclusion::Source]
                    } else {
                        Vec::new()
                    },
                    "{}: source exclusion",
                    case.id
                );
                assert_eq!(
                    filter.permanent_types,
                    case.permanent_types.to_vec(),
                    "{}: permanent types",
                    case.id
                );
                assert!(filter.required_subtypes.is_empty(), "{}", case.id);
                assert!(filter.required_keywords.is_empty(), "{}", case.id);
            }
            other => panic!("{}: expected one chosen Untap, got {other:?}", case.id),
        }
        assert!(f.spell_effect.is_empty(), "{}", case.id);
    }
}

#[test]
fn q180_cards_fingerprint_match_pinned_oracle_text() {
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
