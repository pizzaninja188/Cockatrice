//! Registry conformance for the queue-v133 three-family batch:
//!
//! * `q133-01-nonmana-self-pump`: Devouring Swarm, Fallen Angel, Tireless Tribe;
//! * `q133-02-sacrifice-self-value`: Brindle Boar, Sunbeam Spellbomb, Witching Well;
//! * `q133-03-conditional-self-pump`: Backwoods Survivalists, Inquisitor's Ox,
//!   Vedalken Infiltrator.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, Cohort, CohortAggregate, CountExpression, EffectSubject, GameCondition,
    Keyword, RelativePlayerSet, SpellEffectKind, StaticAbilityDef, TargetController, TargetKind,
    TriggerCondition,
};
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
        id: "devouring_swarm",
        name: "Devouring Swarm",
        cost: "{1}{B}{B}",
        mana_value: 3,
        types: &["Creature", "Insect"],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "ef2ee4bc5f42e417fda16eacab66d80e288814be9b3841b9deca75f7fedefe43",
    },
    Identity {
        id: "fallen_angel",
        name: "Fallen Angel",
        cost: "{3}{B}{B}",
        mana_value: 5,
        types: &["Creature", "Angel"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "5123da8a17af5731bb9850540f4982650cd7a57d8921e52c20af8304dd699be5",
    },
    Identity {
        id: "tireless_tribe",
        name: "Tireless Tribe",
        cost: "{W}",
        mana_value: 1,
        types: &["Creature", "Human", "Nomad"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "cfc1bf42411c540f83e7a3abf9e32450e6252ae4f8d71ebaa5d5ed7f19c629b6",
    },
    Identity {
        id: "brindle_boar",
        name: "Brindle Boar",
        cost: "{2}{G}",
        mana_value: 3,
        types: &["Creature", "Boar"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "41d92290e400ad86e7428eb281c43a60ccee3885c94e67fc30d6cfb802fe2dd2",
    },
    Identity {
        id: "sunbeam_spellbomb",
        name: "Sunbeam Spellbomb",
        cost: "{1}",
        mana_value: 1,
        types: &["Artifact"],
        power: None,
        toughness: None,
        fingerprint: "d530b3b1b5a62ddcd12764352f134640c73411ae09ab2be3d7d6e0346abfb0a2",
    },
    Identity {
        id: "witching_well",
        name: "Witching Well",
        cost: "{U}",
        mana_value: 1,
        types: &["Artifact"],
        power: None,
        toughness: None,
        fingerprint: "a30252d176433cc0ad8ce49b94428c40d959062e3764dff4e81c9447604623e6",
    },
    Identity {
        id: "backwoods_survivalists",
        name: "Backwoods Survivalists",
        cost: "{3}{G}",
        mana_value: 4,
        types: &["Creature", "Human", "Warrior"],
        power: Some(4),
        toughness: Some(3),
        fingerprint: "4720f8c9328db30a111240c01128a3eed078f4a2ea3cff6cd4c9da5784e50f0b",
    },
    Identity {
        id: "inquisitors_ox",
        name: "Inquisitor's Ox",
        cost: "{3}{W}",
        mana_value: 4,
        types: &["Creature", "Ox"],
        power: Some(2),
        toughness: Some(5),
        fingerprint: "ed47f0af6c6a3b3f0528546eaf6b0584a06b9515d31cb9c258709e9501224d37",
    },
    Identity {
        id: "vedalken_infiltrator",
        name: "Vedalken Infiltrator",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Creature", "Vedalken", "Rogue"],
        power: Some(1),
        toughness: Some(3),
        fingerprint: "0192b8ebbbc49c84e17bf46462f594887199d9888c251c37aacd186b697fa697",
    },
];

#[test]
fn q133_batch_identity_matches_the_pinned_bulk() {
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
fn q133_batch_fingerprints_match_the_pinned_oracle_text() {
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

fn assert_creature_sacrifice(cost: &AbilityCost, id: &str) {
    let AbilityCost::SacrificePermanent { filter, count } = cost else {
        panic!("{id}: expected a creature sacrifice cost, got {cost:?}");
    };
    assert_eq!(*count, 1, "{id}: one creature");
    assert_eq!(filter.kind, TargetKind::Creature, "{id}: creature filter");
    assert_eq!(
        filter.controller,
        TargetController::You,
        "{id}: only the activator's creatures (the source may sacrifice itself)"
    );
}

fn assert_source_pump(effect: &SpellEffectKind, power: i32, toughness: i32, id: &str) {
    let SpellEffectKind::PumpTarget {
        power: actual_power,
        toughness: actual_toughness,
        subject: EffectSubject::Source,
        ..
    } = effect
    else {
        panic!("{id}: expected a source pump, got {effect:?}");
    };
    assert_eq!(
        (*actual_power, *actual_toughness),
        (power, toughness),
        "{id}: printed pump"
    );
}

#[test]
fn q133_nonmana_self_pump_matches_the_printed_costs_and_effects() {
    let swarm = face("devouring_swarm");
    assert_eq!(swarm.keywords, [Keyword::Flying]);
    let [swarm_activation] = swarm.activated_abilities.as_slice() else {
        panic!("Devouring Swarm: one printed activated ability");
    };
    assert_creature_sacrifice(&swarm_activation.costs[0], "devouring_swarm");
    assert_source_pump(&swarm_activation.effect[0], 1, 1, "devouring_swarm");

    let angel = face("fallen_angel");
    assert_eq!(angel.keywords, [Keyword::Flying]);
    let [angel_activation] = angel.activated_abilities.as_slice() else {
        panic!("Fallen Angel: one printed activated ability");
    };
    assert_creature_sacrifice(&angel_activation.costs[0], "fallen_angel");
    assert_source_pump(&angel_activation.effect[0], 2, 1, "fallen_angel");

    let tribe = face("tireless_tribe");
    let [tribe_activation] = tribe.activated_abilities.as_slice() else {
        panic!("Tireless Tribe: one printed activated ability");
    };
    assert_eq!(
        tribe_activation.costs,
        [AbilityCost::Discard],
        "Tireless Tribe: discard a card"
    );
    assert_source_pump(&tribe_activation.effect[0], 0, 4, "tireless_tribe");
}

#[test]
fn q133_sacrifice_self_value_matches_the_printed_activations() {
    let boar = face("brindle_boar");
    let [boar_activation] = boar.activated_abilities.as_slice() else {
        panic!("Brindle Boar: one printed activated ability");
    };
    assert_eq!(boar_activation.costs, [AbilityCost::SacrificeSelf]);
    assert!(matches!(
        boar_activation.effect.as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Fixed(4),
            ..
        }]
    ));

    let bomb = face("sunbeam_spellbomb");
    let [life, draw] = bomb.activated_abilities.as_slice() else {
        panic!("Sunbeam Spellbomb: two printed activated abilities");
    };
    assert_eq!(
        life.costs,
        [AbilityCost::Mana(cost("{W}")), AbilityCost::SacrificeSelf]
    );
    assert!(matches!(
        life.effect.as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Fixed(5),
            ..
        }]
    ));
    assert_eq!(
        draw.costs,
        [AbilityCost::Mana(cost("{1}")), AbilityCost::SacrificeSelf]
    );
    assert!(matches!(
        draw.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    ));

    let well = face("witching_well");
    let [well_trigger] = well.triggered_abilities.as_slice() else {
        panic!("Witching Well: one printed triggered ability");
    };
    assert_eq!(
        well_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(matches!(
        well_trigger.effect.as_slice(),
        [SpellEffectKind::Scry {
            count: Amount::Fixed(2)
        }]
    ));
    let [well_activation] = well.activated_abilities.as_slice() else {
        panic!("Witching Well: one printed activated ability");
    };
    assert_eq!(
        well_activation.costs,
        [
            AbilityCost::Mana(cost("{3}{U}")),
            AbilityCost::SacrificeSelf
        ]
    );
    assert!(matches!(
        well_activation.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(2),
            ..
        }]
    ));
}

fn assert_delirium(condition: &GameCondition, id: &str) {
    let GameCondition::Quantity {
        count:
            CountExpression::Cohort {
                cohort: Cohort::Graveyard { owners, filter },
                aggregate: CohortAggregate::DistinctCardTypes,
            },
        min,
        max,
    } = condition
    else {
        panic!("{id}: expected a distinct-card-types graveyard quantity, got {condition:?}");
    };
    assert_eq!(
        *owners,
        RelativePlayerSet::Controller,
        "{id}: your graveyard"
    );
    assert_eq!(*filter, None, "{id}: any graveyard card");
    assert_eq!(*min, Some(4), "{id}: four or more card types");
    assert_eq!(*max, None, "{id}: no upper bound");
}

fn assert_metalcraft(condition: &GameCondition, id: &str) {
    let GameCondition::Quantity {
        count:
            CountExpression::Cohort {
                cohort: Cohort::Battlefield(filter),
                aggregate: CohortAggregate::Count,
            },
        min,
        ..
    } = condition
    else {
        panic!("{id}: expected a battlefield artifact count, got {condition:?}");
    };
    assert_eq!(*min, Some(3), "{id}: three or more artifacts");
    assert_eq!(
        filter.controllers,
        RelativePlayerSet::Controller,
        "{id}: you control the artifacts"
    );
    assert_eq!(
        filter.matching.permanent_types,
        [tricerules_cards::primitives::PermanentTypeFilter::Artifact],
        "{id}: artifact filter"
    );
}

fn assert_conditional_self<'a>(
    definition: &'a StaticAbilityDef,
    power: i32,
    toughness: i32,
    keywords: &[Keyword],
    id: &str,
) -> &'a GameCondition {
    let StaticAbilityDef::ConditionalSelfModifier {
        condition,
        delta_power,
        delta_toughness,
        keywords: actual_keywords,
        ..
    } = definition
    else {
        panic!("{id}: expected a conditional self modifier, got {definition:?}");
    };
    assert_eq!(
        (*delta_power, *delta_toughness),
        (power, toughness),
        "{id}: printed P/T bonus"
    );
    assert_eq!(actual_keywords, keywords, "{id}: printed keyword grant");
    condition
}

#[test]
fn q133_conditional_self_pump_matches_the_printed_conditions() {
    let backwoods = face("backwoods_survivalists");
    let [backwoods_static] = backwoods.static_abilities.as_slice() else {
        panic!("Backwoods Survivalists: one printed static ability");
    };
    let condition = assert_conditional_self(
        &backwoods_static.definition,
        1,
        1,
        &[Keyword::Trample],
        "backwoods_survivalists",
    );
    assert_delirium(condition, "backwoods_survivalists");

    let ox = face("inquisitors_ox");
    let [ox_static] = ox.static_abilities.as_slice() else {
        panic!("Inquisitor's Ox: one printed static ability");
    };
    let condition = assert_conditional_self(
        &ox_static.definition,
        1,
        0,
        &[Keyword::Vigilance],
        "inquisitors_ox",
    );
    assert_delirium(condition, "inquisitors_ox");

    let infiltrator = face("vedalken_infiltrator");
    let [evasion, metalcraft] = infiltrator.static_abilities.as_slice() else {
        panic!("Vedalken Infiltrator: two printed static abilities");
    };
    assert!(matches!(
        &evasion.definition,
        StaticAbilityDef::SelfCombatRestriction { restriction, .. }
            if restriction.cant_be_blocked
    ));
    let condition =
        assert_conditional_self(&metalcraft.definition, 1, 0, &[], "vedalken_infiltrator");
    assert_metalcraft(condition, "vedalken_infiltrator");
}
