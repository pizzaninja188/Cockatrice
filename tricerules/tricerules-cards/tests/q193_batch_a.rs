#![allow(unused_imports)]
//! Registry conformance for the queue-v193 three-family batch:
//!
//! * `q193-01-graveyard-return-activations`: Blessed Ghoul, Clattering Augur,
//!   Talons of Wildwood.
//! * `q193-02-artifact-etb-utility`: Meteorite, Hierophant's Chalice,
//!   Pendulum of Patterns.
//! * `q193-03-flash-artifact-utility`: Etherium Astrolabe, Supply Drop,
//!   Galvanic Key.
//!
//! Every name, cost, type line, color, mana value, body and fingerprint below is printed data
//! from the pinned Scryfall bulk or printed Oracle text, never a value read back from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, EffectSubject, LifeAmount,
    PermanentTypeFilter, PlayerRecipient, SpellEffectKind, StaticAbilityDef, TargetController,
    TargetKind, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Keyword, Layout, ManaCost,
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

struct NormalIdentity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    colors: &'static [Color],
    color_identity: &'static [Color],
    types: &'static [&'static str],
    supertypes: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "blessed_ghoul",
        face_id: "blessed_ghoul",
        name: "Blessed Ghoul",
        cost: "{W/B}",
        mana_value: 1,
        colors: &[Color::White, Color::Black],
        color_identity: &[Color::White, Color::Black],
        types: &["Creature", "Zombie", "Cleric"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        keywords: &[Keyword::Lifelink],
        fingerprint: "5b2cc835c45c070be658fa9495f0b0099f1e0fff599bc88b5c6eb1ada5721c6a",
    },
    NormalIdentity {
        id: "clattering_augur",
        face_id: "clattering_augur",
        name: "Clattering Augur",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Skeleton", "Shaman"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "9cf4d4cb959cb89ef0b12bdb704dd7883349fa69a803b5ec2e7cdfcde259ee3d",
    },
    NormalIdentity {
        id: "talons_of_wildwood",
        face_id: "talons_of_wildwood",
        name: "Talons of Wildwood",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "fa3809900d60c9da93256b0991f40cc034c50953435e8f35035926995780b9a0",
    },
    NormalIdentity {
        id: "meteorite",
        face_id: "meteorite",
        name: "Meteorite",
        cost: "{5}",
        mana_value: 5,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "295f5ee19d321959298ac74ce8b025341ed0545281b1c1cb3db99d88a2aff827",
    },
    NormalIdentity {
        id: "hierophants_chalice",
        face_id: "hierophants_chalice",
        name: "Hierophant's Chalice",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "30b77ec1abe06606c4c7749211edd046264b9c78615581b9aa33a3360029601a",
    },
    NormalIdentity {
        id: "pendulum_of_patterns",
        face_id: "pendulum_of_patterns",
        name: "Pendulum of Patterns",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "8fb7704a3d17ab65ab924f48b8e5a9a3f33a4e102f6651a75a937ca7b0554248",
    },
    NormalIdentity {
        id: "etherium_astrolabe",
        face_id: "etherium_astrolabe",
        name: "Etherium Astrolabe",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue, Color::Black],
        types: &["Artifact"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[Keyword::Flash],
        fingerprint: "e093880e8923fb4ebe3346c82f63508c2cda86971a102efb02fd46328fa5e970",
    },
    NormalIdentity {
        id: "supply_drop",
        face_id: "supply_drop",
        name: "Supply Drop",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[Keyword::Flash],
        fingerprint: "63090ee8a8c070319ecd66375ed12c46424f056a64bf2ed51e4c16b48b5a0ad4",
    },
    NormalIdentity {
        id: "galvanic_key",
        face_id: "galvanic_key",
        name: "Galvanic Key",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[Keyword::Flash],
        fingerprint: "9f94477073cf225949f163da8b5c75346c2af195164ae0501234889a9d731804",
    },
];

fn assert_identity(case: &NormalIdentity) {
    let card = definition(case.id);
    assert_eq!(card.name, case.name, "{}: name", case.id);
    assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
    assert_eq!(card.face_count(), 1, "{}: single face", case.id);
    let f = face(case.id);
    assert_eq!(f.face_id.as_str(), case.face_id, "{}: face id", case.id);
    assert_eq!(f.name, case.name, "{}: face name", case.id);
    assert_eq!(
        f.mana_cost,
        cost(case.cost),
        "{}: printed mana cost",
        case.id
    );
    assert_eq!(
        f.mana_cost.mana_value(),
        case.mana_value,
        "{}: mana value",
        case.id
    );
    assert_eq!(f.colors(), case.colors, "{}: colors", case.id);
    assert_eq!(
        card.color_identity(),
        case.color_identity,
        "{}: color identity",
        case.id
    );
    assert_eq!(f.supertypes, case.supertypes, "{}: supertypes", case.id);
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: types",
        case.id
    );
    assert_eq!(f.power, case.power, "{}: power", case.id);
    assert_eq!(f.toughness, case.toughness, "{}: toughness", case.id);
    assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
    assert!(
        f.spell_keywords.is_empty() && f.protections.is_empty(),
        "{}: no spell keywords or protections",
        case.id
    );
    assert!(
        registry::global().id_for_name(case.name) == Some(case.id),
        "{}: name resolution",
        case.id
    );
}

fn assert_mana_cost_with(actual: &AbilityCost, expected: &str, id: &str) {
    match actual {
        AbilityCost::Mana(mana) => assert_eq!(mana.to_string(), expected, "{id}"),
        other => panic!("{id}: expected mana cost, got {other:?}"),
    }
}

#[test]
fn q193_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q193_graveyard_return_shapes() {
    // Blessed Ghoul: Lifelink plus {2}{W/B} graveyard self-return.
    let ghoul = face("blessed_ghoul");
    assert_eq!(ghoul.keywords, [Keyword::Lifelink]);
    assert!(ghoul.spell_effect.is_empty() && ghoul.spell_program.is_none());
    assert!(ghoul.static_abilities.is_empty() && ghoul.triggered_abilities.is_empty());
    let [ability] = ghoul.activated_abilities.as_slice() else {
        panic!("blessed_ghoul: one activated ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.source_zone, AbilitySourceZone::Graveyard);
    assert_eq!(ability.costs.len(), 1);
    assert_mana_cost_with(&ability.costs[0], "{2}{W/B}", "blessed_ghoul");
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::ReturnToOwnersHand {
            subject: EffectSubject::Source,
        }]
    ));
    assert_eq!(ability.timing, ActivationTiming::Normal);
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Clattering Augur: can't block, ETB draw then lose 1, and {2}{B}{B} graveyard return.
    let augur = face("clattering_augur");
    assert!(augur.keywords.is_empty() && augur.spell_effect.is_empty());
    let [restriction] = augur.static_abilities.as_slice() else {
        panic!("clattering_augur: one static restriction");
    };
    assert_eq!(
        restriction.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        &restriction.definition,
        StaticAbilityDef::SelfCombatRestriction {
            restriction,
            condition: None,
        } if restriction.cant_block && !restriction.cant_be_blocked
    ));
    let [trigger] = augur.triggered_abilities.as_slice() else {
        panic!("clattering_augur: one entry trigger");
    };
    assert_eq!(trigger.ability_id.as_str(), "triggered_01");
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(!trigger.may && trigger.intervening_if.is_none());
    let [draw, loss] = trigger.effect.as_slice() else {
        panic!("clattering_augur: draw then lose life");
    };
    assert!(matches!(
        draw,
        SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }
    ));
    assert!(matches!(
        loss,
        SpellEffectKind::LoseLife {
            who: PlayerRecipient::Controller,
            amount: LifeAmount::Fixed(1),
        }
    ));
    let [ability] = augur.activated_abilities.as_slice() else {
        panic!("clattering_augur: one graveyard activation");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(ability.source_zone, AbilitySourceZone::Graveyard);
    assert_eq!(ability.costs.len(), 1);
    assert_mana_cost_with(&ability.costs[0], "{2}{B}{B}", "clattering_augur");
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::ReturnToOwnersHand {
            subject: EffectSubject::Source,
        }]
    ));
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Talons of Wildwood: Aura attach, +1/+1 and trample static, {2}{G} graveyard return.
    let talons = face("talons_of_wildwood");
    assert!(talons.keywords.is_empty() && talons.triggered_abilities.is_empty());
    assert!(
        matches!(
            talons.spell_effect.as_slice(),
            [SpellEffectKind::AuraAttach { .. }]
        ),
        "talons_of_wildwood: printed Enchant creature attach"
    );
    assert!(talons.spell_program.is_none());
    let [modifier] = talons.static_abilities.as_slice() else {
        panic!("talons_of_wildwood: one attached modifier");
    };
    assert_eq!(
        modifier.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        &modifier.definition,
        StaticAbilityDef::AttachedModifier {
            delta_power: 1,
            delta_toughness: 1,
            keywords,
            ..
        } if keywords == &vec![Keyword::Trample]
    ));
    let [ability] = talons.activated_abilities.as_slice() else {
        panic!("talons_of_wildwood: one graveyard activation");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(ability.source_zone, AbilitySourceZone::Graveyard);
    assert_eq!(ability.costs.len(), 1);
    assert_mana_cost_with(&ability.costs[0], "{2}{G}", "talons_of_wildwood");
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::ReturnToOwnersHand {
            subject: EffectSubject::Source,
        }]
    ));
    assert!(ability.targeting.is_none() && ability.program.is_none());
}

#[test]
fn q193_artifact_etb_utility_shapes() {
    // Meteorite: ETB 2 damage to any target plus {T} any-color mana.
    let meteorite = face("meteorite");
    assert!(meteorite.keywords.is_empty() && meteorite.spell_effect.is_empty());
    assert!(meteorite.static_abilities.is_empty());
    let [trigger] = meteorite.triggered_abilities.as_slice() else {
        panic!("meteorite: one entry trigger");
    };
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(!trigger.may && trigger.program.is_none() && trigger.modal.is_none());
    let [SpellEffectKind::DamageTarget { amount, target }] = trigger.effect.as_slice() else {
        panic!("meteorite: damage target");
    };
    assert_eq!(*amount, Amount::Fixed(2));
    assert_eq!(target.kind, TargetKind::AnyTarget);
    let targeting = trigger.targeting.as_ref().expect("any-target group");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
    assert_eq!(targeting.groups[0].effect_indices, [0]);
    assert_eq!(targeting.groups[0].prompt, "Choose any target");
    let [ability] = meteorite.activated_abilities.as_slice() else {
        panic!("meteorite: one mana ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs, [AbilityCost::Tap]);
    let [SpellEffectKind::ProduceMana { options, .. }] = ability.effect.as_slice() else {
        panic!("meteorite: produce mana");
    };
    assert_eq!(
        options
            .iter()
            .map(|o| (o.w, o.u, o.b, o.r, o.g, o.c))
            .collect::<Vec<_>>(),
        vec![
            (1, 0, 0, 0, 0, 0),
            (0, 1, 0, 0, 0, 0),
            (0, 0, 1, 0, 0, 0),
            (0, 0, 0, 1, 0, 0),
            (0, 0, 0, 0, 1, 0),
        ],
        "meteorite: five colored options only"
    );
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Hierophant's Chalice: ETB drain target opponent plus {T} colorless mana.
    let chalice = face("hierophants_chalice");
    assert!(chalice.triggered_abilities.len() == 1 && chalice.activated_abilities.len() == 1);
    let [trigger] = chalice.triggered_abilities.as_slice() else {
        panic!("chalice: one entry trigger");
    };
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    let [SpellEffectKind::DrainTarget { amount, target }] = trigger.effect.as_slice() else {
        panic!("chalice: drain target opponent");
    };
    assert_eq!(*amount, 1);
    assert_eq!(target.kind, TargetKind::OpponentPlayer);
    let targeting = trigger.targeting.as_ref().expect("opponent target group");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
    assert_eq!(targeting.groups[0].effect_indices, [0]);
    let [ability] = chalice.activated_abilities.as_slice() else {
        panic!("chalice: one mana ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs, [AbilityCost::Tap]);
    let [SpellEffectKind::ProduceMana { options, .. }] = ability.effect.as_slice() else {
        panic!("chalice: produce colorless mana");
    };
    assert_eq!(
        options
            .iter()
            .map(|o| (o.w, o.u, o.b, o.r, o.g, o.c))
            .collect::<Vec<_>>(),
        vec![(0, 0, 0, 0, 0, 1)]
    );
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Pendulum of Patterns: ETB gain 3 life plus {5}, {T}, sacrifice-self draw.
    let pendulum = face("pendulum_of_patterns");
    let [trigger] = pendulum.triggered_abilities.as_slice() else {
        panic!("pendulum: one entry trigger");
    };
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(trigger.targeting.is_none() && trigger.program.is_none());
    let [SpellEffectKind::GainLife { amount, who }] = trigger.effect.as_slice() else {
        panic!("pendulum: gain life");
    };
    assert_eq!(*amount, Amount::Fixed(3));
    assert_eq!(*who, PlayerRecipient::Controller);
    let [ability] = pendulum.activated_abilities.as_slice() else {
        panic!("pendulum: one activation");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs.len(), 3);
    assert_mana_cost_with(&ability.costs[0], "{5}", "pendulum_of_patterns");
    assert_eq!(ability.costs[1], AbilityCost::Tap);
    assert_eq!(ability.costs[2], AbilityCost::SacrificeSelf);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    ));
    assert!(ability.targeting.is_none() && ability.program.is_none());
}

#[test]
fn q193_flash_artifact_shapes() {
    // Etherium Astrolabe: Flash plus {B}, {T}, sacrifice an artifact: draw.
    let astrolabe = face("etherium_astrolabe");
    assert_eq!(astrolabe.keywords, [Keyword::Flash]);
    assert!(astrolabe.spell_effect.is_empty() && astrolabe.triggered_abilities.is_empty());
    assert!(astrolabe.static_abilities.is_empty());
    let [ability] = astrolabe.activated_abilities.as_slice() else {
        panic!("etherium_astrolabe: one activation");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs.len(), 3);
    assert_mana_cost_with(&ability.costs[0], "{B}", "etherium_astrolabe");
    assert_eq!(ability.costs[1], AbilityCost::Tap);
    let AbilityCost::SacrificePermanent { filter, .. } = &ability.costs[2] else {
        panic!("etherium_astrolabe: sacrifice artifact cost");
    };
    assert_eq!(filter.kind, TargetKind::AnyPermanent);
    assert_eq!(filter.controller, TargetController::You);
    assert_eq!(filter.permanent_types, vec![PermanentTypeFilter::Artifact]);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    ));
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Supply Drop: Flash, ETB +2/+2 on a creature you control, {4},{T},sac draw.
    let drop = face("supply_drop");
    assert_eq!(drop.keywords, [Keyword::Flash]);
    assert!(drop.spell_effect.is_empty() && drop.static_abilities.is_empty());
    let [trigger] = drop.triggered_abilities.as_slice() else {
        panic!("supply_drop: one entry trigger");
    };
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    let [SpellEffectKind::PumpTarget {
        power,
        toughness,
        scale,
        subject,
    }] = trigger.effect.as_slice()
    else {
        panic!("supply_drop: pump target");
    };
    assert_eq!((*power, *toughness), (2, 2));
    assert!(scale.is_none());
    let EffectSubject::Chosen(filter) = subject else {
        panic!("supply_drop: chosen creature target");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(filter.controller, TargetController::You);
    let targeting = trigger.targeting.as_ref().expect("friendly target group");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
    assert_eq!(targeting.groups[0].effect_indices, [0]);
    assert_eq!(
        targeting.groups[0].prompt,
        "Choose target creature you control"
    );
    let [ability] = drop.activated_abilities.as_slice() else {
        panic!("supply_drop: one activation");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(ability.costs.len(), 3);
    assert_mana_cost_with(&ability.costs[0], "{4}", "supply_drop");
    assert_eq!(ability.costs[1], AbilityCost::Tap);
    assert_eq!(ability.costs[2], AbilityCost::SacrificeSelf);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    ));
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Galvanic Key: Flash plus {3}, {T}: untap target artifact.
    let key = face("galvanic_key");
    assert_eq!(key.keywords, [Keyword::Flash]);
    assert!(key.spell_effect.is_empty() && key.triggered_abilities.is_empty());
    let [ability] = key.activated_abilities.as_slice() else {
        panic!("galvanic_key: one activation");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs.len(), 2);
    assert_mana_cost_with(&ability.costs[0], "{3}", "galvanic_key");
    assert_eq!(ability.costs[1], AbilityCost::Tap);
    let [SpellEffectKind::Untap {
        subject: EffectSubject::Chosen(filter),
    }] = ability.effect.as_slice()
    else {
        panic!("galvanic_key: untap chosen artifact");
    };
    assert_eq!(filter.kind, TargetKind::AnyPermanent);
    assert_eq!(filter.permanent_types, vec![PermanentTypeFilter::Artifact]);
    let targeting = ability.targeting.as_ref().expect("artifact target group");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
    assert_eq!(targeting.groups[0].effect_indices, [0]);
    assert_eq!(targeting.groups[0].prompt, "Choose target artifact");
    assert!(ability.program.is_none());
}

#[test]
fn q193_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
