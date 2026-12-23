//! Registry conformance for the queue-v182 cohorts.
//!
//! * `q182-01-double-typecycling-creatures`: Igneous Pouncer, Pale Recluse,
//!   Sanctum Plowbeast, Valley Rannet.
//! * `q182-02-heroic-simple-extensions`: Battlewise Hoplite, Phalanx Leader,
//!   Arena Athlete, Wavecrash Triton, Tethmos High Priest.
//! * `q182-03-keyword-only-creatures`: Mirri, Cat Warrior; Stalker Hag;
//!   Rograkh, Son of Rohgahh; Azorius First-Wing; Horizon Drake;
//!   Righteous Avengers; Zodiac Rooster.
//!
//! Expected values are printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
#![allow(unused_imports)]
use tricerules_cards::primitives::{
    AbilityCost, Amount, CardTypeFilter, CastTriggerPlayer, CombatRestriction,
    CombatRestrictionScope, CounterKind, CreatureScopeController, EffectSubject, Evasion,
    GraveyardDestination, GraveyardFilter, GraveyardOwner, Keyword, ProtectionCardType,
    ProtectionQuality, SearchDestination, SpellEffectKind, TargetController, TargetKind,
    TargetingSourceFilter, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, AbilitySourceZone, CardDefinition, CardFace, Color, Layout,
    ManaCost,
};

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

struct KeywordOnlyExpected {
    id: &'static str,
    landwalks: &'static [&'static str],
    protections: &'static [ProtectionQuality],
    color_indicator: Option<&'static [Color]>,
}

#[test]
fn q182_keyword_only_cards_match_printed_shapes() {
    let cases = [
        KeywordOnlyExpected {
            id: "mirri,_cat_warrior",
            landwalks: &["Forest"],
            protections: &[],
            color_indicator: None,
        },
        KeywordOnlyExpected {
            id: "stalker_hag",
            landwalks: &["Swamp", "Forest"],
            protections: &[],
            color_indicator: None,
        },
        KeywordOnlyExpected {
            id: "rograkh,_son_of_rohgahh",
            landwalks: &[],
            protections: &[],
            color_indicator: Some(&[Color::Red]),
        },
        KeywordOnlyExpected {
            id: "azorius_first-wing",
            landwalks: &[],
            protections: &[ProtectionQuality::CardType(ProtectionCardType::Enchantment)],
            color_indicator: None,
        },
        KeywordOnlyExpected {
            id: "horizon_drake",
            landwalks: &[],
            protections: &[ProtectionQuality::CardType(ProtectionCardType::Land)],
            color_indicator: None,
        },
        KeywordOnlyExpected {
            id: "righteous_avengers",
            landwalks: &["Plains"],
            protections: &[],
            color_indicator: None,
        },
        KeywordOnlyExpected {
            id: "zodiac_rooster",
            landwalks: &["Plains"],
            protections: &[],
            color_indicator: None,
        },
    ];
    for case in cases {
        let id = case.id;
        let f = face(id);
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.spell_effect.is_empty(), "{id}");
        assert_eq!(
            f.evasions,
            case.landwalks
                .iter()
                .map(|subtype| Evasion::Landwalk {
                    land_subtype: (*subtype).to_string(),
                })
                .collect::<Vec<_>>(),
            "{id}: printed landwalks"
        );
        assert_eq!(f.protections, case.protections, "{id}: printed protections");
        assert_eq!(
            f.color_indicator.as_deref(),
            case.color_indicator,
            "{id}: printed color indicator"
        );
    }
    assert_eq!(
        face("rograkh,_son_of_rohgahh").keywords,
        [
            Keyword::FirstStrike,
            Keyword::Menace,
            Keyword::Trample,
            Keyword::Partner
        ]
    );
    assert_eq!(face("stalker_hag").mana_cost, cost("{B/G}{B/G}{B/G}"));
}
