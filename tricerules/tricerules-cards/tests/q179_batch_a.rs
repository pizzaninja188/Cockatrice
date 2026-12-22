//! Registry conformance for the queue-v179 cohorts.
//!
//! * `q179-01-dies-mill`: Koma's Faithful, Returned Reveler, Forsaken Drifters,
//!   Burrowing Razormaw, Mindeye Drake, Rotcrown Ghoul.
//! * `q179-02-etb-token-creatures`: Elturgard Ranger, Ferocious Pup, Valorous Steed,
//!   Gallant Cavalry.
//! * `q179-03-named-self-search`: Squadron Hawk, Nesting Wurm, Skyshroud Sentinel,
//!   Howling Wolf.
//!
//! Expected values are printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
#![allow(unused_imports)]
use tricerules_cards::primitives::{
    Amount, CardSearchZone, Color, Keyword, ObjectFilter, PlayerRecipient, SearchDestination,
    SearchZoneSelection, SpellEffectKind, TargetKind, TriggerCondition,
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
        id: "komas_faithful",
        face_id: "komas_faithful",
        name: "Koma's Faithful",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        types: &["Creature", "Elf", "Cleric"],
        power: Some(3),
        toughness: Some(1),
        keywords: &[Keyword::Lifelink],
        triggers: 1,
        fingerprint: "6a7984c9997ff84a20df1bf602656e77ac15b6cc71e77144e62d33ff9e1efe1c",
    },
    NormalIdentity {
        id: "returned_reveler",
        face_id: "returned_reveler",
        name: "Returned Reveler",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        types: &["Creature", "Zombie", "Satyr"],
        power: Some(1),
        toughness: Some(3),
        keywords: &[],
        triggers: 1,
        fingerprint: "f9f5c174b406df705b83cdf32bfecab69294c4ef85cf9fb30d1eb627daaa4ea5",
    },
    NormalIdentity {
        id: "forsaken_drifters",
        face_id: "forsaken_drifters",
        name: "Forsaken Drifters",
        cost: "{3}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        types: &["Creature", "Zombie"],
        power: Some(4),
        toughness: Some(2),
        keywords: &[],
        triggers: 1,
        fingerprint: "e58269a775d74f0742bd35221b33888ac17ccc2220595636834d64095e6a7a37",
    },
    NormalIdentity {
        id: "burrowing_razormaw",
        face_id: "burrowing_razormaw",
        name: "Burrowing Razormaw",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        types: &["Creature", "Beast"],
        power: Some(4),
        toughness: Some(2),
        keywords: &[],
        triggers: 1,
        fingerprint: "814a3208f817c4acbf772fea75e5f6857e44b00a76e04c103e493821829b3fc1",
    },
    NormalIdentity {
        id: "mindeye_drake",
        face_id: "mindeye_drake",
        name: "Mindeye Drake",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        types: &["Creature", "Drake"],
        power: Some(2),
        toughness: Some(5),
        keywords: &[Keyword::Flying],
        triggers: 1,
        fingerprint: "c95555330e995487d15738a51c256a4b390f1d5c10910decbf195073afdb0947",
    },
    NormalIdentity {
        id: "rotcrown_ghoul",
        face_id: "rotcrown_ghoul",
        name: "Rotcrown Ghoul",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        types: &["Creature", "Zombie"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        triggers: 1,
        fingerprint: "2062c2372669bf08d0031d39468d351b11b9ccb3711c114a20becb12ab764ab9",
    },
    NormalIdentity {
        id: "elturgard_ranger",
        face_id: "elturgard_ranger",
        name: "Elturgard Ranger",
        cost: "{4}{G}",
        mana_value: 5,
        colors: &[Color::Green],
        types: &["Creature", "Human", "Elf", "Ranger"],
        power: Some(4),
        toughness: Some(1),
        keywords: &[Keyword::Reach],
        triggers: 1,
        fingerprint: "9b8ef88dc821f72c891a28d6da7f60931bf9fbb4e145088fa5bfc524005c5917",
    },
    NormalIdentity {
        id: "ferocious_pup",
        face_id: "ferocious_pup",
        name: "Ferocious Pup",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        types: &["Creature", "Wolf"],
        power: Some(0),
        toughness: Some(1),
        keywords: &[],
        triggers: 1,
        fingerprint: "90703d5c06de6cccf3d289c1dbdf1a283391be9185b8e04a9bb4bb1a7c181c73",
    },
    NormalIdentity {
        id: "valorous_steed",
        face_id: "valorous_steed",
        name: "Valorous Steed",
        cost: "{4}{W}",
        mana_value: 5,
        colors: &[Color::White],
        types: &["Creature", "Unicorn"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[Keyword::Vigilance],
        triggers: 1,
        fingerprint: "700c7dd9584859c80eae20fdaeb4f47a9b7a5474022e770fe0db0fee9b24d1e9",
    },
    NormalIdentity {
        id: "gallant_cavalry",
        face_id: "gallant_cavalry",
        name: "Gallant Cavalry",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        types: &["Creature", "Human", "Knight"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Vigilance],
        triggers: 1,
        fingerprint: "700c7dd9584859c80eae20fdaeb4f47a9b7a5474022e770fe0db0fee9b24d1e9",
    },
    NormalIdentity {
        id: "squadron_hawk",
        face_id: "squadron_hawk",
        name: "Squadron Hawk",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        types: &["Creature", "Bird"],
        power: Some(1),
        toughness: Some(1),
        keywords: &[Keyword::Flying],
        triggers: 1,
        fingerprint: "8c57a80a3b1ee1e46f4cdb907271afa7da74daa05f5ac5f68a09db1475a54d1e",
    },
    NormalIdentity {
        id: "nesting_wurm",
        face_id: "nesting_wurm",
        name: "Nesting Wurm",
        cost: "{4}{G}{G}",
        mana_value: 6,
        colors: &[Color::Green],
        types: &["Creature", "Wurm"],
        power: Some(4),
        toughness: Some(3),
        keywords: &[Keyword::Trample],
        triggers: 1,
        fingerprint: "37ccd24346770691d3bb59aabb3296e5025287b5a29a29f361cc06cde2776709",
    },
    NormalIdentity {
        id: "skyshroud_sentinel",
        face_id: "skyshroud_sentinel",
        name: "Skyshroud Sentinel",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        types: &["Creature", "Elf"],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        triggers: 1,
        fingerprint: "0d2a28e23b7ddef1098f3c78bc360527f2fb5e4680dba9bd78b1562f68c0eda1",
    },
    NormalIdentity {
        id: "howling_wolf",
        face_id: "howling_wolf",
        name: "Howling Wolf",
        cost: "{2}{G}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        types: &["Creature", "Wolf"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        triggers: 1,
        fingerprint: "321cdec54b0f5a51ada387fb0c8a0882dec536fb1a8b28e364b749997fbb6ba7",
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
fn q179_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

struct MillShape {
    id: &'static str,
    line: u16,
    mill: u32,
    each_player: bool,
    targeted: bool,
    keywords: &'static [Keyword],
}

const DIES_MILL: &[MillShape] = &[
    MillShape {
        id: "komas_faithful",
        line: 2,
        mill: 3,
        each_player: true,
        targeted: false,
        keywords: &[Keyword::Lifelink],
    },
    MillShape {
        id: "returned_reveler",
        line: 1,
        mill: 3,
        each_player: true,
        targeted: false,
        keywords: &[],
    },
    MillShape {
        id: "forsaken_drifters",
        line: 1,
        mill: 4,
        each_player: false,
        targeted: false,
        keywords: &[],
    },
    MillShape {
        id: "burrowing_razormaw",
        line: 1,
        mill: 4,
        each_player: false,
        targeted: false,
        keywords: &[],
    },
    MillShape {
        id: "mindeye_drake",
        line: 2,
        mill: 5,
        each_player: false,
        targeted: true,
        keywords: &[Keyword::Flying],
    },
    MillShape {
        id: "rotcrown_ghoul",
        line: 1,
        mill: 5,
        each_player: false,
        targeted: true,
        keywords: &[],
    },
];

#[test]
fn q179_dies_mill_creatures_match_printed_shapes() {
    for case in DIES_MILL {
        let f = face(case.id);
        assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
        assert_eq!(f.triggered_abilities.len(), 1, "{}: one trigger", case.id);
        let trigger = &f.triggered_abilities[0];
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![case.line]),
            "{}: printed ability line",
            case.id
        );
        assert!(
            matches!(trigger.trigger, TriggerCondition::WhenSelfDies),
            "{}: WhenSelfDies trigger",
            case.id
        );
        assert!(
            trigger.targeting.is_none(),
            "{}: legacy target derived from effect",
            case.id
        );
        assert!(!trigger.may, "{}: mandatory trigger", case.id);
        assert!(
            trigger.intervening_if.is_none(),
            "{}: no intervening if",
            case.id
        );
        if case.targeted {
            assert!(
                matches!(
                    trigger.effect.as_slice(),
                    [SpellEffectKind::MillTargetPlayer { count, target }]
                        if *count == case.mill && *target == ObjectFilter { kind: TargetKind::AnyPlayer, ..ObjectFilter::default() }
                ),
                "{}: MillTargetPlayer count and any-player target",
                case.id
            );
        } else {
            let expected_who = if case.each_player {
                PlayerRecipient::EachPlayer
            } else {
                PlayerRecipient::Controller
            };
            assert!(
                matches!(
                    trigger.effect.as_slice(),
                    [SpellEffectKind::Mill { count, who }]
                        if *count == Amount::Fixed(case.mill) && *who == expected_who
                ),
                "{}: Mill count and recipient",
                case.id
            );
        }
        assert!(f.spell_effect.is_empty(), "{}", case.id);
    }
}

struct EtbTokenShape {
    id: &'static str,
    line: u16,
    token: &'static str,
    keywords: &'static [Keyword],
}

const ETB_TOKENS: &[EtbTokenShape] = &[
    EtbTokenShape {
        id: "elturgard_ranger",
        line: 2,
        token: "wolf_g_2_2",
        keywords: &[Keyword::Reach],
    },
    EtbTokenShape {
        id: "ferocious_pup",
        line: 1,
        token: "wolf_g_2_2",
        keywords: &[],
    },
    EtbTokenShape {
        id: "valorous_steed",
        line: 2,
        token: "knight_w_2_2_vigilance",
        keywords: &[Keyword::Vigilance],
    },
    EtbTokenShape {
        id: "gallant_cavalry",
        line: 2,
        token: "knight_w_2_2_vigilance",
        keywords: &[Keyword::Vigilance],
    },
];

#[test]
fn q179_etb_token_creatures_match_printed_shapes() {
    for case in ETB_TOKENS {
        let f = face(case.id);
        assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
        assert_eq!(f.triggered_abilities.len(), 1, "{}: one trigger", case.id);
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
            "{}: untargeted trigger",
            case.id
        );
        assert!(!trigger.may, "{}: mandatory trigger", case.id);
        assert!(
            matches!(
                trigger.effect.as_slice(),
                [SpellEffectKind::CreateTokens {
                    token,
                    count: Amount::Fixed(1),
                    who: PlayerRecipient::Controller,
                    tapped: false,
                    sacrifice_timing: None, power_toughness: None }] if token == case.token
            ),
            "{}: one printed token under its controller",
            case.id
        );
        assert!(f.spell_effect.is_empty(), "{}", case.id);
    }
}

struct SearchShape {
    id: &'static str,
    line: u16,
    printed_name: &'static str,
    keywords: &'static [Keyword],
}

const NAMED_SEARCH: &[SearchShape] = &[
    SearchShape {
        id: "squadron_hawk",
        line: 2,
        printed_name: "Squadron Hawk",
        keywords: &[Keyword::Flying],
    },
    SearchShape {
        id: "nesting_wurm",
        line: 2,
        printed_name: "Nesting Wurm",
        keywords: &[Keyword::Trample],
    },
    SearchShape {
        id: "skyshroud_sentinel",
        line: 1,
        printed_name: "Skyshroud Sentinel",
        keywords: &[],
    },
    SearchShape {
        id: "howling_wolf",
        line: 1,
        printed_name: "Howling Wolf",
        keywords: &[],
    },
];

#[test]
fn q179_named_self_search_creatures_match_printed_shapes() {
    for case in NAMED_SEARCH {
        let f = face(case.id);
        assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
        assert_eq!(f.triggered_abilities.len(), 1, "{}: one trigger", case.id);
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
            "{}: untargeted trigger",
            case.id
        );
        assert!(
            trigger.program.is_none(),
            "{}: flat optional search effect",
            case.id
        );
        assert!(
            !trigger.may,
            "{}: mandatory trigger with optional search",
            case.id
        );
        assert!(
            matches!(
                trigger.effect.as_slice(),
                [SpellEffectKind::SearchLibrary {
                    who: PlayerRecipient::Controller,
                    optional: true,
                    count: 3,
                    filter: Some(filter),
                    zones: SearchZoneSelection::Fixed(zones),
                    destination: SearchDestination::Hand,
                    shuffle: true,
                    reveal: true,
                    selection_bounds: None,
                    selection_constraint: None,
                    slots,
                    count_by_cast_cost: None,
                    conditional_destination: None,
                }] if filter.exact_name.as_deref() == Some(case.printed_name)
                    && zones.as_slice() == [CardSearchZone::Library]
                    && slots.is_empty()
            ),
            "{}: exact-name up-to-three optional reveal-and-shuffle search",
            case.id
        );
        assert!(f.spell_effect.is_empty(), "{}", case.id);
    }
}

#[test]
fn q179_cards_fingerprint_match_pinned_oracle_text() {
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
