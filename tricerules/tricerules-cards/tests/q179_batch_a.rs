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

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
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
