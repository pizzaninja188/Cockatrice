//! Registry conformance for the queue-v138 three-family batch:
//!
//! * `q138-01-delayed-draw-complements`: Flare, Force Void, Heal, Mystic Melting (Bone Harvest ejected, issue #553);
//! * `q138-02-sacrifice-counter`: Bloodflow Connoisseur, Carrion Feeder, Scarland Thrinax;
//! * `q138-03-equipment-trample`: Brawler's Plate, Meteoric Mace, Ramosian Greatsword.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CounterKind, EffectSubject, Keyword, SpellEffectKind, SpellKeyword,
    StaticAbilityDef, TargetController, TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, CardDefinition, CardFace, Layout, ManaCost};

fn fingerprint_row(id: &str) -> Vec<&'static str> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let row = fingerprints
        .lines()
        .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .unwrap_or_else(|| panic!("{id}: missing fingerprint row"));
    let fields: Vec<&str> = row.split('\t').collect();
    assert_eq!(fields.len(), 5, "{id}: fingerprint row shape");
    fields
}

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

struct Identity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "flare",
        name: "Flare",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "dc0df85350ab668d8f9ae8c817292b0e9d23d833590e23d6844b608f29a45deb",
    },
    Identity {
        id: "force_void",
        name: "Force Void",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "683ff739bb133a2a3720cc1a9b5d22806da2a456097e70da375c92a7939decb0",
    },
    Identity {
        id: "heal",
        name: "Heal",
        cost: "{W}",
        mana_value: 1,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "8faaf1dda60a6bd720b3240eb555d055898c0e5279f2b92bf7b219c177061e4f",
    },
    Identity {
        id: "mystic_melting",
        name: "Mystic Melting",
        cost: "{3}{G}",
        mana_value: 4,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "5cb24595e6cbbf29fb713bace68767a4c1a10bfaa72325c7597916d230eddebe",
    },
    Identity {
        id: "bloodflow_connoisseur",
        name: "Bloodflow Connoisseur",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Creature", "Vampire"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "e4cb90afd993abf91249d07ddb3f0fce26eb000914341f2b614f0a3e8fb36477",
    },
    Identity {
        id: "carrion_feeder",
        name: "Carrion Feeder",
        cost: "{B}",
        mana_value: 1,
        types: &["Creature", "Zombie"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "7ac1ab36fffcae840126eec574d04d36c46ea4ede35979bd327116c289c32253",
    },
    Identity {
        id: "scarland_thrinax",
        name: "Scarland Thrinax",
        cost: "{B}{R}{G}",
        mana_value: 3,
        types: &["Creature", "Lizard"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "e4cb90afd993abf91249d07ddb3f0fce26eb000914341f2b614f0a3e8fb36477",
    },
    Identity {
        id: "brawlers_plate",
        name: "Brawler's Plate",
        cost: "{3}",
        mana_value: 3,
        types: &["Artifact", "Equipment"],
        power: None,
        toughness: None,
        fingerprint: "08844c8c2aa6b4aca107bffe3e4b21fe2a127e2c72ce4a3d2555b481a4dbb81c",
    },
    Identity {
        id: "meteoric_mace",
        name: "Meteoric Mace",
        cost: "{4}{R}{R}",
        mana_value: 6,
        types: &["Artifact", "Equipment"],
        power: None,
        toughness: None,
        fingerprint: "eedea6fb2cb313e3bc2530eab7d9819b4868cb8b97fa2964f0ad24b72c79508b",
    },
    Identity {
        id: "ramosian_greatsword",
        name: "Ramosian Greatsword",
        cost: "{4}{R}",
        mana_value: 5,
        types: &["Artifact", "Equipment"],
        power: None,
        toughness: None,
        fingerprint: "921d89b929ae10bd890b797ac1e762dd69d706bb5d70f041cce312f339157bb1",
    },
];

#[test]
fn q138_batch_identity_matches_the_pinned_bulk() {
    for expected in CARDS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}: name", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
        let card = face(expected.id);
        assert_eq!(
            card.face_id.as_str(),
            expected.id,
            "{}: face id",
            expected.id
        );
        assert_eq!(
            card.mana_cost,
            cost(expected.cost),
            "{}: printed mana cost",
            expected.id
        );
        assert_eq!(
            card.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        let types: Vec<&str> = card.types.iter().map(String::as_str).collect();
        assert_eq!(types, expected.types, "{}: printed types", expected.id);
        assert!(card.supertypes.is_empty(), "{}: no supertypes", expected.id);
        assert_eq!(card.power, expected.power, "{}: printed power", expected.id);
        assert_eq!(
            card.toughness, expected.toughness,
            "{}: printed toughness",
            expected.id
        );
    }
}

#[test]
fn q138_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(row[2], expected.id, "{}: fingerprint face id", expected.id);
        assert_eq!(
            row[3], expected.name,
            "{}: fingerprint face name",
            expected.id
        );
        assert_eq!(
            row[4], expected.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}

#[test]
fn q138_delayed_draw_complements_match_the_printed_rider_and_delayed_draw() {
    for id in ["flare", "force_void", "heal", "mystic_melting"] {
        let card = face(id);
        assert_eq!(card.types, ["Instant"], "{id}: printed type");
        let [rider, delayed] = card.spell_effect.as_slice() else {
            panic!("{id}: exactly the rider and the delayed draw");
        };
        match id {
            "flare" => assert!(
                matches!(
                    rider,
                    SpellEffectKind::DamageTarget { amount: Amount::Fixed(1), target }
                        if target.kind == TargetKind::AnyTarget
                ),
                "{id}: printed one damage to any target"
            ),
            "force_void" => assert!(
                matches!(
                    rider,
                    SpellEffectKind::CounterTargetSpell {
                        unless_controller_pays: Some(Amount::Fixed(1)),
                        ..
                    }
                ),
                "{id}: printed soft counter at {{1}}"
            ),
            "heal" => assert!(
                matches!(
                    rider,
                    SpellEffectKind::PreventNextDamage { amount: 1, target }
                        if target.kind == TargetKind::AnyTarget
                ),
                "{id}: printed one-point any-target shield"
            ),
            "mystic_melting" => assert!(
                matches!(
                    rider,
                    SpellEffectKind::Destroy {
                        subject: EffectSubject::Chosen(filter),
                        ..
                    } if filter.permanent_types
                        == [
                            tricerules_cards::primitives::PermanentTypeFilter::Artifact,
                            tricerules_cards::primitives::PermanentTypeFilter::Enchantment,
                        ]
                ),
                "{id}: printed artifact-or-enchantment destruction"
            ),
            _ => unreachable!(),
        }
        let SpellEffectKind::CreateDelayedTrigger {
            subject, ability, ..
        } = delayed
        else {
            panic!("{id}: expected the delayed draw, got {delayed:?}");
        };
        assert!(subject.is_none(), "{id}: subjectless temporal observer");
        assert_eq!(
            ability.trigger,
            TriggerCondition::AtBeginningOfNextTurnUpkeep,
            "{id}: the next turn's upkeep"
        );
        assert!(
            matches!(
                ability.effect.as_slice(),
                [SpellEffectKind::Draw {
                    count: Amount::Fixed(1),
                    ..
                }]
            ),
            "{id}: exactly one card, got {:?}",
            ability.effect
        );
        assert!(
            ability.program.is_none(),
            "{id}: the delayed draw is a legacy effect list"
        );
        assert!(
            ability.presentation == tricerules_cards::AbilityPresentation::OracleLines(vec![2]),
            "{id}: the delayed draw maps the second printed line"
        );
        if id == "force_void" {
            assert!(
                card.targeting.is_none(),
                "{id}: the counter owns its target"
            );
        } else {
            let targeting = card
                .targeting
                .as_ref()
                .unwrap_or_else(|| panic!("{id}: targeted spell"));
            let [group] = targeting.groups.as_slice() else {
                panic!("{id}: one printed target group");
            };
            assert_eq!(group.effect_indices, [0], "{id}: rider owns the target");
            assert_eq!((group.min, group.max), (1, 1), "{id}: one target");
        }
    }
}

#[test]
fn q138_sacrifice_counter_matches_the_printed_cost_and_counter() {
    for id in [
        "bloodflow_connoisseur",
        "carrion_feeder",
        "scarland_thrinax",
    ] {
        let card = face(id);
        let [activated] = card.activated_abilities.as_slice() else {
            panic!("{id}: one printed activated ability");
        };
        let [AbilityCost::SacrificePermanent { filter, count }] = activated.costs.as_slice() else {
            panic!(
                "{id}: the printed sacrifice cost, got {:?}",
                activated.costs
            );
        };
        assert_eq!(*count, 1, "{id}: one creature");
        assert_eq!(filter.kind, TargetKind::Creature, "{id}: a creature");
        assert_eq!(
            filter.controller,
            TargetController::You,
            "{id}: you control"
        );
        assert!(
            matches!(
                activated.effect.as_slice(),
                [SpellEffectKind::PutCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                    subject: EffectSubject::Source,
                }]
            ),
            "{id}: the printed source +1/+1 counter, got {:?}",
            activated.effect
        );
        assert!(
            activated.presentation
                == tricerules_cards::AbilityPresentation::OracleLines(if id == "carrion_feeder" {
                    vec![2]
                } else {
                    vec![1]
                }),
            "{id}: the activated line"
        );
    }
    assert_eq!(
        face("carrion_feeder").static_abilities.len(),
        1,
        "Carrion Feeder prints one static restriction"
    );
    assert!(
        matches!(
            face("carrion_feeder").static_abilities[0].definition,
            StaticAbilityDef::SelfCombatRestriction {
                restriction: tricerules_cards::primitives::CombatRestriction {
                    cant_block: true,
                    ..
                },
                ..
            }
        ),
        "Carrion Feeder can't block"
    );
    assert_eq!(
        face("carrion_feeder").static_abilities[0].presentation,
        tricerules_cards::AbilityPresentation::OracleLines(vec![1])
    );
    assert!(face("bloodflow_connoisseur").static_abilities.is_empty());
    assert!(face("scarland_thrinax").static_abilities.is_empty());
}

#[test]
fn q138_equipment_trample_matches_the_printed_modifier_equip_and_keywords() {
    struct Equipment {
        id: &'static str,
        power: i32,
        toughness: i32,
        equip: &'static str,
        static_line: u16,
        equip_line: u16,
    }
    let cards = [
        Equipment {
            id: "brawlers_plate",
            power: 2,
            toughness: 2,
            equip: "{4}",
            static_line: 1,
            equip_line: 2,
        },
        Equipment {
            id: "meteoric_mace",
            power: 4,
            toughness: 0,
            equip: "{4}",
            static_line: 1,
            equip_line: 2,
        },
        Equipment {
            id: "ramosian_greatsword",
            power: 3,
            toughness: 1,
            equip: "{2}",
            static_line: 2,
            equip_line: 3,
        },
    ];
    for expected in cards {
        let card = face(expected.id);
        let [static_ability] = card.static_abilities.as_slice() else {
            panic!("{}: one printed static modifier", expected.id);
        };
        let StaticAbilityDef::AttachedModifier {
            delta_power,
            delta_toughness,
            keywords,
            ..
        } = &static_ability.definition
        else {
            panic!("{}: expected AttachedModifier", expected.id);
        };
        assert_eq!(
            (*delta_power, *delta_toughness),
            (expected.power, expected.toughness),
            "{}: printed modifier",
            expected.id
        );
        assert_eq!(
            keywords,
            &[Keyword::Trample],
            "{}: exactly trample",
            expected.id
        );
        assert_eq!(
            static_ability.presentation,
            tricerules_cards::AbilityPresentation::OracleLines(vec![expected.static_line]),
            "{}: the static line",
            expected.id
        );
        let [activated] = card.activated_abilities.as_slice() else {
            panic!("{}: one printed equip ability", expected.id);
        };
        let [AbilityCost::Mana(mana)] = activated.costs.as_slice() else {
            panic!("{}: the printed equip cost", expected.id);
        };
        assert_eq!(
            mana.to_string(),
            expected.equip,
            "{}: equip cost",
            expected.id
        );
        assert!(
            matches!(
                activated.effect.as_slice(),
                [SpellEffectKind::Equip { target }]
                    if target.kind == TargetKind::Creature
                        && target.controller == TargetController::You
            ),
            "{}: equip a creature you control",
            expected.id
        );
        assert_eq!(
            activated.presentation,
            tricerules_cards::AbilityPresentation::OracleLines(vec![expected.equip_line]),
            "{}: the equip line",
            expected.id
        );
    }
    assert_eq!(
        face("meteoric_mace").spell_keywords,
        [SpellKeyword::Cascade]
    );
    assert!(face("meteoric_mace").keywords.is_empty());
    assert_eq!(face("ramosian_greatsword").keywords, [Keyword::Convoke]);
    assert!(face("ramosian_greatsword").spell_keywords.is_empty());
    assert!(face("brawlers_plate").keywords.is_empty());
    assert!(face("brawlers_plate").spell_keywords.is_empty());
}
