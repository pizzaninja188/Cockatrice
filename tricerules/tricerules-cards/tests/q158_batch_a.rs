//! Registry conformance for the queue-v158 cohorts.
//!
//! Adventure vanilla fronts, counted life gain, and Eldrazi Scion entry triggers. Identity,
//! printed values and typed shapes come from the pinned bulk and printed Oracle text, not from the
//! definitions under test.
use tricerules_cards::primitives::{Amount, SpellEffectKind, TriggerCondition};
use tricerules_cards::{
    registry, CardDefinition, CardFace, CharacteristicDefiningAbility, Color, Keyword, Layout,
    ManaCost,
};

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str, index: usize) -> &'static CardFace {
    &definition(id).faces[index]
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
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "folk_medicine",
        face_id: "folk_medicine",
        name: "Folk Medicine",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green, Color::White],
        types: &["Instant"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "festival_of_trokin",
        face_id: "festival_of_trokin",
        name: "Festival of Trokin",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Sorcery"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "peach_garden_oath",
        face_id: "peach_garden_oath",
        name: "Peach Garden Oath",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Sorcery"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "incubator_drone",
        face_id: "incubator_drone",
        name: "Incubator Drone",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[],
        color_identity: &[Color::Blue],
        types: &["Creature", "Eldrazi", "Drone"],
        power: Some(2),
        toughness: Some(3),
    },
    NormalIdentity {
        id: "eldrazi_skyspawner",
        face_id: "eldrazi_skyspawner",
        name: "Eldrazi Skyspawner",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[],
        color_identity: &[Color::Blue],
        types: &["Creature", "Eldrazi", "Drone"],
        power: Some(2),
        toughness: Some(1),
    },
    NormalIdentity {
        id: "scion_summoner",
        face_id: "scion_summoner",
        name: "Scion Summoner",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[],
        color_identity: &[Color::Green],
        types: &["Creature", "Eldrazi", "Drone"],
        power: Some(2),
        toughness: Some(2),
    },
];

#[test]
fn q158_scion_cards_match_devoid_and_token_trigger() {
    for case in &NORMALS[3..] {
        let card = definition(case.id);
        assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
        let face = face(case.id, 0);
        assert_eq!(face.face_id.as_str(), case.face_id, "{}: face id", case.id);
        assert_eq!(face.name, case.name, "{}: name", case.id);
        assert_eq!(
            face.mana_cost,
            ManaCost::parse(case.cost).expect("printed cost"),
            "{}: cost",
            case.id
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            case.mana_value,
            "{}: mana value",
            case.id
        );
        assert_eq!(
            face.colors(),
            case.colors,
            "{}: colorless under Devoid",
            case.id
        );
        assert_eq!(
            card.color_identity().as_slice(),
            case.color_identity,
            "{}: color identity still reads the mana cost",
            case.id
        );
        assert_eq!(
            face.types.iter().map(String::as_str).collect::<Vec<_>>(),
            case.types,
            "{}: types",
            case.id
        );
        assert_eq!(face.power, case.power, "{}: power", case.id);
        assert_eq!(face.toughness, case.toughness, "{}: toughness", case.id);
        assert!(
            face.characteristic_defining_abilities
                .iter()
                .any(|ability| {
                    matches!(ability.definition, CharacteristicDefiningAbility::Devoid)
                }),
            "{}: Devoid",
            case.id
        );
        let [triggered] = face.triggered_abilities.as_slice() else {
            panic!("{}: one entry trigger", case.id);
        };
        assert_eq!(
            triggered.trigger,
            TriggerCondition::WhenSelfEntersBattlefield
        );
        let [SpellEffectKind::CreateTokens { token, count, .. }] = triggered.effect.as_slice()
        else {
            panic!("{}: Scion token creation", case.id);
        };
        assert_eq!(token.as_str(), "eldrazi_scion_c_1_1");
        assert_eq!(*count, Amount::Fixed(1));
    }
    assert_eq!(face("eldrazi_skyspawner", 0).keywords, [Keyword::Flying]);
    assert!(face("incubator_drone", 0).keywords.is_empty());
    assert!(face("scion_summoner", 0).keywords.is_empty());
}
