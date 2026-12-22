#![allow(unused_imports)]
//! Registry conformance for the queue-v128 three-family batch:
//!
//! * `q128-01-mana-ability-cohort`: Heart Warden, Maraleaf Pixie, Salvaged Manaworker,
//!   Worn Powerstone;
//! * `q128-02-flying-pump`: Battlefield Percher, Mistwalker, Thunder Wall;
//! * `q128-03-menace-riders`: Insolent Neonate, The Mary Janes, Unwilling Ingredient.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, ActivationLimit, Amount, CountExpression, EffectSubject, EntersTappedAffected,
    Keyword, LifeAmount, ManaAmount, RelativePlayerSet, SpellCostModifier, SpellEffectKind,
    StaticAbilityDef,
};
use tricerules_cards::AbilitySourceZone;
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
        id: "heart_warden",
        face_id: "heart_warden",
        name: "Heart Warden",
        cost: "{1}{G}",
        mana_value: 2,
        types: &["Creature", "Elf", "Druid"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "6ff4064fd7825ed0af0a968039fdd677721139002af861f411d9dca4fdb24ed1",
    },
    Identity {
        id: "maraleaf_pixie",
        face_id: "maraleaf_pixie",
        name: "Maraleaf Pixie",
        cost: "{G}{U}",
        mana_value: 2,
        types: &["Creature", "Faerie"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "99c15c2a56cfc28d96d73b496d82be3a30200f4a2310e8a51b6b521a6b94ff6a",
    },
    Identity {
        id: "salvaged_manaworker",
        face_id: "salvaged_manaworker",
        name: "Salvaged Manaworker",
        cost: "{2}",
        mana_value: 2,
        types: &["Artifact", "Creature", "Construct"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(3),
        fingerprint: "842df181586922151936cde326768bdd0cb80b66967ff5de8ccf5c8ea5a40d68",
    },
    Identity {
        id: "worn_powerstone",
        face_id: "worn_powerstone",
        name: "Worn Powerstone",
        cost: "{3}",
        mana_value: 3,
        types: &["Artifact"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "34556c466fed91e01df8e4fbf17d899bc14e37e093cde8cb577ccfde1a7617d1",
    },
    Identity {
        id: "battlefield_percher",
        face_id: "battlefield_percher",
        name: "Battlefield Percher",
        cost: "{3}{B}{B}",
        mana_value: 5,
        types: &["Creature", "Bird"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "0599a0f737f91fac4714f5272d42d39f675ea213247fde5c3f7aec3860365942",
    },
    Identity {
        id: "mistwalker",
        face_id: "mistwalker",
        name: "Mistwalker",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Creature", "Shapeshifter"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(4),
        fingerprint: "6da15dd57ed90a703c2a9e330b2f0abfa8e7cf7d7296d7a40f29857867bc1e7e",
    },
    Identity {
        id: "thunder_wall",
        face_id: "thunder_wall",
        name: "Thunder Wall",
        cost: "{1}{U}{U}",
        mana_value: 3,
        types: &["Creature", "Wall"],
        supertypes: &[],
        power: Some(0),
        toughness: Some(2),
        fingerprint: "e0ac40f5501fdb439a2d6c0ad3e8da7c5cefb74875baf788c563e189d6514d4c",
    },
    Identity {
        id: "insolent_neonate",
        face_id: "insolent_neonate",
        name: "Insolent Neonate",
        cost: "{R}",
        mana_value: 1,
        types: &["Creature", "Vampire"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "297f280a3c453b5251c9323bb9b7310145885c69027a3d3de7a5235d74b495a6",
    },
    Identity {
        id: "the_mary_janes",
        face_id: "the_mary_janes",
        name: "The Mary Janes",
        cost: "{3}{R}",
        mana_value: 4,
        types: &["Creature", "Human", "Bard", "Performer"],
        supertypes: &["Legendary"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "0730c153b0ec878ccfa6172124c56da3749feb042c70ebffa2f4935f0e60f13b",
    },
    Identity {
        id: "unwilling_ingredient",
        face_id: "unwilling_ingredient",
        name: "Unwilling Ingredient",
        cost: "{B}",
        mana_value: 1,
        types: &["Creature", "Frog"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "d139ad3bc431792060cbd07a88e6fce19eef740f6d36f0bbcc0064cefe0b3abb",
    },
];

fn option_mask(amount: &ManaAmount) -> [u32; 6] {
    [amount.w, amount.u, amount.b, amount.r, amount.g, amount.c]
}

#[test]
fn q128_batch_identity_matches_the_pinned_bulk() {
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
fn q128_batch_fingerprints_match_the_pinned_oracle_text() {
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
fn q128_mana_cohort_matches_the_printed_mana_shapes() {
    let warden = face("heart_warden");
    assert_eq!(warden.activated_abilities.len(), 2);
    assert_eq!(warden.activated_abilities[0].costs, [AbilityCost::Tap]);
    assert!(matches!(
        warden.activated_abilities[0].effect.as_slice(),
        [SpellEffectKind::ProduceMana { options, .. }]
            if options.len() == 1 && option_mask(&options[0]) == [0, 0, 0, 0, 1, 0]
    ));
    assert_eq!(
        warden.activated_abilities[1].costs,
        [AbilityCost::Mana(cost("{2}")), AbilityCost::SacrificeSelf]
    );
    assert!(matches!(
        warden.activated_abilities[1].effect.as_slice(),
        [SpellEffectKind::Draw {
            who: tricerules_cards::primitives::PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    ));

    let pixie = face("maraleaf_pixie");
    assert_eq!(pixie.keywords, [Keyword::Flying]);
    assert_eq!(pixie.activated_abilities.len(), 1);
    assert_eq!(pixie.activated_abilities[0].costs, [AbilityCost::Tap]);
    assert!(matches!(
        pixie.activated_abilities[0].effect.as_slice(),
        [SpellEffectKind::ProduceMana { options, .. }]
            if options.len() == 2
                && option_mask(&options[0]) == [0, 0, 0, 0, 1, 0]
                && option_mask(&options[1]) == [0, 1, 0, 0, 0, 0]
    ));

    let worker = face("salvaged_manaworker");
    assert_eq!(worker.activated_abilities.len(), 1);
    assert_eq!(
        worker.activated_abilities[0].costs,
        [AbilityCost::Mana(cost("{1}"))]
    );
    assert_eq!(
        worker.activated_abilities[0].activation_limit,
        Some(ActivationLimit::PerTurn { max_activations: 1 })
    );
    assert!(matches!(
        worker.activated_abilities[0].effect.as_slice(),
        [SpellEffectKind::ProduceMana { options, .. }]
            if options.as_slice()
                == [
                    ManaAmount { w: 1, ..Default::default() },
                    ManaAmount { u: 1, ..Default::default() },
                    ManaAmount { b: 1, ..Default::default() },
                    ManaAmount { r: 1, ..Default::default() },
                    ManaAmount { g: 1, ..Default::default() },
                ]
    ));

    let stone = face("worn_powerstone");
    assert_eq!(stone.activated_abilities.len(), 1);
    assert_eq!(stone.activated_abilities[0].costs, [AbilityCost::Tap]);
    assert!(matches!(
        stone.activated_abilities[0].effect.as_slice(),
        [SpellEffectKind::ProduceMana { options, .. }]
            if options.len() == 1 && option_mask(&options[0]) == [0, 0, 0, 0, 0, 2]
    ));
    assert!(matches!(
        stone.static_abilities.as_slice(),
        [ability] if matches!(
            ability.definition,
            StaticAbilityDef::EntersTapped {
                affected: EntersTappedAffected::Self_,
                ..
            }
        )
    ));
}

#[test]
fn q128_flying_pump_matches_the_printed_shapes() {
    for (id, power, toughness) in [
        ("battlefield_percher", 1i32, 1i32),
        ("mistwalker", 1, -1),
        ("thunder_wall", 1, 1),
    ] {
        let card = face(id);
        assert!(
            card.keywords.contains(&Keyword::Flying),
            "{id}: printed flying"
        );
        let pump = card
            .activated_abilities
            .last()
            .unwrap_or_else(|| panic!("{id}: pump"));
        assert!(matches!(
            pump.effect.as_slice(),
            [SpellEffectKind::PumpTarget {
                power: actual_power,
                toughness: actual_toughness,
                subject: EffectSubject::Source,
                ..
            }] if *actual_power == power && *actual_toughness == toughness
        ));
    }

    let percher = face("battlefield_percher");
    assert!(matches!(
        percher.static_abilities.as_slice(),
        [ability] if matches!(
            &ability.definition,
            StaticAbilityDef::SelfCombatRestriction { restriction, .. }
                if restriction.cant_block_creatures_matching.len() == 1
                    && restriction.cant_block_creatures_matching[0].excluded_keywords
                        == [Keyword::Flying]
        )
    ));
    assert!(percher.characteristic_defining_abilities.is_empty());

    let mist = face("mistwalker");
    assert!(matches!(
        mist.characteristic_defining_abilities.as_slice(),
        [ability] if ability.definition
            == tricerules_cards::CharacteristicDefiningAbility::Changeling
    ));

    let wall = face("thunder_wall");
    assert_eq!(wall.keywords, [Keyword::Defender, Keyword::Flying]);
}

#[test]
fn q128_menace_riders_match_the_printed_shapes() {
    let neonate = face("insolent_neonate");
    assert_eq!(neonate.keywords, [Keyword::Menace]);
    assert_eq!(
        neonate.activated_abilities[0].costs,
        [AbilityCost::Discard, AbilityCost::SacrificeSelf]
    );
    assert!(matches!(
        neonate.activated_abilities[0].effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    ));

    let mary = face("the_mary_janes");
    assert_eq!(mary.keywords, [Keyword::Menace]);
    assert_eq!(
        mary.cost_modifiers,
        [SpellCostModifier::GenericReduction {
            amount: Amount::Count(CountExpression::DeclaredAttackers {
                players: RelativePlayerSet::All,
                filter: Default::default(),
            }),
        }]
    );

    let ingredient = face("unwilling_ingredient");
    assert_eq!(ingredient.keywords, [Keyword::Menace]);
    assert_eq!(
        ingredient.activated_abilities[0].source_zone,
        AbilitySourceZone::Graveyard
    );
    assert_eq!(
        ingredient.activated_abilities[0].costs,
        [AbilityCost::Mana(cost("{2}{B}")), AbilityCost::ExileSelf]
    );
    assert!(matches!(
        ingredient.activated_abilities[0].effect.as_slice(),
        [
            SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            },
            SpellEffectKind::LoseLife {
                amount: LifeAmount::Fixed(1),
                ..
            }
        ]
    ));
}
