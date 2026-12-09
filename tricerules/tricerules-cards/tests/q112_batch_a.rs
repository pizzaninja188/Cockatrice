#![allow(unused_imports)]
//! Registry conformance for the queue-v112 three-shape batch:
//!
//! * `01-cascade-creatures`: Bloodbraid Elf, Boarding Party, Annoyed Altisaur, Heralds of Tzeentch;
//! * `02-aura-trample`: Audacity, Setessan Training, Yavimaya's Embrace;
//! * `03-team-haste`: Emblem of the Warmind, Fires of Yavimaya, Samut, Hazoret's Champion.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall bulk.
//! Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the refreshed
//! `oracle_fingerprints.tsv`. The tests never derive an expectation from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CreatureScopeController, EffectSubject, SpellEffectKind, StaticAbilityDef,
    TargetController, TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, Keyword, Layout, SpellKeyword};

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

fn face(id: &str) -> &'static tricerules_cards::CardFace {
    definition(id).primary_face()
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
        id: "bloodbraid_elf",
        face_id: "bloodbraid_elf",
        name: "Bloodbraid Elf",
        cost: "{2}{R}{G}",
        mana_value: 4,
        types: &["Creature", "Elf", "Berserker"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "c7db9e2b7ca09f82688e4a0f302b213576e4b070b5e4ed04af3223af3ac009b3",
    },
    Identity {
        id: "boarding_party",
        face_id: "boarding_party",
        name: "Boarding Party",
        cost: "{5}{R}",
        mana_value: 6,
        types: &["Creature", "Human", "Pirate"],
        supertypes: &[],
        power: Some(6),
        toughness: Some(3),
        fingerprint: "8f4911a181d9220b06591ef6eb2e12d718a3f19d844192657a11d657d03bf57e",
    },
    Identity {
        id: "annoyed_altisaur",
        face_id: "annoyed_altisaur",
        name: "Annoyed Altisaur",
        cost: "{5}{G}{G}",
        mana_value: 7,
        types: &["Creature", "Dinosaur"],
        supertypes: &[],
        power: Some(6),
        toughness: Some(5),
        fingerprint: "c3a3a3c5506e8e94edb361c8d11fb2d5caaa8147f4181ac561293d16cdaad2bc",
    },
    Identity {
        id: "heralds_of_tzeentch",
        face_id: "heralds_of_tzeentch",
        name: "Heralds of Tzeentch",
        cost: "{4}{U}",
        mana_value: 5,
        types: &["Creature", "Demon"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "62c76c5d8af49cf0d445d3c46da4e6830c1364e21a3146d87404273bffd4aa97",
    },
    Identity {
        id: "audacity",
        face_id: "audacity",
        name: "Audacity",
        cost: "{G}",
        mana_value: 1,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "13e2edea62ed39f4f9ca613121e87c4a55f7f35664347a5a6cccd2bb84ab4e36",
    },
    Identity {
        id: "setessan_training",
        face_id: "setessan_training",
        name: "Setessan Training",
        cost: "{1}{G}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "9d86ada5d983d7a81841fdbac245d089c987e1874dc4caf01037b82051104662",
    },
    Identity {
        id: "yavimayas_embrace",
        face_id: "yavimayas_embrace",
        name: "Yavimaya's Embrace",
        cost: "{5}{G}{U}{U}",
        mana_value: 8,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "436474380fadd09d19df30a651b30beceed4d76c65cc2d01a9778e5de846ec97",
    },
    Identity {
        id: "emblem_of_the_warmind",
        face_id: "emblem_of_the_warmind",
        name: "Emblem of the Warmind",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "b66645362f21f4728fb86d86e984070618be434a414edfab0b71457f45a7dde8",
    },
    Identity {
        id: "fires_of_yavimaya",
        face_id: "fires_of_yavimaya",
        name: "Fires of Yavimaya",
        cost: "{1}{R}{G}",
        mana_value: 3,
        types: &["Enchantment"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "40cdbf9c28866a52292506e1d084ab306c65864a4496aba69ec73ff4f6a5e992",
    },
    Identity {
        id: "samut,_hazorets_champion",
        face_id: "samut_hazorets_champion",
        name: "Samut, Hazoret's Champion",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Creature", "Human", "Warrior", "Cleric"],
        supertypes: &["Legendary"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "797a896b5ec3eaa874cb6dd73003146fa35c4296e27be2babf0d3f0b33b85ee6",
    },
];

#[test]
fn q112_batch_identities_and_mana_values_match_the_pinned_bulk() {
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
        assert_eq!(
            f.supertypes, expected.supertypes,
            "{}: supertypes",
            expected.id
        );
        assert_eq!(f.power, expected.power, "{}: power", expected.id);
        assert_eq!(
            f.toughness, expected.toughness,
            "{}: toughness",
            expected.id
        );
    }
}

#[test]
fn q112_cascade_maps_definitions() {
    let cases: [(&str, &[Keyword]); 4] = [
        ("bloodbraid_elf", &[Keyword::Haste]),
        ("boarding_party", &[Keyword::Haste]),
        ("annoyed_altisaur", &[Keyword::Reach, Keyword::Trample]),
        ("heralds_of_tzeentch", &[Keyword::Flying]),
    ];
    for (id, keywords) in cases {
        let f = face(id);
        assert_eq!(f.keywords, keywords, "{id}: printed battlefield keywords");
        assert_eq!(
            f.spell_keywords,
            [SpellKeyword::Cascade],
            "{id}: Cascade is the only spell keyword"
        );
        assert!(
            f.spell_effect.is_empty(),
            "{id}: the family has no separate spell payload"
        );
        assert!(f.modal_spell.is_none(), "{id}: not modal");
        assert!(f.static_abilities.is_empty(), "{id}: no static abilities");
        assert!(
            f.triggered_abilities.is_empty(),
            "{id}: no triggered abilities"
        );
        assert!(
            f.activated_abilities.is_empty(),
            "{id}: no activated abilities"
        );
    }
}

#[test]
fn q112_aura_trample_maps_definitions() {
    struct AuraCase {
        id: &'static str,
        power: i32,
        toughness: i32,
        restricted_attach: bool,
        statics: usize,
        triggers: usize,
    }
    let cases = [
        AuraCase {
            id: "audacity",
            power: 2,
            toughness: 0,
            restricted_attach: false,
            statics: 1,
            triggers: 1,
        },
        AuraCase {
            id: "setessan_training",
            power: 1,
            toughness: 0,
            restricted_attach: true,
            statics: 1,
            triggers: 1,
        },
        AuraCase {
            id: "yavimayas_embrace",
            power: 2,
            toughness: 2,
            restricted_attach: false,
            statics: 2,
            triggers: 0,
        },
    ];
    for case in cases {
        let f = face(case.id);
        let [SpellEffectKind::AuraAttach { target }] = f.spell_effect.as_slice() else {
            panic!("{}: exactly one AuraAttach", case.id);
        };
        assert_eq!(target.kind, TargetKind::Creature, "{}: creature", case.id);
        assert_eq!(
            target.controller,
            if case.restricted_attach {
                TargetController::You
            } else {
                TargetController::Any
            },
            "{}: attach restriction",
            case.id
        );
        assert_eq!(
            f.static_abilities.len(),
            case.statics,
            "{}: static count",
            case.id
        );
        assert_eq!(
            f.triggered_abilities.len(),
            case.triggers,
            "{}: trigger count",
            case.id
        );
        let pump = f
            .static_abilities
            .iter()
            .find_map(|ability| match &ability.definition {
                StaticAbilityDef::AttachedModifier {
                    delta_power,
                    delta_toughness,
                    keywords,
                    ..
                } => Some((*delta_power, *delta_toughness, keywords.clone())),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{}: missing AttachedModifier", case.id));
        assert_eq!(
            (pump.0, pump.1),
            (case.power, case.toughness),
            "{}: printed pump",
            case.id
        );
        assert_eq!(pump.2, [Keyword::Trample], "{}: printed trample", case.id);
    }

    // Audacity's rider is exactly one battlefield-to-graveyard draw.
    let [audacity_trigger] = face("audacity").triggered_abilities.as_slice() else {
        panic!("audacity: one trigger");
    };
    assert_eq!(audacity_trigger.trigger, TriggerCondition::WhenSelfDies);
    assert!(
        matches!(
            audacity_trigger.effect.as_slice(),
            [SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            }]
        ),
        "audacity: exactly one draw"
    );

    // Setessan Training's rider is exactly one entry draw.
    let [training_trigger] = face("setessan_training").triggered_abilities.as_slice() else {
        panic!("setessan_training: one trigger");
    };
    assert_eq!(
        training_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(
        matches!(
            training_trigger.effect.as_slice(),
            [SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            }]
        ),
        "setessan_training: exactly one draw"
    );

    // Yavimaya's Embrace's first static is control, not a second pump.
    let yavimaya = face("yavimayas_embrace");
    assert_eq!(
        yavimaya.static_abilities[0].definition,
        StaticAbilityDef::ControlsAttached,
        "yavimayas_embrace: control rider"
    );
}

#[test]
fn q112_team_haste_maps_definitions() {
    for id in [
        "emblem_of_the_warmind",
        "fires_of_yavimaya",
        "samut,_hazorets_champion",
    ] {
        let f = face(id);
        let [anthem] = f.static_abilities.as_slice() else {
            panic!("{id}: exactly one anthem");
        };
        assert!(
            matches!(
                &anthem.definition,
                StaticAbilityDef::AnthemKeyword {
                    filter,
                    condition: None,
                    keyword: Keyword::Haste,
                } if filter.controller == Some(CreatureScopeController::YouControl)
                    && filter.matching.required_subtypes.is_empty()
                    && !filter.exclude_self
            ),
            "{id}: creatures you control have haste, got {:?}",
            anthem.definition
        );
    }

    // Emblem of the Warmind attaches only to a creature you control.
    let emblem = face("emblem_of_the_warmind");
    let [SpellEffectKind::AuraAttach { target }] = emblem.spell_effect.as_slice() else {
        panic!("emblem_of_the_warmind: one AuraAttach");
    };
    assert_eq!(target.kind, TargetKind::Creature);
    assert_eq!(target.controller, TargetController::You);

    // Fires of Yavimaya: sacrifice itself for exactly +2/+2 on one target creature.
    let fires = face("fires_of_yavimaya");
    assert!(fires.spell_effect.is_empty(), "fires: not an Aura");
    let [activation] = fires.activated_abilities.as_slice() else {
        panic!("fires_of_yavimaya: one activation");
    };
    assert_eq!(activation.costs, [AbilityCost::SacrificeSelf]);
    assert!(
        matches!(
            activation.effect.as_slice(),
            [SpellEffectKind::PumpTarget {
                power: 2,
                toughness: 2,
                subject: EffectSubject::Chosen(filter),
                ..
            }] if filter.kind == TargetKind::Creature
        ),
        "fires_of_yavimaya: printed +2/+2 target creature pump"
    );

    // Samut is the creature member: Legendary, no other abilities.
    let samut = face("samut,_hazorets_champion");
    assert_eq!(samut.supertypes, ["Legendary"]);
    assert!(samut.spell_effect.is_empty(), "samut: not a spell");
    assert!(samut.triggered_abilities.is_empty(), "samut: no triggers");
    assert!(
        samut.activated_abilities.is_empty(),
        "samut: no activations"
    );
}

#[test]
fn q112_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        // A fingerprint row alone is not registration: require the card in the live registry so
        // this guard fails in the red state instead of passing on a stale row.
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
