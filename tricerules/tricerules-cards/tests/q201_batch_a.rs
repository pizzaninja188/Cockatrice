//! Registry conformance for the queue-v201 three-family batch.
//!
//! * `q201-01-subtype-anthem-lords`: ten creature subtype-anthem lords.
//! * `q201-02-aura-modifiers`: five Aura P/T modifiers with keywords or combat restrictions.
//! * `q201-03-toughness-anthems`: five global toughness-anthem Enchantments.
//!
//! Expected values are printed source data from the pinned bulk or printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CreatureScopeController, EffectSubject, Keyword, ObjectFilter,
    SpellEffectKind, StaticAbilityDef, TargetKind, TriggerCondition,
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
        id: "wizened_cenn",
        face_id: "wizened_cenn",
        name: "Wizened Cenn",
        cost: "{W}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Kithkin", "Cleric"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "d8b4bd03fbc8642f6cc82c3d726b0bf613d68a08803b79c7f3b872dacac9ece3",
    },
    NormalIdentity {
        id: "chief_of_the_edge",
        face_id: "chief_of_the_edge",
        name: "Chief of the Edge",
        cost: "{W}{B}",
        mana_value: 2,
        colors: &[Color::White, Color::Black],
        color_identity: &[Color::White, Color::Black],
        supertypes: &[],
        types: &["Creature", "Human", "Warrior"],
        power: Some(3),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "a6e7b1d0cabf4d1de92815323a1025a2e436c5024398859a65289ecbdf20cdee",
    },
    NormalIdentity {
        id: "chief_of_the_scale",
        face_id: "chief_of_the_scale",
        name: "Chief of the Scale",
        cost: "{W}{B}",
        mana_value: 2,
        colors: &[Color::White, Color::Black],
        color_identity: &[Color::White, Color::Black],
        supertypes: &[],
        types: &["Creature", "Human", "Warrior"],
        power: Some(2),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "2b4aaab586bc5337f3c4d1ae5cfc45f6c5db641c0521f407b0b0bf1b21ff1d00",
    },
    NormalIdentity {
        id: "gallows_warden",
        face_id: "gallows_warden",
        name: "Gallows Warden",
        cost: "{4}{W}",
        mana_value: 5,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Spirit"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[Keyword::Flying],
        fingerprint: "70047dcf202f89f629732db7a737d3625d8de6e9dad6d289b1c93295c0e2246b",
    },
    NormalIdentity {
        id: "veteran_armorsmith",
        face_id: "veteran_armorsmith",
        name: "Veteran Armorsmith",
        cost: "{W}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Soldier"],
        power: Some(2),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "fa23e5d0a7f29246ea7d5146905605443347ecd42ede1a690acbe76de6d980ba",
    },
    NormalIdentity {
        id: "veteran_swordsmith",
        face_id: "veteran_swordsmith",
        name: "Veteran Swordsmith",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Soldier"],
        power: Some(3),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "fe873550cccfc5da55983a39d7d084d37126c7e99372cafe22b1235a3e409ae2",
    },
    NormalIdentity {
        id: "kobold_taskmaster",
        face_id: "kobold_taskmaster",
        name: "Kobold Taskmaster",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Kobold"],
        power: Some(1),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "ca9969b811aa89514cc5398a4028e406fab94585c31b5e9189459bb35ef40d52",
    },
    NormalIdentity {
        id: "kobold_drill_sergeant",
        face_id: "kobold_drill_sergeant",
        name: "Kobold Drill Sergeant",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Kobold", "Soldier"],
        power: Some(1),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "1791b13083137a3289e04a703c90167018f4348c7b84b3525aa90a2e8fe1c217",
    },
    NormalIdentity {
        id: "rageblood_shaman",
        face_id: "rageblood_shaman",
        name: "Rageblood Shaman",
        cost: "{1}{R}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Minotaur", "Shaman"],
        power: Some(2),
        toughness: Some(3),
        keywords: &[Keyword::Trample],
        fingerprint: "097eb87c07ef277612f70e72e0bc1e989809cb9ba5e8e01a189ab53881e6030d",
    },
    NormalIdentity {
        id: "sunrise_sovereign",
        face_id: "sunrise_sovereign",
        name: "Sunrise Sovereign",
        cost: "{5}{R}",
        mana_value: 6,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Giant", "Warrior"],
        power: Some(5),
        toughness: Some(5),
        keywords: &[],
        fingerprint: "4c6f3aa171bbe675fde428064533b3342a358f7f65a09f4fee3773520691886c",
    },
    NormalIdentity {
        id: "crippling_blight",
        face_id: "crippling_blight",
        name: "Crippling Blight",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "842667386f6f382b702f49bbe95a3a419cfc10653cee4c74fb95af89776f9cff",
    },
    NormalIdentity {
        id: "cagemail",
        face_id: "cagemail",
        name: "Cagemail",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "60ad67d68c9c0690efefee31c12293c935139d4f537b4757328a60736cbd4b59",
    },
    NormalIdentity {
        id: "maniacal_rage",
        face_id: "maniacal_rage",
        name: "Maniacal Rage",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "8ce2808472d18da9e62a951f105139eafdff7168a4a37be29a752eb42d88b85e",
    },
    NormalIdentity {
        id: "serras_embrace",
        face_id: "serras_embrace",
        name: "Serra's Embrace",
        cost: "{2}{W}{W}",
        mana_value: 4,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "fcc1cab28ebf96ebc2d5f32d58872c882486fc12ca79c70980a949cfd8274e97",
    },
    NormalIdentity {
        id: "zephids_embrace",
        face_id: "zephids_embrace",
        name: "Zephid's Embrace",
        cost: "{2}{U}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "e8cc02d6baf6caefb3ba20eccfebf81e80fd8d44b42e8c755447dfa4c1539b01",
    },
    NormalIdentity {
        id: "fortifying_provisions",
        face_id: "fortifying_provisions",
        name: "Fortifying Provisions",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "3ea255a81b6e68a7f3b342df9466401f400b086c057d0811db14466de7faf9f3",
    },
    NormalIdentity {
        id: "angelic_shield",
        face_id: "angelic_shield",
        name: "Angelic Shield",
        cost: "{W}{U}",
        mana_value: 2,
        colors: &[Color::White, Color::Blue],
        color_identity: &[Color::White, Color::Blue],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "d9d8acd1166a535d6e3d3e6966116712140715fd93be34487204b75195c69ca1",
    },
    NormalIdentity {
        id: "spidersilk_armor",
        face_id: "spidersilk_armor",
        name: "Spidersilk Armor",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "f56aa037a112324a404e34ff75e1cc784492b2480dac1f6656a3d1ade8e40334",
    },
    NormalIdentity {
        id: "builders_blessing",
        face_id: "builders_blessing",
        name: "Builder's Blessing",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "7feaa76cce8d3d4d924cdf0e8314eec50cbc3a5f7f9fa559d15f23f333a9e497",
    },
    NormalIdentity {
        id: "castle",
        face_id: "castle",
        name: "Castle",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "7feaa76cce8d3d4d924cdf0e8314eec50cbc3a5f7f9fa559d15f23f333a9e497",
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
fn q201_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q201_cards_fingerprint_match_pinned_oracle_text() {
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
    subtype: &'static str,
    delta_power: i32,
    delta_toughness: i32,
    keywords: &'static [Keyword],
    granted_keyword: Option<Keyword>,
    anthem_line: u16,
}

const LORD_SHAPES: &[LordShape] = &[
    LordShape {
        id: "wizened_cenn",
        subtype: "Kithkin",
        delta_power: 1,
        delta_toughness: 1,
        keywords: &[],
        granted_keyword: None,
        anthem_line: 1,
    },
    LordShape {
        id: "chief_of_the_edge",
        subtype: "Warrior",
        delta_power: 1,
        delta_toughness: 0,
        keywords: &[],
        granted_keyword: None,
        anthem_line: 1,
    },
    LordShape {
        id: "chief_of_the_scale",
        subtype: "Warrior",
        delta_power: 0,
        delta_toughness: 1,
        keywords: &[],
        granted_keyword: None,
        anthem_line: 1,
    },
    LordShape {
        id: "gallows_warden",
        subtype: "Spirit",
        delta_power: 0,
        delta_toughness: 1,
        keywords: &[Keyword::Flying],
        granted_keyword: None,
        anthem_line: 2,
    },
    LordShape {
        id: "veteran_armorsmith",
        subtype: "Soldier",
        delta_power: 0,
        delta_toughness: 1,
        keywords: &[],
        granted_keyword: None,
        anthem_line: 1,
    },
    LordShape {
        id: "veteran_swordsmith",
        subtype: "Soldier",
        delta_power: 1,
        delta_toughness: 0,
        keywords: &[],
        granted_keyword: None,
        anthem_line: 1,
    },
    LordShape {
        id: "kobold_taskmaster",
        subtype: "Kobold",
        delta_power: 1,
        delta_toughness: 0,
        keywords: &[],
        granted_keyword: None,
        anthem_line: 1,
    },
    LordShape {
        id: "kobold_drill_sergeant",
        subtype: "Kobold",
        delta_power: 0,
        delta_toughness: 1,
        keywords: &[],
        granted_keyword: Some(Keyword::Trample),
        anthem_line: 1,
    },
    LordShape {
        id: "rageblood_shaman",
        subtype: "Minotaur",
        delta_power: 1,
        delta_toughness: 1,
        keywords: &[Keyword::Trample],
        granted_keyword: Some(Keyword::Trample),
        anthem_line: 2,
    },
    LordShape {
        id: "sunrise_sovereign",
        subtype: "Giant",
        delta_power: 2,
        delta_toughness: 2,
        keywords: &[],
        granted_keyword: Some(Keyword::Trample),
        anthem_line: 1,
    },
];

fn assert_lord_filter(
    filter: &tricerules_cards::primitives::CreatureScopeFilter,
    subtype: &str,
    label: &str,
) {
    assert_eq!(
        filter.controller,
        Some(CreatureScopeController::YouControl),
        "{label}: controller scope"
    );
    assert!(
        filter.exclude_self,
        "{label}: printed other excludes source"
    );
    assert_eq!(
        filter.matching.kind,
        TargetKind::Creature,
        "{label}: creature scope"
    );
    assert_eq!(
        filter.matching.required_subtypes,
        [subtype],
        "{label}: subtype"
    );
    assert_eq!(filter.matching.tapped, None, "{label}: no tapped filter");
    assert_eq!(filter.matching.is_color, None, "{label}: no color filter");
    assert!(filter.matching.required_keywords.is_empty(), "{label}");
    assert_eq!(filter.matching.combat_role, None, "{label}");
}

#[test]
fn q201_subtype_lords_match_printed_shapes() {
    for case in LORD_SHAPES {
        let f = face(case.id);
        assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        assert!(f.targeting.is_none(), "{}", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert_eq!(f.supertypes, Vec::<String>::new(), "{}", case.id);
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
        assert_lord_filter(filter, case.subtype, case.id);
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
            assert_lord_filter(keyword_filter, case.subtype, case.id);
            assert_eq!(*actual_keyword, keyword, "{}: granted keyword", case.id);
        }
    }
}

struct AuraShape {
    id: &'static str,
    delta_power: i32,
    delta_toughness: i32,
    keywords: &'static [Keyword],
    cant_attack: bool,
    cant_block: bool,
}

const AURA_SHAPES: &[AuraShape] = &[
    AuraShape {
        id: "crippling_blight",
        delta_power: -1,
        delta_toughness: -1,
        keywords: &[],
        cant_attack: false,
        cant_block: true,
    },
    AuraShape {
        id: "cagemail",
        delta_power: 2,
        delta_toughness: 2,
        keywords: &[],
        cant_attack: true,
        cant_block: false,
    },
    AuraShape {
        id: "maniacal_rage",
        delta_power: 2,
        delta_toughness: 2,
        keywords: &[],
        cant_attack: false,
        cant_block: true,
    },
    AuraShape {
        id: "serras_embrace",
        delta_power: 2,
        delta_toughness: 2,
        keywords: &[Keyword::Flying, Keyword::Vigilance],
        cant_attack: false,
        cant_block: false,
    },
    AuraShape {
        id: "zephids_embrace",
        delta_power: 2,
        delta_toughness: 2,
        keywords: &[Keyword::Flying, Keyword::Shroud],
        cant_attack: false,
        cant_block: false,
    },
];

#[test]
fn q201_aura_modifiers_match_printed_shapes() {
    for case in AURA_SHAPES {
        let f = face(case.id);
        assert_eq!(f.types, ["Enchantment", "Aura"], "{}", case.id);
        assert_eq!((f.power, f.toughness), (None, None), "{}", case.id);
        assert!(f.keywords.is_empty(), "{}", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.targeting.is_none(), "{}", case.id);
        assert_eq!(
            f.spell_effect,
            [SpellEffectKind::AuraAttach {
                target: ObjectFilter::default_creature(),
            }],
            "{}: enchant creature attach",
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
            delta_power,
            delta_toughness,
            keywords,
            restriction,
            ..
        } = &ability.definition
        else {
            panic!("{}: expected AttachedModifier", case.id);
        };
        assert_eq!(*condition, None, "{}", case.id);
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
        assert_eq!(restriction.cant_attack, case.cant_attack, "{}", case.id);
        assert_eq!(restriction.cant_block, case.cant_block, "{}", case.id);
        assert!(!restriction.cant_be_blocked, "{}", case.id);
        assert!(restriction.cant_be_blocked_by.is_empty(), "{}", case.id);
        assert!(
            restriction.cant_block_creatures_matching.is_empty(),
            "{}",
            case.id
        );
        assert_eq!(restriction.minimum_blockers, None, "{}", case.id);
        assert_eq!(restriction.maximum_blockers, None, "{}", case.id);
    }
}

fn assert_global_anthem(
    static_ability: &tricerules_cards::IdentifiedStaticAbility,
    delta_power: i32,
    delta_toughness: i32,
    tapped: Option<bool>,
    line: u16,
    label: &str,
) {
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![line]),
        "{label}"
    );
    let StaticAbilityDef::AnthemPt {
        filter,
        condition,
        delta_power: actual_power,
        delta_toughness: actual_toughness,
    } = &static_ability.definition
    else {
        panic!("{label}: expected AnthemPt");
    };
    assert_eq!(*condition, None, "{label}");
    assert_eq!(
        filter.controller,
        Some(CreatureScopeController::YouControl),
        "{label}"
    );
    assert!(
        !filter.exclude_self,
        "{label}: applies to all controlled creatures"
    );
    assert_eq!(filter.matching.kind, TargetKind::Creature, "{label}");
    assert_eq!(filter.matching.tapped, tapped, "{label}: tapped filter");
    assert_eq!(filter.matching.is_color, None, "{label}");
    assert!(filter.matching.required_subtypes.is_empty(), "{label}");
    assert_eq!(
        (*actual_power, *actual_toughness),
        (delta_power, delta_toughness),
        "{label}: printed anthem modifier"
    );
}

#[test]
fn q201_toughness_anthems_match_printed_shapes() {
    for (id, tapped) in [("builders_blessing", Some(false)), ("castle", Some(false))] {
        let f = face(id);
        assert_eq!(f.types, ["Enchantment"], "{id}");
        assert!(f.keywords.is_empty(), "{id}");
        assert!(f.spell_effect.is_empty(), "{id}");
        assert!(f.targeting.is_none(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        let [anthem] = f.static_abilities.as_slice() else {
            panic!("{id}: exactly one anthem");
        };
        assert_eq!(anthem.ability_id.as_str(), "static_01", "{id}");
        assert_global_anthem(anthem, 0, 2, tapped, 1, id);
    }

    let fortifying = face("fortifying_provisions");
    assert_eq!(fortifying.types, ["Enchantment"]);
    assert!(fortifying.keywords.is_empty());
    assert!(fortifying.spell_effect.is_empty());
    assert!(fortifying.targeting.is_none());
    assert!(fortifying.activated_abilities.is_empty());
    let [fortifying_static] = fortifying.static_abilities.as_slice() else {
        panic!("fortifying_provisions: one static ability");
    };
    assert_eq!(fortifying_static.ability_id.as_str(), "static_01");
    assert_global_anthem(fortifying_static, 0, 1, None, 1, "fortifying_provisions");
    let [fortifying_trigger] = fortifying.triggered_abilities.as_slice() else {
        panic!("fortifying_provisions: one entry trigger");
    };
    assert_eq!(fortifying_trigger.ability_id.as_str(), "triggered_01");
    assert_eq!(
        fortifying_trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        fortifying_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(!fortifying_trigger.may);
    assert!(fortifying_trigger.targeting.is_none());
    let [SpellEffectKind::CreateTokens {
        token,
        count,
        who,
        tapped,
        sacrifice_timing,
        power_toughness: None,
    }] = fortifying_trigger.effect.as_slice()
    else {
        panic!("fortifying_provisions: one Food token creation");
    };
    assert_eq!(token, "food");
    assert_eq!(*count, Amount::Fixed(1));
    assert_eq!(
        *who,
        tricerules_cards::primitives::PlayerRecipient::Controller
    );
    assert!(!*tapped);
    assert_eq!(*sacrifice_timing, None);

    let shield = face("angelic_shield");
    assert_eq!(shield.types, ["Enchantment"]);
    assert!(shield.keywords.is_empty());
    assert!(shield.spell_effect.is_empty());
    assert!(shield.targeting.is_none());
    assert!(shield.triggered_abilities.is_empty());
    let [shield_static] = shield.static_abilities.as_slice() else {
        panic!("angelic_shield: one static ability");
    };
    assert_eq!(shield_static.ability_id.as_str(), "static_01");
    assert_global_anthem(shield_static, 0, 1, None, 1, "angelic_shield");
    let [shield_activated] = shield.activated_abilities.as_slice() else {
        panic!("angelic_shield: one activated ability");
    };
    assert_eq!(shield_activated.ability_id.as_str(), "activated_01");
    assert_eq!(
        shield_activated.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(shield_activated.costs, [AbilityCost::SacrificeSelf]);
    assert!(shield_activated.conditions.is_empty());
    assert_eq!(shield_activated.activation_limit, None);
    let [SpellEffectKind::ReturnToOwnersHand { subject }] = shield_activated.effect.as_slice()
    else {
        panic!("angelic_shield: one bounce effect");
    };
    let EffectSubject::Chosen(target) = subject else {
        panic!("angelic_shield: chosen creature target");
    };
    assert_eq!(**target, ObjectFilter::default_creature());
    let groups = &shield_activated
        .targeting
        .as_ref()
        .expect("angelic_shield targeting")
        .groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, [0]);
    assert_eq!(groups[0].prompt, "Choose target creature");

    let spidersilk = face("spidersilk_armor");
    assert_eq!(spidersilk.types, ["Enchantment"]);
    assert!(spidersilk.keywords.is_empty());
    assert!(spidersilk.spell_effect.is_empty());
    assert!(spidersilk.targeting.is_none());
    assert!(spidersilk.triggered_abilities.is_empty());
    assert!(spidersilk.activated_abilities.is_empty());
    let [spidersilk_anthem, spidersilk_reach] = spidersilk.static_abilities.as_slice() else {
        panic!("spidersilk_armor: two static abilities");
    };
    assert_eq!(spidersilk_anthem.ability_id.as_str(), "static_01");
    assert_global_anthem(spidersilk_anthem, 0, 1, None, 1, "spidersilk_armor anthem");
    assert_eq!(spidersilk_reach.ability_id.as_str(), "static_02");
    assert_eq!(
        spidersilk_reach.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    let StaticAbilityDef::AnthemKeyword {
        filter,
        condition,
        keyword,
    } = &spidersilk_reach.definition
    else {
        panic!("spidersilk_armor: AnthemKeyword");
    };
    assert_eq!(*condition, None);
    assert_eq!(filter.controller, Some(CreatureScopeController::YouControl));
    assert!(!filter.exclude_self);
    assert_eq!(filter.matching.kind, TargetKind::Creature);
    assert_eq!(*keyword, Keyword::Reach);
}
