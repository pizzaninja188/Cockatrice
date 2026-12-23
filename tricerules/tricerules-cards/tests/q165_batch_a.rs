//! Registry conformance for the queue-v165 cohorts.
//!
//! * `q165-01-shrink-compositions`: Agony Warp, Ichor Slick, Blight Grenade.
//! * `q165-02-counter-entry-creatures`: Krakilin, Spiteful Squad, Suntouched Myr.
//! * `q165-03-static-only-creatures`: Icehide Golem, Yargle, Inkwell Leviathan,
//!   Melira's Keepers, Graceful Adept.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    CounterPlacementAffected, Evasion, MaximumHandSizeRule, RelativePlayerSet, StaticAbilityDef,
};
use tricerules_cards::{registry, CardDefinition, CardFace, Color, Keyword, Layout, ManaCost};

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
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "agony_warp",
        face_id: "agony_warp",
        name: "Agony Warp",
        cost: "{U}{B}",
        mana_value: 2,
        colors: &[Color::Blue, Color::Black],
        color_identity: &[Color::Blue, Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "ichor_slick",
        face_id: "ichor_slick",
        name: "Ichor Slick",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "blight_grenade",
        face_id: "blight_grenade",
        name: "Blight Grenade",
        cost: "{4}{B}",
        mana_value: 5,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "krakilin",
        face_id: "krakilin",
        name: "Krakilin",
        cost: "{X}{G}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Beast"],
        power: Some(0),
        toughness: Some(0),
    },
    NormalIdentity {
        id: "spiteful_squad",
        face_id: "spiteful_squad",
        name: "Spiteful Squad",
        cost: "{2}{W}{B}",
        mana_value: 4,
        colors: &[Color::White, Color::Black],
        color_identity: &[Color::White, Color::Black],
        supertypes: &[],
        types: &["Creature", "Human", "Warlock"],
        power: Some(0),
        toughness: Some(0),
    },
    NormalIdentity {
        id: "suntouched_myr",
        face_id: "suntouched_myr",
        name: "Suntouched Myr",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact", "Creature", "Myr"],
        power: Some(0),
        toughness: Some(0),
    },
    NormalIdentity {
        id: "icehide_golem",
        face_id: "icehide_golem",
        name: "Icehide Golem",
        cost: "{S}",
        mana_value: 1,
        colors: &[],
        color_identity: &[],
        supertypes: &["Snow"],
        types: &["Artifact", "Creature", "Golem"],
        power: Some(2),
        toughness: Some(2),
    },
    NormalIdentity {
        id: "yargle,_goliath_of_otaria",
        face_id: "yargle_goliath_of_otaria",
        name: "Yargle, Goliath of Otaria",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &["Legendary"],
        types: &["Creature", "Frog", "Spirit"],
        power: Some(3),
        toughness: Some(9),
    },
    NormalIdentity {
        id: "inkwell_leviathan",
        face_id: "inkwell_leviathan",
        name: "Inkwell Leviathan",
        cost: "{7}{U}{U}",
        mana_value: 9,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Artifact", "Creature", "Leviathan"],
        power: Some(7),
        toughness: Some(11),
    },
    NormalIdentity {
        id: "meliras_keepers",
        face_id: "meliras_keepers",
        name: "Melira's Keepers",
        cost: "{4}{G}",
        mana_value: 5,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Human", "Warrior"],
        power: Some(4),
        toughness: Some(4),
    },
    NormalIdentity {
        id: "graceful_adept",
        face_id: "graceful_adept",
        name: "Graceful Adept",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Human", "Wizard"],
        power: Some(1),
        toughness: Some(3),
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
fn q165_static_only_creatures_match_printed_shape() {
    for case in &NORMALS[6..11] {
        assert_identity(case);
    }

    let golem = face("icehide_golem");
    assert!(golem.spell_effect.is_empty());
    assert!(golem.keywords.is_empty());
    assert!(golem.evasions.is_empty());
    assert!(golem.static_abilities.is_empty());
    assert!(golem.activated_abilities.is_empty());
    assert!(golem.triggered_abilities.is_empty());

    let yargle = face("yargle,_goliath_of_otaria");
    assert!(yargle.spell_effect.is_empty());
    assert!(yargle.keywords.is_empty());
    assert!(yargle.evasions.is_empty());
    assert!(yargle.static_abilities.is_empty());
    assert!(yargle.activated_abilities.is_empty());
    assert!(yargle.triggered_abilities.is_empty());

    let leviathan = face("inkwell_leviathan");
    assert!(leviathan.spell_effect.is_empty());
    assert_eq!(leviathan.keywords, [Keyword::Trample, Keyword::Shroud]);
    assert_eq!(
        leviathan.evasions,
        [Evasion::Landwalk {
            land_subtype: "Island".into()
        }]
    );
    assert!(leviathan.activated_abilities.is_empty());
    assert!(leviathan.triggered_abilities.is_empty());
    assert!(leviathan.static_abilities.is_empty());

    let melira = face("meliras_keepers");
    assert!(melira.spell_effect.is_empty());
    assert!(melira.keywords.is_empty());
    assert!(melira.evasions.is_empty());
    assert!(melira.activated_abilities.is_empty());
    assert!(melira.triggered_abilities.is_empty());
    let [prohibit] = melira.static_abilities.as_slice() else {
        panic!("Melira's Keepers: one counter prohibition");
    };
    assert_eq!(
        prohibit.definition,
        StaticAbilityDef::ProhibitCounters {
            affected: CounterPlacementAffected::Self_,
        }
    );

    let adept = face("graceful_adept");
    assert!(adept.spell_effect.is_empty());
    assert!(adept.keywords.is_empty());
    assert!(adept.evasions.is_empty());
    assert!(adept.activated_abilities.is_empty());
    assert!(adept.triggered_abilities.is_empty());
    let [hand] = adept.static_abilities.as_slice() else {
        panic!("Graceful Adept: one hand-size static");
    };
    assert_eq!(
        hand.definition,
        StaticAbilityDef::MaximumHandSize {
            players: RelativePlayerSet::Controller,
            maximum: MaximumHandSizeRule::Unlimited,
        }
    );
}
