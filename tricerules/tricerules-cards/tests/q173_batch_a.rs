//! Registry conformance for the queue-v173 cohorts.
//!
//! * `q173-01-named-etb-search`: Screaming Seahawk, Avarax, Daru Cavalier, Embermage Goblin.
//! * `q173-02-single-card-tutor-spells`: fifteen one-line library-search spells.
//! * `q173-03-embalm-graveyard-copies`: Sacred Cat, Oketra's Attendant, Tah-Crop Skirmisher,
//!   Aven Initiate, Honored Hydra, Unwavering Initiate.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, Keyword, SpellEffectKind,
};
use tricerules_cards::{registry, AbilityPresentation, CardDefinition, CardFace, Color, ManaCost};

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

struct EmbalmCase {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    keywords: &'static [Keyword],
    cycling: bool,
    embalm_cost: &'static str,
    embalm_line: u16,
    token: &'static str,
    token_types: &'static [&'static str],
}

const EMBALM_CASES: &[EmbalmCase] = &[
    EmbalmCase {
        id: "sacred_cat",
        name: "Sacred Cat",
        cost: "{W}",
        types: &["Creature", "Cat"],
        power: 1,
        toughness: 1,
        keywords: &[Keyword::Lifelink],
        cycling: false,
        embalm_cost: "{W}",
        embalm_line: 2,
        token: "sacred_cat_w_1_1_zombie_cat",
        token_types: &["Creature", "Cat", "Zombie"],
    },
    EmbalmCase {
        id: "oketras_attendant",
        name: "Oketra's Attendant",
        cost: "{3}{W}{W}",
        types: &["Creature", "Bird", "Soldier"],
        power: 3,
        toughness: 3,
        keywords: &[Keyword::Flying],
        cycling: true,
        embalm_cost: "{3}{W}{W}",
        embalm_line: 3,
        token: "oketras_attendant_w_3_3_zombie_bird_soldier",
        token_types: &["Creature", "Bird", "Soldier", "Zombie"],
    },
    EmbalmCase {
        id: "tah-crop_skirmisher",
        name: "Tah-Crop Skirmisher",
        cost: "{1}{U}",
        types: &["Creature", "Snake", "Warrior"],
        power: 2,
        toughness: 1,
        keywords: &[],
        cycling: false,
        embalm_cost: "{3}{U}",
        embalm_line: 1,
        token: "tah-crop_skirmisher_w_2_1_zombie_snake_warrior",
        token_types: &["Creature", "Snake", "Warrior", "Zombie"],
    },
    EmbalmCase {
        id: "aven_initiate",
        name: "Aven Initiate",
        cost: "{3}{U}",
        types: &["Creature", "Bird", "Warrior"],
        power: 3,
        toughness: 2,
        keywords: &[Keyword::Flying],
        cycling: false,
        embalm_cost: "{6}{U}",
        embalm_line: 2,
        token: "aven_initiate_w_3_2_zombie_bird_warrior",
        token_types: &["Creature", "Bird", "Warrior", "Zombie"],
    },
    EmbalmCase {
        id: "honored_hydra",
        name: "Honored Hydra",
        cost: "{5}{G}",
        types: &["Creature", "Snake", "Hydra"],
        power: 6,
        toughness: 6,
        keywords: &[Keyword::Trample],
        cycling: false,
        embalm_cost: "{3}{G}",
        embalm_line: 2,
        token: "honored_hydra_w_6_6_zombie_snake_hydra",
        token_types: &["Creature", "Snake", "Hydra", "Zombie"],
    },
    EmbalmCase {
        id: "unwavering_initiate",
        name: "Unwavering Initiate",
        cost: "{2}{W}",
        types: &["Creature", "Human", "Warrior"],
        power: 3,
        toughness: 2,
        keywords: &[Keyword::Vigilance],
        cycling: false,
        embalm_cost: "{4}{W}",
        embalm_line: 2,
        token: "unwavering_initiate_w_3_2_zombie_human_warrior",
        token_types: &["Creature", "Human", "Warrior", "Zombie"],
    },
];

#[test]
fn q173_embalm_cards_match_printed_graveyard_abilities() {
    for case in EMBALM_CASES {
        let card = face(case.id);
        assert!(card.spell_effect.is_empty(), "{}", case.id);
        assert!(card.spell_program.is_none(), "{}", case.id);
        assert!(card.triggered_abilities.is_empty(), "{}", case.id);
        assert!(card.static_abilities.is_empty(), "{}", case.id);
        assert!(card.targeting.is_none(), "{}", case.id);
        assert_eq!(card.mana_cost, cost(case.cost), "{}", case.id);
        assert_eq!(
            card.types.iter().map(String::as_str).collect::<Vec<_>>(),
            case.types,
            "{}",
            case.id
        );
        assert_eq!(card.power, Some(case.power), "{}", case.id);
        assert_eq!(card.toughness, Some(case.toughness), "{}", case.id);
        assert_eq!(card.keywords, case.keywords, "{}", case.id);
        let abilities = card.activated_abilities.as_slice();
        if case.cycling {
            assert_eq!(abilities.len(), 2, "{}: cycling and embalm", case.id);
            let cycling = &abilities[0];
            assert_eq!(cycling.ability_id.as_str(), "activated_01", "{}", case.id);
            assert_eq!(
                cycling.presentation,
                AbilityPresentation::OracleLines(vec![2]),
                "{}: printed cycling line",
                case.id
            );
            assert_eq!(cycling.source_zone, AbilitySourceZone::Hand, "{}", case.id);
            assert_eq!(
                cycling.costs,
                vec![AbilityCost::Mana(cost("{2}")), AbilityCost::DiscardSelf],
                "{}: cycling cost",
                case.id
            );
            assert_eq!(cycling.timing, ActivationTiming::Normal, "{}", case.id);
            assert!(matches!(
                cycling.effect.as_slice(),
                [SpellEffectKind::Draw {
                    count: Amount::Fixed(1),
                    ..
                }]
            ));
        } else {
            assert_eq!(abilities.len(), 1, "{}: embalm only", case.id);
        }
        let embalm = abilities.last().expect("embalm ability");
        assert_eq!(
            embalm.ability_id.as_str(),
            if case.cycling {
                "activated_02"
            } else {
                "activated_01"
            },
            "{}",
            case.id
        );
        assert_eq!(
            embalm.presentation,
            AbilityPresentation::OracleLines(vec![case.embalm_line]),
            "{}: printed embalm line",
            case.id
        );
        assert_eq!(
            embalm.source_zone,
            AbilitySourceZone::Graveyard,
            "{}",
            case.id
        );
        assert_eq!(embalm.timing, ActivationTiming::SorcerySpeed, "{}", case.id);
        assert!(embalm.program.is_none(), "{}", case.id);
        assert!(embalm.targeting.is_none(), "{}", case.id);
        assert_eq!(
            embalm.costs,
            vec![
                AbilityCost::Mana(cost(case.embalm_cost)),
                AbilityCost::ExileSelf
            ],
            "{}: embalm cost",
            case.id
        );
        let [SpellEffectKind::CreateTokens { token, count, .. }] = embalm.effect.as_slice() else {
            panic!("{}: one token creation", case.id);
        };
        assert_eq!(token, case.token, "{}", case.id);
        assert_eq!(*count, Amount::Fixed(1), "{}", case.id);
    }
}

#[test]
fn q173_embalm_tokens_carry_exact_white_zombie_copies() {
    for case in EMBALM_CASES {
        let token = definition(case.token);
        assert!(registry::global().is_token(case.token), "{}", case.id);
        assert_eq!(token.name, case.name, "{}: token name", case.id);
        assert_eq!(token.face_count(), 1, "{}", case.id);
        let f = token.primary_face();
        let expected_face_id = if case.id == "tah-crop_skirmisher" {
            "tah_crop_skirmisher_w_2_1_zombie_snake_warrior"
        } else {
            case.token
        };
        assert_eq!(f.face_id.as_str(), expected_face_id, "{}", case.id);
        assert_eq!(f.name, case.name, "{}", case.id);
        assert_eq!(f.mana_cost.to_string(), "", "{}: no mana cost", case.id);
        assert_eq!(f.mana_cost.mana_value(), 0, "{}: MV 0", case.id);
        assert_eq!(
            f.colors_override,
            Some(vec![Color::White]),
            "{}: white",
            case.id
        );
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            case.token_types,
            "{}: types + Zombie",
            case.id
        );
        assert_eq!(f.power, Some(case.power), "{}: printed power", case.id);
        assert_eq!(
            f.toughness,
            Some(case.toughness),
            "{}: printed toughness",
            case.id
        );
        assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
        let abilities = f.activated_abilities.as_slice();
        assert_eq!(
            abilities.len(),
            if case.cycling { 2 } else { 1 },
            "{}",
            case.id
        );
        if case.cycling {
            let cycling = &abilities[0];
            assert_eq!(cycling.source_zone, AbilitySourceZone::Hand, "{}", case.id);
            assert_eq!(
                cycling.costs,
                vec![AbilityCost::Mana(cost("{2}")), AbilityCost::DiscardSelf],
                "{}",
                case.id
            );
            assert_eq!(
                cycling.presentation,
                AbilityPresentation::Fallback,
                "{}",
                case.id
            );
        }
        let embalm = abilities.last().expect("copied embalm ability");
        assert_eq!(
            embalm.source_zone,
            AbilitySourceZone::Graveyard,
            "{}",
            case.id
        );
        assert_eq!(embalm.timing, ActivationTiming::SorcerySpeed, "{}", case.id);
        assert_eq!(
            embalm.presentation,
            AbilityPresentation::Fallback,
            "{}",
            case.id
        );
        assert_eq!(
            embalm.costs,
            vec![
                AbilityCost::Mana(cost(case.embalm_cost)),
                AbilityCost::ExileSelf
            ],
            "{}: copied cost",
            case.id
        );
        let [SpellEffectKind::CreateTokens { token, count, .. }] = embalm.effect.as_slice() else {
            panic!("{}: copied token creation", case.id);
        };
        assert_eq!(token, case.token, "{}", case.id);
        assert_eq!(*count, Amount::Fixed(1), "{}", case.id);
    }
}
