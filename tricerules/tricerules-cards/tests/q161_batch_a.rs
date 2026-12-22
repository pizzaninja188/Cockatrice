//! Registry conformance for the queue-v161 cohorts.
//!
//! Another-creature-dies optional counters, restricted any-color mana for creature spells, and
//! creature-spell cast sacrifice triggers. Identity, printed values and typed shapes come from the
//! pinned bulk and printed Oracle text, not from the definitions under test.
use tricerules_cards::primitives::{
    Amount, CardTypeFilter, CastTriggerPlayer, EffectSubject, PermanentEventFilter,
    PermanentTypeFilter, SpellCastFilter, SpellEffectKind, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityCost, AbilityPresentation, CardDefinition, CardFace, ChoicePresentation,
    Color, CounterKind, Keyword, Layout, ManaAmount, ManaCost, ManaSpendingRestriction,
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
    &definition(id).faces[0]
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
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "algae_gharial",
        face_id: "algae_gharial",
        name: "Algae Gharial",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Crocodile"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "401c349e2ad9138b98139162db1088c234a47d625ccc93a2292b4bef7346cb7a",
    },
    NormalIdentity {
        id: "scavenger_drake",
        face_id: "scavenger_drake",
        name: "Scavenger Drake",
        cost: "{3}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Drake"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "734c47cf5fc5b48c59f8eb2866005a5c5ed71dbb1b7a06603b5256e417b06e82",
    },
    NormalIdentity {
        id: "rockslide_elemental",
        face_id: "rockslide_elemental",
        name: "Rockslide Elemental",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Creature", "Elemental"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "7464bb96d02dfee0631f390daa676d583ab48ea8b1b6dcd519b4aee7229246a4",
    },
    NormalIdentity {
        id: "ancient_ziggurat",
        face_id: "ancient_ziggurat",
        name: "Ancient Ziggurat",
        cost: "",
        mana_value: 0,
        colors: &[],
        color_identity: &[],
        types: &["Land"],
        power: None,
        toughness: None,
        fingerprint: "2a586edaa439be769cac3d7d96777685059c46f5333bb36d026550c2317d8aaa",
    },
    NormalIdentity {
        id: "beastcaller_savant",
        face_id: "beastcaller_savant",
        name: "Beastcaller Savant",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Elf", "Shaman", "Ally"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "ea943c6013e8b5fa0050fe4a07b8ec80808ee6c865287e7c179456b9924eca1c",
    },
    NormalIdentity {
        id: "humble_naturalist",
        face_id: "humble_naturalist",
        name: "Humble Naturalist",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Human", "Druid"],
        power: Some(1),
        toughness: Some(3),
        fingerprint: "2a586edaa439be769cac3d7d96777685059c46f5333bb36d026550c2317d8aaa",
    },
    NormalIdentity {
        id: "skittering_horror",
        face_id: "skittering_horror",
        name: "Skittering Horror",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Phyrexian", "Horror"],
        power: Some(4),
        toughness: Some(3),
        fingerprint: "ff4b99e81dc08f328bfa788e415fefb9003d0e7e1be357fbd579ae4dbdd43852",
    },
    NormalIdentity {
        id: "skittering_monstrosity",
        face_id: "skittering_monstrosity",
        name: "Skittering Monstrosity",
        cost: "{3}{B}{B}",
        mana_value: 5,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Horror"],
        power: Some(5),
        toughness: Some(5),
        fingerprint: "ff4b99e81dc08f328bfa788e415fefb9003d0e7e1be357fbd579ae4dbdd43852",
    },
    NormalIdentity {
        id: "skittering_skirge",
        face_id: "skittering_skirge",
        name: "Skittering Skirge",
        cost: "{B}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Phyrexian", "Imp"],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "04eb68843fc191efff8d167fc0642b0572c74db0a9a5e0507aaee660baa8a86c",
    },
];

fn assert_identity(case: &NormalIdentity) {
    let card = definition(case.id);
    assert_eq!(card.name, case.name, "{}: name", case.id);
    assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
    assert_eq!(card.face_count(), 1, "{}: single face", case.id);
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: registry resolves the printed name",
        case.id
    );
    let f = face(case.id);
    assert_eq!(f.face_id.as_str(), case.face_id, "{}: face id", case.id);
    assert_eq!(f.name, case.name, "{}: face name", case.id);
    assert_eq!(
        f.mana_cost,
        ManaCost::parse(case.cost).expect("printed cost"),
        "{}: cost",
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
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: types",
        case.id
    );
    assert_eq!(f.power, case.power, "{}: power", case.id);
    assert_eq!(f.toughness, case.toughness, "{}: toughness", case.id);
}

#[test]
fn q161_dies_another_counter_cards_match_printed_shape() {
    for (offset, keyword) in [Keyword::Shroud, Keyword::Flying, Keyword::FirstStrike]
        .into_iter()
        .enumerate()
    {
        let case = &NORMALS[offset];
        assert_identity(case);
        let f = face(case.id);
        assert_eq!(f.keywords, [keyword], "{}: printed keyword", case.id);
        assert!(f.spell_effect.is_empty());
        assert!(f.activated_abilities.is_empty());
        assert!(f.static_abilities.is_empty());
        assert!(f.additional_costs.is_empty());
        let [ability] = f.triggered_abilities.as_slice() else {
            panic!("{}: exactly one triggered ability", case.id);
        };
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{}: trigger line mapping",
            case.id
        );
        assert_eq!(
            ability.trigger,
            TriggerCondition::WheneverCreatureDies {
                controller: CastTriggerPlayer::AnyPlayer,
                filter: PermanentEventFilter {
                    permanent_type: Some(PermanentTypeFilter::Creature),
                    exclude_source: true,
                    ..PermanentEventFilter::default()
                },
            },
            "{}: any player's another creature dies",
            case.id
        );
        assert!(ability.may, "{}: printed optional may", case.id);
        assert!(
            matches!(
                ability.effect.as_slice(),
                [SpellEffectKind::PutCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                    subject: EffectSubject::Source,
                }]
            ),
            "{}: one +1/+1 counter on the source",
            case.id
        );
    }
}

fn expected_any_color_options() -> [ManaAmount; 5] {
    [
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
    ]
}

#[test]
fn q161_creature_spell_mana_cards_match_restricted_any_color_mana() {
    let cases = [
        ("ancient_ziggurat", false, vec![1]),
        ("beastcaller_savant", true, vec![2]),
        ("humble_naturalist", false, vec![1]),
    ];
    for (offset, (id, haste, oracle_lines)) in cases.into_iter().enumerate() {
        let case = &NORMALS[3 + offset];
        assert_identity(case);
        let f = face(id);
        assert_eq!(
            f.keywords,
            if haste { vec![Keyword::Haste] } else { vec![] },
            "{id}: printed haste only on Beastcaller Savant"
        );
        assert!(f.spell_effect.is_empty());
        assert!(f.triggered_abilities.is_empty());
        assert!(f.static_abilities.is_empty());
        assert!(f.additional_costs.is_empty());
        let [ability] = f.activated_abilities.as_slice() else {
            panic!("{id}: exactly one activated mana ability");
        };
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(oracle_lines.clone()),
            "{id}: ability line mapping"
        );
        assert_eq!(ability.costs, [AbilityCost::Tap], "{id}: {{T}} cost");
        let [SpellEffectKind::ProduceMana {
            options,
            commander_color_identity: false,
            restriction:
                Some(ManaSpendingRestriction {
                    presentation,
                    unrestricted: false,
                    cast_spell,
                    activate_ability,
                    activate_any_ability: false,
                    all_nonspell_costs: false,
                    special_actions,
                    spending_effects,
                    ..
                }),
            conditional: None,
        }] = ability.effect.as_slice()
        else {
            panic!("{id}: one restricted any-color ProduceMana effect");
        };
        assert_eq!(
            options.as_slice(),
            &expected_any_color_options(),
            "{id}: five single-color options"
        );
        assert_eq!(
            presentation,
            &ChoicePresentation::OracleLines(oracle_lines),
            "{id}: restriction presentation maps the printed line"
        );
        assert_eq!(cast_spell.len(), 1, "{id}: one cast-spell filter");
        assert_eq!(
            cast_spell[0].card_type,
            Some(CardTypeFilter::Creature),
            "{id}: only creature spells"
        );
        assert_eq!(cast_spell[0].subtype, None, "{id}: no subtype restriction");
        assert!(activate_ability.is_empty(), "{id}");
        assert!(special_actions.is_empty(), "{id}");
        assert!(spending_effects.is_empty(), "{id}");
    }
}

#[test]
fn q161_cast_creature_sacrifice_cards_match_trigger_and_payload() {
    let cases = [
        ("skittering_horror", false, vec![1]),
        ("skittering_monstrosity", false, vec![1]),
        ("skittering_skirge", true, vec![2]),
    ];
    for (offset, (id, flying, oracle_lines)) in cases.into_iter().enumerate() {
        let case = &NORMALS[6 + offset];
        assert_identity(case);
        let f = face(id);
        assert_eq!(
            f.keywords,
            if flying {
                vec![Keyword::Flying]
            } else {
                vec![]
            },
            "{id}: printed flying only on Skittering Skirge"
        );
        assert!(f.spell_effect.is_empty());
        assert!(f.activated_abilities.is_empty());
        assert!(f.static_abilities.is_empty());
        assert!(f.additional_costs.is_empty());
        let [ability] = f.triggered_abilities.as_slice() else {
            panic!("{id}: exactly one triggered ability");
        };
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(oracle_lines),
            "{id}: trigger line mapping"
        );
        match &ability.trigger {
            TriggerCondition::WheneverPlayerCastsSpell {
                caster,
                filter,
                ordinal,
                ..
            } => {
                assert_eq!(*caster, CastTriggerPlayer::Controller, "{id}: you cast");
                assert_eq!(
                    filter,
                    &SpellCastFilter {
                        card_type: Some(CardTypeFilter::Creature),
                        ..SpellCastFilter::default()
                    },
                    "{id}: a creature spell"
                );
                assert_eq!(*ordinal, None, "{id}: every creature spell cast");
            }
            other => panic!("{id}: unexpected trigger {other:?}"),
        }
        assert!(!ability.may, "{id}: mandatory trigger");
        assert!(
            matches!(
                ability.effect.as_slice(),
                [SpellEffectKind::Sacrifice {
                    subject: EffectSubject::Source,
                }]
            ),
            "{id}: sacrifice the source"
        );
    }
}

#[test]
fn q161_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let rows = fingerprint_rows(case.id);
        assert_eq!(rows.len(), 1, "{}: one fingerprint row", case.id);
        let row = &rows[0];
        assert_eq!(row.len(), 5, "{}: fingerprint row shape", case.id);
        assert_eq!(row[1], case.name, "{}: fingerprint name", case.id);
        assert_eq!(row[2], case.face_id, "{}: fingerprint face id", case.id);
        assert_eq!(row[3], case.name, "{}: fingerprint face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
