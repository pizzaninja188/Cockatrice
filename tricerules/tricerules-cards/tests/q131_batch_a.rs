#![allow(unused_imports)]
//! Registry conformance for the queue-v131 three-family batch:
//!
//! * `q131-01-draw-triggers`: Elemental Bond, Thunderous Snapper, Enchantress's Presence,
//!   Satyr Enchanter, Sturmgeist;
//! * `q131-02-dies-triggers`: Falkenrath Noble, Auspicious Ancestor, Star Pupil,
//!   Simulacrum Shaper, Tibalt's Rager;
//! * `q131-03-attack-triggers`: Lothlórien Lookout, Sigiled Skink, Phase Dolphin.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CardTypeFilter, CastTriggerPlayer, Color, ConditionPlayerSet, CounterKind,
    CounterSnapshotSource, EffectSubject, Keyword, PermanentTypeFilter, PowerComparison,
    RelativePlayerSet, SpellEffectKind, TargetController, TargetKind, TriggerCondition,
};
use tricerules_cards::{
    registry, CardDefinition, CardFace, CharacteristicDefiningAbility, Layout, ManaCost,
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
        id: "elemental_bond",
        name: "Elemental Bond",
        cost: "{2}{G}",
        mana_value: 3,
        types: &["Enchantment"],
        power: None,
        toughness: None,
        fingerprint: "809b53539009fdb4bc1886e21b9fdd52ff818599cde10501dcff50efcddfe6be",
    },
    Identity {
        id: "thunderous_snapper",
        name: "Thunderous Snapper",
        cost: "{G/U}{G/U}{G/U}{G/U}",
        mana_value: 4,
        types: &["Creature", "Turtle", "Hydra"],
        power: Some(4),
        toughness: Some(4),
        fingerprint: "9e19e222e99e124d21bf4fd92556087a1c2e005f14bb95479da14240c44483da",
    },
    Identity {
        id: "enchantresss_presence",
        name: "Enchantress's Presence",
        cost: "{2}{G}",
        mana_value: 3,
        types: &["Enchantment"],
        power: None,
        toughness: None,
        fingerprint: "17165e63134c2cb43e842be3e9941bc455c5baaaf067a912632e9dadd3c62b49",
    },
    Identity {
        id: "satyr_enchanter",
        name: "Satyr Enchanter",
        cost: "{1}{G}{W}",
        mana_value: 3,
        types: &["Creature", "Satyr", "Druid"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "17165e63134c2cb43e842be3e9941bc455c5baaaf067a912632e9dadd3c62b49",
    },
    Identity {
        id: "sturmgeist",
        name: "Sturmgeist",
        cost: "{3}{U}{U}",
        mana_value: 5,
        types: &["Creature", "Spirit"],
        power: None,
        toughness: None,
        fingerprint: "0358970a491b4761f0d35d462351dba035c5c95c79746cfad2d4c8e1dafa4f50",
    },
    Identity {
        id: "falkenrath_noble",
        name: "Falkenrath Noble",
        cost: "{3}{B}",
        mana_value: 4,
        types: &["Creature", "Vampire", "Noble"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "e0dfec22b74c9051305a4d676b2729b8181a605bf0a61a40ea1e405d7afe8f12",
    },
    Identity {
        id: "auspicious_ancestor",
        name: "Auspicious Ancestor",
        cost: "{3}{W}",
        mana_value: 4,
        types: &["Creature", "Human", "Cleric"],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "a9834d715d7c9ab9793a33ceda160fe5e26a2619b4bce545bac891e33c22a512",
    },
    Identity {
        id: "star_pupil",
        name: "Star Pupil",
        cost: "{W}",
        mana_value: 1,
        types: &["Creature", "Human", "Wizard"],
        power: Some(0),
        toughness: Some(0),
        fingerprint: "13bf6a1be13f26219ad4497bc6b7e9f3bd450da14aa306dc4e86c0524db7d232",
    },
    Identity {
        id: "simulacrum_shaper",
        name: "Simulacrum Shaper",
        cost: "{1}{G}{G}",
        mana_value: 3,
        types: &["Creature", "Elf", "Druid"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "5d020fa485808cff88e6492b8872a7a9990bc69852478f2d5dedd43be13d15c9",
    },
    Identity {
        id: "tibalts_rager",
        name: "Tibalt's Rager",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Creature", "Devil"],
        power: Some(1),
        toughness: Some(2),
        fingerprint: "31fe117d87b68b785506d5abdbc88c88c53d24ad811ac259e5b708c6c29d8d29",
    },
    Identity {
        id: "lothlorien_lookout",
        name: "Lothlórien Lookout",
        cost: "{1}{G}",
        mana_value: 2,
        types: &["Creature", "Elf", "Scout"],
        power: Some(1),
        toughness: Some(3),
        fingerprint: "e31cf08db845aaf16c9e43ca810ac2e248306c335e3822ce206169dc7ffd941b",
    },
    Identity {
        id: "sigiled_skink",
        name: "Sigiled Skink",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Creature", "Lizard"],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "366e893716fbaa87563d3b2eb6a163cbaeac8fb6bdd9c1ececa7df59d90f48dc",
    },
    Identity {
        id: "phase_dolphin",
        name: "Phase Dolphin",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Creature", "Elemental", "Whale"],
        power: Some(1),
        toughness: Some(4),
        fingerprint: "1e5e9e68394e52ff92ff4a0e2c5d165c908aa01a0968a9833cbee9b53708aa96",
    },
];

#[test]
fn q131_batch_identity_matches_the_pinned_bulk() {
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
fn q131_batch_fingerprints_match_the_pinned_oracle_text() {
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
fn q131_draw_triggers_match_the_printed_events_and_effect() {
    let bond = face("elemental_bond");
    let [bond_trigger] = bond.triggered_abilities.as_slice() else {
        panic!("Elemental Bond: one printed triggered ability");
    };
    match &bond_trigger.trigger {
        TriggerCondition::WheneverPermanentEntersBattlefield {
            controller,
            filter,
            creature_filter,
        } => {
            assert_eq!(*controller, CastTriggerPlayer::Controller);
            assert_eq!(filter.permanent_type, Some(PermanentTypeFilter::Creature));
            assert!(!filter.exclude_source, "Oracle says a creature you control");
            assert_eq!(
                creature_filter.as_ref().and_then(|filter| filter.power),
                Some(PowerComparison::AtLeast(3)),
                "CR 603.4: power 3 or greater as it enters"
            );
        }
        other => panic!("unexpected Elemental Bond trigger: {other:?}"),
    }
    assert!(matches!(
        bond_trigger.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    ));

    let snapper = face("thunderous_snapper");
    let [snapper_trigger] = snapper.triggered_abilities.as_slice() else {
        panic!("Thunderous Snapper: one printed triggered ability");
    };
    match &snapper_trigger.trigger {
        TriggerCondition::WheneverPlayerCastsSpell {
            caster,
            filter,
            ordinal,
            ..
        } => {
            assert_eq!(*caster, CastTriggerPlayer::Controller);
            assert_eq!(filter.min_mana_value, Some(5));
            assert_eq!(filter.max_mana_value, None);
            assert_eq!(*ordinal, None);
        }
        other => panic!("unexpected Thunderous Snapper trigger: {other:?}"),
    }
    assert!(matches!(
        snapper_trigger.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    ));

    for id in ["enchantresss_presence", "satyr_enchanter"] {
        let card = face(id);
        let [trigger] = card.triggered_abilities.as_slice() else {
            panic!("{id}: one printed triggered ability");
        };
        match &trigger.trigger {
            TriggerCondition::WheneverPlayerCastsSpell { caster, filter, .. } => {
                assert_eq!(*caster, CastTriggerPlayer::Controller, "{id}");
                assert_eq!(
                    filter.card_type,
                    Some(CardTypeFilter::Enchantment),
                    "{id}: an enchantment spell"
                );
                assert_eq!(filter.min_mana_value, None, "{id}");
            }
            other => panic!("{id}: unexpected trigger {other:?}"),
        }
        assert!(matches!(
            trigger.effect.as_slice(),
            [SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            }]
        ));
    }

    let sturmgeist = face("sturmgeist");
    assert_eq!(sturmgeist.keywords, [Keyword::Flying]);
    let [cda] = sturmgeist.characteristic_defining_abilities.as_slice() else {
        panic!("Sturmgeist: one printed characteristic-defining ability");
    };
    assert_eq!(
        cda.definition,
        CharacteristicDefiningAbility::CountScaledPowerToughness {
            count: tricerules_cards::primitives::CountExpression::CardsInHand {
                players: ConditionPlayerSet::Relative(RelativePlayerSet::Controller),
            },
            power_per_match: 1,
            toughness_per_match: 1,
        },
        "CR 604.3/613.4a: P/T equal to the controller's hand size in every zone"
    );
    let [attack_draw] = sturmgeist.triggered_abilities.as_slice() else {
        panic!("Sturmgeist: one printed triggered ability");
    };
    assert_eq!(
        attack_draw.trigger,
        TriggerCondition::WheneverSelfDealsCombatDamageToPlayer
    );
    assert!(matches!(
        attack_draw.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    ));
}

#[test]
fn q131_dies_triggers_match_the_printed_events_and_effects() {
    let noble = face("falkenrath_noble");
    assert_eq!(noble.keywords, [Keyword::Flying]);
    let [noble_trigger] = noble.triggered_abilities.as_slice() else {
        panic!("Falkenrath Noble: one printed triggered ability");
    };
    match &noble_trigger.trigger {
        TriggerCondition::WheneverCreatureDies { controller, filter } => {
            assert_eq!(*controller, CastTriggerPlayer::AnyPlayer);
            assert!(filter.permanent_type.is_none());
            assert!(!filter.exclude_source);
        }
        other => panic!("unexpected Falkenrath Noble trigger: {other:?}"),
    }
    assert!(matches!(
        noble_trigger.effect.as_slice(),
        [SpellEffectKind::DrainTarget {
            amount: 1,
            target,
        }] if target.kind == TargetKind::AnyPlayer
    ));

    let ancestor = face("auspicious_ancestor");
    assert_eq!(ancestor.triggered_abilities.len(), 2);
    assert_eq!(
        ancestor.triggered_abilities[0].trigger,
        TriggerCondition::WhenSelfDies
    );
    assert!(matches!(
        ancestor.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Fixed(3),
            ..
        }]
    ));
    match &ancestor.triggered_abilities[1].trigger {
        TriggerCondition::WheneverPlayerCastsSpell { caster, filter, .. } => {
            assert_eq!(*caster, CastTriggerPlayer::AnyPlayer);
            assert_eq!(filter.is_color, Some(Color::White));
        }
        other => panic!("unexpected Auspicious Ancestor trigger: {other:?}"),
    }
    assert!(
        ancestor.triggered_abilities[1].program.is_some(),
        "the optional {{1}} payment is a typed Choose program"
    );

    let pupil = face("star_pupil");
    let [enters] = pupil.static_abilities.as_slice() else {
        panic!("Star Pupil: one printed static ability");
    };
    assert!(matches!(
        enters.definition,
        tricerules_cards::primitives::StaticAbilityDef::EntersWithCounters {
            counter: CounterKind::PlusOnePlusOne,
            amount: Amount::Fixed(1),
            ..
        }
    ));
    let [dies] = pupil.triggered_abilities.as_slice() else {
        panic!("Star Pupil: one printed triggered ability");
    };
    assert_eq!(dies.trigger, TriggerCondition::WhenSelfDies);
    assert!(matches!(
        dies.effect.as_slice(),
        [SpellEffectKind::PutCounterSnapshot {
            from: CounterSnapshotSource::Source,
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature
            && filter.controller == TargetController::You
    ));

    let shaper = face("simulacrum_shaper");
    assert_eq!(shaper.triggered_abilities.len(), 2);
    assert_eq!(
        shaper.triggered_abilities[0].trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(
        shaper.triggered_abilities[0].program.is_some(),
        "the optional basic-land search is a typed Choose program"
    );
    assert_eq!(
        shaper.triggered_abilities[1].trigger,
        TriggerCondition::WhenSelfDies
    );
    assert!(matches!(
        shaper.triggered_abilities[1].effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    ));

    let rager = face("tibalts_rager");
    let [dies] = rager.triggered_abilities.as_slice() else {
        panic!("Tibalt's Rager: one printed triggered ability");
    };
    assert_eq!(dies.trigger, TriggerCondition::WhenSelfDies);
    assert!(matches!(
        dies.effect.as_slice(),
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(1),
            target,
        }] if target.kind == TargetKind::AnyTarget
    ));
    let [pump] = rager.activated_abilities.as_slice() else {
        panic!("Tibalt's Rager: one printed activated ability");
    };
    assert_eq!(pump.costs, [AbilityCost::Mana(cost("{1}{R}"))]);
    assert!(matches!(
        pump.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 0,
            subject: EffectSubject::Source,
            ..
        }]
    ));
}

#[test]
fn q131_attack_triggers_match_the_printed_events_and_effects() {
    for id in ["lothlorien_lookout", "sigiled_skink"] {
        let card = face(id);
        let [trigger] = card.triggered_abilities.as_slice() else {
            panic!("{id}: one printed triggered ability");
        };
        assert_eq!(
            trigger.trigger,
            TriggerCondition::WheneverSelfAttacks {
                minimum_other_attackers: 0,
                first_time_each_turn: false
            },
            "{id}: the source itself may attack alone"
        );
        assert!(matches!(
            trigger.effect.as_slice(),
            [SpellEffectKind::Scry {
                count: Amount::Fixed(1)
            }]
        ));
        assert!(trigger.targeting.is_none(), "{id}: scry does not target");
    }

    let dolphin = face("phase_dolphin");
    let [trigger] = dolphin.triggered_abilities.as_slice() else {
        panic!("Phase Dolphin: one printed triggered ability");
    };
    assert_eq!(
        trigger.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false
        }
    );
    match trigger.effect.as_slice() {
        [SpellEffectKind::ApplyCombatRestriction { scope, restriction }] => {
            assert!(restriction.cant_be_blocked);
            let tricerules_cards::primitives::CombatRestrictionScope::Chosen(filter) = scope else {
                panic!("Phase Dolphin: the restriction targets a chosen creature");
            };
            assert_eq!(filter.kind, TargetKind::Creature);
            assert_eq!(
                filter.combat_role,
                Some(tricerules_cards::primitives::CombatRole::Attacking)
            );
            assert_eq!(filter.excluded_objects.len(), 1, "another target creature");
        }
        other => panic!("unexpected Phase Dolphin effect: {other:?}"),
    }
    let targeting = trigger.targeting.as_ref().expect("printed target group");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!(targeting.groups[0].min, 1);
    assert_eq!(targeting.groups[0].max, 1);
}
