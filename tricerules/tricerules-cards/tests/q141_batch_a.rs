//! Registry conformance for the queue-v141 three-family batch:
//!
//! * `q141-01-divided-damage`: Arc Lightning, Flames of the Firebrand, Magic Missile;
//! * `q141-02-graveyard-soft-counter`: Circular Logic, Countervailing Winds,
//!   Rakshasa's Disdain;
//! * `q141-03-cant-block-cantrip`: Demonic Dread, Renegade Tactics, Stun.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, Amount, CombatRestrictionScope, DamageDivision,
    SpellEffectKind, SpellKeyword, StaticAbilityDef, TargetKind,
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

fn cost(text: &str) -> ManaCost {
    ManaCost::parse(text).expect("printed mana cost")
}

struct Identity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    // q141-01 divided damage
    Identity {
        id: "arc_lightning",
        name: "Arc Lightning",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Sorcery"],
        fingerprint: "592b2b5fe3e671cca60dc801f9cc89d642a8b4eea86b24ef015b16e9737810f8",
    },
    Identity {
        id: "flames_of_the_firebrand",
        name: "Flames of the Firebrand",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Sorcery"],
        fingerprint: "9869aa9b148465d939c7f6d79dfd2075f677b68b0068cb0b09b06f47497826a0",
    },
    Identity {
        id: "magic_missile",
        name: "Magic Missile",
        cost: "{1}{R}{R}",
        mana_value: 3,
        types: &["Sorcery"],
        fingerprint: "1a5471a7b333edb9d17bc438f48b68420daf163db120408d8b9fd5b24917b220",
    },
    // q141-02 graveyard soft counters
    Identity {
        id: "circular_logic",
        name: "Circular Logic",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Instant"],
        fingerprint: "d37e8417ee5ec3977d896a881b1eb409ecb4e42a9bafc63d86fde3808aaffdd6",
    },
    Identity {
        id: "countervailing_winds",
        name: "Countervailing Winds",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Instant"],
        fingerprint: "cd30450be3c9e5f454bdf1f77c217886acb2761616a1f19c0a417d9733ab8e67",
    },
    Identity {
        id: "rakshasas_disdain",
        name: "Rakshasa's Disdain",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Instant"],
        fingerprint: "9fb3b1e41a42436d71dba663d97b7d6e07506724e5dbb3ffc01d7f098ae4b6a6",
    },
    // q141-03 single-target can't block
    Identity {
        id: "demonic_dread",
        name: "Demonic Dread",
        cost: "{1}{B}{R}",
        mana_value: 3,
        types: &["Sorcery"],
        fingerprint: "d15a4363f6c69e8049ba2b119c70efdfc3b5ebcac3854b8dbc47b7980b9cdafe",
    },
    Identity {
        id: "renegade_tactics",
        name: "Renegade Tactics",
        cost: "{R}",
        mana_value: 1,
        types: &["Sorcery"],
        fingerprint: "b3d3bbc305be41d9980afee25fd6c7b623b6459cd7cc31060a15a09fdf89069d",
    },
    Identity {
        id: "stun",
        name: "Stun",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Instant"],
        fingerprint: "b3d3bbc305be41d9980afee25fd6c7b623b6459cd7cc31060a15a09fdf89069d",
    },
];

#[test]
fn q141_batch_identity_matches_the_pinned_bulk() {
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
        assert_eq!(card.power, None, "{}: no printed power", expected.id);
        assert_eq!(
            card.toughness, None,
            "{}: no printed toughness",
            expected.id
        );
    }
}

#[test]
fn q141_batch_fingerprints_match_the_pinned_oracle_text() {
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

const DIVIDED: &[(&str, u32, u32, u32)] = &[
    ("arc_lightning", 3, 1, 3),
    ("flames_of_the_firebrand", 3, 1, 3),
    ("magic_missile", 3, 1, 3),
];

#[test]
fn q141_divided_spells_match_the_printed_amount_and_target_cap() {
    for (id, amount, min, max) in DIVIDED {
        let card = face(id);
        let [SpellEffectKind::DamageTargets {
            amount: effect_amount,
            target,
            division,
            extra_mana_per_target,
        }] = card.spell_effect.as_slice()
        else {
            panic!(
                "{id}: exactly one divided-damage instruction, got {:?}",
                card.spell_effect
            );
        };
        assert_eq!(
            effect_amount,
            &Amount::Fixed(*amount),
            "{id}: printed fixed damage"
        );
        assert_eq!(
            division,
            &DamageDivision::ChooseAtCast,
            "{id}: division is announced at cast"
        );
        assert_eq!(*extra_mana_per_target, 0, "{id}: no per-target surcharge");
        assert_eq!(target.kind, TargetKind::AnyTarget, "{id}: any target");
        let targeting = card.targeting.as_ref().expect("{id}: target group");
        let [group] = targeting.groups.as_slice() else {
            panic!("{id}: exactly one target group");
        };
        assert_eq!((group.min, group.max), (*min, *max), "{id}: target cap");
        assert_eq!(group.effect_indices, vec![0], "{id}: effect binding");
    }

    let missile = face("magic_missile");
    assert!(missile.static_abilities.iter().any(|ability| matches!(
        &ability.definition,
        StaticAbilityDef::SpellCannotBeCountered
    )));
    assert_eq!(
        missile.static_abilities[0].presentation,
        AbilityPresentation::OracleLines(vec![1]),
        "Magic Missile's uncounterable line is its first printed line"
    );
}

const SOFT_COUNTERS: &[(&str, bool, bool)] = &[
    ("circular_logic", true, false),
    ("countervailing_winds", false, true),
    ("rakshasas_disdain", false, false),
];

#[test]
fn q141_soft_counters_match_the_graveyard_payment_and_riders() {
    for (id, madness, cycling) in SOFT_COUNTERS {
        let card = face(id);
        let [SpellEffectKind::CounterTargetSpell {
            unless_controller_pays,
            ..
        }] = card.spell_effect.as_slice()
        else {
            panic!(
                "{id}: exactly one counter instruction, got {:?}",
                card.spell_effect
            );
        };
        assert!(
            matches!(unless_controller_pays, Some(Amount::Count(_))),
            "{id}: the payment is a live count amount"
        );
        let targeting = card.targeting.as_ref().expect("{id}: target group");
        let [group] = targeting.groups.as_slice() else {
            panic!("{id}: exactly one target group");
        };
        assert_eq!((group.min, group.max), (1, 1), "{id}: one spell target");
        assert_eq!(group.effect_indices, vec![0], "{id}: effect binding");

        let madness_ability = card
            .static_abilities
            .iter()
            .find(|ability| matches!(&ability.definition, StaticAbilityDef::Madness { .. }));
        assert_eq!(
            madness_ability.is_some(),
            *madness,
            "{id}: printed madness static"
        );
        let cycling_ability = card.activated_abilities.iter().find(|ability| {
            ability.source_zone == AbilitySourceZone::Hand
                && ability.costs.contains(&AbilityCost::DiscardSelf)
        });
        assert_eq!(
            cycling_ability.is_some(),
            *cycling,
            "{id}: printed hand-zone cycling ability"
        );
        if let Some(ability) = cycling_ability {
            assert_eq!(
                ability.costs,
                vec![AbilityCost::Mana(cost("{2}")), AbilityCost::DiscardSelf],
                "{id}: cycling costs {{2}} and the card"
            );
            assert_eq!(
                ability.effect,
                vec![SpellEffectKind::Draw {
                    who: Default::default(),
                    count: Amount::Fixed(1),
                }]
            );
        }
    }
    let circular = face("circular_logic");
    let madness = circular
        .static_abilities
        .iter()
        .find_map(|ability| match &ability.definition {
            StaticAbilityDef::Madness { cost } => Some(cost),
            _ => None,
        })
        .expect("Circular Logic madness");
    assert_eq!(madness.to_string(), "{U}", "printed madness fee");
}

const CANT_BLOCK: &[(&str, bool)] = &[
    ("demonic_dread", false),
    ("renegade_tactics", true),
    ("stun", true),
];

#[test]
fn q141_cant_block_spells_match_the_restriction_and_riders() {
    for (id, draws) in CANT_BLOCK {
        let card = face(id);
        let SpellEffectKind::ApplyCombatRestriction { scope, restriction } = &card.spell_effect[0]
        else {
            panic!("{id}: first effect is the combat restriction");
        };
        let CombatRestrictionScope::Chosen(filter) = scope else {
            panic!("{id}: the restriction is applied to a chosen creature");
        };
        assert_eq!(filter.kind, TargetKind::Creature, "{id}: creature target");
        assert!(restriction.cant_block, "{id}: can't block");
        assert!(
            !restriction.cant_attack && !restriction.cant_be_blocked,
            "{id}: no other restriction"
        );
        let targeting = card.targeting.as_ref().expect("{id}: target group");
        let [group] = targeting.groups.as_slice() else {
            panic!("{id}: exactly one target group");
        };
        assert_eq!((group.min, group.max), (1, 1), "{id}: one target");
        assert_eq!(group.effect_indices, vec![0], "{id}: effect binding");
        let has_draw = card.spell_effect.iter().any(|effect| {
            matches!(
                effect,
                SpellEffectKind::Draw {
                    count: Amount::Fixed(1),
                    ..
                }
            )
        });
        assert_eq!(has_draw, *draws, "{id}: printed draw rider");
    }

    let demonic = face("demonic_dread");
    assert_eq!(
        demonic.spell_keywords,
        vec![SpellKeyword::Cascade],
        "Demonic Dread prints cascade"
    );
    let renegade = face("renegade_tactics");
    assert_eq!(
        renegade.spell_effect.len(),
        2,
        "Renegade Tactics prints the restriction and the draw"
    );
    let stun = face("stun");
    assert_eq!(
        stun.spell_effect.len(),
        2,
        "Stun prints the restriction and the draw"
    );
}
