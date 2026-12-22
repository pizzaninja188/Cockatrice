//! Registry conformance for the queue-v137 three-family batch:
//!
//! * `q137-01-etb-optional-tap`: Leonin Snarecaster, Niblis of the Mist, Somnomancer;
//! * `q137-02-dies-opponent-discard`: Elvish Doomsayer, Noxious Toad, Screeching Buzzard;
//! * `q137-03-dies-mass-pump`: Death's-Head Buzzard, Havoc Demon, Plague Dogs.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CreatureScopeFilter, DiscardQuantity, EffectSubject, Keyword,
    ObjectFilter, PlayerRecipient, SpellEffectKind, TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, CardDefinition, CardFace, Layout, ManaCost};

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
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "leonin_snarecaster",
        name: "Leonin Snarecaster",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Creature", "Cat", "Soldier"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "f962fe07b4df3d1a7846f52080f581812b8517191477faded6cd69e800767d32",
    },
    Identity {
        id: "niblis_of_the_mist",
        name: "Niblis of the Mist",
        cost: "{2}{W}",
        mana_value: 3,
        types: &["Creature", "Spirit"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[Keyword::Flying],
        fingerprint: "8783340a2ed2b90c7347de1df0c908ca445d6e392f06fb9cdbfa6511f76979a0",
    },
    Identity {
        id: "somnomancer",
        name: "Somnomancer",
        cost: "{1}{W/U}",
        mana_value: 2,
        types: &["Creature", "Kithkin", "Wizard"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "f962fe07b4df3d1a7846f52080f581812b8517191477faded6cd69e800767d32",
    },
    Identity {
        id: "elvish_doomsayer",
        name: "Elvish Doomsayer",
        cost: "{1}{B}",
        mana_value: 2,
        types: &["Creature", "Elf", "Shaman"],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "15221252f6f7c648a4773931bab523193713421451700c5fa3daa2df03487e72",
    },
    Identity {
        id: "noxious_toad",
        name: "Noxious Toad",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Creature", "Frog"],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "15221252f6f7c648a4773931bab523193713421451700c5fa3daa2df03487e72",
    },
    Identity {
        id: "screeching_buzzard",
        name: "Screeching Buzzard",
        cost: "{3}{B}",
        mana_value: 4,
        types: &["Creature", "Bird"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Flying],
        fingerprint: "565eb583ad2e1d427c1a7afd59a271a87e5cdce25a560f7e1efa204b35efeb79",
    },
    Identity {
        id: "deaths-head_buzzard",
        name: "Death's-Head Buzzard",
        cost: "{1}{B}{B}",
        mana_value: 3,
        types: &["Creature", "Bird"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[Keyword::Flying],
        fingerprint: "ba2c9135c5354fed5459fd9586b6cf46b01ff17d816cb678101547a37a82d135",
    },
    Identity {
        id: "havoc_demon",
        name: "Havoc Demon",
        cost: "{5}{B}{B}",
        mana_value: 7,
        types: &["Creature", "Demon"],
        power: Some(5),
        toughness: Some(5),
        keywords: &[Keyword::Flying],
        fingerprint: "0c3ac536ce49c717a406bb72cca5a5040dfb0e484e0318b54e26631bc151de50",
    },
    Identity {
        id: "plague_dogs",
        name: "Plague Dogs",
        cost: "{4}{B}",
        mana_value: 5,
        types: &["Creature", "Phyrexian", "Zombie", "Dog"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "45094d6f472d0fde7fea0638926c997abddb4941855ffd37837951d2df585f63",
    },
];

#[test]
fn q137_batch_identity_matches_the_pinned_bulk() {
    for expected in CARDS {
        let id = expected.id;
        let definition = definition(id);
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, expected.name);
        assert_eq!(registry::global().id_for_name(expected.name), Some(id));
        let card = face(id);
        assert_eq!(card.face_id.as_str(), id.replace('-', "_"), "{id}");
        assert_eq!(card.mana_cost.to_string(), expected.cost, "{id}");
        assert_eq!(card.mana_cost.mana_value(), expected.mana_value, "{id}");
        assert_eq!(card.types, expected.types, "{id}");
        assert_eq!(card.power, expected.power, "{id}");
        assert_eq!(card.toughness, expected.toughness, "{id}");
        assert_eq!(card.keywords, expected.keywords, "{id}");
        assert!(card.static_abilities.is_empty(), "{id}");
        assert!(card.spell_effect.is_empty(), "{id}");
    }
}

#[test]
fn q137_batch_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for expected in CARDS {
        let id = expected.id;
        let row = fingerprints
            .lines()
            .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}: fingerprint row shape");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], expected.name);
        assert_eq!(fields[2], id.replace('-', "_"));
        assert_eq!(fields[3], expected.name);
        assert_eq!(
            fields[4], expected.fingerprint,
            "fingerprint drift for {id}"
        );
    }
}

#[test]
fn q137_etb_optional_tap_matches_the_printed_optional_tap_trigger() {
    for id in ["leonin_snarecaster", "niblis_of_the_mist", "somnomancer"] {
        let card = face(id);
        assert_eq!(card.activated_abilities.len(), 0, "{id}");
        assert_eq!(card.triggered_abilities.len(), 1, "{id}");
        let ability = &card.triggered_abilities[0];
        assert_eq!(
            ability.trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{id}"
        );
        assert!(ability.may, "{id}: printed 'you may'");
        assert!(ability.intervening_if.is_none(), "{id}");
        assert_eq!(
            ability.effect,
            [SpellEffectKind::Tap {
                subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                    kind: TargetKind::Creature,
                    ..ObjectFilter::default()
                })),
            }],
            "{id}: exactly one target creature is tapped"
        );
        let targeting = ability.targeting.as_ref().expect("targeting");
        assert_eq!(targeting.groups.len(), 1, "{id}");
        let group = &targeting.groups[0];
        assert_eq!((group.min, group.max), (1, 1), "{id}");
        assert_eq!(group.effect_indices, [0], "{id}");
        assert!(group.relation.is_none(), "{id}");
        assert!(!group.controlled_by_chooser, "{id}");
    }
}

#[test]
fn q137_dies_opponent_discard_matches_the_printed_dies_trigger() {
    for id in ["elvish_doomsayer", "noxious_toad", "screeching_buzzard"] {
        let card = face(id);
        assert_eq!(card.activated_abilities.len(), 0, "{id}");
        assert_eq!(card.triggered_abilities.len(), 1, "{id}");
        let ability = &card.triggered_abilities[0];
        assert_eq!(ability.trigger, TriggerCondition::WhenSelfDies, "{id}");
        assert!(!ability.may, "{id}");
        assert!(ability.intervening_if.is_none(), "{id}");
        assert!(ability.targeting.is_none(), "{id}: untargeted");
        assert_eq!(
            ability.effect,
            [SpellEffectKind::Discard {
                who: PlayerRecipient::EachOpponent,
                quantity: DiscardQuantity::Exact(1),
            }],
            "{id}: each opponent discards exactly one card"
        );
    }
}

#[test]
fn q137_dies_mass_pump_matches_the_printed_dies_trigger() {
    for (id, shrink) in [
        ("deaths-head_buzzard", (-1, -1)),
        ("havoc_demon", (-5, -5)),
        ("plague_dogs", (-1, -1)),
    ] {
        let card = face(id);
        assert_eq!(card.triggered_abilities.len(), 1, "{id}");
        if id != "plague_dogs" {
            assert_eq!(card.activated_abilities.len(), 0, "{id}");
        }
        let ability = &card.triggered_abilities[0];
        assert_eq!(ability.trigger, TriggerCondition::WhenSelfDies, "{id}");
        assert!(!ability.may, "{id}");
        assert!(ability.intervening_if.is_none(), "{id}");
        assert!(ability.targeting.is_none(), "{id}: untargeted");
        assert_eq!(
            ability.effect,
            [SpellEffectKind::PumpAll {
                filter: CreatureScopeFilter::default(),
                power: shrink.0,
                toughness: shrink.1,
                scale: None,
            }],
            "{id}: every creature gets the printed shrink"
        );
    }

    let dogs = face("plague_dogs");
    assert_eq!(dogs.activated_abilities.len(), 1, "plague_dogs");
    let ability = &dogs.activated_abilities[0];
    assert_eq!(
        ability.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{2}").expect("printed mana cost")),
            AbilityCost::SacrificeSelf,
        ],
        "plague_dogs: printed {{2}} and sacrifice this creature"
    );
    assert_eq!(
        ability.effect,
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }],
        "plague_dogs: draw exactly one card"
    );
    assert!(ability.targeting.is_none(), "plague_dogs");
}
