//! Registry conformance for the queue-v162 cohorts.
//!
//! * `q162-01-token-doubling`: Adrix and Nev, Twincasters; Exalted Sunborn; Bard, King of Dale.
//! * `q162-02-dies-return-grant`: Supernatural Stamina, Undying Malice, Feign Death,
//!   Infuse with Vitality, Pain 101.
//! * `q162-03-library-reorder`: Inkfathom Divers, Sage of Epityr, Aven Fateshaper, Crystal Seer,
//!   Halimar Depths, Gilt-Leaf Seer, Index, Discombobulate.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    CastTriggerPlayer, DrawReplacementCondition, InstructionKind, ResolutionCost, SpellEffectKind,
    StaticAbilityDef, TargetingSourceFilter, TriggerCondition, TriggeredAbilityDef,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Keyword, Layout, ManaCost,
};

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
        id: "adrix_and_nev,_twincasters",
        face_id: "adrix_and_nev_twincasters",
        name: "Adrix and Nev, Twincasters",
        cost: "{2}{G}{U}",
        mana_value: 4,
        colors: &[Color::Green, Color::Blue],
        color_identity: &[Color::Blue, Color::Green],
        supertypes: &["Legendary"],
        types: &["Creature", "Merfolk", "Wizard"],
        power: Some(2),
        toughness: Some(2),
    },
    NormalIdentity {
        id: "exalted_sunborn",
        face_id: "exalted_sunborn",
        name: "Exalted Sunborn",
        cost: "{3}{W}{W}",
        mana_value: 5,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Angel", "Wizard"],
        power: Some(4),
        toughness: Some(5),
    },
    NormalIdentity {
        id: "bard,_king_of_dale",
        face_id: "bard_king_of_dale",
        name: "Bard, King of Dale",
        cost: "{4}{W}{U}",
        mana_value: 6,
        colors: &[Color::White, Color::Blue],
        color_identity: &[Color::White, Color::Blue],
        supertypes: &["Legendary"],
        types: &["Creature", "Human", "Noble", "Archer"],
        power: Some(3),
        toughness: Some(5),
    },
    NormalIdentity {
        id: "supernatural_stamina",
        face_id: "supernatural_stamina",
        name: "Supernatural Stamina",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "undying_malice",
        face_id: "undying_malice",
        name: "Undying Malice",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "feign_death",
        face_id: "feign_death",
        name: "Feign Death",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "infuse_with_vitality",
        face_id: "infuse_with_vitality",
        name: "Infuse with Vitality",
        cost: "{B}{G}",
        mana_value: 2,
        colors: &[Color::Black, Color::Green],
        color_identity: &[Color::Black, Color::Green],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "pain_101",
        face_id: "pain_101",
        name: "Pain 101",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "inkfathom_divers",
        face_id: "inkfathom_divers",
        name: "Inkfathom Divers",
        cost: "{3}{U}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Merfolk", "Soldier"],
        power: Some(3),
        toughness: Some(3),
    },
    NormalIdentity {
        id: "sage_of_epityr",
        face_id: "sage_of_epityr",
        name: "Sage of Epityr",
        cost: "{U}",
        mana_value: 1,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Human", "Wizard"],
        power: Some(1),
        toughness: Some(1),
    },
    NormalIdentity {
        id: "aven_fateshaper",
        face_id: "aven_fateshaper",
        name: "Aven Fateshaper",
        cost: "{6}{U}",
        mana_value: 7,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Bird", "Wizard"],
        power: Some(4),
        toughness: Some(5),
    },
    NormalIdentity {
        id: "crystal_seer",
        face_id: "crystal_seer",
        name: "Crystal Seer",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Vedalken", "Wizard"],
        power: Some(2),
        toughness: Some(2),
    },
    NormalIdentity {
        id: "halimar_depths",
        face_id: "halimar_depths",
        name: "Halimar Depths",
        cost: "",
        mana_value: 0,
        colors: &[],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Land"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "gilt-leaf_seer",
        face_id: "gilt_leaf_seer",
        name: "Gilt-Leaf Seer",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Elf", "Shaman"],
        power: Some(2),
        toughness: Some(2),
    },
    NormalIdentity {
        id: "index",
        face_id: "index",
        name: "Index",
        cost: "{U}",
        mana_value: 1,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "discombobulate",
        face_id: "discombobulate",
        name: "Discombobulate",
        cost: "{2}{U}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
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

fn assert_ward_two_ability(ability: &TriggeredAbilityDef, id: &str) {
    assert_eq!(
        ability.trigger,
        TriggerCondition::WheneverSelfBecomesTarget {
            source: TargetingSourceFilter::SpellOrAbility,
            source_controller: CastTriggerPlayer::Opponent,
            first_time_each_turn: false,
        },
        "{id}: opponent-only becomes-target trigger"
    );
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1]),
        "{id}: Ward line"
    );
    assert!(ability.effect.is_empty(), "{id}: Ward is a Program");
    let program = ability.program.as_ref().expect("Ward Program");
    assert!(program.body.yields.is_empty(), "{id}: Ward yields nothing");
    let [step] = program.body.steps.as_slice() else {
        panic!("{id}: one Ward step");
    };
    let InstructionKind::Perform(effect) = &step.kind else {
        panic!("{id}: Ward Perform leaf");
    };
    assert_eq!(
        **effect,
        SpellEffectKind::CounterTriggeringStackObjectUnlessPays {
            cost: ResolutionCost::Mana(ManaCost::parse("{2}").unwrap()),
        },
        "{id}: Ward {{2}}"
    );
}

#[test]
fn q162_token_doubling_cards_match_printed_shape() {
    for case in &NORMALS[0..3] {
        assert_identity(case);
    }

    let adrix = face("adrix_and_nev,_twincasters");
    assert!(adrix.keywords.is_empty());
    assert!(adrix.evasions.is_empty());
    assert!(adrix.activated_abilities.is_empty());
    assert!(adrix.spell_effect.is_empty());
    assert!(adrix.warp_cost.is_none());
    let [ward] = adrix.triggered_abilities.as_slice() else {
        panic!("Adrix: exactly one triggered ability");
    };
    assert_ward_two_ability(ward, "adrix_and_nev,_twincasters");
    let [tokens] = adrix.static_abilities.as_slice() else {
        panic!("Adrix: exactly one static ability");
    };
    assert_eq!(
        tokens.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        tokens.definition,
        StaticAbilityDef::DoubleTokensCreatedUnderYourControl
    );

    let exalted = face("exalted_sunborn");
    assert_eq!(exalted.keywords, [Keyword::Flying, Keyword::Lifelink]);
    assert_eq!(
        exalted.warp_cost.as_ref().map(ToString::to_string),
        Some("{1}{W}".to_string())
    );
    assert!(exalted.triggered_abilities.is_empty());
    assert!(exalted.activated_abilities.is_empty());
    assert!(exalted.spell_effect.is_empty());
    let [tokens] = exalted.static_abilities.as_slice() else {
        panic!("Exalted Sunborn: exactly one static ability");
    };
    assert_eq!(
        tokens.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        tokens.definition,
        StaticAbilityDef::DoubleTokensCreatedUnderYourControl
    );

    let bard = face("bard,_king_of_dale");
    assert_eq!(bard.keywords, [Keyword::Reach, Keyword::Vigilance]);
    assert!(bard.triggered_abilities.is_empty());
    assert!(bard.activated_abilities.is_empty());
    assert!(bard.spell_effect.is_empty());
    assert!(bard.warp_cost.is_none());
    let [draw, tokens] = bard.static_abilities.as_slice() else {
        panic!("Bard: two static abilities");
    };
    assert_eq!(draw.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(
        draw.definition,
        StaticAbilityDef::DoubleControllerDraws {
            condition: DrawReplacementCondition::ExceptFirstSuccessfulDrawInOwnDrawStep,
        }
    );
    assert_eq!(
        tokens.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        tokens.definition,
        StaticAbilityDef::DoubleTokensCreatedUnderYourControl
    );
}
