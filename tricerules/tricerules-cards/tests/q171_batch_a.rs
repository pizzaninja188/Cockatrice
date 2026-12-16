//! Registry conformance for the queue-v171 cohorts.
//!
//! * `q171-01-delirium-self-modifiers`: Moldgraf Scavenger, Gnarlwood Dryad, Foul Watcher.
//! * `q171-02-powerstone-etb-tokens`: Koilos Roc, Stone Retrieval Unit, Argothian Opportunist.
//! * `q171-03-aura-regenerate-grants`: Regeneration, Gaea's Embrace, Serpent Skin.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, CardTypeFilter, Cohort,
    CohortAggregate, CountExpression, EffectSubject, GameCondition, LibraryPartitionKind,
    ObjectFilter, PlayerRecipient, RelativePlayerSet, SpellEffectKind, StaticAbilityDef,
    TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Keyword, Layout, ManaAmount,
    ManaCost, ManaSpendingRestriction,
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
        id: "moldgraf_scavenger",
        face_id: "moldgraf_scavenger",
        name: "Moldgraf Scavenger",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Fungus"],
        power: Some(0),
        toughness: Some(4),
        fingerprint: "186e11717f584cb71b1213a458ed13e09bc0bc4f794fc0a862e44326a670c138",
    },
    NormalIdentity {
        id: "gnarlwood_dryad",
        face_id: "gnarlwood_dryad",
        name: "Gnarlwood Dryad",
        cost: "{G}",
        mana_value: 1,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Dryad", "Horror"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "c8d6d89331c095130434295386b4bde16a8ac1f75f07d92cf7f850f65e32b0db",
    },
    NormalIdentity {
        id: "foul_watcher",
        face_id: "foul_watcher",
        name: "Foul Watcher",
        cost: "{1}{U}",
        mana_value: 2,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Nightmare", "Bird"],
        power: Some(1),
        toughness: Some(2),
        fingerprint: "7de013db982f6b414989f5fc7a3ec625fcfcfa50f9efe0ef69892a3ca3a9ce16",
    },
    NormalIdentity {
        id: "koilos_roc",
        face_id: "koilos_roc",
        name: "Koilos Roc",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Bird"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "3d0c9f5614b4f03842492312a488d2ca785f494cfb5c8a7c53397f5a7982cafc",
    },
    NormalIdentity {
        id: "stone_retrieval_unit",
        face_id: "stone_retrieval_unit",
        name: "Stone Retrieval Unit",
        cost: "{4}",
        mana_value: 4,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact", "Creature", "Construct"],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "ab3cf2d9272b53485224c7e0e1b13696fbbdd231c45e869e544e3343c6d1e92d",
    },
    NormalIdentity {
        id: "argothian_opportunist",
        face_id: "argothian_opportunist",
        name: "Argothian Opportunist",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Human", "Scout"],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "ab3cf2d9272b53485224c7e0e1b13696fbbdd231c45e869e544e3343c6d1e92d",
    },
    NormalIdentity {
        id: "regeneration",
        face_id: "regeneration",
        name: "Regeneration",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "3ac27bf772aca94a85867f3da70ea7c50315d2e830ccc3e5d3625e1f419d321e",
    },
    NormalIdentity {
        id: "gaeas_embrace",
        face_id: "gaeas_embrace",
        name: "Gaea's Embrace",
        cost: "{2}{G}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "7357500eb9944f82c44850840a00df20e76d8cb9df3fe0ca987a625034ce9816",
    },
    NormalIdentity {
        id: "serpent_skin",
        face_id: "serpent_skin",
        name: "Serpent Skin",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "284d0e356fe5e2626f76f2ff9acc59f1c38e9eac06846805645486e9285b6c33",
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
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: registry resolves printed name to canonical id",
        case.id
    );
}

fn assert_delirium_condition(condition: &GameCondition, id: &str) {
    let GameCondition::Quantity {
        count:
            CountExpression::Cohort {
                cohort: Cohort::Graveyard { owners, filter },
                aggregate: CohortAggregate::DistinctCardTypes,
            },
        min,
        max,
    } = condition
    else {
        panic!("{id}: expected distinct-card-types graveyard quantity, got {condition:?}");
    };
    assert_eq!(
        *owners,
        RelativePlayerSet::Controller,
        "{id}: your graveyard"
    );
    assert_eq!(*filter, None, "{id}: any graveyard card");
    assert_eq!(*min, Some(4), "{id}: four or more card types");
    assert_eq!(*max, None, "{id}: no upper bound");
}

fn mana_restriction(face: &CardFace, expected: ManaAmount) -> &ManaSpendingRestriction {
    let ability = &face.activated_abilities[0];
    assert_eq!(ability.costs, [AbilityCost::Tap]);
    let [SpellEffectKind::ProduceMana {
        commander_color_identity: false,
        options,
        restriction: Some(restriction),
        conditional: None,
    }] = ability.effect.as_slice()
    else {
        panic!("expected one restricted mana effect")
    };
    assert_eq!(options, &[expected]);
    restriction
}

#[test]
fn q171_batch_identities_match_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q171_delirium_self_modifiers_match_printed_shape() {
    let cases = [
        ("moldgraf_scavenger", 1u16, 3i32, 0i32, None),
        ("gnarlwood_dryad", 2, 2, 2, None),
        ("foul_watcher", 3, 1, 0, Some((2u16, 1u32))),
    ];
    for (id, line, delta_power, delta_toughness, surveil) in cases {
        let f = face(id);
        assert!(f.spell_effect.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.targeting.is_none(), "{id}");
        assert!(f.evasions.is_empty(), "{id}");
        assert!(f.protections.is_empty(), "{id}");
        assert!(f.spell_program.is_none(), "{id}");
        let [static_ability] = f.static_abilities.as_slice() else {
            panic!("{id}: one static ability");
        };
        assert_eq!(static_ability.ability_id.as_str(), "static_01", "{id}");
        assert_eq!(
            static_ability.presentation,
            AbilityPresentation::OracleLines(vec![line]),
            "{id}: printed delirium line"
        );
        let StaticAbilityDef::ConditionalSelfModifier {
            condition,
            delta_power: power,
            delta_toughness: toughness,
            keywords,
            ..
        } = &static_ability.definition
        else {
            panic!("{id}: conditional self modifier");
        };
        assert_eq!((*power, *toughness), (delta_power, delta_toughness), "{id}");
        assert!(keywords.is_empty(), "{id}: no granted keywords");
        assert_delirium_condition(condition, id);

        match surveil {
            Some((trigger_line, count)) => {
                assert!(f.triggered_abilities.len() == 1, "{id}: one entry trigger");
                let trigger = &f.triggered_abilities[0];
                assert_eq!(trigger.ability_id.as_str(), "triggered_01", "{id}");
                assert_eq!(
                    trigger.presentation,
                    AbilityPresentation::OracleLines(vec![trigger_line]),
                    "{id}: surveil line"
                );
                assert_eq!(
                    trigger.trigger,
                    TriggerCondition::WhenSelfEntersBattlefield,
                    "{id}"
                );
                assert_eq!(
                    trigger.effect,
                    [SpellEffectKind::LibraryPartition {
                        count,
                        top_min: 0,
                        top_max: None,
                        kind: LibraryPartitionKind::Surveil,
                    }],
                    "{id}: surveil 1"
                );
                assert!(trigger.targeting.is_none(), "{id}");
            }
            None => assert!(f.triggered_abilities.is_empty(), "{id}"),
        }
    }
    assert_eq!(face("moldgraf_scavenger").keywords, []);
    assert_eq!(face("gnarlwood_dryad").keywords, [Keyword::Deathtouch]);
    assert_eq!(face("foul_watcher").keywords, [Keyword::Flying]);
}

#[test]
fn q171_powerstone_etb_tokens_match_printed_shape() {
    let cases = [
        ("koilos_roc", 3u16, vec![Keyword::Flash, Keyword::Flying]),
        ("stone_retrieval_unit", 1, vec![]),
        ("argothian_opportunist", 1, vec![]),
    ];
    for (id, line, keywords) in cases {
        let f = face(id);
        assert!(f.spell_effect.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.targeting.is_none(), "{id}");
        assert!(f.spell_program.is_none(), "{id}");
        assert_eq!(f.keywords, keywords, "{id}: printed keywords");
        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("{id}: one entry trigger");
        };
        assert_eq!(trigger.ability_id.as_str(), "triggered_01", "{id}");
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![line]),
            "{id}: printed token line"
        );
        assert_eq!(
            trigger.trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{id}"
        );
        assert!(
            matches!(
                trigger.effect.as_slice(),
                [SpellEffectKind::CreateTokens {
                    token,
                    count,
                    who,
                    tapped,
                    ..
                }] if token == "powerstone"
                    && *count == Amount::Fixed(1)
                    && *who == PlayerRecipient::Controller
                    && *tapped
            ),
            "{id}: creates one tapped Powerstone token for the controller: {:?}",
            trigger.effect
        );
        assert!(trigger.targeting.is_none(), "{id}");
    }

    let registry = registry::global();
    assert!(registry.is_token("powerstone"));
    let token = registry.get("powerstone").expect("Powerstone token");
    assert_eq!(token.name, "Powerstone");
    let token_face = token.primary_face();
    assert_eq!(token_face.face_id.as_str(), "powerstone");
    assert_eq!(
        token_face
            .types
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["Artifact", "Powerstone"]
    );
    assert!(token_face.colors().is_empty(), "Powerstone is colorless");
    assert_eq!((token_face.power, token_face.toughness), (None, None));
    assert!(token_face.static_abilities.is_empty());
    assert!(token_face.triggered_abilities.is_empty());
    let [ability] = token_face.activated_abilities.as_slice() else {
        panic!("Powerstone: one activated mana ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(ability.presentation, AbilityPresentation::Fallback);
    assert_eq!(ability.costs, [AbilityCost::Tap]);
    assert!(ability.targeting.is_none());
    let restriction = mana_restriction(
        token_face,
        ManaAmount {
            c: 1,
            ..Default::default()
        },
    );
    assert_eq!(restriction.cast_spell.len(), 1);
    assert_eq!(
        restriction.cast_spell[0].card_type,
        Some(CardTypeFilter::Artifact)
    );
    assert!(!restriction.activate_any_ability);
    assert!(restriction.all_nonspell_costs);
    assert!(restriction.activate_ability.is_empty());
    assert!(restriction.special_actions.is_empty());
}

#[test]
fn q171_aura_regenerate_grants_match_printed_shape() {
    struct AuraCase {
        id: &'static str,
        face_keywords: &'static [Keyword],
        static_line: Option<u16>,
        delta: (i32, i32),
        static_keywords: &'static [Keyword],
        activation_line: u16,
    }
    let cases = [
        AuraCase {
            id: "regeneration",
            face_keywords: &[],
            static_line: None,
            delta: (0, 0),
            static_keywords: &[],
            activation_line: 2,
        },
        AuraCase {
            id: "gaeas_embrace",
            face_keywords: &[],
            static_line: Some(2),
            delta: (3, 3),
            static_keywords: &[Keyword::Trample],
            activation_line: 3,
        },
        AuraCase {
            id: "serpent_skin",
            face_keywords: &[Keyword::Flash],
            static_line: Some(3),
            delta: (1, 1),
            static_keywords: &[],
            activation_line: 4,
        },
    ];
    for case in cases {
        let id = case.id;
        let f = face(id);
        assert_eq!(f.keywords, case.face_keywords, "{id}: printed keywords");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.evasions.is_empty(), "{id}");
        assert!(f.protections.is_empty(), "{id}");
        assert!(f.spell_program.is_none(), "{id}");
        let [SpellEffectKind::AuraAttach { target }] = f.spell_effect.as_slice() else {
            panic!("{id}: one AuraAttach effect");
        };
        assert_eq!(
            *target,
            ObjectFilter::default_creature(),
            "{id}: Enchant creature"
        );

        match case.static_line {
            Some(line) => {
                let [static_ability] = f.static_abilities.as_slice() else {
                    panic!("{id}: one static ability");
                };
                assert_eq!(static_ability.ability_id.as_str(), "static_01", "{id}");
                assert_eq!(
                    static_ability.presentation,
                    AbilityPresentation::OracleLines(vec![line]),
                    "{id}: printed modifier line"
                );
                let StaticAbilityDef::AttachedModifier {
                    delta_power,
                    delta_toughness,
                    keywords,
                    activated_abilities,
                    triggered_abilities,
                    ..
                } = &static_ability.definition
                else {
                    panic!("{id}: attached modifier");
                };
                assert_eq!(
                    (*delta_power, *delta_toughness),
                    case.delta,
                    "{id}: printed attached P/T modifier"
                );
                assert_eq!(*keywords, case.static_keywords, "{id}");
                assert!(activated_abilities.is_empty(), "{id}");
                assert!(triggered_abilities.is_empty(), "{id}");
            }
            None => assert!(f.static_abilities.is_empty(), "{id}"),
        }

        let [ability] = f.activated_abilities.as_slice() else {
            panic!("{id}: one activated ability");
        };
        assert_eq!(ability.ability_id.as_str(), "activated_01", "{id}");
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![case.activation_line]),
            "{id}: printed regeneration line"
        );
        assert_eq!(ability.source_zone, AbilitySourceZone::Battlefield, "{id}");
        assert_eq!(ability.timing, ActivationTiming::Normal, "{id}");
        assert_eq!(
            ability.costs,
            [AbilityCost::Mana(
                ManaCost::parse("{G}").expect("printed activation mana")
            )],
            "{id}: printed activation cost"
        );
        assert_eq!(
            ability.effect,
            [SpellEffectKind::Regenerate {
                subject: EffectSubject::AttachedObject,
            }],
            "{id}: Regenerate enchanted creature"
        );
        assert!(ability.targeting.is_none(), "{id}");
        assert!(ability.program.is_none(), "{id}");
        assert!(ability.modal.is_none(), "{id}");
    }
}

#[test]
fn q171_cards_fingerprint_match_pinned_oracle_text() {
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
