#![allow(unused_imports)]
//! Registry conformance for the queue-v114 three-shape batch:
//!
//! * `q114-01-aura-static-keyword`: Angelic Gift, Battle Mastery, Diplomatic Immunity,
//!   Robe of Mirrors;
//! * `q114-02-payload-then-draw`: Bandage, Withstand, Refresh, Tranquil Path,
//!   Slip Through Space;
//! * `q114-03-prowess-riders`: Dwarven Forge-Chanter, Ingenious Skaab, Jhessian Thief,
//!   Lotus-Eye Mystics.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CardTypeFilter, CastTriggerPlayer, CombatRestriction,
    CombatRestrictionScope, EffectSubject, GraveyardDestination, GraveyardOwner, InstructionKind,
    PermanentTypeFilter, ResolutionCost, SpellEffectKind, StaticAbilityDef, TargetController,
    TargetKind, TargetingSourceFilter, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CharacteristicDefiningAbility, Keyword, Layout,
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
        id: "angelic_gift",
        face_id: "angelic_gift",
        name: "Angelic Gift",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "351d95fc30ba92dc3216f250192c26e13fcd438c5869a0b934469b2ac0afb319",
    },
    Identity {
        id: "battle_mastery",
        face_id: "battle_mastery",
        name: "Battle Mastery",
        cost: "{2}{W}",
        mana_value: 3,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "a433bd94e6395906922e4317ae351ebfede4c9dcdc296bc9520e2ccb022a04ff",
    },
    Identity {
        id: "diplomatic_immunity",
        face_id: "diplomatic_immunity",
        name: "Diplomatic Immunity",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "8b0258a59d23e27fbc18c8344af49abdc688cbf8ba481508d1cd809c408b66ce",
    },
    Identity {
        id: "robe_of_mirrors",
        face_id: "robe_of_mirrors",
        name: "Robe of Mirrors",
        cost: "{U}",
        mana_value: 1,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "5e4a6db8ee8fcd98f9fa69ac8eb0c622fa8c04b5fde6020ab0b8f67e0ba2fa73",
    },
    Identity {
        id: "bandage",
        face_id: "bandage",
        name: "Bandage",
        cost: "{W}",
        mana_value: 1,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "cfbb566ad6bb176fae40c1e59fd824230cb4c5eb9b3cf3bbec285a1eb88092fe",
    },
    Identity {
        id: "withstand",
        face_id: "withstand",
        name: "Withstand",
        cost: "{2}{W}",
        mana_value: 3,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "8f7f62b614799094aa62eddb8fd04226a44c357eedda2b26ef4dcefd7c4a1a26",
    },
    Identity {
        id: "refresh",
        face_id: "refresh",
        name: "Refresh",
        cost: "{2}{G}",
        mana_value: 3,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "5bf7a87e76bf382380ab7595475c7df7f6988275686befcf9eab841e03f91954",
    },
    Identity {
        id: "tranquil_path",
        face_id: "tranquil_path",
        name: "Tranquil Path",
        cost: "{4}{G}",
        mana_value: 5,
        types: &["Sorcery"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "7eb76749fce27a8e5c12dc1be38a93c30194606fe0a03dcb1511e90e65b7fca6",
    },
    Identity {
        id: "slip_through_space",
        face_id: "slip_through_space",
        name: "Slip Through Space",
        cost: "{U}",
        mana_value: 1,
        types: &["Sorcery"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "4813a973f5232f1c5c802f4c9452904ef516987cfa5280caf44be4a8ae3d7009",
    },
    Identity {
        id: "dwarven_forge-chanter",
        face_id: "dwarven_forge_chanter",
        name: "Dwarven Forge-Chanter",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Creature", "Dwarf", "Wizard"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(3),
        fingerprint: "23ae3951932e3c1da0a946195f6dc0f98dbc01047369ad54e724f5a2a21fcfde",
    },
    Identity {
        id: "ingenious_skaab",
        face_id: "ingenious_skaab",
        name: "Ingenious Skaab",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Creature", "Zombie", "Horror"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "95c4314fc292038343c817c12c989a429646c1753f6ec05aa2450a6b05763bb9",
    },
    Identity {
        id: "jhessian_thief",
        face_id: "jhessian_thief",
        name: "Jhessian Thief",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Creature", "Human", "Rogue"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(3),
        fingerprint: "79f28b58705fb329e7ff947551eca91d24f09c7d2576701359722349c4e304ec",
    },
    Identity {
        id: "lotus-eye_mystics",
        face_id: "lotus_eye_mystics",
        name: "Lotus-Eye Mystics",
        cost: "{3}{W}",
        mana_value: 4,
        types: &["Creature", "Human", "Monk"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "db21ea9a85dc79449450a69e740c7af41168e6fd90fea957851ceef6deee8408",
    },
];

#[test]
fn q114_batch_identities_and_mana_values_match_the_pinned_bulk() {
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

fn attached_keywords(id: &str) -> Vec<Keyword> {
    let f = face(id);
    let [SpellEffectKind::AuraAttach { target }] = f.spell_effect.as_slice() else {
        panic!("{id}: exactly one AuraAttach");
    };
    assert!(target.any_of.is_none(), "{id}: no disjunctive attach");
    assert_eq!(target.kind, TargetKind::Creature, "{id}: creature attach");
    assert_eq!(
        target.controller,
        TargetController::Any,
        "{id}: any controller"
    );
    f.static_abilities
        .iter()
        .find_map(|ability| match &ability.definition {
            StaticAbilityDef::AttachedModifier { keywords, .. } => Some(keywords.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{id}: missing AttachedModifier"))
}

#[test]
fn q114_aura_maps_definitions() {
    assert_eq!(
        attached_keywords("angelic_gift"),
        vec![Keyword::Flying],
        "angelic_gift: flying grant"
    );
    assert_eq!(
        attached_keywords("battle_mastery"),
        vec![Keyword::DoubleStrike],
        "battle_mastery: double-strike grant"
    );
    assert_eq!(
        attached_keywords("diplomatic_immunity"),
        vec![Keyword::Shroud],
        "diplomatic_immunity: attached shroud grant"
    );
    assert_eq!(
        attached_keywords("robe_of_mirrors"),
        vec![Keyword::Shroud],
        "robe_of_mirrors: attached shroud grant"
    );

    // Angelic Gift adds exactly one entry draw.
    let [angelic_trigger] = face("angelic_gift").triggered_abilities.as_slice() else {
        panic!("angelic_gift: one trigger");
    };
    assert_eq!(
        angelic_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(
        matches!(
            angelic_trigger.effect.as_slice(),
            [SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            }]
        ),
        "angelic_gift: exactly one card"
    );

    // Diplomatic Immunity's own face keyword is the printed shroud; the other three Auras have
    // no face keyword of their own.
    assert_eq!(face("diplomatic_immunity").keywords, [Keyword::Shroud]);
    assert!(face("angelic_gift").keywords.is_empty());
    assert!(face("battle_mastery").keywords.is_empty());
    assert!(face("robe_of_mirrors").keywords.is_empty());
    assert!(face("diplomatic_immunity").triggered_abilities.is_empty());
    assert!(face("battle_mastery").triggered_abilities.is_empty());
    assert!(face("robe_of_mirrors").triggered_abilities.is_empty());
}

fn assert_single_target_group(id: &str) {
    let targeting = face(id)
        .targeting
        .as_ref()
        .unwrap_or_else(|| panic!("{id}: targeting"));
    assert_eq!(targeting.groups.len(), 1, "{id}: one group");
    assert_eq!(targeting.groups[0].min, 1, "{id}: min");
    assert_eq!(targeting.groups[0].max, 1, "{id}: max");
    assert_eq!(targeting.groups[0].effect_indices, [0], "{id}: effect 0");
}

fn assert_spell_only(id: &str) {
    let f = face(id);
    assert!(f.triggered_abilities.is_empty(), "{id}: no triggers");
    assert!(f.activated_abilities.is_empty(), "{id}: no activations");
    assert!(f.static_abilities.is_empty(), "{id}: no statics");
    assert!(f.keywords.is_empty(), "{id}: no face keywords");
}

fn assert_no_cda(id: &str) {
    assert!(
        face(id).characteristic_defining_abilities.is_empty(),
        "{id}: no characteristic-defining ability"
    );
}

fn prevention_amount(id: &str) -> u32 {
    let [SpellEffectKind::PreventNextDamage { amount, target }, SpellEffectKind::Draw { count, .. }] =
        face(id).spell_effect.as_slice()
    else {
        panic!("{id}: prevention then draw");
    };
    assert_eq!(*count, Amount::Fixed(1), "{id}: one card");
    assert_eq!(target.kind, TargetKind::AnyTarget, "{id}: any target");
    assert!(target.any_of.is_none(), "{id}: no disjunction");
    assert_eq!(target.permanent_types, [], "{id}: no type restriction");
    assert_single_target_group(id);
    *amount
}

#[test]
fn q114_payload_maps_definitions() {
    assert_eq!(prevention_amount("bandage"), 1);
    assert_eq!(prevention_amount("withstand"), 3);
    assert_spell_only("bandage");
    assert_spell_only("withstand");
    assert_no_cda("bandage");
    assert_no_cda("withstand");

    let [SpellEffectKind::Regenerate { subject }, SpellEffectKind::Draw { count, .. }] =
        face("refresh").spell_effect.as_slice()
    else {
        panic!("refresh: regenerate then draw");
    };
    assert_eq!(*count, Amount::Fixed(1), "refresh: one card");
    let EffectSubject::Chosen(filter) = subject else {
        panic!("refresh: chosen creature");
    };
    assert_eq!(filter.kind, TargetKind::Creature, "refresh: creature");
    assert_single_target_group("refresh");
    assert_spell_only("refresh");
    assert_no_cda("refresh");

    let [SpellEffectKind::DestroyAll {
        kind,
        prevent_regeneration,
    }, SpellEffectKind::Draw { count, .. }] = face("tranquil_path").spell_effect.as_slice()
    else {
        panic!("tranquil_path: sweep then draw");
    };
    assert_eq!(*count, Amount::Fixed(1), "tranquil_path: one card");
    assert_eq!(kind.kind, TargetKind::AnyPermanent);
    assert_eq!(
        kind.permanent_types,
        [PermanentTypeFilter::Enchantment],
        "tranquil_path: enchantments only"
    );
    assert!(
        !prevent_regeneration,
        "tranquil_path: regeneration is allowed"
    );
    assert!(
        face("tranquil_path").targeting.is_none(),
        "tranquil_path: untargeted sweep"
    );
    assert_spell_only("tranquil_path");
    assert_no_cda("tranquil_path");

    let slip = face("slip_through_space");
    let [SpellEffectKind::ApplyCombatRestriction { scope, restriction }, SpellEffectKind::Draw { count, .. }] =
        slip.spell_effect.as_slice()
    else {
        panic!("slip_through_space: restriction then draw");
    };
    assert_eq!(*count, Amount::Fixed(1), "slip_through_space: one card");
    let CombatRestrictionScope::Chosen(filter) = scope else {
        panic!("slip_through_space: chosen scope");
    };
    assert_eq!(
        filter.kind,
        TargetKind::Creature,
        "slip_through_space: creature"
    );
    assert_eq!(
        *restriction,
        CombatRestriction {
            cant_be_blocked: true,
            ..Default::default()
        },
        "slip_through_space: can't be blocked only"
    );
    assert_single_target_group("slip_through_space");
    assert_spell_only("slip_through_space");
    let [devoid] = slip.characteristic_defining_abilities.as_slice() else {
        panic!("slip_through_space: one CDA");
    };
    assert_eq!(devoid.definition, CharacteristicDefiningAbility::Devoid);
    assert_eq!(
        devoid.presentation,
        AbilityPresentation::OracleLines(vec![1]),
        "slip_through_space: Devoid on line 1"
    );
}

fn prowess_trigger(f: &tricerules_cards::CardFace) -> &tricerules_cards::TriggeredAbilityDef {
    f.triggered_abilities
        .iter()
        .find(|ability| {
            matches!(
                &ability.trigger,
                TriggerCondition::WheneverPlayerCastsSpell {
                    caster: CastTriggerPlayer::Controller,
                    filter,
                    ..
                } if filter.card_type == Some(CardTypeFilter::Noncreature)
            )
        })
        .unwrap_or_else(|| panic!("{}: missing printed prowess trigger", f.face_id))
}

#[test]
fn q114_prowess_maps_definitions() {
    // Dwarven Forge-Chanter: PayLife Ward plus prowess, in printed line order.
    let chanter = face("dwarven_forge-chanter");
    assert_eq!(
        chanter.triggered_abilities.len(),
        2,
        "chanter: two triggers"
    );
    assert_eq!(
        chanter.triggered_abilities[0].trigger,
        TriggerCondition::WheneverSelfBecomesTarget {
            source: TargetingSourceFilter::SpellOrAbility,
            source_controller: CastTriggerPlayer::Opponent,
        }
    );
    let ward_program = chanter.triggered_abilities[0]
        .program
        .as_ref()
        .expect("chanter: ward program");
    let [ward_step] = ward_program.body.steps.as_slice() else {
        panic!("chanter: one ward step");
    };
    assert_eq!(ward_step.id, "ward");
    let InstructionKind::Perform(op) = &ward_step.kind else {
        panic!("chanter: ward performs a resolution cost");
    };
    let SpellEffectKind::CounterTriggeringStackObjectUnlessPays { cost } = &**op else {
        panic!("chanter: ward counters unless paid");
    };
    assert_eq!(
        *cost,
        ResolutionCost::PayLife { amount: 2 },
        "chanter: exact printed ward cost"
    );
    let chanter_prowess = prowess_trigger(chanter);
    assert!(matches!(
        chanter_prowess.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 1,
            ..
        }]
    ));

    // Ingenious Skaab: prowess plus the {U} +1/-1 activation.
    let skaab = face("ingenious_skaab");
    let skaab_prowess = prowess_trigger(skaab);
    assert!(matches!(
        skaab_prowess.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 1,
            ..
        }]
    ));
    let [activation] = skaab.activated_abilities.as_slice() else {
        panic!("skaab: one activation");
    };
    assert!(
        matches!(activation.costs.as_slice(), [AbilityCost::Mana(cost)] if cost.to_string() == "{U}")
    );
    assert!(matches!(
        activation.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: -1,
            ..
        }]
    ));

    // Jhessian Thief: prowess plus the combat-damage draw.
    let thief = face("jhessian_thief");
    let _ = prowess_trigger(thief);
    assert!(thief.triggered_abilities.iter().any(|ability| {
        ability.trigger == TriggerCondition::WheneverSelfDealsCombatDamageToPlayer
            && matches!(
                ability.effect.as_slice(),
                [SpellEffectKind::Draw {
                    count: Amount::Fixed(1),
                    ..
                }]
            )
    }));

    // Lotus-Eye Mystics: prowess plus the ETB enchantment return.
    let mystics = face("lotus-eye_mystics");
    let _ = prowess_trigger(mystics);
    let [SpellEffectKind::MoveGraveyardCards {
        filter,
        destination,
        ..
    }] = mystics
        .triggered_abilities
        .iter()
        .find(|ability| ability.trigger == TriggerCondition::WhenSelfEntersBattlefield)
        .map(|ability| ability.effect.as_slice())
        .unwrap_or_else(|| panic!("mystics: entry return"))
    else {
        panic!("mystics: one graveyard move");
    };
    assert_eq!(*destination, GraveyardDestination::Hand);
    assert_eq!(
        filter.owner,
        GraveyardOwner::Controller,
        "mystics: only its controller's graveyard"
    );
    let card_filter = filter.card.as_ref().expect("mystics: card filter");
    assert_eq!(card_filter.card_type, Some(CardTypeFilter::Enchantment));
}

#[test]
fn q114_batch_fingerprints_match_the_pinned_oracle_text() {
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
