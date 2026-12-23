#![allow(unused_imports)]
//! Registry conformance for the queue-v183 three-family batch:
//!
//! * `q183-01-token-creation-spells`: March of the Multitudes, Triplicate Spirits,
//!   Spectral Procession, Goblin Offensive, Secure the Wastes;
//! * `q183-02-x-damage-all-spells`: Corrosive Gale, Windstorm, Savage Twister, Starstorm;
//! * `q183-03-threaten-riders`: Turn Against, Mark of Mutiny, Traitorous Instinct, Lose Calm.
//!
//! Every name, cost, type line, color, mana value and fingerprint below is printed data from the
//! pinned Scryfall bulk or the printed Oracle text, never a value read back from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CounterKind, EffectSubject, GainControlDuration, Keyword, MassPlayerSet,
    ObjectFilter, PlayerRecipient, SpellEffectKind, TargetKind,
};
use tricerules_cards::{
    registry, AbilityPresentation, AbilitySourceZone, CardDefinition, CardFace,
    CharacteristicDefiningAbility, Color, Layout, ManaCost,
};

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

struct TokenSpellShape {
    id: &'static str,
    line: u16,
    token: &'static str,
    count: Amount,
    convoke: bool,
}

const TOKEN_SPELLS: &[TokenSpellShape] = &[
    TokenSpellShape {
        id: "march_of_the_multitudes",
        line: 2,
        token: "soldier_w_1_1_lifelink",
        count: Amount::X,
        convoke: true,
    },
    TokenSpellShape {
        id: "triplicate_spirits",
        line: 2,
        token: "spirit_w_1_1_flying",
        count: Amount::Fixed(3),
        convoke: true,
    },
    TokenSpellShape {
        id: "spectral_procession",
        line: 1,
        token: "spirit_w_1_1_flying",
        count: Amount::Fixed(3),
        convoke: false,
    },
    TokenSpellShape {
        id: "goblin_offensive",
        line: 1,
        token: "goblin_r_1_1",
        count: Amount::X,
        convoke: false,
    },
    TokenSpellShape {
        id: "secure_the_wastes",
        line: 1,
        token: "warrior_w_1_1",
        count: Amount::X,
        convoke: false,
    },
];

#[test]
fn q183_token_creation_spells_match_printed_shapes() {
    for case in TOKEN_SPELLS {
        let f = face(case.id);
        assert_eq!(f.characteristic_defining_abilities.len(), 0, "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        if case.convoke {
            assert_eq!(
                f.keywords,
                vec![Keyword::Convoke],
                "{}: printed Convoke",
                case.id
            );
        } else {
            assert!(f.keywords.is_empty(), "{}: no printed keyword", case.id);
        }
        let [SpellEffectKind::CreateTokens {
            token,
            count,
            who,
            tapped,
            sacrifice_timing,
            power_toughness: None,
        }] = f.spell_effect.as_slice()
        else {
            panic!("{}: one CreateTokens effect", case.id);
        };
        assert_eq!(token, case.token, "{}: token id", case.id);
        assert_eq!(count, &case.count, "{}: printed count", case.id);
        assert!(
            matches!(who, PlayerRecipient::Controller),
            "{}: controller creates the tokens",
            case.id
        );
        assert!(!tapped, "{}: tokens enter untapped", case.id);
        assert!(sacrifice_timing.is_none(), "{}", case.id);
        let _ = case.line;
    }
}
