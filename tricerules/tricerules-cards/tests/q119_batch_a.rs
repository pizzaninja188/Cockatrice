#![allow(unused_imports)]
//! Registry conformance for the queue-v119 three-family batch:
//!
//! * `q119-01-flash-riders`: Adaptive Shimmerer, Cloistered Telepath, Dictate of Heliod,
//!   Seal Away, Stunt Double;
//! * `q119-02-haste-riders`: Chandra's Emberling, Crocodile of the Crossing, Fervent Cathar,
//!   Iron-Barb Hellion, Mad Prophet, Voldaren Duelist;
//! * `q119-03-vigilance-riders`: Akroan Phalanx, Faithful Watchdog, Furtive Analyst, Gumato,
//!   Spock, Logical Choice.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. Expectations never derive from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CardTypeFilter, CastTriggerPlayer, CombatRestrictionScope, CounterKind,
    CreatureScopeController, EffectSubject, Keyword, SpellEffectKind, StaticAbilityDef,
    TargetController, TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, CardFace, Layout, ManaCost};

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
    supertypes: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "adaptive_shimmerer",
        face_id: "adaptive_shimmerer",
        name: "Adaptive Shimmerer",
        cost: "{5}",
        mana_value: 5,
        types: &["Creature", "Insect"],
        supertypes: &[],
        power: Some(0),
        toughness: Some(0),
        fingerprint: "c46813272d4399a9a6ececc4aa5b967b93e6ccc4f32de5b5a7bebb2b83368e14",
    },
    Identity {
        id: "cloistered_telepath",
        face_id: "cloistered_telepath",
        name: "Cloistered Telepath",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Creature", "Talosian", "Advisor"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "53e897c4986fd0cd597c098ef3d7f01fd174e11fe2ab920379e11449f390af35",
    },
    Identity {
        id: "dictate_of_heliod",
        face_id: "dictate_of_heliod",
        name: "Dictate of Heliod",
        cost: "{3}{W}{W}",
        mana_value: 5,
        types: &["Enchantment"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "c1a803a97ca328fa0ef53d7b610bfc6575752b299c12d71d10d767c48bf5edf6",
    },
    Identity {
        id: "seal_away",
        face_id: "seal_away",
        name: "Seal Away",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Enchantment"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "26f7b4c5b8d7752208c2c3d57f0c8632d0a9b824422f631a3b28f314c858ec14",
    },
    Identity {
        id: "stunt_double",
        face_id: "stunt_double",
        name: "Stunt Double",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Creature", "Shapeshifter"],
        supertypes: &[],
        power: Some(0),
        toughness: Some(0),
        fingerprint: "161808d0cd0a2f7ea39946a59e9a49238637871c0e2663ee9be137b0dd1daef7",
    },
    Identity {
        id: "chandras_emberling",
        face_id: "chandras_emberling",
        name: "Chandra's Emberling",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Creature", "Gremlin", "Elemental"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "27ab43b1b7d4c30ae478063150f9a34130e4a9700d939b37e5d443dc517f2712",
    },
    Identity {
        id: "crocodile_of_the_crossing",
        face_id: "crocodile_of_the_crossing",
        name: "Crocodile of the Crossing",
        cost: "{3}{G}",
        mana_value: 4,
        types: &["Creature", "Crocodile"],
        supertypes: &[],
        power: Some(5),
        toughness: Some(4),
        fingerprint: "16509e8fef6d2d86c4f0fd08731c12612448fb3727185f69d4efe86a5c17deea",
    },
    Identity {
        id: "fervent_cathar",
        face_id: "fervent_cathar",
        name: "Fervent Cathar",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Creature", "Human", "Knight"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "33307aa29b17e3f686657c2d3b5caf55fcdfa00c006db05b286fc8529250220b",
    },
    Identity {
        id: "iron-barb_hellion",
        face_id: "iron_barb_hellion",
        name: "Iron-Barb Hellion",
        cost: "{5}{R}",
        mana_value: 6,
        types: &["Creature", "Hellion", "Beast"],
        supertypes: &[],
        power: Some(5),
        toughness: Some(4),
        fingerprint: "45d54b22e37563fedb2d78fa1b4a3d019b2684ac58efc8611e62feb31ac3154e",
    },
    Identity {
        id: "mad_prophet",
        face_id: "mad_prophet",
        name: "Mad Prophet",
        cost: "{3}{R}",
        mana_value: 4,
        types: &["Creature", "Human", "Shaman"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "1b69b05d244ab8eb858cacfc1c0480a8b5c94aebc7c9b41a7cf78392e7373214",
    },
    Identity {
        id: "voldaren_duelist",
        face_id: "voldaren_duelist",
        name: "Voldaren Duelist",
        cost: "{3}{R}",
        mana_value: 4,
        types: &["Creature", "Vampire", "Warrior"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "33307aa29b17e3f686657c2d3b5caf55fcdfa00c006db05b286fc8529250220b",
    },
    Identity {
        id: "akroan_phalanx",
        face_id: "akroan_phalanx",
        name: "Akroan Phalanx",
        cost: "{3}{W}",
        mana_value: 4,
        types: &["Creature", "Human", "Soldier"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "b3a4b44d87dc1916fae66d00f38fd7df72ddc7ae17f363134d0fceb24e166855",
    },
    Identity {
        id: "faithful_watchdog",
        face_id: "faithful_watchdog",
        name: "Faithful Watchdog",
        cost: "{G}{W}",
        mana_value: 2,
        types: &["Creature", "Dog"],
        supertypes: &[],
        power: Some(0),
        toughness: Some(0),
        fingerprint: "2222d528d352202952d9556e238be32a5085e20d1beec5d2dfb34c5efc3d4dbf",
    },
    Identity {
        id: "furtive_analyst",
        face_id: "furtive_analyst",
        name: "Furtive Analyst",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Creature", "Human", "Wizard"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(4),
        fingerprint: "299a38c2d3f19239916cc3607c8e3fde404e24c40f06a51d1937dff0dbeed4c6",
    },
    Identity {
        id: "gumato",
        face_id: "gumato",
        name: "Gumato",
        cost: "{4}{G}",
        mana_value: 5,
        types: &["Creature", "Ape", "Beast"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(5),
        fingerprint: "35a91bc2b14e97ee24b7f13bb1711e25e8efc76487bca9a2498e4791c2a7d2cd",
    },
    Identity {
        id: "spock,_logical_choice",
        face_id: "spock_logical_choice",
        name: "Spock, Logical Choice",
        cost: "{3}{U}{U}",
        mana_value: 5,
        types: &["Creature", "Vulcan", "Human", "Scientist"],
        supertypes: &["Legendary"],
        power: Some(3),
        toughness: Some(5),
        fingerprint: "8a33d1976c447d7273b32178771a598906896b740a8fd1465f13a396754b54cc",
    },
];

#[test]
fn q119_batch_identity_and_mana_values_match_the_pinned_bulk() {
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
fn q119_batch_fingerprints_match_the_pinned_oracle_text() {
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
fn q119_flash_cards_map_the_shared_keyword_and_one_rider() {
    for id in [
        "adaptive_shimmerer",
        "cloistered_telepath",
        "dictate_of_heliod",
        "seal_away",
        "stunt_double",
    ] {
        let card = face(id);
        assert_eq!(card.keywords, vec![Keyword::Flash], "{id}: printed Flash");
        assert_eq!(
            card.static_abilities.len()
                + card.triggered_abilities.len()
                + card.activated_abilities.len(),
            1,
            "{id}: exactly one non-keyword rider"
        );
        assert!(card.spell_effect.is_empty(), "{id}: no spell effect");
    }

    let adaptive = &face("adaptive_shimmerer").static_abilities[0];
    assert!(matches!(
        &adaptive.definition,
        StaticAbilityDef::EntersWithCounters {
            counter: CounterKind::PlusOnePlusOne,
            amount: Amount::Fixed(3),
            ..
        }
    ));

    let telepath = &face("cloistered_telepath").triggered_abilities[0];
    assert_eq!(
        telepath.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    let program = telepath.program.as_ref().expect("ordered loot program");
    assert_eq!(program.body.steps.len(), 2, "draw then discard");

    let dictate = &face("dictate_of_heliod").static_abilities[0];
    assert!(matches!(
        dictate.definition,
        StaticAbilityDef::AnthemPt {
            delta_power: 2,
            delta_toughness: 2,
            ..
        }
    ));

    let seal = &face("seal_away").triggered_abilities[0];
    assert_eq!(seal.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        seal.effect.as_slice(),
        [SpellEffectKind::ExileUntilSourceLeaves { target }]
            if target.kind == TargetKind::Creature
                && target.tapped == Some(true)
                && target.controller == TargetController::Opponent
    ));
    assert_eq!(
        seal.targeting.as_ref().expect("target group").groups[0].min,
        1
    );

    let stunt = &face("stunt_double").static_abilities[0];
    assert!(matches!(
        &stunt.definition,
        StaticAbilityDef::EntersAsCopy { filter, .. } if filter.kind == TargetKind::Creature
    ));
}

#[test]
fn q119_haste_cards_map_the_shared_keyword_and_one_rider() {
    for id in [
        "chandras_emberling",
        "crocodile_of_the_crossing",
        "fervent_cathar",
        "iron-barb_hellion",
        "mad_prophet",
        "voldaren_duelist",
    ] {
        let card = face(id);
        assert_eq!(card.keywords, vec![Keyword::Haste], "{id}: printed Haste");
        assert_eq!(
            card.static_abilities.len()
                + card.triggered_abilities.len()
                + card.activated_abilities.len(),
            1,
            "{id}: exactly one non-keyword rider"
        );
        assert!(card.spell_effect.is_empty(), "{id}: no spell effect");
    }

    let emberling = &face("chandras_emberling").triggered_abilities[0];
    assert!(matches!(
        &emberling.trigger,
        TriggerCondition::WheneverPlayerCastsSpell { caster, filter, .. }
            if *caster == CastTriggerPlayer::Controller
                && filter.card_type == Some(CardTypeFilter::Noncreature)
    ));
    assert!(matches!(
        emberling.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }]
    ));

    let crocodile = &face("crocodile_of_the_crossing").triggered_abilities[0];
    assert_eq!(
        crocodile.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(matches!(
        crocodile.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature
    ));

    for id in ["fervent_cathar", "voldaren_duelist"] {
        let rider = &face(id).triggered_abilities[0];
        assert_eq!(rider.trigger, TriggerCondition::WhenSelfEntersBattlefield);
        assert!(matches!(
            rider.effect.as_slice(),
            [SpellEffectKind::ApplyCombatRestriction {
                scope: CombatRestrictionScope::Chosen(filter),
                restriction,
            }] if filter.kind == TargetKind::Creature && restriction.cant_block
        ));
    }

    let hellion = &face("iron-barb_hellion").static_abilities[0];
    assert!(matches!(
        &hellion.definition,
        StaticAbilityDef::SelfCombatRestriction { restriction, condition: None }
            if restriction.cant_block
    ));

    let prophet = &face("mad_prophet").activated_abilities[0];
    assert_eq!(prophet.costs, [AbilityCost::Tap, AbilityCost::Discard]);
    assert!(matches!(
        prophet.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    ));
}

#[test]
fn q119_vigilance_cards_map_the_shared_keyword_and_one_rider() {
    for id in [
        "akroan_phalanx",
        "faithful_watchdog",
        "furtive_analyst",
        "gumato",
        "spock,_logical_choice",
    ] {
        let card = face(id);
        assert_eq!(
            card.keywords,
            vec![Keyword::Vigilance],
            "{id}: printed Vigilance"
        );
        assert_eq!(
            card.static_abilities.len()
                + card.triggered_abilities.len()
                + card.activated_abilities.len(),
            1,
            "{id}: exactly one non-keyword rider"
        );
        assert!(card.spell_effect.is_empty(), "{id}: no spell effect");
    }

    let phalanx = &face("akroan_phalanx").activated_abilities[0];
    assert_eq!(
        phalanx.costs,
        [AbilityCost::Mana(ManaCost::parse("{2}{R}").unwrap())]
    );
    assert!(matches!(
        phalanx.effect.as_slice(),
        [SpellEffectKind::PumpAll {
            filter,
            power: 1,
            toughness: 0,
            ..
        }] if filter.controller == Some(CreatureScopeController::YouControl)
    ));

    let watchdog = &face("faithful_watchdog").static_abilities[0];
    assert!(matches!(
        &watchdog.definition,
        StaticAbilityDef::EntersWithCounters {
            counter: CounterKind::PlusOnePlusOne,
            amount: Amount::Fixed(3),
            ..
        }
    ));

    let analyst = &face("furtive_analyst").activated_abilities[0];
    assert_eq!(
        analyst.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{2}").unwrap()),
            AbilityCost::Tap
        ]
    );
    assert_eq!(
        analyst
            .program
            .as_ref()
            .expect("ordered loot")
            .body
            .steps
            .len(),
        2
    );

    let gumato = &face("gumato").activated_abilities[0];
    assert_eq!(gumato.costs, [AbilityCost::Tap]);
    assert!(gumato.is_mana_ability());
    let [SpellEffectKind::ProduceMana { options, .. }] = gumato.effect.as_slice() else {
        panic!("gumato: one mana instruction");
    };
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].g, 3, "gumato: three green mana");

    let spock = &face("spock,_logical_choice").activated_abilities[0];
    assert_eq!(spock.costs, [AbilityCost::Tap]);
    assert!(matches!(
        spock.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    ));
}
