#![allow(unused_imports)]
//! Registry conformance for the queue-v122 three-family batch:
//!
//! * `q122-01-additional-cost-sacrifice`: Infernal Plunge, Demon of Catastrophes, Kuldotha Rebirth,
//!   Incendiary Sabotage, Final Flare;
//! * `q122-02-self-cost-reduction`: Bone Picker, Cryptic Serpent, Wizard's Retort, Fantastic Bounce;
//! * `q122-03-combat-self-pump`: Sustainer of the Realm, Pygmy Troll, Fortress Cyclops.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. Expectations never derive from the definition under test.
use tricerules_cards::primitives::{
    AdditionalCost, Amount, CountExpression, EffectSubject, Keyword, PermanentTypeFilter,
    PlayerRecipient, SpellCostModifier, SpellEffectKind, TargetController, TargetKind,
    TriggerCondition,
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
        id: "infernal_plunge",
        face_id: "infernal_plunge",
        name: "Infernal Plunge",
        cost: "{R}",
        mana_value: 1,
        types: &["Sorcery"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "28e45e4553bb6235065794050e68980283e3473667a4febf2427ccfc7e2b6af9",
    },
    Identity {
        id: "demon_of_catastrophes",
        face_id: "demon_of_catastrophes",
        name: "Demon of Catastrophes",
        cost: "{2}{B}{B}",
        mana_value: 4,
        types: &["Creature", "Demon"],
        supertypes: &[],
        power: Some(6),
        toughness: Some(6),
        fingerprint: "651234ced879dd44bdfeb60aea831354d9c2f9cef2ca10cf5b0f467dc531cdc2",
    },
    Identity {
        id: "kuldotha_rebirth",
        face_id: "kuldotha_rebirth",
        name: "Kuldotha Rebirth",
        cost: "{R}",
        mana_value: 1,
        types: &["Sorcery"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "34ff86f7a0e058f57353c1f20be9124af942d808cfdc4be733c23c5435ee728c",
    },
    Identity {
        id: "incendiary_sabotage",
        face_id: "incendiary_sabotage",
        name: "Incendiary Sabotage",
        cost: "{2}{R}{R}",
        mana_value: 4,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "672dcca9070efabbc17752617b1b246df2f2a71e50a9183b3b449c1078c70f1b",
    },
    Identity {
        id: "final_flare",
        face_id: "final_flare",
        name: "Final Flare",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "ffec7691f5b4b37eb98660501daff0179a726c555bfd91857f0418f5ca8a197f",
    },
    Identity {
        id: "bone_picker",
        face_id: "bone_picker",
        name: "Bone Picker",
        cost: "{3}{B}",
        mana_value: 4,
        types: &["Creature", "Bird"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "7574cd724989b52e7fcd04ac3d9b3e94681bdd0e8de9173c15d0926dd33c0b47",
    },
    Identity {
        id: "cryptic_serpent",
        face_id: "cryptic_serpent",
        name: "Cryptic Serpent",
        cost: "{5}{U}{U}",
        mana_value: 7,
        types: &["Creature", "Serpent"],
        supertypes: &[],
        power: Some(6),
        toughness: Some(5),
        fingerprint: "7e01ea42f2b8eebc0a221ca922c2a842e5f05629cfbd5a187682ba9178998752",
    },
    Identity {
        id: "wizards_retort",
        face_id: "wizards_retort",
        name: "Wizard's Retort",
        cost: "{1}{U}{U}",
        mana_value: 3,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "ea6c5df2f85cb51788e7572b64c9f87e56498388847503c8bf57b68c872a558c",
    },
    Identity {
        id: "fantastic_bounce",
        face_id: "fantastic_bounce",
        name: "Fantastic Bounce",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Sorcery"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "a8dd45e9b80a2088e9e9619f307956e15da05afeae0d6dbba7bd28150bff27e2",
    },
    Identity {
        id: "sustainer_of_the_realm",
        face_id: "sustainer_of_the_realm",
        name: "Sustainer of the Realm",
        cost: "{2}{W}{W}",
        mana_value: 4,
        types: &["Creature", "Angel"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "905dc1f1758c9862c83d057b5e2aacfd88f55d14e4c4fd099832f340b60f3c5c",
    },
    Identity {
        id: "pygmy_troll",
        face_id: "pygmy_troll",
        name: "Pygmy Troll",
        cost: "{1}{G}",
        mana_value: 2,
        types: &["Creature", "Troll"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "0a5058473c52f8268027aa83b8b5d02a180ef7f1bbd3bc43a1e8b96c1e0ace46",
    },
    Identity {
        id: "fortress_cyclops",
        face_id: "fortress_cyclops",
        name: "Fortress Cyclops",
        cost: "{3}{R}{W}",
        mana_value: 5,
        types: &["Creature", "Cyclops", "Soldier"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "3349ff07ca0aa46b4d07c6067a64e69aa19be674a25ad38d143d678aca42a026",
    },
];

#[test]
fn q122_batch_identity_and_mana_values_match_the_pinned_bulk() {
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
fn q122_batch_fingerprints_match_the_pinned_oracle_text() {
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
fn q122_sac_cost_cards_map_their_printed_sacrifice_cost_and_payload() {
    let plunge = face("infernal_plunge");
    assert!(matches!(
        plunge.additional_costs.as_slice(),
        [AdditionalCost::SacrificePermanent { filter }]
            if filter.kind == TargetKind::Creature
    ));
    assert!(matches!(
        plunge.spell_effect.as_slice(),
        [SpellEffectKind::AddMana { amount, .. }] if amount.r == 3
    ));

    let demon = face("demon_of_catastrophes");
    assert_eq!(demon.keywords, [Keyword::Flying, Keyword::Trample]);
    assert!(matches!(
        demon.additional_costs.as_slice(),
        [AdditionalCost::SacrificePermanent { filter }]
            if filter.kind == TargetKind::Creature
    ));
    assert!(
        demon.spell_effect.is_empty(),
        "no spell effect on a creature"
    );

    let rebirth = face("kuldotha_rebirth");
    assert!(matches!(
        rebirth.additional_costs.as_slice(),
        [AdditionalCost::SacrificePermanent { filter }]
            if filter.permanent_types == [PermanentTypeFilter::Artifact]
    ));
    assert!(matches!(
        rebirth.spell_effect.as_slice(),
        [SpellEffectKind::CreateTokens {
            token,
            count: Amount::Fixed(3),
            ..
        }] if token == "goblin_r_1_1"
    ));

    let sabotage = face("incendiary_sabotage");
    assert!(matches!(
        sabotage.additional_costs.as_slice(),
        [AdditionalCost::SacrificePermanent { filter }]
            if filter.permanent_types == [PermanentTypeFilter::Artifact]
    ));
    assert!(matches!(
        sabotage.spell_effect.as_slice(),
        [SpellEffectKind::DamageAll {
            amount: Amount::Fixed(3),
            kind,
            ..
        }] if kind.kind == TargetKind::Creature
    ));

    let flare = face("final_flare");
    let [AdditionalCost::SacrificePermanent { filter }] = flare.additional_costs.as_slice() else {
        panic!("Final Flare: exactly one additional sacrifice");
    };
    let branches = filter.any_of.as_ref().expect("disjunctive sacrifice cost");
    assert_eq!(branches.len(), 2, "creature or enchantment branches");
    assert_eq!(branches[0].kind, TargetKind::Creature);
    assert_eq!(branches[0].controller, TargetController::You);
    assert!(branches[0].permanent_types.is_empty());
    assert_eq!(branches[1].kind, TargetKind::AnyPermanent);
    assert_eq!(branches[1].controller, TargetController::You);
    assert_eq!(
        branches[1].permanent_types,
        [PermanentTypeFilter::Enchantment]
    );
    assert!(matches!(
        flare.spell_effect.as_slice(),
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(5),
            target,
        }] if target.kind == TargetKind::Creature
    ));
}

#[test]
fn q122_cost_reduction_cards_map_their_printed_reduction_and_body() {
    let picker = face("bone_picker");
    assert_eq!(picker.keywords, [Keyword::Flying, Keyword::Deathtouch]);
    assert!(matches!(
        picker.cost_modifiers.as_slice(),
        [SpellCostModifier::ConditionalGenericReduction { amount: 3, condition }]
            if matches!(
                condition,
                tricerules_cards::primitives::GameCondition::Quantity {
                    count: CountExpression::CreatureDeathsThisTurn,
                    min: Some(1),
                    ..
                }
            )
    ));

    let serpent = face("cryptic_serpent");
    assert!(matches!(
        serpent.cost_modifiers.as_slice(),
        [SpellCostModifier::GenericReduction { amount: Amount::Count(count) }]
            if format!("{count:?}").contains("Graveyard")
                && format!("{count:?}").contains("InstantOrSorcery")
                && format!("{count:?}").contains("owners: Controller")
                && !format!("{count:?}").contains("owners: All")
    ));

    let retort = face("wizards_retort");
    assert!(matches!(
        retort.cost_modifiers.as_slice(),
        [SpellCostModifier::ConditionalGenericReduction { amount: 1, condition }]
            if format!("{condition:?}").contains("Wizard")
                && format!("{condition:?}").contains("AnyPermanent")
                && format!("{condition:?}").contains("controllers: Controller")
                && !format!("{condition:?}").contains("kind: Creature")
    ));
    assert!(matches!(
        retort.spell_effect.as_slice(),
        [SpellEffectKind::CounterTargetSpell { .. }]
    ));

    let bounce = face("fantastic_bounce");
    assert!(matches!(
        bounce.cost_modifiers.as_slice(),
        [SpellCostModifier::TargetMatchGenericReduction {
            amount: 2,
            filter: tricerules_cards::primitives::TargetMatchFilter::Battlefield(filter),
        }] if filter.kind == TargetKind::Creature && filter.tapped == Some(true)
    ));
    assert!(matches!(
        bounce.spell_effect.as_slice(),
        [
            SpellEffectKind::ReturnToOwnersHand {
                subject: EffectSubject::Chosen(_)
            },
            SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            },
        ]
    ));
    assert_eq!(
        bounce
            .targeting
            .as_ref()
            .expect("one target group")
            .groups
            .len(),
        1,
        "one nonland-permanent target group"
    );
}

#[test]
fn q122_combat_pump_cards_map_their_printed_trigger_and_pump() {
    let sustainer = face("sustainer_of_the_realm");
    assert_eq!(sustainer.keywords, [Keyword::Flying]);
    let [block] = sustainer.triggered_abilities.as_slice() else {
        panic!("Sustainer: one block trigger");
    };
    assert!(matches!(
        block.trigger,
        TriggerCondition::WheneverSelfBlocksCreature { .. }
    ));
    assert_eq!(
        block.effect,
        [SpellEffectKind::PumpTarget {
            power: 0,
            toughness: 2,
            scale: None,
            subject: EffectSubject::Source,
        }]
    );
    assert_eq!(
        block.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );

    let troll = face("pygmy_troll");
    let [becomes_blocked] = troll.triggered_abilities.as_slice() else {
        panic!("Pygmy Troll: one becomes-blocked trigger");
    };
    assert!(matches!(
        becomes_blocked.trigger,
        TriggerCondition::WheneverSelfBecomesBlockedByCreature { .. }
    ));
    assert_eq!(
        becomes_blocked.effect,
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 1,
            scale: None,
            subject: EffectSubject::Source,
        }]
    );
    let [regenerate] = troll.activated_abilities.as_slice() else {
        panic!("Pygmy Troll: one regenerate activation");
    };
    assert_eq!(
        regenerate.costs,
        [tricerules_cards::primitives::AbilityCost::Mana(
            ManaCost::parse("{G}").unwrap()
        )]
    );
    assert_eq!(
        regenerate.effect,
        [SpellEffectKind::Regenerate {
            subject: EffectSubject::Source,
        }]
    );

    let cyclops = face("fortress_cyclops");
    assert_eq!(cyclops.triggered_abilities.len(), 2);
    assert!(matches!(
        cyclops.triggered_abilities[0].trigger,
        TriggerCondition::WheneverSelfAttacks { .. }
    ));
    assert_eq!(
        cyclops.triggered_abilities[0].effect,
        [SpellEffectKind::PumpTarget {
            power: 3,
            toughness: 0,
            scale: None,
            subject: EffectSubject::Source,
        }]
    );
    assert!(matches!(
        cyclops.triggered_abilities[1].trigger,
        TriggerCondition::WheneverSelfBlocksCreature { .. }
    ));
    assert_eq!(
        cyclops.triggered_abilities[1].effect,
        [SpellEffectKind::PumpTarget {
            power: 0,
            toughness: 3,
            scale: None,
            subject: EffectSubject::Source,
        }]
    );
}
