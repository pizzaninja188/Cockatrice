//! Registry conformance for the queue-v92 card data.
//!
//! Module 1 covers the four "{1}{colored}: This creature gets +N/+M until end of turn" creatures,
//! module 2 the four "{T}: Target creature gets +N/+M until end of turn" bodies, and module 3 the
//! three "Whenever you cast a noncreature spell, this creature gets +N/+M until end of turn"
//! creatures. Fingerprints are asserted against the pinned bulk after the presentation metadata
//! refresh.

use tricerules_cards::primitives::{AbilityCost, SpellEffectKind};
use tricerules_cards::{
    AbilityPresentation, CardDefinition, CardFace, CharacteristicDefiningAbility, Keyword, Layout,
};

fn face(definition: &CardDefinition) -> &CardFace {
    definition.primary_face()
}

// ── 01 Two-mana self pump ────────────────────────────────────────────────

struct TwoManaCase {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    types: &'static [&'static str],
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
    activation: &'static str,
    pump_power: i32,
    pump_toughness: i32,
    fingerprint: &'static str,
}

const TWO_MANA: &[TwoManaCase] = &[
    TwoManaCase {
        id: "ghostly_changeling",
        name: "Ghostly Changeling",
        mana: "{2}{B}",
        types: &["Creature", "Shapeshifter"],
        power: 2,
        toughness: 2,
        keywords: &[],
        activation: "{1}{B}",
        pump_power: 1,
        pump_toughness: 1,
        fingerprint: "081ebebdcb2501250f254c3ad0cca00648817cabfa062d017db1a4afbdb1df08",
    },
    TwoManaCase {
        id: "masked_blackguard",
        name: "Masked Blackguard",
        mana: "{1}{B}",
        types: &["Creature", "Human", "Rogue"],
        power: 2,
        toughness: 1,
        keywords: &[Keyword::Flash],
        activation: "{2}{B}",
        pump_power: 1,
        pump_toughness: 1,
        fingerprint: "952471282924fadcc88459ded7c2e57d7f2d28a287ef11cc2a0b12ca8091461b",
    },
    TwoManaCase {
        id: "minotaur_sureshot",
        name: "Minotaur Sureshot",
        mana: "{2}{R}",
        types: &["Creature", "Minotaur", "Archer"],
        power: 2,
        toughness: 3,
        keywords: &[Keyword::Reach],
        activation: "{1}{R}",
        pump_power: 1,
        pump_toughness: 0,
        fingerprint: "d3a5f17d36a5dace428e69bd5af676213a0136150cfc2b6d4fa66a3d060332d0",
    },
    TwoManaCase {
        id: "capashen_knight",
        name: "Capashen Knight",
        mana: "{1}{W}",
        types: &["Creature", "Human", "Knight"],
        power: 1,
        toughness: 1,
        keywords: &[Keyword::FirstStrike],
        activation: "{1}{W}",
        pump_power: 1,
        pump_toughness: 0,
        fingerprint: "442085bdd278f39019b1424ca9cb4ac120dc2c3826ecd1e2aeb4a490455ffd11",
    },
];

#[test]
fn q92_two_mana_self_pump_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for case in TWO_MANA {
        let registered = registry
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id));
        assert_eq!(registered.layout, Layout::Normal, "{}", case.id);
        assert_eq!(registered.name, case.name, "{}", case.id);
        assert_eq!(
            registry.id_for_name(case.name),
            Some(case.id),
            "{}",
            case.id
        );
        let f = face(registered);
        assert_eq!(f.face_id.as_str(), case.id, "{} face id", case.id);
        assert_eq!(f.mana_cost.to_string(), case.mana, "{} mana cost", case.id);
        assert_eq!(f.types, case.types, "{} types", case.id);
        assert_eq!(
            (f.power, f.toughness),
            (Some(case.power), Some(case.toughness)),
            "{} body",
            case.id
        );
        assert_eq!(f.keywords, case.keywords, "{} keywords", case.id);
        assert!(f.supertypes.is_empty(), "{} supertypes", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        assert!(f.targeting.is_none(), "{}", case.id);

        let [pump] = f.activated_abilities.as_slice() else {
            panic!("{}: exactly one activated ability", case.id);
        };
        assert_eq!(
            pump.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{}",
            case.id
        );
        assert!(!pump.is_mana_ability(), "{}", case.id);
        assert!(
            pump.targeting.is_none(),
            "{}: an untargeted self pump",
            case.id
        );
        assert!(pump.activation_limit.is_none(), "{}", case.id);
        let [AbilityCost::Mana(printed)] = pump.costs.as_slice() else {
            panic!("{}: one printed mana cost: {:?}", case.id, pump.costs);
        };
        assert_eq!(
            printed.to_string(),
            case.activation,
            "{} printed activation cost (not the card cost)",
            case.id
        );
        let [SpellEffectKind::PumpTarget {
            power,
            toughness,
            subject,
            ..
        }] = pump.effect.as_slice()
        else {
            panic!("{}: pumps itself: {:?}", case.id, pump.effect);
        };
        assert_eq!(*power, case.pump_power, "{} pump power", case.id);
        assert_eq!(
            *toughness, case.pump_toughness,
            "{} pump toughness",
            case.id
        );
        assert!(
            matches!(subject, tricerules_cards::primitives::EffectSubject::Source),
            "{}: an untargeted self reference",
            case.id
        );
    }
}

#[test]
fn q92_ghostly_changeling_authors_changeling_as_a_cda() {
    let registry = tricerules_cards::registry::global();
    let f = face(registry.get("ghostly_changeling").unwrap());
    assert_eq!(
        f.characteristic_defining_abilities,
        [CharacteristicDefiningAbility::Changeling],
        "Changeling is a characteristic-defining ability, not a keyword"
    );
    assert!(
        f.keywords.is_empty(),
        "changeling is not authored as a Keyword"
    );
}

// ── 02 Tap target pump ──────────────────────────────────────────────────

struct TapPumpCase {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    mana: &'static str,
    types: &'static [&'static str],
    body: Option<(u32, u32)>,
    keywords: &'static [Keyword],
    affinity: bool,
    pump_power: i32,
    pump_toughness: i32,
    fingerprint: &'static str,
}

const TAP_PUMPS: &[TapPumpCase] = &[
    TapPumpCase {
        id: "scale_of_chiss-goria",
        face_id: "scale_of_chiss_goria",
        name: "Scale of Chiss-Goria",
        mana: "{3}",
        types: &["Artifact"],
        body: None,
        keywords: &[Keyword::Flash],
        affinity: true,
        pump_power: 0,
        pump_toughness: 1,
        fingerprint: "8a0d0a6ad786c6443413695263822c2c51f306078d1bf0a56f9f74fa330ef7b3",
    },
    TapPumpCase {
        id: "tooth_of_chiss-goria",
        face_id: "tooth_of_chiss_goria",
        name: "Tooth of Chiss-Goria",
        mana: "{3}",
        types: &["Artifact"],
        body: None,
        keywords: &[Keyword::Flash],
        affinity: true,
        pump_power: 1,
        pump_toughness: 0,
        fingerprint: "359b4173fd62f6e678cdc4f11e65fc273d3184d90ff8e9b02baee10a6cda9f82",
    },
    TapPumpCase {
        id: "kabuto_moth",
        face_id: "kabuto_moth",
        name: "Kabuto Moth",
        mana: "{2}{W}",
        types: &["Creature", "Spirit"],
        body: Some((1, 2)),
        keywords: &[Keyword::Flying],
        affinity: false,
        pump_power: 1,
        pump_toughness: 2,
        fingerprint: "df247357f7750464f5ebe55fb989aef73bf71686b831f6fc55661ed3f999bbb4",
    },
    TapPumpCase {
        id: "crenellated_wall",
        face_id: "crenellated_wall",
        name: "Crenellated Wall",
        mana: "{4}",
        types: &["Artifact", "Creature", "Wall"],
        body: Some((0, 4)),
        keywords: &[Keyword::Defender],
        affinity: false,
        pump_power: 0,
        pump_toughness: 4,
        fingerprint: "21224f79a40f0a33838fc7c9174106543d4d2358557e188adb41c869fe640d8b",
    },
];

#[test]
fn q92_tap_target_pump_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for case in TAP_PUMPS {
        let registered = registry
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id));
        assert_eq!(registered.layout, Layout::Normal, "{}", case.id);
        assert_eq!(registered.name, case.name, "{}", case.id);
        assert_eq!(
            registry.id_for_name(case.name),
            Some(case.id),
            "{}",
            case.id
        );
        let f = face(registered);
        assert_eq!(f.face_id.as_str(), case.face_id, "{} face id", case.id);
        assert_eq!(f.mana_cost.to_string(), case.mana, "{} mana cost", case.id);
        assert_eq!(f.types, case.types, "{} types", case.id);
        assert_eq!(f.keywords, case.keywords, "{} keywords", case.id);
        assert!(f.supertypes.is_empty(), "{} supertypes", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        assert!(f.targeting.is_none(), "{}", case.id);
        assert_eq!(
            (f.power, f.toughness),
            (
                case.body.map(|(power, _)| power),
                case.body.map(|(_, toughness)| toughness)
            ),
            "{} body",
            case.id
        );

        if case.affinity {
            let [modifier] = f.cost_modifiers.as_slice() else {
                panic!("{}: exactly one cast-cost modifier", case.id);
            };
            let tricerules_cards::primitives::SpellCostModifier::BattlefieldCountGenericReduction {
                amount_per_match,
                filter,
                aggregate,
            } = modifier
            else {
                panic!("{}: affinity is a counted generic reduction", case.id);
            };
            assert_eq!(
                *amount_per_match, 1,
                "{}: one generic per artifact",
                case.id
            );
            assert_eq!(
                *aggregate,
                tricerules_cards::primitives::BattlefieldAggregate::Count,
                "{}: each artifact counts once, not by name",
                case.id
            );
            assert_eq!(
                filter.controllers,
                tricerules_cards::primitives::RelativePlayerSet::Controller,
                "{}: only artifacts its controller controls reduce the cost",
                case.id
            );
            assert_eq!(
                filter.matching.permanent_types,
                vec![tricerules_cards::primitives::PermanentTypeFilter::Artifact],
                "{}: only artifacts reduce the cost",
                case.id
            );
        } else {
            assert!(f.cost_modifiers.is_empty(), "{}", case.id);
        }

        let [pump] = f.activated_abilities.as_slice() else {
            panic!("{}: exactly one activated ability", case.id);
        };
        assert_eq!(
            pump.presentation,
            AbilityPresentation::OracleLines(match case.id {
                "scale_of_chiss-goria" | "tooth_of_chiss-goria" => vec![3],
                _ => vec![2],
            }),
            "{}",
            case.id
        );
        assert!(!pump.is_mana_ability(), "{}", case.id);
        assert_eq!(
            pump.costs.as_slice(),
            [AbilityCost::Tap],
            "{}: the cost is the printed tap cost",
            case.id
        );
        let [SpellEffectKind::PumpTarget {
            power,
            toughness,
            subject,
            ..
        }] = pump.effect.as_slice()
        else {
            panic!("{}: pumps a chosen creature: {:?}", case.id, pump.effect);
        };
        assert_eq!(*power, case.pump_power, "{} pump power", case.id);
        assert_eq!(
            *toughness, case.pump_toughness,
            "{} pump toughness",
            case.id
        );
        assert!(
            matches!(
                subject,
                tricerules_cards::primitives::EffectSubject::Chosen(_)
            ),
            "{}: the pump targets a chosen creature",
            case.id
        );
    }
}

// ── 03 Noncreature prowess ─────────────────────────────────────────────

struct ProwessCase {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    types: &'static [&'static str],
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
    pump_power: i32,
    pump_toughness: i32,
    fingerprint: &'static str,
}

const PROWESS: &[ProwessCase] = &[
    ProwessCase {
        id: "frenzied_devils",
        name: "Frenzied Devils",
        mana: "{4}{R}",
        types: &["Creature", "Devil"],
        power: 3,
        toughness: 3,
        keywords: &[Keyword::Haste],
        pump_power: 2,
        pump_toughness: 2,
        fingerprint: "603858b9b2827a39b6bcce0dc9aa6b62c76dfa25aa95365b4cb6c70d889550bb",
    },
    ProwessCase {
        id: "sky_theater_strix",
        name: "Sky Theater Strix",
        mana: "{1}{U}",
        types: &["Creature", "Bird"],
        power: 1,
        toughness: 2,
        keywords: &[Keyword::Flying],
        pump_power: 1,
        pump_toughness: 0,
        fingerprint: "05b14d1870eb9dc818345c22c10789495d7773edd242da7630e7dd0caef8e075",
    },
    ProwessCase {
        id: "cunning_breezedancer",
        name: "Cunning Breezedancer",
        mana: "{4}{W}{U}",
        types: &["Creature", "Dragon"],
        power: 4,
        toughness: 4,
        keywords: &[Keyword::Flying],
        pump_power: 2,
        pump_toughness: 2,
        fingerprint: "7170929c19e5f7d9834d8813cb25020c7583ac9e2ba715f46e66b662db7e3ad1",
    },
];

#[test]
fn q92_noncreature_prowess_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for case in PROWESS {
        let registered = registry
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id));
        assert_eq!(registered.layout, Layout::Normal, "{}", case.id);
        assert_eq!(registered.name, case.name, "{}", case.id);
        assert_eq!(
            registry.id_for_name(case.name),
            Some(case.id),
            "{}",
            case.id
        );
        let f = face(registered);
        assert_eq!(f.face_id.as_str(), case.id, "{} face id", case.id);
        assert_eq!(f.mana_cost.to_string(), case.mana, "{} mana cost", case.id);
        assert_eq!(f.types, case.types, "{} types", case.id);
        assert_eq!(
            (f.power, f.toughness),
            (Some(case.power), Some(case.toughness)),
            "{} body",
            case.id
        );
        assert_eq!(f.keywords, case.keywords, "{} keywords", case.id);
        assert!(f.supertypes.is_empty(), "{} supertypes", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        assert!(f.targeting.is_none(), "{}", case.id);
        assert!(
            f.activated_abilities.is_empty(),
            "{}: no activated ability",
            case.id
        );

        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("{}: exactly one triggered ability", case.id);
        };
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{}",
            case.id
        );
        assert!(trigger.targeting.is_none(), "{}", case.id);
        assert!(!trigger.may, "{}: the pump is mandatory", case.id);
        let tricerules_cards::primitives::TriggerCondition::WheneverPlayerCastsSpell {
            caster,
            filter,
            ..
        } = &trigger.trigger
        else {
            panic!("{}: a spell-cast trigger: {:?}", case.id, trigger.trigger);
        };
        assert_eq!(
            *caster,
            tricerules_cards::CastTriggerPlayer::Controller,
            "{}: only its controller's casts trigger",
            case.id
        );
        assert_eq!(
            filter.card_type,
            Some(tricerules_cards::primitives::CardTypeFilter::Noncreature),
            "{}: only noncreature spells trigger",
            case.id
        );
        let [SpellEffectKind::PumpTarget {
            power,
            toughness,
            subject,
            ..
        }] = trigger.effect.as_slice()
        else {
            panic!("{}: pumps itself: {:?}", case.id, trigger.effect);
        };
        assert_eq!(*power, case.pump_power, "{} pump power", case.id);
        assert_eq!(
            *toughness, case.pump_toughness,
            "{} pump toughness",
            case.id
        );
        assert!(
            matches!(subject, tricerules_cards::primitives::EffectSubject::Source),
            "{}: an untargeted self reference",
            case.id
        );
    }
}

#[test]
fn q92_batch_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let cases = TWO_MANA
        .iter()
        .map(|case| (case.id, case.name, case.id, case.fingerprint))
        .chain(
            TAP_PUMPS
                .iter()
                .map(|case| (case.id, case.name, case.face_id, case.fingerprint)),
        )
        .chain(
            PROWESS
                .iter()
                .map(|case| (case.id, case.name, case.id, case.fingerprint)),
        );
    for (id, name, face_id, fingerprint) in cases {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{}\t", id)))
            .unwrap_or_else(|| panic!("missing fingerprint row for {}", id));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], name);
        assert_eq!(fields[2], face_id);
        assert_eq!(fields[4], fingerprint, "fingerprint drift for {}", id);
    }
}
