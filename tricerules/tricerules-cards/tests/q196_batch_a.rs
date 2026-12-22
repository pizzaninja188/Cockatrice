//! Registry conformance for the queue-v196 three-family batch.
//!
//! * `q196-01-adventure-utility-spells`: Blessed Hippogriff // Tyr's Blessing,
//!   Young Blue Dragon // Sand Augury, Young Red Dragon // Bathe in Gold.
//! * `q196-02-shrink-pump-permanents`: Flowstone Embrace, Flowstone Hellion,
//!   Storm God's Oracle.
//! * `q196-03-cost-reduction-compositions`: Wizard's Lightning, Venom's Hunger,
//!   Revoke Demise, Gearseeker Serpent, Slag Strider.
//!
//! Every name, cost, type line, color, mana value, body and fingerprint below is printed data
//! from the pinned Scryfall bulk or printed Oracle text, never a value read back from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, BattlefieldCreatureCountFilter, CardTypeFilter, CohortAggregate,
    CombatRestriction, CombatRestrictionScope, CountExpression, EffectSubject, GameCondition,
    GraveyardDestination, GraveyardFilter, GraveyardOwner, InstructionKind, Keyword, ObjectFilter,
    PermanentTypeFilter, PlayerRecipient, RelativePlayerSet, SpellCostModifier, SpellEffectKind,
    StaticAbilityDef, TargetController, TargetKind, TargetMatchFilter, TargetOwner,
    TriggerCondition, ZoneCardFilter,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Layout, ManaCost,
};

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

fn face(id: &str, index: usize) -> &'static CardFace {
    &definition(id).faces[index]
}

fn cost(text: &str) -> ManaCost {
    ManaCost::parse(text).expect("printed mana cost")
}

struct FaceIdentity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    colors: &'static [Color],
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
}

struct AdventureIdentity {
    id: &'static str,
    name: &'static str,
    faces: [FaceIdentity; 2],
    fingerprints: [(&'static str, &'static str); 2],
}

const ADVENTURES: &[AdventureIdentity] = &[
    AdventureIdentity {
        id: "blessed_hippogriff_tyrs_blessing",
        name: "Blessed Hippogriff // Tyr's Blessing",
        faces: [
            FaceIdentity {
                id: "blessed_hippogriff",
                name: "Blessed Hippogriff",
                cost: "{3}{W}",
                mana_value: 4,
                colors: &[Color::White],
                types: &["Creature", "Hippogriff"],
                power: Some(2),
                toughness: Some(3),
                keywords: &[Keyword::Flying],
            },
            FaceIdentity {
                id: "tyrs_blessing",
                name: "Tyr's Blessing",
                cost: "{W}",
                mana_value: 1,
                colors: &[Color::White],
                types: &["Instant", "Adventure"],
                power: None,
                toughness: None,
                keywords: &[],
            },
        ],
        fingerprints: [
            (
                "blessed_hippogriff",
                "39e8e3cdb96977c054d8d5a5bc7638cc253d72e455343fb9e8c77b6b50d88dee",
            ),
            (
                "tyrs_blessing",
                "4ed803a91a210de109b83288cfd635264071798a48aaaf0882cac3e4bf2520ef",
            ),
        ],
    },
    AdventureIdentity {
        id: "young_blue_dragon_sand_augury",
        name: "Young Blue Dragon // Sand Augury",
        faces: [
            FaceIdentity {
                id: "young_blue_dragon",
                name: "Young Blue Dragon",
                cost: "{4}{U}",
                mana_value: 5,
                colors: &[Color::Blue],
                types: &["Creature", "Dragon"],
                power: Some(3),
                toughness: Some(3),
                keywords: &[Keyword::Flying],
            },
            FaceIdentity {
                id: "sand_augury",
                name: "Sand Augury",
                cost: "{1}{U}",
                mana_value: 2,
                colors: &[Color::Blue],
                types: &["Sorcery", "Adventure"],
                power: None,
                toughness: None,
                keywords: &[],
            },
        ],
        fingerprints: [
            (
                "young_blue_dragon",
                "75a4c2fe3b9e4d3cd2bd3d7787c7c138adf405fad5c27011227787947baf9b14",
            ),
            (
                "sand_augury",
                "1ecdaa9e25dc4c0771de2cfaeaa5bc410c1080e62b276b0d1dc21518372cc84f",
            ),
        ],
    },
    AdventureIdentity {
        id: "young_red_dragon_bathe_in_gold",
        name: "Young Red Dragon // Bathe in Gold",
        faces: [
            FaceIdentity {
                id: "young_red_dragon",
                name: "Young Red Dragon",
                cost: "{3}{R}",
                mana_value: 4,
                colors: &[Color::Red],
                types: &["Creature", "Dragon"],
                power: Some(3),
                toughness: Some(2),
                keywords: &[Keyword::Flying],
            },
            FaceIdentity {
                id: "bathe_in_gold",
                name: "Bathe in Gold",
                cost: "{1}{R}",
                mana_value: 2,
                colors: &[Color::Red],
                types: &["Instant", "Adventure"],
                power: None,
                toughness: None,
                keywords: &[],
            },
        ],
        fingerprints: [
            (
                "young_red_dragon",
                "eb15f687af89e0f5524e2e6907d8dc1055c4a4764dd27eca280563049849b622",
            ),
            (
                "bathe_in_gold",
                "d8391033400a9667ccfd4b8e5a72d2f5f53d196155c92ae48f43bd1059f2dfd9",
            ),
        ],
    },
];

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
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "flowstone_embrace",
        face_id: "flowstone_embrace",
        name: "Flowstone Embrace",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "e6592a0448501c0ba9d71c481e2cfa3683073f8b810ff454c34b60fdf0ae74ef",
    },
    NormalIdentity {
        id: "flowstone_hellion",
        face_id: "flowstone_hellion",
        name: "Flowstone Hellion",
        cost: "{4}{R}",
        mana_value: 5,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Creature", "Hellion", "Beast"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[Keyword::Haste],
        fingerprint: "1e9997570fd6d1d6fa159d4275f32f20f6d0e3753fa55d8b8efd60a1769a3c51",
    },
    NormalIdentity {
        id: "storm_gods_oracle",
        face_id: "storm_gods_oracle",
        name: "Storm God's Oracle",
        cost: "{1}{U}{R}",
        mana_value: 3,
        colors: &[Color::Blue, Color::Red],
        color_identity: &[Color::Blue, Color::Red],
        types: &["Enchantment", "Creature", "Human", "Shaman"],
        power: Some(1),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "ecbead8178fef86f2df90303e41b92a670cc560e5fe2deef6326270a2cec937a",
    },
    NormalIdentity {
        id: "wizards_lightning",
        face_id: "wizards_lightning",
        name: "Wizard's Lightning",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "4c70c19559fb93bbacb82a628657806a9cbc375caa13b917ccacab41081c1a45",
    },
    NormalIdentity {
        id: "venoms_hunger",
        face_id: "venoms_hunger",
        name: "Venom's Hunger",
        cost: "{4}{B}",
        mana_value: 5,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "ebddfea204aa05723cf32ed0cb57f5a87b8afdba8432908b4d3329bfc98124c8",
    },
    NormalIdentity {
        id: "revoke_demise",
        face_id: "revoke_demise",
        name: "Revoke Demise",
        cost: "{4}{B}",
        mana_value: 5,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "58c7504700313b3f29da7a67190e75eb7b2988ec96dff5fa79fed90ed73c8d61",
    },
    NormalIdentity {
        id: "gearseeker_serpent",
        face_id: "gearseeker_serpent",
        name: "Gearseeker Serpent",
        cost: "{5}{U}{U}",
        mana_value: 7,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Creature", "Serpent"],
        power: Some(5),
        toughness: Some(6),
        keywords: &[],
        fingerprint: "3639297b7f4cfa0518101be444e2261fa0fb05863abec0ccd1352cd75214f5b6",
    },
    NormalIdentity {
        id: "slag_strider",
        face_id: "slag_strider",
        name: "Slag Strider",
        cost: "{5}{R}{R}",
        mana_value: 7,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Creature", "Elemental"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "13eb3c99c07a3321f927714631cf89e76e3cacfaca6f0cb30851b3e8b12e2655",
    },
];

#[test]
fn q196_batch_identity_matches_the_pinned_bulk() {
    for expected in ADVENTURES {
        let card = definition(expected.id);
        assert_eq!(card.name, expected.name, "{}: name", expected.id);
        assert_eq!(card.layout, Layout::Adventure, "{}: layout", expected.id);
        assert_eq!(card.face_count(), 2, "{}: two faces", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: name resolution",
            expected.id
        );
        for (index, expected_face) in expected.faces.iter().enumerate() {
            let f = face(expected.id, index);
            assert_eq!(
                f.face_id.as_str(),
                expected_face.id,
                "{}: face id",
                expected.id
            );
            assert_eq!(f.name, expected_face.name, "{}: face name", expected.id);
            assert_eq!(
                f.mana_cost,
                cost(expected_face.cost),
                "{}: {} cost",
                expected.id,
                expected_face.name
            );
            assert_eq!(
                f.mana_cost.mana_value(),
                expected_face.mana_value,
                "{}: {} mana value",
                expected.id,
                expected_face.name
            );
            assert_eq!(f.colors(), expected_face.colors, "{}: colors", expected.id);
            assert_eq!(
                f.types.iter().map(String::as_str).collect::<Vec<_>>(),
                expected_face.types,
                "{}: {} types",
                expected.id,
                expected_face.name
            );
            assert_eq!(f.power, expected_face.power, "{}: power", expected.id);
            assert_eq!(
                f.toughness, expected_face.toughness,
                "{}: toughness",
                expected.id
            );
            assert_eq!(
                f.keywords, expected_face.keywords,
                "{}: keywords",
                expected.id
            );
        }
    }
    for expected in NORMALS {
        let card = definition(expected.id);
        assert_eq!(card.name, expected.name, "{}: name", expected.id);
        assert_eq!(card.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(card.face_count(), 1, "{}: single face", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: name resolution",
            expected.id
        );
        let f = face(expected.id, 0);
        assert_eq!(
            f.face_id.as_str(),
            expected.face_id,
            "{}: face id",
            expected.id
        );
        assert_eq!(f.name, expected.name);
        assert_eq!(f.mana_cost, cost(expected.cost), "{}: cost", expected.id);
        assert_eq!(
            f.mana_cost.mana_value(),
            expected.mana_value,
            "{}: mana value",
            expected.id
        );
        assert_eq!(f.colors(), expected.colors, "{}: colors", expected.id);
        assert_eq!(
            card.color_identity().as_slice(),
            expected.color_identity,
            "{}: color identity",
            expected.id
        );
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            expected.types,
            "{}: types",
            expected.id
        );
        assert_eq!(f.power, expected.power, "{}: power", expected.id);
        assert_eq!(
            f.toughness, expected.toughness,
            "{}: toughness",
            expected.id
        );
        assert_eq!(f.keywords, expected.keywords, "{}: keywords", expected.id);
        assert!(
            f.protections.is_empty(),
            "{}: no protection qualities",
            expected.id
        );
    }
}

#[test]
fn q196_cards_fingerprint_match_pinned_oracle_text() {
    for expected in ADVENTURES {
        let mut rows = fingerprint_rows(expected.id);
        rows.sort_by_key(|row| row[2].to_string());
        let mut expected_rows = expected.fingerprints;
        expected_rows.sort_by_key(|row| row.0);
        assert_eq!(rows.len(), 2, "{}: two face fingerprints", expected.id);
        for (row, (face_id, hash)) in rows.iter().zip(expected_rows) {
            assert_eq!(row[0], expected.id);
            assert_eq!(row[1], expected.name);
            assert_eq!(row[2], face_id);
            assert_eq!(row[4], hash);
        }
    }
    for expected in NORMALS {
        let rows = fingerprint_rows(expected.id);
        assert_eq!(rows.len(), 1, "{}: one fingerprint row", expected.id);
        let row = &rows[0];
        assert_eq!(row[0], expected.id);
        assert_eq!(row[1], expected.name);
        assert_eq!(row[2], expected.face_id);
        assert_eq!(row[3], expected.name);
        assert_eq!(row[4], expected.fingerprint);
    }
}

fn assert_single_target_group(
    targeting: Option<&tricerules_cards::primitives::TargetingDef>,
    min: u32,
    max: u32,
    effect_indices: &[u32],
) {
    let targeting = targeting.expect("targeting definition");
    assert_eq!(targeting.groups.len(), 1);
    let group = &targeting.groups[0];
    assert_eq!((group.min, group.max), (min, max));
    assert_eq!(group.effect_indices, effect_indices);
}

fn assert_artifact_affinity(f: &CardFace) {
    let [modifier] = f.cost_modifiers.as_slice() else {
        panic!("expected one cost modifier");
    };
    let SpellCostModifier::BattlefieldCountGenericReduction {
        amount_per_match,
        filter,
        aggregate,
    } = modifier
    else {
        panic!("expected affinity BattlefieldCountGenericReduction");
    };
    assert_eq!(*amount_per_match, 1);
    assert_eq!(*aggregate, CohortAggregate::Count);
    assert_eq!(filter.controllers, RelativePlayerSet::Controller);
    assert!(!filter.exclude_source);
    assert!(filter.any_of.is_none());
    assert_eq!(filter.matching.kind, TargetKind::AnyPermanent);
    assert_eq!(
        filter.matching.permanent_types,
        vec![PermanentTypeFilter::Artifact]
    );
}

#[test]
fn q196_adventure_shapes() {
    let hippogriff = face("blessed_hippogriff_tyrs_blessing", 0);
    assert_eq!(hippogriff.keywords, [Keyword::Flying]);
    assert!(hippogriff.static_abilities.is_empty());
    let [trigger] = hippogriff.triggered_abilities.as_slice() else {
        panic!("Blessed Hippogriff: one attack trigger");
    };
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        trigger.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false
        }
    ));
    let [SpellEffectKind::GrantKeywords { subject, keywords }] = trigger.effect.as_slice() else {
        panic!("Blessed Hippogriff: flying grant");
    };
    assert_eq!(keywords, &[Keyword::Flying]);
    let EffectSubject::Chosen(filter) = subject else {
        panic!("Blessed Hippogriff: chosen target");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(
        filter.combat_role,
        Some(tricerules_cards::primitives::CombatRole::Attacking)
    );
    assert_eq!(filter.excluded_keywords, [Keyword::Flying]);
    assert_eq!(filter.controller, TargetController::Any);
    assert_eq!(filter.owner, TargetOwner::Any);
    assert_single_target_group(trigger.targeting.as_ref(), 1, 1, &[0]);

    let tyrs = face("blessed_hippogriff_tyrs_blessing", 1);
    let [SpellEffectKind::GrantKeywords { subject, keywords }] = tyrs.spell_effect.as_slice()
    else {
        panic!("Tyr's Blessing: indestructible grant");
    };
    assert_eq!(keywords, &[Keyword::Indestructible]);
    let EffectSubject::Chosen(filter) = subject else {
        panic!("Tyr's Blessing: chosen target");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_single_target_group(tyrs.targeting.as_ref(), 1, 1, &[0]);

    let blue = face("young_blue_dragon_sand_augury", 0);
    assert_eq!(blue.keywords, [Keyword::Flying]);
    assert!(blue.triggered_abilities.is_empty());
    assert!(blue.activated_abilities.is_empty());
    assert!(blue.static_abilities.is_empty());
    assert!(blue.spell_effect.is_empty() && blue.targeting.is_none());
    let sand = face("young_blue_dragon_sand_augury", 1);
    assert!(sand.spell_effect.is_empty());
    assert!(sand.targeting.is_none());
    let program = sand
        .spell_program
        .as_ref()
        .expect("Sand Augury: ordered program");
    let [scry, draw] = program.body.steps.as_slice() else {
        panic!("Sand Augury: Scry then Draw");
    };
    assert!(matches!(
        &scry.kind,
        InstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::Scry { count: Amount::Fixed(1) })
    ));
    assert!(matches!(
        &draw.kind,
        InstructionKind::Perform(effect)
            if matches!(
                effect.as_ref(),
                SpellEffectKind::Draw {
                    who: PlayerRecipient::Controller,
                    count: Amount::Fixed(1),
                }
            )
    ));

    let red = face("young_red_dragon_bathe_in_gold", 0);
    assert_eq!(red.keywords, [Keyword::Flying]);
    let [static_ability] = red.static_abilities.as_slice() else {
        panic!("Young Red Dragon: cant_block static");
    };
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        &static_ability.definition,
        StaticAbilityDef::SelfCombatRestriction { restriction, condition }
            if restriction.cant_block
                && !restriction.cant_attack
                && !restriction.cant_be_blocked
                && restriction.cant_be_blocked_by.is_empty()
                && restriction.cant_block_creatures_matching.is_empty()
                && restriction.minimum_blockers.is_none()
                && restriction.maximum_blockers.is_none()
                && condition.is_none()
    ));
    let bathe = face("young_red_dragon_bathe_in_gold", 1);
    assert!(bathe.spell_program.is_none());
    assert!(!bathe.spell_effect.is_empty());
    assert!(matches!(
        bathe.spell_effect.as_slice(),
        [SpellEffectKind::CreateTokens {
            token,
            count: Amount::Fixed(1),
            who: PlayerRecipient::Controller,
            tapped: false,
            sacrifice_timing: None, power_toughness: None }] if token == "treasure"
    ));
}

#[test]
fn q196_shrink_pump_shapes() {
    let embrace = face("flowstone_embrace", 0);
    let [SpellEffectKind::AuraAttach { target }] = embrace.spell_effect.as_slice() else {
        panic!("Flowstone Embrace: AuraAttach");
    };
    assert_eq!(target.kind, TargetKind::Creature);
    assert_eq!(target.controller, TargetController::Any);
    assert_eq!(target.owner, TargetOwner::Any);
    assert!(embrace.static_abilities.is_empty() && embrace.triggered_abilities.is_empty());
    let [ability] = embrace.activated_abilities.as_slice() else {
        panic!("Flowstone Embrace: one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs, [AbilityCost::Tap]);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: -2,
            scale: None,
            subject: EffectSubject::AttachedObject,
        }]
    ));
    assert!(ability.targeting.is_none() && ability.program.is_none());

    let hellion = face("flowstone_hellion", 0);
    assert_eq!(hellion.keywords, [Keyword::Haste]);
    let [ability] = hellion.activated_abilities.as_slice() else {
        panic!("Flowstone Hellion: one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{0}"))]);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: -1,
            scale: None,
            subject: EffectSubject::Source,
        }]
    ));
    assert!(ability.targeting.is_none() && ability.program.is_none());

    let oracle = face("storm_gods_oracle", 0);
    assert!(oracle.keywords.is_empty());
    let [ability] = oracle.activated_abilities.as_slice() else {
        panic!("Storm God's Oracle: one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{1}"))]);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: -1,
            scale: None,
            subject: EffectSubject::Source,
        }]
    ));
    assert!(ability.targeting.is_none() && ability.program.is_none());
    let [trigger] = oracle.triggered_abilities.as_slice() else {
        panic!("Storm God's Oracle: one dies trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfDies);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let [SpellEffectKind::DamageTarget { amount, target }] = trigger.effect.as_slice() else {
        panic!("Storm God's Oracle: dies damage");
    };
    assert_eq!(*amount, Amount::Fixed(3));
    assert_eq!(target.kind, TargetKind::AnyTarget);
    assert_single_target_group(trigger.targeting.as_ref(), 1, 1, &[0]);
}

fn assert_condition_is_creature_subtype(condition: &GameCondition, subtype: &str) {
    assert_eq!(
        condition,
        &GameCondition::Quantity {
            count: CountExpression::BattlefieldCreatures {
                filter: BattlefieldCreatureCountFilter {
                    controllers: RelativePlayerSet::Controller,
                    exclude_source: false,
                    matching: Box::new(ObjectFilter {
                        kind: TargetKind::Creature,
                        required_subtypes: vec![subtype.into()],
                        ..ObjectFilter::default()
                    }),
                }
            },
            min: Some(1),
            max: None,
        }
    );
}

#[test]
fn q196_cost_reduction_shapes() {
    let lightning = face("wizards_lightning", 0);
    let [modifier] = lightning.cost_modifiers.as_slice() else {
        panic!("Wizard's Lightning: one reduction");
    };
    let SpellCostModifier::ConditionalGenericReduction { amount, condition } = modifier else {
        panic!("Wizard's Lightning: conditional reduction");
    };
    assert_eq!(*amount, 2);
    assert_condition_is_creature_subtype(condition, "Wizard");
    assert!(matches!(
        lightning.spell_effect.as_slice(),
        [SpellEffectKind::DamageTarget { amount: Amount::Fixed(3), target }]
            if target.kind == TargetKind::AnyTarget
    ));
    assert_single_target_group(lightning.targeting.as_ref(), 1, 1, &[0]);

    let hunger = face("venoms_hunger", 0);
    let [modifier] = hunger.cost_modifiers.as_slice() else {
        panic!("Venom's Hunger: one reduction");
    };
    let SpellCostModifier::ConditionalGenericReduction { amount, condition } = modifier else {
        panic!("Venom's Hunger: conditional reduction");
    };
    assert_eq!(*amount, 2);
    assert_condition_is_creature_subtype(condition, "Villain");
    let [destroy, gain] = hunger.spell_effect.as_slice() else {
        panic!("Venom's Hunger: destroy then gain life");
    };
    assert!(matches!(
        destroy,
        SpellEffectKind::Destroy { subject: EffectSubject::Chosen(filter) }
            if filter.kind == TargetKind::Creature
    ));
    assert_eq!(
        gain,
        &SpellEffectKind::GainLife {
            amount: Amount::Fixed(2),
            who: PlayerRecipient::Controller,
        }
    );
    assert_single_target_group(hunger.targeting.as_ref(), 1, 1, &[0]);

    let demise = face("revoke_demise", 0);
    let [modifier] = demise.cost_modifiers.as_slice() else {
        panic!("Revoke Demise: one reduction");
    };
    let SpellCostModifier::TargetMatchGenericReduction { amount, filter } = modifier else {
        panic!("Revoke Demise: target-match reduction");
    };
    assert_eq!(*amount, 2);
    assert_eq!(
        filter,
        &TargetMatchFilter::Graveyard(GraveyardFilter {
            owner: GraveyardOwner::Controller,
            card: Some(ZoneCardFilter {
                card_type: Some(CardTypeFilter::Creature),
                max_mana_value: Some(3),
                ..ZoneCardFilter::default()
            }),
            ..GraveyardFilter::default()
        })
    );
    let [move_card, gain] = demise.spell_effect.as_slice() else {
        panic!("Revoke Demise: reanimate then gain life");
    };
    assert_eq!(
        move_card,
        &SpellEffectKind::MoveGraveyardCards {
            filter: GraveyardFilter {
                owner: GraveyardOwner::Controller,
                card: Some(ZoneCardFilter {
                    card_type: Some(CardTypeFilter::Creature),
                    ..ZoneCardFilter::default()
                }),
                ..GraveyardFilter::default()
            },
            destination: GraveyardDestination::Battlefield { tapped: false },
            linked_exile_id: None,
            entry_modifiers: Vec::new(),
        }
    );
    assert_eq!(
        gain,
        &SpellEffectKind::GainLife {
            amount: Amount::Fixed(2),
            who: PlayerRecipient::Controller,
        }
    );
    assert_single_target_group(demise.targeting.as_ref(), 1, 1, &[0]);

    let serpent = face("gearseeker_serpent", 0);
    assert_artifact_affinity(serpent);
    assert!(serpent.keywords.is_empty());
    let [ability] = serpent.activated_abilities.as_slice() else {
        panic!("Gearseeker Serpent: one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{5}{U}"))]);
    assert_eq!(
        ability.effect.as_slice(),
        [SpellEffectKind::ApplyCombatRestriction {
            scope: CombatRestrictionScope::Source,
            restriction: CombatRestriction {
                cant_be_blocked: true,
                ..CombatRestriction::default()
            },
        }]
    );
    assert!(ability.targeting.is_none() && ability.program.is_none());

    let strider = face("slag_strider", 0);
    assert_artifact_affinity(strider);
    assert!(strider.keywords.is_empty());
    let [ability] = strider.activated_abilities.as_slice() else {
        panic!("Slag Strider: one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs.len(), 2);
    assert_eq!(ability.costs[0], AbilityCost::Mana(cost("{1}")));
    let AbilityCost::SacrificePermanent { filter, count } = &ability.costs[1] else {
        panic!("Slag Strider: sacrifice an artifact");
    };
    assert_eq!(*count, 1);
    assert_eq!(filter.kind, TargetKind::AnyPermanent);
    assert_eq!(filter.controller, TargetController::You);
    assert_eq!(filter.permanent_types, [PermanentTypeFilter::Artifact]);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::DamageTarget { amount: Amount::Fixed(1), target }]
            if target.kind == TargetKind::AnyTarget
    ));
    assert_single_target_group(ability.targeting.as_ref(), 1, 1, &[0]);
}
