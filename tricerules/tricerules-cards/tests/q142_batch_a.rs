//! Registry conformance for the queue-v142 three-family batch:
//!
//! * `q142-01-pay-life-regenerate`: Deepwood Ghoul, Marrow Bats, Mischievous Poltergeist;
//! * `q142-02-etb-sacrifice`: Accursed Centaur, Kjeldoran Dead, Spined Fluke;
//! * `q142-03-damage-self`: Char, Psionic Blast, Orcish Cannonade.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, EffectSubject, ObjectFilter, PlayerRecipient, SacrificeRestriction,
    SpellEffectKind, TargetKind, TriggerCondition,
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
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    // q142-01 pay-life regeneration
    Identity {
        id: "deepwood_ghoul",
        name: "Deepwood Ghoul",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Creature", "Zombie"],
        power: 2,
        toughness: 1,
        fingerprint: "03a7a7f7327cd20c4501c08b0f7bd8d64cdaa1274b810a4e48214671b638dace",
    },
    Identity {
        id: "marrow_bats",
        name: "Marrow Bats",
        cost: "{4}{B}",
        mana_value: 5,
        types: &["Creature", "Bat", "Skeleton"],
        power: 4,
        toughness: 1,
        fingerprint: "b0becd6db619c21ae1ca7986d434ab8235088f03a343b1b327f42d404a424af4",
    },
    Identity {
        id: "mischievous_poltergeist",
        name: "Mischievous Poltergeist",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Creature", "Spirit"],
        power: 1,
        toughness: 1,
        fingerprint: "73b4c349f338baa657afe0817ea187f79f8943bc0cfa5168070ee0feafa364b9",
    },
    // q142-02 entry sacrifice
    Identity {
        id: "accursed_centaur",
        name: "Accursed Centaur",
        cost: "{B}",
        mana_value: 1,
        types: &["Creature", "Zombie", "Centaur"],
        power: 2,
        toughness: 2,
        fingerprint: "1fbcffa3c95ec6ff1a27aa5f5ef0a060a9dcd6549f4139a0aa3280c445f6fb43",
    },
    Identity {
        id: "kjeldoran_dead",
        name: "Kjeldoran Dead",
        cost: "{B}",
        mana_value: 1,
        types: &["Creature", "Skeleton"],
        power: 3,
        toughness: 1,
        fingerprint: "ea5c7f7cd645e9e9873e83e3ee17f1277d8b1e5baf078f85698bc8313f49261c",
    },
    Identity {
        id: "spined_fluke",
        name: "Spined Fluke",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Creature", "Worm", "Horror"],
        power: 5,
        toughness: 1,
        fingerprint: "ea5c7f7cd645e9e9873e83e3ee17f1277d8b1e5baf078f85698bc8313f49261c",
    },
    // q142-03 damage with a self-damage rider
    Identity {
        id: "char",
        name: "Char",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Instant"],
        power: 0,
        toughness: 0,
        fingerprint: "04727133edc964c55270b3d8c81ed5d7f2cd2ea1c07b5602ba9d929072e34e5a",
    },
    Identity {
        id: "psionic_blast",
        name: "Psionic Blast",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Instant"],
        power: 0,
        toughness: 0,
        fingerprint: "3cf653f55254288ea772b79df31d17677813efc209b9cb05f73817ab2ab39b65",
    },
    Identity {
        id: "orcish_cannonade",
        name: "Orcish Cannonade",
        cost: "{1}{R}{R}",
        mana_value: 3,
        types: &["Instant"],
        power: 0,
        toughness: 0,
        fingerprint: "42bb936a762db1011924cade25d2ac0831cf9ffafc36965cf2ea19be5a239993",
    },
];

#[test]
fn q142_batch_identity_matches_the_pinned_bulk() {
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
        if expected.power == 0 && expected.toughness == 0 {
            assert_eq!(card.power, None, "{}: no printed power", expected.id);
            assert_eq!(
                card.toughness, None,
                "{}: no printed toughness",
                expected.id
            );
        } else {
            assert_eq!(
                card.power,
                Some(expected.power),
                "{}: printed power",
                expected.id
            );
            assert_eq!(
                card.toughness,
                Some(expected.toughness),
                "{}: printed toughness",
                expected.id
            );
        }
    }
}

#[test]
fn q142_batch_fingerprints_match_the_pinned_oracle_text() {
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

const PAY_LIFE: &[(&str, u32, bool)] = &[
    ("deepwood_ghoul", 2, false),
    ("marrow_bats", 4, true),
    ("mischievous_poltergeist", 1, true),
];

#[test]
fn q142_pay_life_cards_match_the_printed_activation_and_keywords() {
    for (id, life, flying) in PAY_LIFE {
        let card = face(id);
        let [ability] = card.activated_abilities.as_slice() else {
            panic!(
                "{id}: exactly one activated ability, got {:?}",
                card.activated_abilities
            );
        };
        assert_eq!(
            ability.ability_id.as_str(),
            "activated_01",
            "{id}: stable id"
        );
        assert_eq!(
            ability.costs,
            vec![AbilityCost::PayLife { amount: *life }],
            "{id}: printed life cost"
        );
        assert_eq!(
            ability.effect,
            vec![SpellEffectKind::Regenerate {
                subject: EffectSubject::Source,
            }],
            "{id}: regenerates its own source"
        );
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![if *flying { 2 } else { 1 }]),
            "{id}: the ability maps to its printed line"
        );
        assert_eq!(
            card.keywords.contains(&Keyword::Flying),
            *flying,
            "{id}: printed flying"
        );
    }
}

const ENTRY_SACRIFICE: &[(&str, bool)] = &[
    ("accursed_centaur", false),
    ("kjeldoran_dead", true),
    ("spined_fluke", true),
];

#[test]
fn q142_entry_sacrifice_cards_match_the_printed_trigger_and_regeneration() {
    for (id, regenerates) in ENTRY_SACRIFICE {
        let card = face(id);
        let [trigger] = card.triggered_abilities.as_slice() else {
            panic!(
                "{id}: exactly one triggered ability, got {:?}",
                card.triggered_abilities
            );
        };
        assert_eq!(
            trigger.trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{id}: printed entry trigger"
        );
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{id}: the trigger maps to the first printed line"
        );
        let [SpellEffectKind::ChooseAndSacrifice {
            players,
            count,
            filter,
            restriction,
            optional: false,
        }] = trigger.effect.as_slice()
        else {
            panic!(
                "{id}: one controller sacrifice effect, got {:?}",
                trigger.effect
            );
        };
        assert_eq!(*players, PlayerRecipient::Controller, "{id}: you choose");
        assert_eq!(*count, 1, "{id}: one creature");
        assert_eq!(
            filter,
            &ObjectFilter::default_creature(),
            "{id}: exactly any creature, with no extra filter"
        );
        assert_eq!(
            *restriction,
            SacrificeRestriction::None,
            "{id}: no relative-power restriction"
        );

        if *regenerates {
            let [ability] = card.activated_abilities.as_slice() else {
                panic!("{id}: exactly one activated ability");
            };
            assert_eq!(
                ability.costs,
                vec![AbilityCost::Mana(cost("{B}"))],
                "{id}: printed {{B}} regeneration"
            );
            assert_eq!(
                ability.effect,
                vec![SpellEffectKind::Regenerate {
                    subject: EffectSubject::Source,
                }],
                "{id}: regenerates its own source"
            );
            assert_eq!(
                ability.presentation,
                AbilityPresentation::OracleLines(vec![2]),
                "{id}: regeneration is the second printed line"
            );
        } else {
            assert!(
                card.activated_abilities.is_empty(),
                "{id}: no activated ability"
            );
        }
    }
}

struct DamageCase {
    id: &'static str,
    damage: u32,
    self_damage: u32,
    draws: bool,
}

const DAMAGE_SELF: &[DamageCase] = &[
    DamageCase {
        id: "char",
        damage: 4,
        self_damage: 2,
        draws: false,
    },
    DamageCase {
        id: "psionic_blast",
        damage: 4,
        self_damage: 2,
        draws: false,
    },
    DamageCase {
        id: "orcish_cannonade",
        damage: 2,
        self_damage: 3,
        draws: true,
    },
];

#[test]
fn q142_damage_self_cards_match_the_printed_damage_and_draw_rider() {
    for case in DAMAGE_SELF {
        let card = face(case.id);
        let [SpellEffectKind::DamageTarget { amount, target }, SpellEffectKind::DamagePlayer {
            amount: self_amount,
            who,
        }, rest @ ..] = card.spell_effect.as_slice()
        else {
            panic!(
                "{}: damage then self-damage, got {:?}",
                case.id, card.spell_effect
            );
        };
        assert_eq!(
            amount,
            &Amount::Fixed(case.damage),
            "{}: printed damage",
            case.id
        );
        assert_eq!(
            target.kind,
            TargetKind::AnyTarget,
            "{}: any target",
            case.id
        );
        assert_eq!(
            self_amount,
            &Amount::Fixed(case.self_damage),
            "{}: printed self-damage",
            case.id
        );
        assert_eq!(*who, PlayerRecipient::Controller, "{}: to you", case.id);
        if case.draws {
            assert_eq!(
                rest,
                [SpellEffectKind::Draw {
                    who: PlayerRecipient::Controller,
                    count: Amount::Fixed(1),
                }],
                "{}: printed draw rider",
                case.id
            );
        } else {
            assert!(rest.is_empty(), "{}: no rider", case.id);
        }
    }
}
