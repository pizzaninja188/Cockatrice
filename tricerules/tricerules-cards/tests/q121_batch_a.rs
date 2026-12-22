#![allow(unused_imports)]
//! Registry conformance for the queue-v121 three-family batch:
//!
//! * `q121-01-once-per-turn-pump`: Blazing Rootwalla, Cutthroat Contender, Putrid Leech;
//! * `q121-02-equipment-modifiers`: Barbed Battlegear, Gilded Pinions, Hook Swords;
//! * `q121-03-qualified-evasion`: Audacious Infiltrator, Bog Rats, Rampart Crawler, Vine Mare.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. Expectations never derive from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, ActivationLimit, Amount, Color, EffectSubject, InstructionKind, Keyword,
    PermanentTypeFilter, PlayerRecipient, SpellEffectKind, StaticAbilityDef, TargetKind,
    TriggerCondition,
};
use tricerules_cards::{registry, AbilityPresentation, CardDefinition, CardFace, Layout, ManaCost};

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
        id: "blazing_rootwalla",
        face_id: "blazing_rootwalla",
        name: "Blazing Rootwalla",
        cost: "{R}",
        mana_value: 1,
        types: &["Creature", "Lizard"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "606a8aec3f616eb08e5e04810b8a77aa94a250099d6efc68d9e51f8f8e820cdf",
    },
    Identity {
        id: "cutthroat_contender",
        face_id: "cutthroat_contender",
        name: "Cutthroat Contender",
        cost: "{B}",
        mana_value: 1,
        types: &["Creature", "Vampire", "Warrior"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "fddb1435e5f5cd2cc39077a19e7fd48ed965959124804bae1527164e30d0a815",
    },
    Identity {
        id: "putrid_leech",
        face_id: "putrid_leech",
        name: "Putrid Leech",
        cost: "{B}{G}",
        mana_value: 2,
        types: &["Creature", "Zombie", "Leech"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "e629489faafd1af130ece8f7a4d7a0c01ff9846c3922ff8342dc57c13264b1d6",
    },
    Identity {
        id: "barbed_battlegear",
        face_id: "barbed_battlegear",
        name: "Barbed Battlegear",
        cost: "{3}",
        mana_value: 3,
        types: &["Artifact", "Equipment"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "f111023c91a4ff2aab149cfb43bcf116ac608d007763f1b2d506debaaf2d3d1a",
    },
    Identity {
        id: "gilded_pinions",
        face_id: "gilded_pinions",
        name: "Gilded Pinions",
        cost: "{2}",
        mana_value: 2,
        types: &["Artifact", "Equipment"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "db48170d89d3443cb469a9e870800a8177a438c69aeeaf7c69899e13a03bc162",
    },
    Identity {
        id: "hook_swords",
        face_id: "hook_swords",
        name: "Hook Swords",
        cost: "{2}{R/W}",
        mana_value: 3,
        types: &["Artifact", "Equipment"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "33420e37053ce2bec45c20f8a275655648138890464b4c778659c0250c09580e",
    },
    Identity {
        id: "audacious_infiltrator",
        face_id: "audacious_infiltrator",
        name: "Audacious Infiltrator",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Creature", "Dwarf", "Rogue"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(1),
        fingerprint: "ff250f4d5803d8f269aca6bd6ea260a27edb214c059c854bd0af230714f3fd3e",
    },
    Identity {
        id: "bog_rats",
        face_id: "bog_rats",
        name: "Bog Rats",
        cost: "{B}",
        mana_value: 1,
        types: &["Creature", "Rat"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "68d89737791fd529a181490d8e257bb49caa21c28b6234e8003cdef5956a8ad3",
    },
    Identity {
        id: "rampart_crawler",
        face_id: "rampart_crawler",
        name: "Rampart Crawler",
        cost: "{B}",
        mana_value: 1,
        types: &["Creature", "Lizard", "Mercenary"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "68d89737791fd529a181490d8e257bb49caa21c28b6234e8003cdef5956a8ad3",
    },
    Identity {
        id: "vine_mare",
        face_id: "vine_mare",
        name: "Vine Mare",
        cost: "{2}{G}{G}",
        mana_value: 4,
        types: &["Creature", "Elemental", "Horse"],
        supertypes: &[],
        power: Some(5),
        toughness: Some(3),
        fingerprint: "19e957a1b4ee5c8c25b6f7688eaf52f2786c008ba682d2854a3cd0357811c13b",
    },
];

#[test]
fn q121_batch_identity_and_mana_values_match_the_pinned_bulk() {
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
            ManaCost::parse(expected.cost).expect("printed cost"),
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
fn q121_batch_fingerprints_match_the_pinned_oracle_text() {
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
fn q121_pump_cards_map_their_printed_cost_delta_and_once_each_turn_limit() {
    for (id, cost, power, toughness) in [
        (
            "blazing_rootwalla",
            AbilityCost::Mana(ManaCost::parse("{R}").unwrap()),
            2,
            0,
        ),
        (
            "cutthroat_contender",
            AbilityCost::PayLife { amount: 1 },
            1,
            0,
        ),
        ("putrid_leech", AbilityCost::PayLife { amount: 2 }, 2, 2),
    ] {
        let card = face(id);
        assert!(
            card.keywords.is_empty(),
            "{id}: no face-level keyword; madness is a static ability"
        );
        let [activated] = card.activated_abilities.as_slice() else {
            panic!("{id}: exactly one activated ability");
        };
        assert_eq!(activated.ability_id.as_str(), "activated_01", "{id}");
        assert_eq!(
            activated.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{id}: activation presents Oracle line 1"
        );
        assert_eq!(activated.costs, [cost], "{id}: exact printed cost");
        assert_eq!(
            activated.activation_limit,
            Some(ActivationLimit::PerTurn { max_activations: 1 }),
            "{id}: printed once-each-turn limit"
        );
        assert_eq!(
            activated.effect,
            [SpellEffectKind::PumpTarget {
                power,
                toughness,
                scale: None,
                subject: EffectSubject::Source,
            }],
            "{id}: printed self-pump"
        );
        assert!(activated.targeting.is_none(), "{id}: no target");
    }

    let rootwalla = face("blazing_rootwalla");
    let [madness] = rootwalla.static_abilities.as_slice() else {
        panic!("Blazing Rootwalla: exactly one madness static");
    };
    assert_eq!(madness.ability_id.as_str(), "madness");
    assert_eq!(
        madness.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        &madness.definition,
        StaticAbilityDef::Madness { cost } if cost == &ManaCost::parse("{0}").unwrap()
    ));
}

#[test]
fn q121_equipment_cards_map_their_equip_activation_and_attached_modifier() {
    for (id, equip, static_line, equip_line, delta_power, delta_toughness, condition, keywords) in [
        ("barbed_battlegear", "{2}", 1, 2, 4, -1, false, &[][..]),
        (
            "gilded_pinions",
            "{2}",
            2,
            3,
            0,
            0,
            false,
            &[Keyword::Flying][..],
        ),
        (
            "hook_swords",
            "{3}",
            2,
            3,
            1,
            1,
            true,
            &[Keyword::FirstStrike][..],
        ),
    ] {
        let card = face(id);
        assert_eq!(
            card.types,
            ["Artifact", "Equipment"],
            "{id}: Equipment type line"
        );
        let [equip_ability] = card.activated_abilities.as_slice() else {
            panic!("{id}: exactly one Equip activation");
        };
        assert_eq!(equip_ability.ability_id.as_str(), "activated_01", "{id}");
        assert_eq!(
            equip_ability.costs,
            [AbilityCost::Mana(ManaCost::parse(equip).unwrap())],
            "{id}: printed equip cost"
        );
        let [SpellEffectKind::Equip { target }] = equip_ability.effect.as_slice() else {
            panic!("{id}: the Equip effect");
        };
        assert_eq!(target.kind, TargetKind::Creature, "{id}: creatures only");
        assert_eq!(
            target.controller,
            tricerules_cards::primitives::TargetController::You,
            "{id}: the printed equip target is a creature you control"
        );
        assert_eq!(
            equip_ability.presentation,
            AbilityPresentation::OracleLines(vec![equip_line]),
            "{id}: Equip is the last printed line"
        );

        let [modifier] = card.static_abilities.as_slice() else {
            panic!("{id}: exactly one attached modifier");
        };
        assert_eq!(
            modifier.presentation,
            AbilityPresentation::OracleLines(vec![static_line]),
            "{id}: modifier presents its printed line"
        );
        let StaticAbilityDef::AttachedModifier {
            condition: actual_condition,
            delta_power: actual_power,
            delta_toughness: actual_toughness,
            keywords: actual_keywords,
            ..
        } = &modifier.definition
        else {
            panic!(
                "{id}: expected AttachedModifier, got {:?}",
                modifier.definition
            );
        };
        assert_eq!(*actual_power, delta_power, "{id}: printed power delta");
        assert_eq!(
            *actual_toughness, delta_toughness,
            "{id}: printed toughness delta"
        );
        assert_eq!(actual_keywords, keywords, "{id}: printed keyword grant");
        assert_eq!(
            actual_condition.is_some(),
            condition,
            "{id}: only Hook Swords is turn-conditioned"
        );
        if condition {
            assert!(
                format!("{actual_condition:?}").contains("ActivePlayer"),
                "{id}: the condition reads the controller's active turn"
            );
        }
    }

    let pinions = face("gilded_pinions");
    let [trigger] = pinions.triggered_abilities.as_slice() else {
        panic!("Gilded Pinions: exactly one entry trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::CreateTokens {
            token,
            count: Amount::Fixed(1),
            ..
        }] if token == "treasure"
    ));

    let swords = face("hook_swords");
    let [trigger] = swords.triggered_abilities.as_slice() else {
        panic!("Hook Swords: exactly one entry trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(trigger.effect.is_empty());
    let program = trigger
        .program
        .as_ref()
        .expect("Hook Swords: token then attach program");
    let expected: tricerules_cards::CardProgram = ron::from_str(
        r#"(body: (steps: [
            (id: "create_tokens", bind: ["created_tokens"], input: None,
                kind: Perform(CreateTokens(token: "ally_w_1_1", count: 1,
                    who: Controller, tapped: false, sacrifice_timing: None))),
            (id: "attach_created_tokens", bind: [], input: Some("created_tokens"),
                kind: Perform(AttachEquipment(
                    equipment: Source, creature: PreviousEffectObjects))),
        ], yields: []), target_bindings: [])"#,
    )
    .expect("the authored Hook Swords program parses");
    assert_eq!(program, &expected);
}

#[test]
fn q121_evasion_cards_map_their_printed_blocking_filter() {
    for id in [
        "audacious_infiltrator",
        "bog_rats",
        "rampart_crawler",
        "vine_mare",
    ] {
        let card = face(id);
        let [restriction] = card.static_abilities.as_slice() else {
            panic!("{id}: exactly one self restriction");
        };
        let StaticAbilityDef::SelfCombatRestriction {
            restriction,
            condition,
        } = &restriction.definition
        else {
            panic!(
                "{id}: expected SelfCombatRestriction, got {:?}",
                restriction.definition
            );
        };
        assert!(condition.is_none(), "{id}: unconditional restriction");
        assert!(
            !restriction.cant_be_blocked,
            "{id}: qualified, not absolute"
        );
        assert_eq!(
            restriction.cant_be_blocked_by.len(),
            1,
            "{id}: exactly one blocker filter"
        );
    }

    let audacious = face("audacious_infiltrator");
    let StaticAbilityDef::SelfCombatRestriction {
        restriction: restricted,
        ..
    } = &audacious.static_abilities[0].definition
    else {
        unreachable!()
    };
    assert_eq!(
        restricted.cant_be_blocked_by[0].permanent_types,
        [PermanentTypeFilter::Artifact]
    );

    for id in ["bog_rats", "rampart_crawler"] {
        let card = face(id);
        let StaticAbilityDef::SelfCombatRestriction {
            restriction: restricted,
            ..
        } = &card.static_abilities[0].definition
        else {
            unreachable!()
        };
        assert_eq!(
            restricted.cant_be_blocked_by[0].required_subtypes,
            ["Wall"],
            "{id}: the printed Wall requirement"
        );
    }

    let mare = face("vine_mare");
    assert_eq!(mare.keywords, [Keyword::Hexproof], "printed hexproof");
    assert_eq!(
        mare.static_abilities[0].presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let StaticAbilityDef::SelfCombatRestriction {
        restriction: restricted,
        ..
    } = &mare.static_abilities[0].definition
    else {
        unreachable!()
    };
    assert_eq!(
        restricted.cant_be_blocked_by[0].is_color,
        Some(Color::Black),
        "the printed black-creature exclusion"
    );
}
