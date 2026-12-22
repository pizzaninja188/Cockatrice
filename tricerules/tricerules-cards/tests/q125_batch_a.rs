#![allow(unused_imports)]
//! Registry conformance for the queue-v125 three-shape batch:
//!
//! * `q125-01-payload-cantrips`: Cunning Strike, Disrupt, Electrolyze, Shake the Foundations;
//! * `q125-02-landcycling-permanents`: Ash Barrens, Free Borg Revolutionaries,
//!   Undulating Witness;
//! * `q125-03-madness-remainder`: Biting Rain, Broken Concentration, Chilling Grasp,
//!   Hell Mongrel, Markov Baron, Murderous Compulsion, Psychotic Haze, Revolutionist,
//!   Terminal Agony.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CardTypeFilter, CreatureScopeController, DamageDivision, EffectSubject,
    GraveyardDestination, InstructionKind, MassPlayerSet, ObjectFilter, PermanentTypeFilter,
    PlayerRecipient, SpellEffectKind, StaticAbilityDef, TargetController, TargetKind,
    TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Keyword, Layout, ManaCost,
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
        id: "cunning_strike",
        face_id: "cunning_strike",
        name: "Cunning Strike",
        cost: "{3}{U}{R}",
        mana_value: 5,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "412e02c90bb511a619ca36a8a222f49280dcf7da386945c90085d0d84d4ae5fe",
    },
    Identity {
        id: "disrupt",
        face_id: "disrupt",
        name: "Disrupt",
        cost: "{U}",
        mana_value: 1,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "7c0291973b7ddf26239d65890fdea5daac35dc3f44121aa1b76f984c16398425",
    },
    Identity {
        id: "electrolyze",
        face_id: "electrolyze",
        name: "Electrolyze",
        cost: "{1}{U}{R}",
        mana_value: 3,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "d4b363746c257f45232bae758c1b46c94d76c00b52c981a9d195fe9c3103b232",
    },
    Identity {
        id: "shake_the_foundations",
        face_id: "shake_the_foundations",
        name: "Shake the Foundations",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "6edbe6bbcd839364318654016e2466e15151513ea90f4af6899b8f9995a03c56",
    },
    Identity {
        id: "ash_barrens",
        face_id: "ash_barrens",
        name: "Ash Barrens",
        cost: "",
        mana_value: 0,
        types: &["Land"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "11b4a162b8244898823083a23bc471b97dc449eb5db329f3838c3bd0e1e03eff",
    },
    Identity {
        id: "free_borg_revolutionaries",
        face_id: "free_borg_revolutionaries",
        name: "Free Borg Revolutionaries",
        cost: "{3}{W}{W}",
        mana_value: 5,
        types: &["Artifact", "Creature", "Borg", "Rebel"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(5),
        fingerprint: "783534773052b312d365921f692a72e98e019af3a25870ca03841d2d2cbd1cab",
    },
    Identity {
        id: "undulating_witness",
        face_id: "undulating_witness",
        name: "Undulating Witness",
        cost: "{4}{U}",
        mana_value: 5,
        types: &["Creature", "Serpent"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(5),
        fingerprint: "7d3b27f38051bbef084f85d561dfd941d9eca8380023ca3763bf8f4d217d79e0",
    },
    Identity {
        id: "biting_rain",
        face_id: "biting_rain",
        name: "Biting Rain",
        cost: "{2}{B}{B}",
        mana_value: 4,
        types: &["Sorcery"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "e97a43dc659a605bd57bd727272dc39189390f211e7b7f92fce1b7605b1d339e",
    },
    Identity {
        id: "broken_concentration",
        face_id: "broken_concentration",
        name: "Broken Concentration",
        cost: "{1}{U}{U}",
        mana_value: 3,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "1b5fd126a3fcb0a5cfe8cfad75905352197643825fc1b56834fdbb6c12eab693",
    },
    Identity {
        id: "chilling_grasp",
        face_id: "chilling_grasp",
        name: "Chilling Grasp",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "f8529bc73a2c85dc86fd6b2def14f15e956e366e0c7f13447117cafc44ef88a9",
    },
    Identity {
        id: "hell_mongrel",
        face_id: "hell_mongrel",
        name: "Hell Mongrel",
        cost: "{3}{B}",
        mana_value: 4,
        types: &["Creature", "Nightmare", "Dog"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(3),
        fingerprint: "e01e387aa44c8061591276fede896dca26b7f5b1a85041066e2e222d80320d27",
    },
    Identity {
        id: "markov_baron",
        face_id: "markov_baron",
        name: "Markov Baron",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Creature", "Vampire", "Noble"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "4c9c5032764c6216e32960719ffa80e577df8f0123ab932ac955c2d1075f5edb",
    },
    Identity {
        id: "murderous_compulsion",
        face_id: "murderous_compulsion",
        name: "Murderous Compulsion",
        cost: "{1}{B}",
        mana_value: 2,
        types: &["Sorcery"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "bfa3762993e5c1508d42543bdb7f877e452586b04e2e1970f621432e69bbf186",
    },
    Identity {
        id: "psychotic_haze",
        face_id: "psychotic_haze",
        name: "Psychotic Haze",
        cost: "{2}{B}{B}",
        mana_value: 4,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "e3836262f8696f3a5cb3bcb824ed86a7dd0f9d704da22550035e9f30789ab05b",
    },
    Identity {
        id: "revolutionist",
        face_id: "revolutionist",
        name: "Revolutionist",
        cost: "{5}{R}",
        mana_value: 6,
        types: &["Creature", "Human", "Wizard"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "655cbd6b95b4f6f54baf98d39206c01d7e93a2a65749eaec6290e9875328ecb4",
    },
    Identity {
        id: "terminal_agony",
        face_id: "terminal_agony",
        name: "Terminal Agony",
        cost: "{2}{B}{R}",
        mana_value: 4,
        types: &["Sorcery"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "5df2f64157f7839f1dc8dd630c7572f955fcf1d848ecb29d508e90712922036d",
    },
];

#[test]
fn q125_batch_identity_and_mana_values_match_the_pinned_bulk() {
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
fn q125_batch_fingerprints_match_the_pinned_oracle_text() {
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

fn assert_no_other_abilities(id: &str) {
    let f = face(id);
    assert!(
        f.triggered_abilities.is_empty(),
        "{id}: no unrelated triggers"
    );
    assert!(
        f.activated_abilities.is_empty(),
        "{id}: no unrelated activations"
    );
    assert!(f.static_abilities.is_empty(), "{id}: no unrelated statics");
    assert!(
        f.characteristic_defining_abilities.is_empty(),
        "{id}: no characteristic-defining ability"
    );
}

#[test]
fn q125_cantrip_payload_composition_and_payloads_match_the_printed_cards() {
    let [SpellEffectKind::DamageTarget { amount, target }, SpellEffectKind::DamageTarget {
        amount: second_amount,
        target: second_target,
    }, SpellEffectKind::Draw { count, .. }] = face("cunning_strike").spell_effect.as_slice()
    else {
        panic!("cunning_strike: creature damage, player-or-planeswalker damage, draw");
    };
    assert_eq!(*amount, Amount::Fixed(2));
    assert_eq!(*second_amount, Amount::Fixed(2));
    assert_eq!(target.kind, TargetKind::Creature);
    let branches = second_target
        .any_of
        .as_ref()
        .expect("cunning_strike: player-or-planeswalker disjunction");
    assert_eq!(branches.len(), 2);
    assert_eq!(branches[0].kind, TargetKind::AnyPlayer);
    assert_eq!(branches[1].kind, TargetKind::AnyPermanent);
    assert_eq!(
        branches[1].permanent_types,
        [PermanentTypeFilter::Planeswalker]
    );
    assert_eq!(*count, Amount::Fixed(1));
    let targeting = face("cunning_strike").targeting.as_ref().expect("targets");
    assert_eq!(targeting.groups.len(), 2);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
    assert_eq!(targeting.groups[0].effect_indices, [0]);
    assert_eq!((targeting.groups[1].min, targeting.groups[1].max), (1, 1));
    assert_eq!(targeting.groups[1].effect_indices, [1]);
    assert_no_other_abilities("cunning_strike");

    let [SpellEffectKind::CounterTargetSpell {
        spell_filter,
        unless_controller_pays,
        ..
    }, SpellEffectKind::Draw { count, .. }] = face("disrupt").spell_effect.as_slice()
    else {
        panic!("disrupt: soft counter then draw");
    };
    assert_eq!(
        spell_filter.card_type,
        Some(CardTypeFilter::InstantOrSorcery),
        "disrupt: instant or sorcery spells only"
    );
    assert_eq!(*unless_controller_pays, Some(Amount::Fixed(1)));
    assert_eq!(*count, Amount::Fixed(1));
    assert!(face("disrupt").targeting.is_none());
    assert_no_other_abilities("disrupt");

    let [SpellEffectKind::DamageTargets {
        amount,
        division,
        extra_mana_per_target,
        ..
    }, SpellEffectKind::Draw { count, .. }] = face("electrolyze").spell_effect.as_slice()
    else {
        panic!("electrolyze: divided damage then draw");
    };
    assert_eq!(*amount, Amount::Fixed(2));
    assert_eq!(*division, DamageDivision::ChooseAtCast);
    assert_eq!(*extra_mana_per_target, 0);
    assert_eq!(*count, Amount::Fixed(1));
    let targeting = face("electrolyze").targeting.as_ref().expect("targets");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 2));
    assert_eq!(targeting.groups[0].effect_indices, [0]);
    assert_no_other_abilities("electrolyze");

    let [SpellEffectKind::DamageAll { amount, kind, .. }, SpellEffectKind::Draw { count, .. }] =
        face("shake_the_foundations").spell_effect.as_slice()
    else {
        panic!("shake_the_foundations: nonflying sweep then draw");
    };
    assert_eq!(*amount, Amount::Fixed(1));
    assert_eq!(kind.kind, TargetKind::Creature);
    assert_eq!(kind.excluded_keywords, [Keyword::Flying]);
    assert_eq!(*count, Amount::Fixed(1));
    assert!(face("shake_the_foundations").targeting.is_none());
    assert_no_other_abilities("shake_the_foundations");
}

fn landcycling(f: &CardFace, index: usize, printed: &str) {
    let ability = &f.activated_abilities[index];
    assert_eq!(
        ability.source_zone,
        tricerules_cards::AbilitySourceZone::Hand
    );
    assert_eq!(
        ability.costs,
        [AbilityCost::Mana(cost(printed)), AbilityCost::DiscardSelf],
        "printed basic-landcycling cost {printed}"
    );
    let [SpellEffectKind::SearchLibrary {
        filter,
        reveal,
        optional,
        count,
        shuffle,
        destination,
        ..
    }] = ability.effect.as_slice()
    else {
        panic!("basic landcycling: one search effect");
    };
    assert_eq!(*count, 1);
    assert!(!*optional);
    assert!(*shuffle);
    assert!(*reveal);
    assert_eq!(
        *destination,
        tricerules_cards::primitives::SearchDestination::Hand
    );
    let filter = filter.as_ref().expect("basic land filter");
    assert_eq!(filter.card_type, Some(CardTypeFilter::BasicLand));
}

#[test]
fn q125_landcycling_permanents_map_landcycling_and_their_riders() {
    let barrens = face("ash_barrens");
    assert_eq!(barrens.types, ["Land"]);
    let mana_ability = &barrens.activated_abilities[0];
    assert_eq!(mana_ability.costs, [AbilityCost::Tap]);
    assert!(matches!(
        mana_ability.effect.as_slice(),
        [SpellEffectKind::ProduceMana { .. }]
    ));
    landcycling(barrens, 1, "{1}");

    let borg = face("free_borg_revolutionaries");
    assert_eq!(
        (borg.power, borg.toughness),
        (Some(4), Some(5)),
        "printed 4/5 body"
    );
    let trigger = &borg.triggered_abilities[0];
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::PumpAll {
            filter,
            power: 1,
            toughness: 1,
            ..
        }] if filter.controller == Some(CreatureScopeController::YouControl)
    ));
    landcycling(borg, 0, "{2}");

    let witness = face("undulating_witness");
    assert_eq!(witness.keywords, [Keyword::Flying]);
    let pump = &witness.activated_abilities[0];
    assert_eq!(pump.costs, [AbilityCost::Mana(cost("{2}"))]);
    assert!(matches!(
        pump.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: -1,
            subject: EffectSubject::Source,
            ..
        }]
    ));
    landcycling(witness, 1, "{2}");
}

fn madness(f: &CardFace, index: usize, printed: &str) {
    let ability = &f.static_abilities[index];
    assert!(
        matches!(
            &ability.definition,
            StaticAbilityDef::Madness { cost: actual } if *actual == cost(printed)
        ),
        "printed Madness {printed}"
    );
}

#[test]
fn q125_madness_remainder_maps_madness_and_their_payloads() {
    assert!(matches!(
        face("biting_rain").spell_effect.as_slice(),
        [SpellEffectKind::PumpAll {
            filter,
            power: -2,
            toughness: -2,
            ..
        }] if filter.controller.is_none()
    ));
    madness(face("biting_rain"), 0, "{2}{B}");

    assert!(matches!(
        face("broken_concentration").spell_effect.as_slice(),
        [SpellEffectKind::CounterTargetSpell { .. }]
    ));
    madness(face("broken_concentration"), 0, "{3}{U}");

    let grasp = face("chilling_grasp");
    assert!(matches!(
        grasp.spell_effect.as_slice(),
        [
            SpellEffectKind::Tap {
                subject: EffectSubject::Chosen(filter)
            },
            SpellEffectKind::SkipNextUntap { .. }
        ] if filter.kind == TargetKind::Creature
    ));
    let targeting = grasp.targeting.as_ref().expect("up to two targets");
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (0, 2));
    assert_eq!(targeting.groups[0].effect_indices, [0, 1]);
    madness(grasp, 0, "{3}{U}");

    let mongrel = face("hell_mongrel");
    let pump = &mongrel.activated_abilities[0];
    assert_eq!(pump.costs, [AbilityCost::Discard]);
    assert!(matches!(
        pump.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 1,
            subject: EffectSubject::Source,
            ..
        }]
    ));
    madness(mongrel, 0, "{2}{B}");

    let baron = face("markov_baron");
    assert_eq!(baron.keywords, [Keyword::Convoke, Keyword::Lifelink]);
    let anthem = &baron.static_abilities[0];
    assert!(matches!(
        &anthem.definition,
        StaticAbilityDef::AnthemPt {
            filter,
            delta_power: 1,
            delta_toughness: 1,
            ..
        } if filter.exclude_self
            && filter.controller == Some(CreatureScopeController::YouControl)
            && filter.matching.required_subtypes == ["Vampire"]
    ));
    madness(baron, 1, "{2}{B}");

    let compulsion = face("murderous_compulsion");
    assert!(matches!(
        compulsion.spell_effect.as_slice(),
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter)
        }] if filter.kind == TargetKind::Creature && filter.tapped == Some(true)
    ));
    madness(compulsion, 0, "{1}{B}");

    let haze = face("psychotic_haze");
    assert!(matches!(
        haze.spell_effect.as_slice(),
        [
            SpellEffectKind::DamageAll {
                amount: Amount::Fixed(1),
                ..
            },
            SpellEffectKind::DamagePlayer {
                amount: Amount::Fixed(1),
                who: PlayerRecipient::EachPlayer,
            }
        ]
    ));
    madness(haze, 0, "{1}{B}");

    let revolutionist = face("revolutionist");
    let trigger = &revolutionist.triggered_abilities[0];
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::MoveGraveyardCards { filter, destination, .. }]
            if *destination == GraveyardDestination::Hand
                && filter
                    .card
                    .as_ref()
                    .and_then(|card| card.card_type)
                    == Some(CardTypeFilter::InstantOrSorcery)
    ));
    madness(revolutionist, 0, "{3}{R}");

    let agony = face("terminal_agony");
    assert!(matches!(
        agony.spell_effect.as_slice(),
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter)
        }] if filter.kind == TargetKind::Creature
    ));
    madness(agony, 0, "{B}{R}");
}
