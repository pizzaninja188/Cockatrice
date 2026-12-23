//! Registry conformance for the queue-v169 cohorts.
//!
//! * `q169-01-heroic-target-team-pump`: Hero of the Nyxborn, Hero of the Winds,
//!   Hero of the Pride, Hero of the Games.
//! * `q169-02-noncreature-cast-team-pump`: Strongarm Monk, Soulblade Djinn,
//!   Winter, Team Player.
//! * `q169-03-sacrifice-land-spells`: Raze, Magma Rift, Shard Volley.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    Amount, CastTriggerPlayer, CreatureScopeController, SpellEffectKind, TargetingSourceFilter,
    TriggerCondition,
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
        id: "hero_of_the_nyxborn",
        face_id: "hero_of_the_nyxborn",
        name: "Hero of the Nyxborn",
        cost: "{1}{R}{W}",
        mana_value: 3,
        colors: &[Color::Red, Color::White],
        color_identity: &[Color::White, Color::Red],
        supertypes: &[],
        types: &["Enchantment", "Creature", "Human", "Soldier"],
        power: Some(2),
        toughness: Some(2),
    },
    NormalIdentity {
        id: "hero_of_the_winds",
        face_id: "hero_of_the_winds",
        name: "Hero of the Winds",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Soldier"],
        power: Some(1),
        toughness: Some(4),
    },
    NormalIdentity {
        id: "hero_of_the_pride",
        face_id: "hero_of_the_pride",
        name: "Hero of the Pride",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Cat", "Soldier"],
        power: Some(2),
        toughness: Some(2),
    },
    NormalIdentity {
        id: "hero_of_the_games",
        face_id: "hero_of_the_games",
        name: "Hero of the Games",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Human", "Soldier"],
        power: Some(3),
        toughness: Some(2),
    },
    NormalIdentity {
        id: "strongarm_monk",
        face_id: "strongarm_monk",
        name: "Strongarm Monk",
        cost: "{4}{W}",
        mana_value: 5,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Monk"],
        power: Some(3),
        toughness: Some(3),
    },
    NormalIdentity {
        id: "soulblade_djinn",
        face_id: "soulblade_djinn",
        name: "Soulblade Djinn",
        cost: "{3}{U}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Djinn"],
        power: Some(4),
        toughness: Some(3),
    },
    NormalIdentity {
        id: "winter,_team_player",
        face_id: "winter_team_player",
        name: "Winter, Team Player",
        cost: "{4}{R}",
        mana_value: 5,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &["Legendary"],
        types: &["Creature", "Human", "Warrior"],
        power: Some(3),
        toughness: Some(3),
    },
    NormalIdentity {
        id: "raze",
        face_id: "raze",
        name: "Raze",
        cost: "{R}",
        mana_value: 1,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "magma_rift",
        face_id: "magma_rift",
        name: "Magma Rift",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
    },
    NormalIdentity {
        id: "shard_volley",
        face_id: "shard_volley",
        name: "Shard Volley",
        cost: "{R}",
        mana_value: 1,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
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

#[test]
fn q169_heroic_target_team_pump_matches_printed_shape() {
    struct Case {
        id: &'static str,
        line: u16,
        token: bool,
        flying: bool,
    }
    let cases = [
        Case {
            id: "hero_of_the_nyxborn",
            line: 2,
            token: true,
            flying: false,
        },
        Case {
            id: "hero_of_the_winds",
            line: 2,
            token: false,
            flying: true,
        },
        Case {
            id: "hero_of_the_pride",
            line: 1,
            token: false,
            flying: false,
        },
        Case {
            id: "hero_of_the_games",
            line: 1,
            token: false,
            flying: false,
        },
    ];
    for case in cases {
        let identity = NORMALS
            .iter()
            .find(|normal| normal.id == case.id)
            .unwrap_or_else(|| panic!("{}: identity", case.id));
        assert_identity(identity);
        let f = face(case.id);
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        assert!(f.targeting.is_none(), "{}", case.id);
        assert!(f.protections.is_empty(), "{}", case.id);
        assert_eq!(
            f.keywords.contains(&Keyword::Flying),
            case.flying,
            "{}: printed Flying",
            case.id
        );
        assert_eq!(
            f.keywords.len(),
            usize::from(case.flying),
            "{}: only printed Flying",
            case.id
        );
        let heroic = f
            .triggered_abilities
            .iter()
            .find(|ability| ability.ability_id.as_str() == "heroic")
            .unwrap_or_else(|| panic!("{}: heroic trigger", case.id));
        assert_eq!(
            heroic.presentation,
            AbilityPresentation::OracleLines(vec![case.line]),
            "{}: heroic line",
            case.id
        );
        assert!(
            matches!(
                heroic.trigger,
                TriggerCondition::WheneverSelfBecomesTarget {
                    source: TargetingSourceFilter::SpellCast,
                    source_controller: CastTriggerPlayer::Controller,
                    first_time_each_turn: false,
                }
            ),
            "{}: heroic trigger shape",
            case.id
        );
        assert!(heroic.targeting.is_none(), "{}", case.id);
        let [SpellEffectKind::PumpAll {
            filter,
            power,
            toughness,
            scale: None,
        }] = heroic.effect.as_slice()
        else {
            panic!("{}: one team pump", case.id);
        };
        assert_eq!((*power, *toughness), (1, 0), "{}", case.id);
        assert_eq!(
            filter.controller,
            Some(CreatureScopeController::YouControl),
            "{}: controlled creatures",
            case.id
        );
        assert!(!filter.exclude_self, "{}: includes the Hero", case.id);
        if case.token {
            assert_eq!(f.triggered_abilities.len(), 2, "{}", case.id);
            let etb = f
                .triggered_abilities
                .iter()
                .find(|ability| ability.ability_id.as_str() == "triggered_01")
                .expect("entry trigger");
            assert_eq!(
                etb.presentation,
                AbilityPresentation::OracleLines(vec![1]),
                "{}: entry line",
                case.id
            );
            assert_eq!(etb.trigger, TriggerCondition::WhenSelfEntersBattlefield);
            assert!(etb.targeting.is_none(), "{}", case.id);
            assert!(
                matches!(
                    etb.effect.as_slice(),
                    [SpellEffectKind::CreateTokens {
                        token,
                        count: Amount::Fixed(1),
                        ..
                    }] if token == "human_soldier_w_1_1"
                ),
                "{}: Human Soldier token",
                case.id
            );
        } else {
            assert_eq!(f.triggered_abilities.len(), 1, "{}", case.id);
        }
    }
}
