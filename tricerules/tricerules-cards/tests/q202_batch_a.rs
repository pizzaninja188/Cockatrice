//! Registry conformance for the queue-v202 three-family batch.
//!
//! * `q202-01-subtype-anthem-lords-ii`: six creature subtype/artifact/colorless anthem lords.
//! * `q202-02-aura-modifiers-ii`: five Aura P/T, color, type and keyword/restriction modifiers.
//! * `q202-03-snow-activated-cohort`: nine Snow cards with `{S}` activated abilities.
//!
//! Expected values are printed source data from the pinned bulk or printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, CombatRestrictionScope, CreatureScopeController, EffectSubject, Keyword,
    ObjectFilter, PermanentTypeFilter, SpellEffectKind, StaticAbilityDef, TargetKind,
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
        id: "drogskol_captain",
        face_id: "drogskol_captain",
        name: "Drogskol Captain",
        cost: "{1}{W}{U}",
        mana_value: 3,
        colors: &[Color::White, Color::Blue],
        color_identity: &[Color::White, Color::Blue],
        supertypes: &[],
        types: &["Creature", "Spirit", "Soldier"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Flying],
        fingerprint: "17c0ccbdc0c5673aff2197ade795abf5f5b982ac7372d42ad424f0e780be7c6e",
    },
    NormalIdentity {
        id: "knight_exemplar",
        face_id: "knight_exemplar",
        name: "Knight Exemplar",
        cost: "{1}{W}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Knight"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::FirstStrike],
        fingerprint: "6aed6a335f5e357c6d0a837796cf87c3ec29c35df47edc0c5d3108856ef2b3c5",
    },
    NormalIdentity {
        id: "stromkirk_captain",
        face_id: "stromkirk_captain",
        name: "Stromkirk Captain",
        cost: "{1}{B}{R}",
        mana_value: 3,
        colors: &[Color::Black, Color::Red],
        color_identity: &[Color::Black, Color::Red],
        supertypes: &[],
        types: &["Creature", "Vampire", "Soldier"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::FirstStrike],
        fingerprint: "77a49aee3659bb14efe4d6bd066e5b7fb2bc5efed3d4dbbc091961d9ec4ed91f",
    },
    NormalIdentity {
        id: "oathsworn_giant",
        face_id: "oathsworn_giant",
        name: "Oathsworn Giant",
        cost: "{4}{W}{W}",
        mana_value: 6,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Giant", "Soldier"],
        power: Some(3),
        toughness: Some(4),
        keywords: &[Keyword::Vigilance],
        fingerprint: "1a1b3e6422a04d60077844fc0a2c3cfc0b5b5c3fb8d43d3b2bec40e2f6448a61",
    },
    NormalIdentity {
        id: "battleground_geist",
        face_id: "battleground_geist",
        name: "Battleground Geist",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Spirit"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[Keyword::Flying],
        fingerprint: "e7894cffdd9b025a1956fa24190f0bff485a48231b9606325b7832c2ef748a10",
    },
    NormalIdentity {
        id: "chief_of_the_foundry",
        face_id: "chief_of_the_foundry",
        name: "Chief of the Foundry",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact", "Creature", "Construct"],
        power: Some(2),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "653f4a48f421f0f1b919fefe6d6ff99f35171e385ad37e87590a0a1e13b01cfe",
    },
    NormalIdentity {
        id: "cast_into_darkness",
        face_id: "cast_into_darkness",
        name: "Cast into Darkness",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "3142dec74712fe907ec63fba98b4f2a1828bd951b90cb63b17be592638007ff6",
    },
    NormalIdentity {
        id: "defensive_stance",
        face_id: "defensive_stance",
        name: "Defensive Stance",
        cost: "{U}",
        mana_value: 1,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "b0345a47fb9a35e265105bcd9ca6488e4ba8bc0f9c6e3e984a32f6bd8241bdbb",
    },
    NormalIdentity {
        id: "sinister_strength",
        face_id: "sinister_strength",
        name: "Sinister Strength",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "1c5757c47305950a46d804b212407503f8f9cdb7d7a524d5372495c0731556bb",
    },
    NormalIdentity {
        id: "call_to_serve",
        face_id: "call_to_serve",
        name: "Call to Serve",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "fdc7279b71dc2cfbad12eae0e6d981d49496a96a0fb961a5249f914fa6f996b2",
    },
    NormalIdentity {
        id: "tall_as_a_beanstalk",
        face_id: "tall_as_a_beanstalk",
        name: "Tall as a Beanstalk",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "9ecfdf0b6ac5223345408452856e09b5734247ded7dfd9054681919249e852e9",
    },
    NormalIdentity {
        id: "frost_raptor",
        face_id: "frost_raptor",
        name: "Frost Raptor",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &["Snow"],
        types: &["Creature", "Bird"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Flying],
        fingerprint: "f7bcd4daef040b2bc2878f895086c5d7d156382bf4775fc3cae17a18de107633",
    },
    NormalIdentity {
        id: "ohran_yeti",
        face_id: "ohran_yeti",
        name: "Ohran Yeti",
        cost: "{3}{R}",
        mana_value: 4,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &["Snow"],
        types: &["Creature", "Yeti"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "5a1b194f1bd85fc562e720c0eb3058944d3a938d3192e3f10befd164d9ada0a2",
    },
    NormalIdentity {
        id: "icebind_pillar",
        face_id: "icebind_pillar",
        name: "Icebind Pillar",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &["Snow"],
        types: &["Artifact"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "1b290235a57c367214ecf782a92f3ea331ad99c8ce03bd2dcc6889502bc7f13b",
    },
    NormalIdentity {
        id: "phyrexian_snowcrusher",
        face_id: "phyrexian_snowcrusher",
        name: "Phyrexian Snowcrusher",
        cost: "{6}",
        mana_value: 6,
        colors: &[],
        color_identity: &[],
        supertypes: &["Snow"],
        types: &["Artifact", "Creature", "Phyrexian", "Juggernaut"],
        power: Some(6),
        toughness: Some(5),
        keywords: &[],
        fingerprint: "1b1085b1236e8c8f7b136a744ac3a70fc1da31e9985ec096529f95ee23bc0646",
    },
    NormalIdentity {
        id: "goblin_rimerunner",
        face_id: "goblin_rimerunner",
        name: "Goblin Rimerunner",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &["Snow"],
        types: &["Creature", "Goblin", "Warrior"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "80f476c41427b0994dba7dd9bcdb6750959c4ebc0f724ca52aa0de9055416f89",
    },
    NormalIdentity {
        id: "thermopod",
        face_id: "thermopod",
        name: "Thermopod",
        cost: "{4}{R}",
        mana_value: 5,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &["Snow"],
        types: &["Creature", "Slug"],
        power: Some(4),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "d2be596bda026ba4840a3578c93b936019b56942b8a27905e61c2ee1ffa1d948",
    },
    NormalIdentity {
        id: "diamond_faerie",
        face_id: "diamond_faerie",
        name: "Diamond Faerie",
        cost: "{2}{G}{W}{U}",
        mana_value: 5,
        colors: &[Color::Green, Color::White, Color::Blue],
        color_identity: &[Color::White, Color::Blue, Color::Green],
        supertypes: &["Snow"],
        types: &["Creature", "Faerie"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[Keyword::Flying],
        fingerprint: "1fabf85d40c877b0800861777fa32534155abab358efeae9c78f446381b31649",
    },
    NormalIdentity {
        id: "icehide_troll",
        face_id: "icehide_troll",
        name: "Icehide Troll",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &["Snow"],
        types: &["Creature", "Troll", "Warrior"],
        power: Some(2),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "85996893683a99cf11dce38936f5bf423cfa07d98ec8263f5776cbe05099ce18",
    },
    NormalIdentity {
        id: "mouth_of_ronom",
        face_id: "mouth_of_ronom",
        name: "Mouth of Ronom",
        cost: "",
        mana_value: 0,
        colors: &[],
        color_identity: &[],
        supertypes: &["Snow"],
        types: &["Land"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "3f56b4c697cd5e27ac9471a11fa3d930e5629096ed2424d6c042afa9385f5b7b",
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
        "{}: printed color identity",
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
fn q202_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q202_cards_fingerprint_match_pinned_oracle_text() {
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

struct LordShape {
    id: &'static str,
    subtype: Option<&'static str>,
    artifact_creature: bool,
    delta_power: i32,
    delta_toughness: i32,
    printed_keywords: &'static [Keyword],
    granted_keyword: Option<Keyword>,
    anthem_line: u16,
}

const LORD_SHAPES: &[LordShape] = &[
    LordShape {
        id: "drogskol_captain",
        subtype: Some("Spirit"),
        artifact_creature: false,
        delta_power: 1,
        delta_toughness: 1,
        printed_keywords: &[Keyword::Flying],
        granted_keyword: Some(Keyword::Hexproof),
        anthem_line: 2,
    },
    LordShape {
        id: "knight_exemplar",
        subtype: Some("Knight"),
        artifact_creature: false,
        delta_power: 1,
        delta_toughness: 1,
        printed_keywords: &[Keyword::FirstStrike],
        granted_keyword: Some(Keyword::Indestructible),
        anthem_line: 2,
    },
    LordShape {
        id: "stromkirk_captain",
        subtype: Some("Vampire"),
        artifact_creature: false,
        delta_power: 1,
        delta_toughness: 1,
        printed_keywords: &[Keyword::FirstStrike],
        granted_keyword: Some(Keyword::FirstStrike),
        anthem_line: 2,
    },
    LordShape {
        id: "oathsworn_giant",
        subtype: None,
        artifact_creature: false,
        delta_power: 0,
        delta_toughness: 2,
        printed_keywords: &[Keyword::Vigilance],
        granted_keyword: Some(Keyword::Vigilance),
        anthem_line: 2,
    },
    LordShape {
        id: "battleground_geist",
        subtype: Some("Spirit"),
        artifact_creature: false,
        delta_power: 1,
        delta_toughness: 0,
        printed_keywords: &[Keyword::Flying],
        granted_keyword: None,
        anthem_line: 2,
    },
    LordShape {
        id: "chief_of_the_foundry",
        subtype: None,
        artifact_creature: true,
        delta_power: 1,
        delta_toughness: 1,
        printed_keywords: &[],
        granted_keyword: None,
        anthem_line: 1,
    },
];

fn assert_lord_filter(
    filter: &tricerules_cards::primitives::CreatureScopeFilter,
    case: &LordShape,
) {
    assert_eq!(
        filter.controller,
        Some(CreatureScopeController::YouControl),
        "{}: controller scope",
        case.id
    );
    assert!(
        filter.exclude_self,
        "{}: printed other excludes source",
        case.id
    );
    assert_eq!(filter.matching.kind, TargetKind::Creature, "{}", case.id);
    assert_eq!(
        filter.matching.required_subtypes,
        case.subtype
            .map(str::to_owned)
            .into_iter()
            .collect::<Vec<_>>(),
        "{}: subtype",
        case.id
    );
    if case.artifact_creature {
        assert_eq!(
            filter.matching.permanent_types,
            [PermanentTypeFilter::Artifact],
            "{}: artifact creature filter",
            case.id
        );
    } else {
        assert!(
            filter.matching.permanent_types.is_empty(),
            "{}: no permanent-type filter",
            case.id
        );
    }
    assert_eq!(filter.matching.tapped, None, "{}", case.id);
    assert_eq!(filter.matching.is_color, None, "{}", case.id);
    assert!(filter.matching.required_keywords.is_empty(), "{}", case.id);
    assert_eq!(filter.matching.combat_role, None, "{}", case.id);
}

#[test]
fn q202_subtype_lords_ii_match_printed_shapes() {
    for case in LORD_SHAPES {
        let f = face(case.id);
        assert_eq!(
            f.keywords, case.printed_keywords,
            "{}: printed keywords",
            case.id
        );
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        assert!(f.targeting.is_none(), "{}", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.supertypes.is_empty(), "{}", case.id);
        let expected_statics = if case.granted_keyword.is_some() { 2 } else { 1 };
        assert_eq!(
            f.static_abilities.len(),
            expected_statics,
            "{}: static ability count",
            case.id
        );
        let anthem = &f.static_abilities[0];
        assert_eq!(anthem.ability_id.as_str(), "static_01", "{}", case.id);
        assert_eq!(
            anthem.presentation,
            AbilityPresentation::OracleLines(vec![case.anthem_line]),
            "{}: anthem presentation line",
            case.id
        );
        let StaticAbilityDef::AnthemPt {
            filter,
            condition,
            delta_power,
            delta_toughness,
        } = &anthem.definition
        else {
            panic!("{}: expected AnthemPt", case.id);
        };
        assert_eq!(*condition, None, "{}", case.id);
        assert_lord_filter(filter, case);
        assert_eq!(
            (*delta_power, *delta_toughness),
            (case.delta_power, case.delta_toughness),
            "{}: printed anthem modifier",
            case.id
        );
        if let Some(keyword) = case.granted_keyword {
            let granted = &f.static_abilities[1];
            assert_eq!(granted.ability_id.as_str(), "static_02", "{}", case.id);
            assert_eq!(
                granted.presentation,
                AbilityPresentation::OracleLines(vec![case.anthem_line]),
                "{}: granted keyword presentation line",
                case.id
            );
            let StaticAbilityDef::AnthemKeyword {
                filter: keyword_filter,
                condition: keyword_condition,
                keyword: actual_keyword,
            } = &granted.definition
            else {
                panic!("{}: expected AnthemKeyword", case.id);
            };
            assert_eq!(*keyword_condition, None, "{}", case.id);
            assert_lord_filter(keyword_filter, case);
            assert_eq!(*actual_keyword, keyword, "{}: granted keyword", case.id);
        }
    }
}

struct AuraShape {
    id: &'static str,
    delta_power: i32,
    delta_toughness: i32,
    keywords: &'static [Keyword],
    cant_block: bool,
    set_colors: Option<&'static [Color]>,
    added_creature_type: Option<&'static str>,
    enchant_not_black: bool,
}

const AURA_SHAPES: &[AuraShape] = &[
    AuraShape {
        id: "cast_into_darkness",
        delta_power: -2,
        delta_toughness: 0,
        keywords: &[],
        cant_block: true,
        set_colors: None,
        added_creature_type: None,
        enchant_not_black: false,
    },
    AuraShape {
        id: "defensive_stance",
        delta_power: -1,
        delta_toughness: 1,
        keywords: &[],
        cant_block: false,
        set_colors: None,
        added_creature_type: None,
        enchant_not_black: false,
    },
    AuraShape {
        id: "sinister_strength",
        delta_power: 3,
        delta_toughness: 1,
        keywords: &[],
        cant_block: false,
        set_colors: Some(&[Color::Black]),
        added_creature_type: None,
        enchant_not_black: false,
    },
    AuraShape {
        id: "call_to_serve",
        delta_power: 1,
        delta_toughness: 2,
        keywords: &[Keyword::Flying],
        cant_block: false,
        set_colors: None,
        added_creature_type: Some("Angel"),
        enchant_not_black: true,
    },
    AuraShape {
        id: "tall_as_a_beanstalk",
        delta_power: 3,
        delta_toughness: 3,
        keywords: &[Keyword::Reach],
        cant_block: false,
        set_colors: None,
        added_creature_type: Some("Giant"),
        enchant_not_black: false,
    },
];

#[test]
fn q202_aura_modifiers_ii_match_printed_shapes() {
    for case in AURA_SHAPES {
        let f = face(case.id);
        assert_eq!(f.types, ["Enchantment", "Aura"], "{}", case.id);
        assert_eq!((f.power, f.toughness), (None, None), "{}", case.id);
        assert!(f.keywords.is_empty(), "{}", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.targeting.is_none(), "{}", case.id);
        let expected_target = if case.enchant_not_black {
            ObjectFilter {
                kind: TargetKind::Creature,
                not_color: Some(Color::Black),
                ..ObjectFilter::default()
            }
        } else {
            ObjectFilter::default_creature()
        };
        assert_eq!(
            f.spell_effect,
            [SpellEffectKind::AuraAttach {
                target: expected_target,
            }],
            "{}: enchant restriction",
            case.id
        );
        let [ability] = f.static_abilities.as_slice() else {
            panic!("{}: exactly one static ability", case.id);
        };
        assert_eq!(ability.ability_id.as_str(), "static_01", "{}", case.id);
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{}: presentation line",
            case.id
        );
        let StaticAbilityDef::AttachedModifier {
            condition,
            add_types,
            set_types,
            set_colors,
            delta_power,
            delta_toughness,
            remove_all_abilities,
            keywords,
            triggered_abilities,
            activated_abilities,
            restriction,
            doesnt_untap_during_untap_step,
            cant_untap,
            ..
        } = &ability.definition
        else {
            panic!("{}: expected AttachedModifier", case.id);
        };
        assert_eq!(*condition, None, "{}", case.id);
        assert_eq!(*set_types, None, "{}", case.id);
        assert_eq!(
            set_colors.as_deref(),
            case.set_colors,
            "{}: color-setting field",
            case.id
        );
        assert_eq!(
            (*delta_power, *delta_toughness),
            (case.delta_power, case.delta_toughness),
            "{}: printed P/T modifier",
            case.id
        );
        assert_eq!(
            keywords, case.keywords,
            "{}: printed keyword grants",
            case.id
        );
        assert_eq!(
            add_types.creature_types,
            case.added_creature_type
                .map(str::to_owned)
                .into_iter()
                .collect::<Vec<_>>(),
            "{}: added creature type",
            case.id
        );
        assert!(add_types.card_types.is_empty(), "{}", case.id);
        assert!(add_types.land_types.is_empty(), "{}", case.id);
        assert!(!*remove_all_abilities, "{}", case.id);
        assert!(triggered_abilities.is_empty(), "{}", case.id);
        assert!(activated_abilities.is_empty(), "{}", case.id);
        assert_eq!(restriction.cant_block, case.cant_block, "{}", case.id);
        assert!(!restriction.cant_attack, "{}", case.id);
        assert!(!restriction.cant_be_blocked, "{}", case.id);
        assert!(restriction.cant_be_blocked_by.is_empty(), "{}", case.id);
        assert!(
            restriction.cant_block_creatures_matching.is_empty(),
            "{}",
            case.id
        );
        assert_eq!(restriction.minimum_blockers, None, "{}", case.id);
        assert_eq!(restriction.maximum_blockers, None, "{}", case.id);
        assert!(!*doesnt_untap_during_untap_step, "{}", case.id);
        assert!(!*cant_untap, "{}", case.id);
    }
}

fn assert_single_mana_cost(
    ability: &tricerules_cards::ActivatedAbilityDef,
    text: &str,
    label: &str,
) {
    assert_eq!(
        ability.costs,
        [AbilityCost::Mana(cost(text))],
        "{label}: printed mana cost"
    );
}

fn assert_activated(
    ability: &tricerules_cards::ActivatedAbilityDef,
    id: &str,
    line: u16,
    label: &str,
) {
    assert_eq!(ability.ability_id.as_str(), id, "{label}");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![line]),
        "{label}: presentation line"
    );
    assert!(ability.conditions.is_empty(), "{label}");
    assert_eq!(ability.activation_limit, None, "{label}");
}

#[test]
fn q202_snow_activated_cohort_match_printed_shapes() {
    // Frost Raptor: {S}{S}: This creature gains shroud until end of turn.
    let raptor = face("frost_raptor");
    assert_eq!(raptor.supertypes, ["Snow"]);
    assert_eq!(raptor.keywords, [Keyword::Flying]);
    assert!(raptor.spell_effect.is_empty());
    assert!(raptor.static_abilities.is_empty());
    assert!(raptor.triggered_abilities.is_empty());
    let [raptor_ability] = raptor.activated_abilities.as_slice() else {
        panic!("frost_raptor: one activated ability");
    };
    assert_activated(raptor_ability, "activated_01", 2, "frost_raptor");
    assert_single_mana_cost(raptor_ability, "{S}{S}", "frost_raptor");
    assert!(raptor_ability.targeting.is_none());
    assert_eq!(
        raptor_ability.effect,
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords: vec![Keyword::Shroud],
        }]
    );

    // Ohran Yeti: {2}{S}: Target snow creature gains first strike until end of turn.
    let yeti = face("ohran_yeti");
    assert_eq!(yeti.supertypes, ["Snow"]);
    assert!(yeti.keywords.is_empty());
    assert!(yeti.static_abilities.is_empty());
    assert!(yeti.triggered_abilities.is_empty());
    let [yeti_ability] = yeti.activated_abilities.as_slice() else {
        panic!("ohran_yeti: one activated ability");
    };
    assert_activated(yeti_ability, "activated_01", 1, "ohran_yeti");
    assert_single_mana_cost(yeti_ability, "{2}{S}", "ohran_yeti");
    let [SpellEffectKind::GrantKeywords {
        subject: EffectSubject::Chosen(target),
        keywords,
    }] = yeti_ability.effect.as_slice()
    else {
        panic!("ohran_yeti: target first-strike grant");
    };
    assert_eq!(target.kind, TargetKind::Creature);
    assert_eq!(target.required_supertypes, ["Snow"]);
    assert_eq!(keywords.as_slice(), [Keyword::FirstStrike]);
    let groups = &yeti_ability
        .targeting
        .as_ref()
        .expect("ohran_yeti targeting")
        .groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, [0]);
    assert_eq!(groups[0].prompt, "Choose target snow creature");

    // Icebind Pillar: {S}, {T}: Tap target artifact or creature.
    let pillar = face("icebind_pillar");
    assert_eq!(pillar.supertypes, ["Snow"]);
    assert_eq!(pillar.types, ["Artifact"]);
    assert_eq!((pillar.power, pillar.toughness), (None, None));
    assert!(pillar.keywords.is_empty());
    assert!(pillar.static_abilities.is_empty());
    assert!(pillar.triggered_abilities.is_empty());
    let [pillar_ability] = pillar.activated_abilities.as_slice() else {
        panic!("icebind_pillar: one activated ability");
    };
    assert_activated(pillar_ability, "activated_01", 1, "icebind_pillar");
    assert_eq!(
        pillar_ability.costs,
        [AbilityCost::Mana(cost("{S}")), AbilityCost::Tap]
    );
    let [SpellEffectKind::Tap {
        subject: EffectSubject::Chosen(target),
    }] = pillar_ability.effect.as_slice()
    else {
        panic!("icebind_pillar: tap chosen target");
    };
    assert_eq!(target.kind, TargetKind::AnyPermanent);
    assert_eq!(
        target.permanent_types,
        [PermanentTypeFilter::Artifact, PermanentTypeFilter::Creature]
    );
    let groups = &pillar_ability
        .targeting
        .as_ref()
        .expect("icebind_pillar targeting")
        .groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, [0]);
    assert_eq!(groups[0].prompt, "Choose target artifact or creature");

    // Phyrexian Snowcrusher: must attack if able; {1}{S}: +1/+0 until end of turn.
    let crusher = face("phyrexian_snowcrusher");
    assert_eq!(crusher.supertypes, ["Snow"]);
    assert_eq!(
        crusher.types,
        ["Artifact", "Creature", "Phyrexian", "Juggernaut"]
    );
    assert_eq!((crusher.power, crusher.toughness), (Some(6), Some(5)));
    assert!(crate::common::has_printed_must_attack(crusher));
    assert!(crusher.keywords.is_empty());
    assert!(crate::common::statics_besides_must_attack(crusher).is_empty());
    assert!(crusher.triggered_abilities.is_empty());
    let [crusher_ability] = crusher.activated_abilities.as_slice() else {
        panic!("phyrexian_snowcrusher: one activated ability");
    };
    assert_activated(crusher_ability, "activated_01", 2, "phyrexian_snowcrusher");
    assert_single_mana_cost(crusher_ability, "{1}{S}", "phyrexian_snowcrusher");
    assert!(crusher_ability.targeting.is_none());
    assert_eq!(
        crusher_ability.effect,
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 0,
            scale: None,
            subject: EffectSubject::Source,
        }]
    );

    // Goblin Rimerunner: {T}: target creature can't block; {S}: gains haste.
    let rimerunner = face("goblin_rimerunner");
    assert_eq!(rimerunner.supertypes, ["Snow"]);
    assert!(rimerunner.static_abilities.is_empty());
    assert!(rimerunner.triggered_abilities.is_empty());
    let [no_block, haste] = rimerunner.activated_abilities.as_slice() else {
        panic!("goblin_rimerunner: two activated abilities");
    };
    assert_activated(no_block, "activated_01", 1, "goblin_rimerunner no block");
    assert_eq!(no_block.costs, [AbilityCost::Tap]);
    let [SpellEffectKind::ApplyCombatRestriction { scope, restriction }] =
        no_block.effect.as_slice()
    else {
        panic!("goblin_rimerunner: combat restriction");
    };
    let CombatRestrictionScope::Chosen(target) = scope else {
        panic!("goblin_rimerunner: chosen target restriction");
    };
    assert_eq!(target.kind, TargetKind::Creature);
    assert!(restriction.cant_block);
    assert!(!restriction.cant_attack);
    let groups = &no_block
        .targeting
        .as_ref()
        .expect("goblin_rimerunner targeting")
        .groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, [0]);
    assert_eq!(groups[0].prompt, "Choose target creature");
    assert_activated(haste, "activated_02", 2, "goblin_rimerunner haste");
    assert_single_mana_cost(haste, "{S}", "goblin_rimerunner haste");
    assert!(haste.targeting.is_none());
    assert_eq!(
        haste.effect,
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords: vec![Keyword::Haste],
        }]
    );

    // Thermopod: {S}: gains haste; Sacrifice a creature: Add {R}.
    let thermopod = face("thermopod");
    assert_eq!(thermopod.supertypes, ["Snow"]);
    assert!(thermopod.static_abilities.is_empty());
    assert!(thermopod.triggered_abilities.is_empty());
    let [thermo_haste, thermo_mana] = thermopod.activated_abilities.as_slice() else {
        panic!("thermopod: two activated abilities");
    };
    assert_activated(thermo_haste, "activated_01", 1, "thermopod haste");
    assert_single_mana_cost(thermo_haste, "{S}", "thermopod haste");
    assert_eq!(
        thermo_haste.effect,
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords: vec![Keyword::Haste],
        }]
    );
    assert_activated(thermo_mana, "activated_02", 2, "thermopod mana");
    let [AbilityCost::SacrificePermanent { filter, count }] = thermo_mana.costs.as_slice() else {
        panic!("thermopod: sacrifice a creature cost");
    };
    assert_eq!(*count, 1);
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(
        filter.controller,
        tricerules_cards::primitives::TargetController::You
    );
    assert!(thermo_mana.targeting.is_none());
    let [SpellEffectKind::ProduceMana { options, .. }] = thermo_mana.effect.as_slice() else {
        panic!("thermopod: mana production");
    };
    assert_eq!(options.len(), 1);
    assert_eq!(
        (
            options[0].w,
            options[0].u,
            options[0].b,
            options[0].r,
            options[0].g,
            options[0].c
        ),
        (0, 0, 0, 1, 0, 0)
    );

    // Diamond Faerie: Flying; {1}{S}: snow creatures you control get +1/+1.
    let faerie = face("diamond_faerie");
    assert_eq!(faerie.supertypes, ["Snow"]);
    assert_eq!(faerie.keywords, [Keyword::Flying]);
    assert!(faerie.static_abilities.is_empty());
    assert!(faerie.triggered_abilities.is_empty());
    let [faerie_ability] = faerie.activated_abilities.as_slice() else {
        panic!("diamond_faerie: one activated ability");
    };
    assert_activated(faerie_ability, "activated_01", 2, "diamond_faerie");
    assert_single_mana_cost(faerie_ability, "{1}{S}", "diamond_faerie");
    assert!(faerie_ability.targeting.is_none());
    let [SpellEffectKind::PumpAll {
        filter,
        power,
        toughness,
        scale,
    }] = faerie_ability.effect.as_slice()
    else {
        panic!("diamond_faerie: PumpAll");
    };
    assert_eq!(*power, 1);
    assert_eq!(*toughness, 1);
    assert_eq!(*scale, None);
    assert_eq!(filter.controller, Some(CreatureScopeController::YouControl));
    assert!(!filter.exclude_self);
    assert_eq!(filter.matching.kind, TargetKind::Creature);
    assert_eq!(filter.matching.required_supertypes, ["Snow"]);

    // Icehide Troll: {S}{S}: +2/+0 and indestructible until end of turn. Tap it.
    let troll = face("icehide_troll");
    assert_eq!(troll.supertypes, ["Snow"]);
    assert!(troll.keywords.is_empty());
    assert!(troll.static_abilities.is_empty());
    assert!(troll.triggered_abilities.is_empty());
    let [troll_ability] = troll.activated_abilities.as_slice() else {
        panic!("icehide_troll: one activated ability");
    };
    assert_activated(troll_ability, "activated_01", 1, "icehide_troll");
    assert_single_mana_cost(troll_ability, "{S}{S}", "icehide_troll");
    assert!(troll_ability.targeting.is_none());
    assert_eq!(
        troll_ability.effect,
        [
            SpellEffectKind::PumpTarget {
                power: 2,
                toughness: 0,
                scale: None,
                subject: EffectSubject::Source,
            },
            SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Source,
                keywords: vec![Keyword::Indestructible],
            },
            SpellEffectKind::Tap {
                subject: EffectSubject::Source,
            },
        ]
    );

    // Mouth of Ronom: Snow Land; {T}: Add {C}; {4}{S}, {T}, Sacrifice: 4 damage to target creature.
    let mouth = face("mouth_of_ronom");
    assert_eq!(mouth.supertypes, ["Snow"]);
    assert_eq!(mouth.types, ["Land"]);
    assert_eq!((mouth.power, mouth.toughness), (None, None));
    assert!(mouth.keywords.is_empty());
    assert!(mouth.static_abilities.is_empty());
    assert!(mouth.triggered_abilities.is_empty());
    let [mouth_mana, mouth_ping] = mouth.activated_abilities.as_slice() else {
        panic!("mouth_of_ronom: two activated abilities");
    };
    assert_activated(mouth_mana, "activated_01", 1, "mouth_of_ronom mana");
    assert_eq!(mouth_mana.costs, [AbilityCost::Tap]);
    assert!(mouth_mana.targeting.is_none());
    let [SpellEffectKind::ProduceMana { options, .. }] = mouth_mana.effect.as_slice() else {
        panic!("mouth_of_ronom: colorless mana production");
    };
    assert_eq!(options.len(), 1);
    assert_eq!(
        (
            options[0].w,
            options[0].u,
            options[0].b,
            options[0].r,
            options[0].g,
            options[0].c
        ),
        (0, 0, 0, 0, 0, 1)
    );
    assert_activated(mouth_ping, "activated_02", 2, "mouth_of_ronom ping");
    assert_eq!(
        mouth_ping.costs,
        [
            AbilityCost::Mana(cost("{4}{S}")),
            AbilityCost::Tap,
            AbilityCost::SacrificeSelf
        ]
    );
    let [SpellEffectKind::DamageTarget { amount, target }] = mouth_ping.effect.as_slice() else {
        panic!("mouth_of_ronom: damage target");
    };
    assert_eq!(*amount, tricerules_cards::primitives::Amount::Fixed(4));
    assert_eq!(target.kind, TargetKind::Creature);
    let groups = &mouth_ping
        .targeting
        .as_ref()
        .expect("mouth_of_ronom targeting")
        .groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, [0]);
    assert_eq!(groups[0].prompt, "Choose target creature");
}
