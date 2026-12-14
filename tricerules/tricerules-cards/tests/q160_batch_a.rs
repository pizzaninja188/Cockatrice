//! Registry conformance for the queue-v160 cohorts.
//!
//! Magecraft cast/copy triggers, Aura death-return compositions, and additional graveyard-exile
//! creature costs. Identity, printed values and typed shapes come from the pinned bulk and printed
//! Oracle text, not from the definitions under test.
use tricerules_cards::primitives::{
    AdditionalCost, Amount, CardTypeFilter, CastTriggerPlayer, EffectSubject, EventZone, Keyword,
    LifeAmount, ObjectFilter, ObjectPaymentConstraint, PlayerRecipient, ReturnController,
    SpellEffectKind, StaticAbilityDef, TargetKind, TriggerCondition, TriggeredCardDestination,
    TriggeredCardReference, ZoneCardFilter,
};
use tricerules_cards::{registry, CardDefinition, CardFace, Color, Layout, ManaCost};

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
    &definition(id).faces[0]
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
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "witherbloom_apprentice",
        face_id: "witherbloom_apprentice",
        name: "Witherbloom Apprentice",
        cost: "{B}{G}",
        mana_value: 2,
        colors: &[Color::Black, Color::Green],
        color_identity: &[Color::Black, Color::Green],
        types: &["Creature", "Human", "Druid"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "b9c2961f25e8d0dc58b3603cd69a451c835c4986a9749de72b3e70a660705497",
    },
    NormalIdentity {
        id: "lorehold_pledgemage",
        face_id: "lorehold_pledgemage",
        name: "Lorehold Pledgemage",
        cost: "{1}{R/W}{R/W}",
        mana_value: 3,
        colors: &[Color::Red, Color::White],
        color_identity: &[Color::White, Color::Red],
        types: &["Creature", "Kor", "Shaman"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "e41794fbd26ce8952ddac13b183912bf6e80808c1ed4e706ef8b58e13695fdea",
    },
    NormalIdentity {
        id: "eager_first-year",
        face_id: "eager_first_year",
        name: "Eager First-Year",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Human", "Wizard"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "3915b7b428a68997ee7f49238cacdcb540209777ef8c4ec9794c129b5a161316",
    },
    NormalIdentity {
        id: "clever_lumimancer",
        face_id: "clever_lumimancer",
        name: "Clever Lumimancer",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Human", "Wizard"],
        power: Some(0),
        toughness: Some(1),
        fingerprint: "b562d0f6d2cce42193439d0666bbaf3ba6ab7b9fe465d56e14e6676e2c755839",
    },
    NormalIdentity {
        id: "false_demise",
        face_id: "false_demise",
        name: "False Demise",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "3fe8e88c5cb4d2d74a0f6fd8ba0c7c4af38b008f1e8f9b44bd3ee5054e2a003b",
    },
    NormalIdentity {
        id: "minions_return",
        face_id: "minions_return",
        name: "Minion's Return",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "796a3be6e97251d5124988c354ec89c24367e9df91bfb713c4e7548dc4822c24",
    },
    NormalIdentity {
        id: "fools_demise",
        face_id: "fools_demise",
        name: "Fool's Demise",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "db12e3d60d18b1c9424bdd90466b055240131c86d0d6f3a42b0029c5c86cc25c",
    },
    NormalIdentity {
        id: "unhallowed_pact",
        face_id: "unhallowed_pact",
        name: "Unhallowed Pact",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "3fe8e88c5cb4d2d74a0f6fd8ba0c7c4af38b008f1e8f9b44bd3ee5054e2a003b",
    },
    NormalIdentity {
        id: "makeshift_mauler",
        face_id: "makeshift_mauler",
        name: "Makeshift Mauler",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Creature", "Zombie", "Horror"],
        power: Some(4),
        toughness: Some(5),
        fingerprint: "4ea5e43cc6f7da7465e709ec312170184b2dc3b8ced28eeb9edba58f76bdb256",
    },
    NormalIdentity {
        id: "stitched_drake",
        face_id: "stitched_drake",
        name: "Stitched Drake",
        cost: "{1}{U}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Creature", "Zombie", "Drake"],
        power: Some(3),
        toughness: Some(4),
        fingerprint: "b7c1b7ae8729e7a8d36bebbff42f3080ecb85480f7573ea9cdc16f0d8c3032df",
    },
    NormalIdentity {
        id: "headless_skaab",
        face_id: "headless_skaab",
        name: "Headless Skaab",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Creature", "Zombie", "Warrior"],
        power: Some(3),
        toughness: Some(6),
        fingerprint: "6438fc31234f276c038e7cb2b2611c42a84d9c5ce717471e286575036c92a7fc",
    },
    NormalIdentity {
        id: "weigh_down",
        face_id: "weigh_down",
        name: "Weigh Down",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "787ae012e8e603068a8ed8a18ebacf1983a364648d42bd7f8d89bfbe3ba510a2",
    },
];

fn assert_identity(case: &NormalIdentity) {
    let card = definition(case.id);
    assert_eq!(card.name, case.name, "{}: name", case.id);
    assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
    assert_eq!(card.face_count(), 1, "{}: single face", case.id);
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: registry resolves the printed name",
        case.id
    );
    let f = face(case.id);
    assert_eq!(f.face_id.as_str(), case.face_id, "{}: face id", case.id);
    assert_eq!(f.name, case.name, "{}: face name", case.id);
    assert_eq!(
        f.mana_cost,
        ManaCost::parse(case.cost).expect("printed cost"),
        "{}: cost",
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
        card.color_identity().as_slice(),
        case.color_identity,
        "{}: color identity",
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
}

#[test]
fn q160_magecraft_cards_match_trigger_and_effects() {
    let cases = [
        ("witherbloom_apprentice", false),
        ("lorehold_pledgemage", true),
        ("eager_first-year", false),
        ("clever_lumimancer", false),
    ];
    for (index, (id, first_strike)) in cases.into_iter().enumerate() {
        assert_identity(&NORMALS[index]);
        let f = face(id);
        assert_eq!(
            f.keywords.contains(&Keyword::FirstStrike),
            first_strike,
            "{id}: printed first strike"
        );
        let [triggered] = f.triggered_abilities.as_slice() else {
            panic!("{id}: exactly one magecraft triggered ability");
        };
        assert_eq!(
            triggered.trigger,
            TriggerCondition::WheneverPlayerCastsOrCopiesSpell {
                player: CastTriggerPlayer::Controller,
                card_type: CardTypeFilter::InstantOrSorcery,
            },
            "{id}: cast or copy an instant or sorcery spell you control"
        );
        assert!(!triggered.may, "{id}: mandatory trigger");
        match id {
            "witherbloom_apprentice" => {
                assert!(
                    matches!(
                        triggered.effect.as_slice(),
                        [
                            SpellEffectKind::LoseLife {
                                amount: LifeAmount::Fixed(1),
                                who: PlayerRecipient::EachOpponent,
                            },
                            SpellEffectKind::GainLife {
                                amount: Amount::Fixed(1),
                                ..
                            }
                        ]
                    ),
                    "{id}: each opponent loses 1 life and controller gains 1 life"
                );
            }
            _ => {
                let (power, toughness) = match id {
                    "lorehold_pledgemage" | "eager_first-year" => (1, 0),
                    "clever_lumimancer" => (2, 2),
                    _ => unreachable!(),
                };
                assert!(
                    matches!(
                        triggered.effect.as_slice(),
                        [SpellEffectKind::PumpTarget {
                            power: actual_power,
                            toughness: actual_toughness,
                            subject: EffectSubject::Source,
                            ..
                        }] if *actual_power == power && *actual_toughness == toughness
                    ),
                    "{id}: printed source pump +{power}/+{toughness}"
                );
            }
        }
    }
}

fn assert_attached_death_return(trigger: &tricerules_cards::TriggeredAbilityDef, id: &str) {
    assert_eq!(
        trigger.trigger,
        TriggerCondition::WheneverAttachedObjectDies,
        "{id}: when enchanted creature dies"
    );
    assert!(
        matches!(
            trigger.effect.as_slice(),
            [SpellEffectKind::ReturnTriggeredCard {
                reference: TriggeredCardReference::TriggerObject,
                from,
                destination: TriggeredCardDestination::Battlefield,
                controller: ReturnController::AbilityController,
                tapped: false,
                ..
            }] if from.as_slice() == [EventZone::Graveyard]
        ),
        "{id}: return that card to the battlefield under the Aura controller's control"
    );
}

#[test]
fn q160_aura_return_cards_match_attached_death_and_self_return() {
    let cases = [
        ("false_demise", false),
        ("minions_return", true),
        ("fools_demise", false),
        ("unhallowed_pact", false),
    ];
    for (offset, (id, has_flash)) in cases.into_iter().enumerate() {
        assert_identity(&NORMALS[4 + offset]);
        let f = face(id);
        assert!(
            matches!(
                f.spell_effect.as_slice(),
                [SpellEffectKind::AuraAttach { .. }]
            ),
            "{id}: Enchant creature Aura attach"
        );
        if has_flash {
            assert_eq!(
                f.keywords,
                [Keyword::Flash],
                "{id}: printed Flash only on Minion's Return"
            );
        } else {
            assert!(
                f.keywords.is_empty(),
                "{id}: printed Flash only on Minion's Return"
            );
        }
        if id == "fools_demise" {
            let [return_dead, self_return] = f.triggered_abilities.as_slice() else {
                panic!("{id}: two triggered abilities");
            };
            assert_attached_death_return(return_dead, id);
            assert_eq!(
                self_return.trigger,
                TriggerCondition::WhenSelfDies,
                "{id}: self graveyard return trigger"
            );
            assert!(
                matches!(
                    self_return.effect.as_slice(),
                    [SpellEffectKind::ReturnTriggeredCard {
                        reference: TriggeredCardReference::AbilitySource,
                        from,
                        destination: TriggeredCardDestination::Hand,
                        ..
                    }] if from.as_slice() == [EventZone::Graveyard]
                ),
                "{id}: return this Aura to its owner's hand"
            );
        } else {
            let [return_dead] = f.triggered_abilities.as_slice() else {
                panic!("{id}: one triggered ability");
            };
            assert_attached_death_return(return_dead, id);
        }
    }
}

#[test]
fn q160_additional_exile_cards_match_cost_and_keywords() {
    let expected_cost = AdditionalCost::ExileGraveyardCards {
        constraint: ObjectPaymentConstraint::ExactCount(1),
        filter: ZoneCardFilter {
            card_type: Some(CardTypeFilter::Creature),
            ..ZoneCardFilter::default()
        },
        exclude_source: false,
    };
    for offset in 0..4 {
        let case = &NORMALS[8 + offset];
        assert_identity(case);
        assert_eq!(
            face(case.id).additional_costs.as_slice(),
            std::slice::from_ref(&expected_cost),
            "{}: exact one creature card from your graveyard as an additional cost",
            case.id
        );
    }
    assert!(face("makeshift_mauler").keywords.is_empty());
    assert_eq!(face("stitched_drake").keywords, [Keyword::Flying]);
    assert!(face("headless_skaab").keywords.is_empty());
    let [static_ability] = face("headless_skaab").static_abilities.as_slice() else {
        panic!("headless_skaab: one enters-tapped static ability");
    };
    assert!(
        matches!(
            &static_ability.definition,
            StaticAbilityDef::EntersTapped { .. }
        ),
        "headless_skaab: enters tapped replacement"
    );
    assert!(face("stitched_drake").static_abilities.is_empty());
    assert!(face("makeshift_mauler").static_abilities.is_empty());

    let weigh = face("weigh_down");
    assert!(
        matches!(
            weigh.spell_effect.as_slice(),
            [SpellEffectKind::PumpTarget {
                power: -3,
                toughness: -3,
                subject: EffectSubject::Chosen(filter),
                ..
            }] if **filter == ObjectFilter {
                kind: TargetKind::Creature,
                ..ObjectFilter::default()
            }
        ),
        "weigh_down: target creature gets -3/-3 until end of turn"
    );
    let targeting = weigh.targeting.as_ref().expect("weigh_down targeting");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
    assert!(face("makeshift_mauler").spell_effect.is_empty());
    assert!(face("stitched_drake").spell_effect.is_empty());
    assert!(face("headless_skaab").spell_effect.is_empty());
}

#[test]
fn q160_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let rows = fingerprint_rows(case.id);
        assert_eq!(rows.len(), 1, "{}: one fingerprint row", case.id);
        let row = &rows[0];
        assert_eq!(row.len(), 5, "{}: fingerprint row shape", case.id);
        assert_eq!(row[1], case.name, "{}: fingerprint name", case.id);
        assert_eq!(row[2], case.face_id, "{}: fingerprint face id", case.id);
        assert_eq!(row[3], case.name, "{}: fingerprint face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
