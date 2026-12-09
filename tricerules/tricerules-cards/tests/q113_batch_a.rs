#![allow(unused_imports)]
//! Registry conformance for the queue-v113 three-shape batch:
//!
//! * `01-aura-pump-riders`: Divine Favor, Grafted Identity, Senseless Rage, Vineweft,
//!   Tricks of the Trade;
//! * `02-etb-bounce-creatures`: Angler Drake, Mist Raven, Interstellar Effigy,
//!   Academy Journeymage;
//! * `03-negative-aura-riders`: Ancestral Vengeance, Mists of Littjara, World-Weary.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, AdditionalCost, Amount, CardTypeFilter, EffectSubject,
    SpellCostModifier, SpellEffectKind, StaticAbilityDef, TargetController, TargetKind,
    TriggerCondition,
};
use tricerules_cards::{registry, Keyword, Layout};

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
        id: "divine_favor",
        face_id: "divine_favor",
        name: "Divine Favor",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "83deb3347a82cdcf87815f1e279748d50560bcf4cb972e2655817c272a51756f",
    },
    Identity {
        id: "grafted_identity",
        face_id: "grafted_identity",
        name: "Grafted Identity",
        cost: "{2}{U}{U}",
        mana_value: 4,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "a50ac5cd965d4b7a6225f645968d7360c135e277a1f4c0092ce32a098ead5d33",
    },
    Identity {
        id: "senseless_rage",
        face_id: "senseless_rage",
        name: "Senseless Rage",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "6024540012f3fc2639ee11fbe8f0b4d9b50a991b8404551dfaf142a7e30fa584",
    },
    Identity {
        id: "vineweft",
        face_id: "vineweft",
        name: "Vineweft",
        cost: "{G}",
        mana_value: 1,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "e28ab6632a631deaa56d17861a26a0953aa6dc8cc79a8cfd298143e176c56fc0",
    },
    Identity {
        id: "tricks_of_the_trade",
        face_id: "tricks_of_the_trade",
        name: "Tricks of the Trade",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "721abb6b8b8a06529393981ea80e4482a7facaf82ffaba53a0e78d65a3c494be",
    },
    Identity {
        id: "angler_drake",
        face_id: "angler_drake",
        name: "Angler Drake",
        cost: "{4}{U}{U}",
        mana_value: 6,
        types: &["Creature", "Drake"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(4),
        fingerprint: "37b32d3506079cf9d3ead05692350a0a0f4bb8b4aee0d384614ed9941eea512c",
    },
    Identity {
        id: "mist_raven",
        face_id: "mist_raven",
        name: "Mist Raven",
        cost: "{2}{U}{U}",
        mana_value: 4,
        types: &["Creature", "Bird"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "a0f744c1a30e1fe8aab202af0df0f0a7ff2f1bacc8ab1ae9b8a40c35fa7c5ff6",
    },
    Identity {
        id: "interstellar_effigy",
        face_id: "interstellar_effigy",
        name: "Interstellar Effigy",
        cost: "{4}{U}",
        mana_value: 5,
        types: &["Artifact", "Creature", "Construct"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(3),
        fingerprint: "ec098eb9e74359796ccdd075012a2510e836dab134c3a3ef4b25e131d7b72bef",
    },
    Identity {
        id: "academy_journeymage",
        face_id: "academy_journeymage",
        name: "Academy Journeymage",
        cost: "{4}{U}",
        mana_value: 5,
        types: &["Creature", "Human", "Wizard"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "ccf0febb684a7aaad0aeeb570caf76e47af9092b958e7725f538c0f4002cce00",
    },
    Identity {
        id: "ancestral_vengeance",
        face_id: "ancestral_vengeance",
        name: "Ancestral Vengeance",
        cost: "{B}{B}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "d2fa97e681f466f7eae353d4deb7a4982af365370209633357dbbc22ca10ac72",
    },
    Identity {
        id: "mists_of_littjara",
        face_id: "mists_of_littjara",
        name: "Mists of Littjara",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "2f9cf303f644dc00f6626d28484bd9e31fa9f0351bae7c62fb09d47c1005abcb",
    },
    Identity {
        id: "world-weary",
        face_id: "world_weary",
        name: "World-Weary",
        cost: "{3}{B}{B}",
        mana_value: 5,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "512e3bad51cdef156f9583343d329587b4cbb146015ad461db421af62a09e821",
    },
];

#[test]
fn q113_batch_identities_and_mana_values_match_the_pinned_bulk() {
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

fn aura_pump(id: &str) -> (i32, i32) {
    let f = face(id);
    let [SpellEffectKind::AuraAttach { target }] = f.spell_effect.as_slice() else {
        panic!("{id}: exactly one AuraAttach");
    };
    if target.any_of.is_none() {
        assert_eq!(target.kind, TargetKind::Creature, "{id}: creature target");
    }
    assert_eq!(
        target.controller,
        TargetController::Any,
        "{id}: any controller"
    );
    f.static_abilities
        .iter()
        .find_map(|ability| match &ability.definition {
            StaticAbilityDef::AttachedModifier {
                delta_power,
                delta_toughness,
                ..
            } => Some((*delta_power, *delta_toughness)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{id}: missing AttachedModifier"))
}

#[test]
fn q113_aura_pump_maps_definitions() {
    for (id, power, toughness) in [
        ("divine_favor", 1, 3),
        ("grafted_identity", 1, 1),
        ("senseless_rage", 2, 2),
        ("vineweft", 1, 1),
        ("tricks_of_the_trade", 2, 0),
    ] {
        assert_eq!(aura_pump(id), (power, toughness), "{id}: printed pump");
    }

    // Divine Favor's rider is exactly one entry life gain of 3.
    let [favor_trigger] = face("divine_favor").triggered_abilities.as_slice() else {
        panic!("divine_favor: one trigger");
    };
    assert_eq!(
        favor_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(
        matches!(
            favor_trigger.effect.as_slice(),
            [SpellEffectKind::GainLife {
                amount: Amount::Fixed(3),
                ..
            }]
        ),
        "divine_favor: exactly three life"
    );

    // Grafted Identity pays one creature as an additional cost and controls the attached creature.
    let grafted = face("grafted_identity");
    let [AdditionalCost::SacrificePermanent { filter }] = grafted.additional_costs.as_slice()
    else {
        panic!("grafted_identity: one sacrifice cost");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(filter.controller, TargetController::You);
    assert_eq!(grafted.static_abilities.len(), 2);
    assert_eq!(
        grafted.static_abilities[0].definition,
        StaticAbilityDef::ControlsAttached
    );
    assert!(grafted.triggered_abilities.is_empty());

    // Senseless Rage's second static is Madness at the printed cost.
    let madness = face("senseless_rage")
        .static_abilities
        .iter()
        .find_map(|ability| match &ability.definition {
            StaticAbilityDef::Madness { cost } => Some(cost.to_string()),
            _ => None,
        });
    assert_eq!(madness.as_deref(), Some("{1}{R}"));

    // Vineweft's only activation is the graveyard self-return.
    let vineweft = face("vineweft");
    let [return_activation] = vineweft.activated_abilities.as_slice() else {
        panic!("vineweft: one activation");
    };
    assert_eq!(return_activation.source_zone, AbilitySourceZone::Graveyard);
    assert!(
        matches!(
            return_activation.costs.as_slice(),
            [AbilityCost::Mana(cost)] if cost.to_string() == "{4}{G}"
        ),
        "vineweft: printed {{4}}{{G}} activation"
    );
    assert!(
        matches!(
            return_activation.effect.as_slice(),
            [SpellEffectKind::ReturnToOwnersHand {
                subject: EffectSubject::Source,
                ..
            }]
        ),
        "vineweft: returns only itself"
    );

    // Tricks of the Trade carries the printed blocking restriction.
    let tricks = face("tricks_of_the_trade");
    assert!(
        tricks.static_abilities.iter().any(|ability| matches!(
            &ability.definition,
            StaticAbilityDef::AttachedModifier {
                delta_power: 2,
                delta_toughness: 0,
                restriction,
                ..
            } if restriction.cant_be_blocked
        )),
        "tricks_of_the_trade: +2/+0 and can't be blocked"
    );
}

fn etb_bounce(
    id: &str,
) -> (
    &'static tricerules_cards::TriggeredAbilityDef,
    TargetController,
    bool,
) {
    let f = face(id);
    let [trigger] = f.triggered_abilities.as_slice() else {
        panic!("{id}: one entry trigger");
    };
    assert_eq!(
        trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield,
        "{id}"
    );
    let [SpellEffectKind::ReturnToOwnersHand {
        subject: EffectSubject::Chosen(filter),
        ..
    }] = trigger.effect.as_slice()
    else {
        panic!("{id}: exactly one chosen bounce");
    };
    assert_eq!(filter.kind, TargetKind::Creature, "{id}");
    (trigger, filter.controller, trigger.may)
}

#[test]
fn q113_bounce_maps_definitions() {
    for (id, may, controller) in [
        ("angler_drake", true, TargetController::Any),
        ("mist_raven", false, TargetController::Any),
        ("interstellar_effigy", false, TargetController::Opponent),
        ("academy_journeymage", false, TargetController::Opponent),
    ] {
        let (trigger, actual_controller, actual_may) = etb_bounce(id);
        assert_eq!(actual_may, may, "{id}: printed optionality");
        assert_eq!(
            actual_controller, controller,
            "{id}: printed controller scope"
        );
        let targeting = trigger.targeting.as_ref().expect("{id}: target group");
        assert_eq!(targeting.groups.len(), 1, "{id}");
        assert_eq!(targeting.groups[0].min, 1, "{id}");
        assert_eq!(targeting.groups[0].max, 1, "{id}");
    }

    assert_eq!(face("angler_drake").keywords, [Keyword::Flying]);
    assert_eq!(face("mist_raven").keywords, [Keyword::Flying]);
    assert!(face("interstellar_effigy").keywords.is_empty());

    // Academy Journeymage's only cost modifier is the printed {1} Wizard reduction.
    let academy = face("academy_journeymage");
    assert!(
        matches!(
            academy.cost_modifiers.as_slice(),
            [SpellCostModifier::ConditionalGenericReduction { amount: 1, .. }]
        ),
        "academy_journeymage: one generic reduction of 1"
    );
}

#[test]
fn q113_negative_aura_maps_definitions() {
    assert_eq!(aura_pump("ancestral_vengeance"), (-1, -1));
    assert_eq!(aura_pump("mists_of_littjara"), (-3, 0));
    assert_eq!(aura_pump("world-weary"), (-4, -4));

    // Ancestral Vengeance's entry counter targets only a creature you control.
    let [ancestral_trigger] = face("ancestral_vengeance").triggered_abilities.as_slice() else {
        panic!("ancestral_vengeance: one trigger");
    };
    assert_eq!(
        ancestral_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(
        matches!(
            ancestral_trigger.effect.as_slice(),
            [SpellEffectKind::PutCounters {
                count: Amount::Fixed(1),
                subject: EffectSubject::Chosen(filter),
                ..
            }] if filter.kind == TargetKind::Creature
                && filter.controller == TargetController::You
        ),
        "ancestral_vengeance: one +1/+1 counter on a creature you control"
    );

    // Mists of Littjara prints Flash and accepts a Vehicle as an attach recipient.
    let mists = face("mists_of_littjara");
    assert_eq!(mists.keywords, [Keyword::Flash]);
    let [SpellEffectKind::AuraAttach { target }] = mists.spell_effect.as_slice() else {
        panic!("mists_of_littjara: one AuraAttach");
    };
    assert!(
        target
            .any_of
            .as_ref()
            .is_some_and(|branches| branches.len() == 2),
        "mists_of_littjara: creature-or-Vehicle attach"
    );

    // World-Weary's only activation is basic landcycling from hand.
    let weary = face("world-weary");
    let [cycling] = weary.activated_abilities.as_slice() else {
        panic!("world-weary: one activation");
    };
    assert_eq!(cycling.source_zone, AbilitySourceZone::Hand);
    assert!(
        matches!(
            cycling.costs.as_slice(),
            [AbilityCost::Mana(cost), AbilityCost::DiscardSelf]
                if cost.to_string() == "{1}{B}"
        ),
        "world-weary: printed {{1}}{{B}} plus discarding this card"
    );
    assert!(
        matches!(
            cycling.effect.as_slice(),
            [SpellEffectKind::SearchLibrary {
                filter: Some(filter),
                reveal: true,
                ..
            }] if filter.card_type == Some(CardTypeFilter::BasicLand)
        ),
        "world-weary: search a basic land"
    );
}

#[test]
fn q113_batch_fingerprints_match_the_pinned_oracle_text() {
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
