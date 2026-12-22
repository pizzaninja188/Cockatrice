#![allow(unused_imports)]
//! Registry conformance for the queue-v129 three-family batch:
//!
//! * `q129-01-spell-cost-reduction`: Goblin Electromancer, Naiad of Hidden Coves, Storm Skreelix;
//! * `q129-02-anthem-scopes`: Azorius Skyguard, Elesh Norn, Grand Cenobite, Nobilis of War,
//!   Thunderclap Wyvern;
//! * `q129-03-haste-endstep`: Archwing Dragon, Spark Elemental, Viashino Sandsprinter.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CardTypeFilter, CastTriggerPlayer, CombatRole, CreatureScopeController,
    EffectSubject, GameCondition, Keyword, RelativePlayerSet, SpellEffectKind, StaticAbilityDef,
    TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, AbilitySourceZone, CardDefinition, CardFace, Layout, ManaCost};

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
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    supertypes: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "goblin_electromancer",
        face_id: "goblin_electromancer",
        name: "Goblin Electromancer",
        cost: "{U}{R}",
        mana_value: 2,
        types: &["Creature", "Goblin", "Wizard"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "1d7d8890ea83b04ba22cc5da8d6b264857495ff9df171f80c9ca9215568fa0bc",
    },
    Identity {
        id: "naiad_of_hidden_coves",
        face_id: "naiad_of_hidden_coves",
        name: "Naiad of Hidden Coves",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Enchantment", "Creature", "Nymph"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "c80535f06ff43183e0e8142769aef9ad7aa0e75361fb008d90377b1477c9f8d5",
    },
    Identity {
        id: "storm_skreelix",
        face_id: "storm_skreelix",
        name: "Storm Skreelix",
        cost: "{3}{U}{R}",
        mana_value: 5,
        types: &["Creature", "Drake", "Horror"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(4),
        fingerprint: "dad9423bf9053234134ede578a023f29b4c4ba1b8ece351d426576369e25dbae",
    },
    Identity {
        id: "azorius_skyguard",
        face_id: "azorius_skyguard",
        name: "Azorius Skyguard",
        cost: "{4}{W}{U}",
        mana_value: 6,
        types: &["Creature", "Human", "Knight"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "09056f00664e61270a70b7f1d83b4cc9d123a379ee747487f42d938b6dc0cac6",
    },
    Identity {
        id: "elesh_norn,_grand_cenobite",
        face_id: "elesh_norn_grand_cenobite",
        name: "Elesh Norn, Grand Cenobite",
        cost: "{5}{W}{W}",
        mana_value: 7,
        types: &["Creature", "Phyrexian", "Praetor"],
        supertypes: &["Legendary"],
        power: Some(4),
        toughness: Some(7),
        fingerprint: "c994b055b78b8d0ded31f2905e7c1586ae415ecf091e24e635de56728719820e",
    },
    Identity {
        id: "nobilis_of_war",
        face_id: "nobilis_of_war",
        name: "Nobilis of War",
        cost: "{R/W}{R/W}{R/W}{R/W}{R/W}",
        mana_value: 5,
        types: &["Creature", "Spirit", "Avatar"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(4),
        fingerprint: "f2719b8c55276187375ba7068a68935bea7fb0a31bc8ce10385a319292b90f8f",
    },
    Identity {
        id: "thunderclap_wyvern",
        face_id: "thunderclap_wyvern",
        name: "Thunderclap Wyvern",
        cost: "{2}{W}{U}",
        mana_value: 4,
        types: &["Creature", "Drake"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "2297f19d4d7d42c86397bfb1cb362100312689c30672b92c3814a3715d15861b",
    },
    Identity {
        id: "archwing_dragon",
        face_id: "archwing_dragon",
        name: "Archwing Dragon",
        cost: "{2}{R}{R}",
        mana_value: 4,
        types: &["Creature", "Dragon"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(4),
        fingerprint: "259ce76e0ce5cdd377754f6cb6f61c7c65ad4784d3faad4feb2ffe661888f4f6",
    },
    Identity {
        id: "spark_elemental",
        face_id: "spark_elemental",
        name: "Spark Elemental",
        cost: "{R}",
        mana_value: 1,
        types: &["Creature", "Elemental"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(1),
        fingerprint: "f6da02dadebe048d06c3ff307a2209f7c6ec8c37385723352a632f5c1712f550",
    },
    Identity {
        id: "viashino_sandsprinter",
        face_id: "viashino_sandsprinter",
        name: "Viashino Sandsprinter",
        cost: "{1}{R}{R}",
        mana_value: 3,
        types: &["Creature", "Lizard", "Warrior"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(1),
        fingerprint: "e43020f36461606979a506c6b4e7b932aa100e7d392402aaf128df225af733d1",
    },
];

#[test]
fn q129_batch_identity_matches_the_pinned_bulk() {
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
            expected.face_id,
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
        let supertypes: Vec<&str> = card.supertypes.iter().map(String::as_str).collect();
        assert_eq!(
            supertypes, expected.supertypes,
            "{}: printed supertypes",
            expected.id
        );
        assert_eq!(card.power, expected.power, "{}: printed power", expected.id);
        assert_eq!(
            card.toughness, expected.toughness,
            "{}: printed toughness",
            expected.id
        );
    }
}

#[test]
fn q129_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(
            row[2], expected.face_id,
            "{}: fingerprint face id",
            expected.id
        );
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
fn q129_cost_reduction_matches_the_printed_mana_shapes() {
    let goblin = face("goblin_electromancer");
    assert_eq!(goblin.keywords, []);
    let [goblin_reduction] = goblin.static_abilities.as_slice() else {
        panic!("Goblin Electromancer: one printed static ability");
    };
    assert_eq!(goblin_reduction.ability_id.as_str(), "static_01");
    assert_eq!(goblin_reduction.condition, None);
    match &goblin_reduction.definition {
        StaticAbilityDef::SpellGenericReduction {
            casters,
            spell_filter,
            amount,
        } => {
            assert_eq!(*casters, RelativePlayerSet::Controller);
            assert_eq!(*amount, Amount::Fixed(1));
            let filter = spell_filter.as_ref().expect("instant-or-sorcery filter");
            assert_eq!(filter.card_type, Some(CardTypeFilter::InstantOrSorcery));
        }
        other => panic!("unexpected Goblin Electromancer static: {other:?}"),
    }

    let naiad = face("naiad_of_hidden_coves");
    let [naiad_reduction] = naiad.static_abilities.as_slice() else {
        panic!("Naiad: one printed static ability");
    };
    assert_eq!(
        naiad_reduction.condition,
        Some(GameCondition::ActivePlayer {
            players: RelativePlayerSet::Opponents,
        })
    );
    match &naiad_reduction.definition {
        StaticAbilityDef::SpellGenericReduction {
            casters,
            spell_filter,
            amount,
        } => {
            assert_eq!(*casters, RelativePlayerSet::Controller);
            assert_eq!(*amount, Amount::Fixed(1));
            assert_eq!(
                *spell_filter, None,
                "the printed spell scope is unrestricted"
            );
        }
        other => panic!("unexpected Naiad static: {other:?}"),
    }

    let skreelix = face("storm_skreelix");
    assert_eq!(skreelix.keywords, [Keyword::Flying]);
    match &skreelix.static_abilities[0].definition {
        StaticAbilityDef::SpellGenericReduction {
            casters,
            spell_filter,
            amount,
        } => {
            assert_eq!(*casters, RelativePlayerSet::Controller);
            assert_eq!(*amount, Amount::Fixed(1));
            assert_eq!(
                spell_filter.as_ref().and_then(|filter| filter.card_type),
                Some(CardTypeFilter::InstantOrSorcery)
            );
        }
        other => panic!("unexpected Storm Skreelix static: {other:?}"),
    }
    let [trigger] = skreelix.triggered_abilities.as_slice() else {
        panic!("Storm Skreelix: one printed cast trigger");
    };
    match &trigger.trigger {
        TriggerCondition::WheneverPlayerCastsSpell { caster, filter, .. } => {
            assert_eq!(*caster, CastTriggerPlayer::Controller);
            assert_eq!(filter.card_type, Some(CardTypeFilter::InstantOrSorcery));
        }
        other => panic!("unexpected Storm Skreelix trigger: {other:?}"),
    }
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 0,
            subject: EffectSubject::Source,
            ..
        }]
    ));
}

#[test]
fn q129_anthem_scopes_match_the_printed_filters_and_deltas() {
    let azorius = face("azorius_skyguard");
    assert_eq!(azorius.keywords, [Keyword::Flying, Keyword::FirstStrike]);
    let [shrink] = azorius.static_abilities.as_slice() else {
        panic!("Azorius Skyguard: one printed static ability");
    };
    match &shrink.definition {
        StaticAbilityDef::AnthemPt {
            filter,
            condition: _,
            delta_power,
            delta_toughness,
        } => {
            assert_eq!(filter.controller, Some(CreatureScopeController::Opponents));
            assert_eq!(filter.matching.kind, TargetKind::Creature);
            assert_eq!((*delta_power, *delta_toughness), (-1, 0));
        }
        other => panic!("unexpected Azorius Skyguard static: {other:?}"),
    }

    let norn = face("elesh_norn,_grand_cenobite");
    assert_eq!(norn.keywords, [Keyword::Vigilance]);
    assert_eq!(norn.static_abilities.len(), 2);
    match &norn.static_abilities[0].definition {
        StaticAbilityDef::AnthemPt {
            filter,
            condition: _,
            delta_power,
            delta_toughness,
        } => {
            assert_eq!(filter.controller, Some(CreatureScopeController::YouControl));
            assert!(filter.exclude_self);
            assert_eq!((*delta_power, *delta_toughness), (2, 2));
        }
        other => panic!("unexpected Elesh Norn own anthem: {other:?}"),
    }
    match &norn.static_abilities[1].definition {
        StaticAbilityDef::AnthemPt {
            filter,
            condition: _,
            delta_power,
            delta_toughness,
        } => {
            assert_eq!(filter.controller, Some(CreatureScopeController::Opponents));
            assert_eq!((*delta_power, *delta_toughness), (-2, -2));
        }
        other => panic!("unexpected Elesh Norn opponent anthem: {other:?}"),
    }

    let nobilis = face("nobilis_of_war");
    assert_eq!(nobilis.keywords, [Keyword::Flying]);
    let [attacking] = nobilis.static_abilities.as_slice() else {
        panic!("Nobilis of War: one printed static ability");
    };
    match &attacking.definition {
        StaticAbilityDef::AnthemPt {
            filter,
            condition: _,
            delta_power,
            delta_toughness,
        } => {
            assert_eq!(filter.controller, Some(CreatureScopeController::YouControl));
            assert_eq!(filter.matching.combat_role, Some(CombatRole::Attacking));
            assert_eq!((*delta_power, *delta_toughness), (2, 0));
        }
        other => panic!("unexpected Nobilis of War static: {other:?}"),
    }

    let wyvern = face("thunderclap_wyvern");
    assert_eq!(wyvern.keywords, [Keyword::Flash, Keyword::Flying]);
    let [flying_anthem] = wyvern.static_abilities.as_slice() else {
        panic!("Thunderclap Wyvern: one printed static ability");
    };
    match &flying_anthem.definition {
        StaticAbilityDef::AnthemPt {
            filter,
            condition: _,
            delta_power,
            delta_toughness,
        } => {
            assert_eq!(filter.controller, Some(CreatureScopeController::YouControl));
            assert!(filter.exclude_self);
            assert_eq!(filter.matching.required_keywords, [Keyword::Flying]);
            assert_eq!((*delta_power, *delta_toughness), (1, 1));
        }
        other => panic!("unexpected Thunderclap Wyvern static: {other:?}"),
    }
}

#[test]
fn q129_haste_endstep_matches_the_printed_triggers_and_cycling() {
    for (id, keywords, returns) in [
        (
            "archwing_dragon",
            [Keyword::Flying, Keyword::Haste].as_slice(),
            true,
        ),
        (
            "spark_elemental",
            [Keyword::Trample, Keyword::Haste].as_slice(),
            false,
        ),
        (
            "viashino_sandsprinter",
            [Keyword::Trample, Keyword::Haste].as_slice(),
            true,
        ),
    ] {
        let card = face(id);
        assert_eq!(card.keywords, keywords, "{id}: printed keywords");
        let [trigger] = card.triggered_abilities.as_slice() else {
            panic!("{id}: one printed end-step trigger");
        };
        assert_eq!(
            trigger.trigger,
            TriggerCondition::AtBeginningOfEndStep {
                player: CastTriggerPlayer::AnyPlayer,
            },
            "{id}: CR 603.2b/513.1 any player's end step"
        );
        let expected = if returns {
            SpellEffectKind::ReturnToOwnersHand {
                subject: EffectSubject::Source,
            }
        } else {
            SpellEffectKind::Sacrifice {
                subject: EffectSubject::Source,
            }
        };
        assert_eq!(trigger.effect, [expected], "{id}: printed disposition");
    }

    let printer = face("viashino_sandsprinter");
    let [cycling] = printer.activated_abilities.as_slice() else {
        panic!("Viashino Sandsprinter: one printed cycling ability");
    };
    assert_eq!(cycling.source_zone, AbilitySourceZone::Hand);
    assert_eq!(
        cycling.costs,
        [AbilityCost::Mana(cost("{R}")), AbilityCost::DiscardSelf]
    );
    assert!(matches!(
        cycling.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    ));
}
