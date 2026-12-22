#![allow(unused_imports)]
//! Registry conformance for the queue-v115 three-family batch:
//!
//! * `q115-01-attack-trigger-riders`: Aerial Guide, Niblis of the Urn, Nightveil Sprite,
//!   Vicious Conquistador;
//! * `q115-02-landfall-riders`: Brushfire Elemental, Geyserfield Stalker, Jaddi Offshoot;
//! * `q115-03-keyword-only-remnant`: Macetail Hystrodon, Winged Shepherd, Vestige of Emrakul,
//!   Wind Spirit, Waterfall Aerialist.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. Expectations never derive from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, Amount, CastTriggerPlayer, CombatRole, EffectSubject,
    InstructionKind, LibraryPartitionKind, LifeAmount, PermanentTypeFilter, PlayerRecipient,
    PowerComparison, ResolutionCost, SpellEffectKind, StaticAbilityDef, TargetController,
    TargetKind, TargetObjectExclusion, TargetingSourceFilter, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardFace, CharacteristicDefiningAbility, Keyword, Layout,
    ManaCost,
};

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

fn definition(id: &str) -> &'static tricerules_cards::CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

struct Identity {
    id: &'static str,
    face_id: &'static str,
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
        id: "aerial_guide",
        face_id: "aerial_guide",
        name: "Aerial Guide",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Creature", "Drake"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "b542f26161e05bbea7c426e0c9d9d9e4e88be63c5977190da73a5197e56982f0",
    },
    Identity {
        id: "niblis_of_the_urn",
        face_id: "niblis_of_the_urn",
        name: "Niblis of the Urn",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Creature", "Spirit"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "780aa252fcb7f0ab7646cdd90b938bd09c9f025033084c54f99f9f96937831a2",
    },
    Identity {
        id: "nightveil_sprite",
        face_id: "nightveil_sprite",
        name: "Nightveil Sprite",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Creature", "Faerie", "Rogue"],
        power: Some(1),
        toughness: Some(2),
        fingerprint: "754221ef62ee7283eed2b5a7e1df2f3dd69917ea59106afab2d232b0c22e8fb6",
    },
    Identity {
        id: "vicious_conquistador",
        face_id: "vicious_conquistador",
        name: "Vicious Conquistador",
        cost: "{B}",
        mana_value: 1,
        types: &["Creature", "Vampire", "Soldier"],
        power: Some(1),
        toughness: Some(2),
        fingerprint: "66324b98ab4e297cbad623b653fd4e91cd3417ac24b2e5efd97522cfa234fe7b",
    },
    Identity {
        id: "brushfire_elemental",
        face_id: "brushfire_elemental",
        name: "Brushfire Elemental",
        cost: "{R}{G}",
        mana_value: 2,
        types: &["Creature", "Elemental"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "177c3c180c703de8923d74f05e0dc6c67f66d3fbd43bebf36d316e7465e322b9",
    },
    Identity {
        id: "geyserfield_stalker",
        face_id: "geyserfield_stalker",
        name: "Geyserfield Stalker",
        cost: "{4}{B}",
        mana_value: 5,
        types: &["Creature", "Elemental"],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "d2311beaeafd87635b6eedb085de895be283c904305c210ad582d2e40655516f",
    },
    Identity {
        id: "jaddi_offshoot",
        face_id: "jaddi_offshoot",
        name: "Jaddi Offshoot",
        cost: "{G}",
        mana_value: 1,
        types: &["Creature", "Plant"],
        power: Some(0),
        toughness: Some(3),
        fingerprint: "a974d932d3b6d67b9d46dbdca03f1cbc0f00a766894cbf4fb70adfa72e5cf10f",
    },
    Identity {
        id: "macetail_hystrodon",
        face_id: "macetail_hystrodon",
        name: "Macetail Hystrodon",
        cost: "{6}{R}",
        mana_value: 7,
        types: &["Creature", "Beast"],
        power: Some(4),
        toughness: Some(4),
        fingerprint: "4cda430fe95d3c01cbb6ba172cf9fbeeee495de494864dec0ff301e436764b87",
    },
    Identity {
        id: "winged_shepherd",
        face_id: "winged_shepherd",
        name: "Winged Shepherd",
        cost: "{5}{W}",
        mana_value: 6,
        types: &["Creature", "Angel"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "534454c922dc8e505fc14f0e6776bbd6bb56038b7745c6d1ce0944464b4a6978",
    },
    Identity {
        id: "vestige_of_emrakul",
        face_id: "vestige_of_emrakul",
        name: "Vestige of Emrakul",
        cost: "{3}{R}",
        mana_value: 4,
        types: &["Creature", "Eldrazi", "Drone"],
        power: Some(3),
        toughness: Some(4),
        fingerprint: "b44e9a4339a0cc6d31b707c797e26567550aaec53e67892ce0952cd26d17ef49",
    },
    Identity {
        id: "wind_spirit",
        face_id: "wind_spirit",
        name: "Wind Spirit",
        cost: "{4}{U}",
        mana_value: 5,
        types: &["Creature", "Elemental", "Spirit"],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "ca637d31a9971a04ea0d23eaacc60cdaa6ad6eb976d441632e638cb40930af35",
    },
    Identity {
        id: "waterfall_aerialist",
        face_id: "waterfall_aerialist",
        name: "Waterfall Aerialist",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Creature", "Djinn", "Wizard"],
        power: Some(3),
        toughness: Some(1),
        fingerprint: "041f36e3845e8d168805fb4318d7776e8b7111f8e1bad81cfa9170641befb100",
    },
];

#[test]
fn q115_batch_identities_and_mana_values_match_the_pinned_bulk() {
    for expected in CARDS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}: name", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: registry id equals slugify(name)",
            expected.id
        );
        let f = face(expected.id);
        assert_eq!(
            f.face_id.as_str(),
            expected.face_id,
            "{}: face",
            expected.id
        );
        assert_eq!(f.name, expected.name, "{}: face name", expected.id);
        assert_eq!(
            f.mana_cost.to_string(),
            expected.cost,
            "{}: printed cost",
            expected.id
        );
        assert_eq!(
            f.mana_cost.mana_value(),
            expected.mana_value,
            "{}: mana value",
            expected.id
        );
        assert_eq!(f.types, expected.types, "{}: types", expected.id);
        assert_eq!(f.power, expected.power, "{}: power", expected.id);
        assert_eq!(
            f.toughness, expected.toughness,
            "{}: toughness",
            expected.id
        );
        assert!(
            f.spell_effect.is_empty(),
            "{}: no spell effect",
            expected.id
        );
        assert!(
            f.characteristic_defining_abilities.is_empty() || expected.id == "vestige_of_emrakul",
            "{}: only printed Devoid CDA",
            expected.id
        );
    }
}

fn attack_trigger(f: &CardFace) -> &tricerules_cards::TriggeredAbilityDef {
    let [ability] = f.triggered_abilities.as_slice() else {
        panic!("{}: exactly one triggered ability", f.face_id);
    };
    assert_eq!(
        ability.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false
        },
        "{}: printed attack trigger",
        f.face_id
    );
    ability
}

#[test]
fn q115_attack_maps_the_shared_trigger_and_each_printed_rider() {
    // Aerial Guide: another attacking creature, never the source, gains flying.
    let aerial = face("aerial_guide");
    assert_eq!(aerial.keywords, [Keyword::Flying]);
    let trigger = attack_trigger(aerial);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let [SpellEffectKind::GrantKeywords {
        subject: EffectSubject::Chosen(filter),
        keywords,
    }] = trigger.effect.as_slice()
    else {
        panic!("aerial_guide: one keyword grant");
    };
    assert_eq!(keywords, &[Keyword::Flying]);
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(filter.combat_role, Some(CombatRole::Attacking));
    assert!(filter
        .excluded_objects
        .contains(&TargetObjectExclusion::Source));
    let targeting = trigger.targeting.as_ref().expect("aerial_guide: target");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!(targeting.groups[0].min, 1);
    assert_eq!(targeting.groups[0].max, 1);
    assert_eq!(targeting.groups[0].effect_indices, [0]);

    // Niblis of the Urn: optional tap of any one creature.
    let niblis = face("niblis_of_the_urn");
    assert_eq!(niblis.keywords, [Keyword::Flying]);
    let trigger = attack_trigger(niblis);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(trigger.may, "niblis_of_the_urn: optional trigger");
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::Tap {
            subject: EffectSubject::Chosen(filter)
        }] if filter.kind == TargetKind::Creature
    ));
    assert_eq!(
        trigger.targeting.as_ref().expect("niblis: target").groups[0].effect_indices,
        [0]
    );

    // Nightveil Sprite: one private surveil, no other face keyword.
    let sprite = face("nightveil_sprite");
    assert_eq!(sprite.keywords, [Keyword::Flying]);
    let trigger = attack_trigger(sprite);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::LibraryPartition {
            count: 1,
            top_min: 0,
            top_max: None,
            kind: LibraryPartitionKind::Surveil,
        }]
    ));
    assert!(
        trigger.targeting.is_none(),
        "nightveil_sprite: surveil is untargeted"
    );

    // Vicious Conquistador: exactly one life from each opponent, never its controller.
    let conquistador = face("vicious_conquistador");
    assert!(conquistador.keywords.is_empty());
    let trigger = attack_trigger(conquistador);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::LoseLife {
            amount: LifeAmount::Fixed(1),
            who: PlayerRecipient::EachOpponent,
        }]
    ));
    assert!(trigger.targeting.is_none());
}

fn landfall_trigger(f: &CardFace) -> &tricerules_cards::TriggeredAbilityDef {
    let [ability] = f.triggered_abilities.as_slice() else {
        panic!("{}: exactly one triggered ability", f.face_id);
    };
    let TriggerCondition::WheneverPermanentEntersBattlefield {
        controller, filter, ..
    } = &ability.trigger
    else {
        panic!("{}: landfall trigger", f.face_id);
    };
    assert_eq!(
        *controller,
        CastTriggerPlayer::Controller,
        "{}: controller-scoped",
        f.face_id
    );
    assert_eq!(
        filter.permanent_type,
        Some(PermanentTypeFilter::Land),
        "{}: land entry",
        f.face_id
    );
    ability
}

#[test]
fn q115_landfall_maps_the_shared_trigger_and_each_printed_rider() {
    // Brushfire Elemental: self pump plus the separate power-limited block restriction.
    let brushfire = face("brushfire_elemental");
    assert_eq!(brushfire.keywords, [Keyword::Haste]);
    let trigger = landfall_trigger(brushfire);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 2,
            subject: EffectSubject::Source,
            ..
        }]
    ));
    let [static_ability] = brushfire.static_abilities.as_slice() else {
        panic!("brushfire: one static restriction");
    };
    let StaticAbilityDef::SelfCombatRestriction { restriction, .. } = &static_ability.definition
    else {
        panic!("brushfire: self combat restriction");
    };
    assert!(matches!(
        restriction.cant_be_blocked_by.as_slice(),
        [filter] if filter.power == Some(PowerComparison::AtMost(2))
    ));
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );

    // Geyserfield Stalker: the same self pump with printed menace.
    let stalker = face("geyserfield_stalker");
    assert_eq!(stalker.keywords, [Keyword::Menace]);
    let trigger = landfall_trigger(stalker);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 2,
            subject: EffectSubject::Source,
            ..
        }]
    ));

    // Jaddi Offshoot: controller-only life gain, not a pump.
    let jaddi = face("jaddi_offshoot");
    assert_eq!(jaddi.keywords, [Keyword::Defender]);
    let trigger = landfall_trigger(jaddi);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Fixed(1),
            who: PlayerRecipient::Controller,
        }]
    ));
    assert!(
        trigger.targeting.is_none(),
        "jaddi_offshoot: life gain is untargeted"
    );
}

fn cycling<'a>(f: &'a CardFace, cost: &str) -> &'a tricerules_cards::ActivatedAbilityDef {
    let [ability] = f.activated_abilities.as_slice() else {
        panic!("{}: exactly one cycling ability", f.face_id);
    };
    assert_eq!(
        ability.source_zone,
        AbilitySourceZone::Hand,
        "{}: cycling is a hand ability",
        f.face_id
    );
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        ability.costs.as_slice(),
        [AbilityCost::Mana(actual), AbilityCost::DiscardSelf]
            if actual.to_string() == cost
    ));
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    ));
    ability
}

#[test]
fn q115_keyword_maps_printed_static_keywords_cycling_devoid_and_ward() {
    let macetail = face("macetail_hystrodon");
    assert_eq!(macetail.keywords, [Keyword::FirstStrike, Keyword::Haste]);
    cycling(macetail, "{3}");

    let shepherd = face("winged_shepherd");
    assert_eq!(shepherd.keywords, [Keyword::Flying, Keyword::Vigilance]);
    cycling(shepherd, "{W}");

    let vestige = face("vestige_of_emrakul");
    assert_eq!(vestige.keywords, [Keyword::Trample]);
    let [devoid] = vestige.characteristic_defining_abilities.as_slice() else {
        panic!("vestige: one CDA");
    };
    assert_eq!(devoid.definition, CharacteristicDefiningAbility::Devoid);
    assert_eq!(
        devoid.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );

    let wind = face("wind_spirit");
    assert_eq!(wind.keywords, [Keyword::Flying, Keyword::Menace]);
    assert!(wind.triggered_abilities.is_empty());
    assert!(wind.activated_abilities.is_empty());
    assert!(wind.static_abilities.is_empty());

    let aerialist = face("waterfall_aerialist");
    assert_eq!(aerialist.keywords, [Keyword::Flying]);
    let [ward] = aerialist.triggered_abilities.as_slice() else {
        panic!("waterfall_aerialist: one ward trigger");
    };
    assert_eq!(ward.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(
        ward.trigger,
        TriggerCondition::WheneverSelfBecomesTarget {
            source: TargetingSourceFilter::SpellOrAbility,
            source_controller: CastTriggerPlayer::Opponent,
        }
    );
    let program = ward
        .program
        .as_ref()
        .expect("waterfall_aerialist: ward program");
    let [step] = program.body.steps.as_slice() else {
        panic!("waterfall_aerialist: one ward step");
    };
    let InstructionKind::Perform(effect) = &step.kind else {
        panic!("waterfall_aerialist: ward is a Perform leaf");
    };
    assert_eq!(
        **effect,
        SpellEffectKind::CounterTriggeringStackObjectUnlessPays {
            cost: ResolutionCost::Mana(ManaCost::parse("{2}").unwrap()),
        }
    );
    assert!(
        ward.targeting.is_none(),
        "waterfall_aerialist: ward does not itself target"
    );
}

#[test]
fn q115_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        // A fingerprint row alone is not registration: require the live registry so this guard
        // fails in the intended red state instead of passing on stale metadata.
        definition(expected.id);
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: name", expected.id);
        assert_eq!(row[2], expected.face_id, "{}: face id", expected.id);
        assert_eq!(row[3], expected.name, "{}: face name", expected.id);
        assert_eq!(
            row[4], expected.fingerprint,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
}
