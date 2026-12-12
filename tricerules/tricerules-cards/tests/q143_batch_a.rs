//! Registry conformance for the queue-v143 three-family batch:
//!
//! * `q143-01-unblockable-cant-block`: Changeling Outcast, Inkfathom Infiltrator, Tormented Soul;
//! * `q143-02-target-player-discard`: Mind Ravel, Skull Fracture, Unhinge;
//! * `q143-03-tap-target-player-lose-life`: Blightspeaker, Cackling Imp, Onyx Goblet.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CardTypeFilter, HandCardAction, HandCardChooser, Keyword, PlayerRecipient,
    SearchDestination, SpellEffectKind, StaticAbilityDef, TargetKind, TriggerCondition,
};
use tricerules_cards::{
    registry, CardDefinition, CardFace, CharacteristicDefiningAbility, Color, Layout, ManaCost,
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
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    // q143-01 unblockable and can't block
    Identity {
        id: "changeling_outcast",
        name: "Changeling Outcast",
        cost: "{B}",
        mana_value: 1,
        types: &["Creature", "Shapeshifter"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "6bde739f2c41f8520575592dcf0148bea84afe0f628d271778ede5e606e312e7",
    },
    Identity {
        id: "inkfathom_infiltrator",
        name: "Inkfathom Infiltrator",
        cost: "{U/B}{U/B}",
        mana_value: 2,
        types: &["Creature", "Merfolk", "Rogue"],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "3a9fd56f0a478a0268d85364956b78d4073c8c457b54ac63171e5112dd046436",
    },
    Identity {
        id: "tormented_soul",
        name: "Tormented Soul",
        cost: "{B}",
        mana_value: 1,
        types: &["Creature", "Spirit"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "3a9fd56f0a478a0268d85364956b78d4073c8c457b54ac63171e5112dd046436",
    },
    // q143-02 target player discards a card
    Identity {
        id: "mind_ravel",
        name: "Mind Ravel",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "77d00c2c14c9b410b01729a8bf85a612bed775f5ce6ab67c6b828d4f9db2a630",
    },
    Identity {
        id: "skull_fracture",
        name: "Skull Fracture",
        cost: "{B}",
        mana_value: 1,
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "2c9839d2f2cc70cd862405c623c858ebaced7c6725073aa93422897203a90a45",
    },
    Identity {
        id: "unhinge",
        name: "Unhinge",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "b2f5408215474862b11067049b918af4b3035e6a27a37b5b0fcda6e0330670a5",
    },
    // q143-03 tap for target player loses 1 life
    Identity {
        id: "blightspeaker",
        name: "Blightspeaker",
        cost: "{1}{B}",
        mana_value: 2,
        types: &["Creature", "Human", "Rebel", "Cleric"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "dab6d1c68066b4a931bf3a87ee19604ca3ed3329596e27d6977fc0de009fa005",
    },
    Identity {
        id: "cackling_imp",
        name: "Cackling Imp",
        cost: "{2}{B}{B}",
        mana_value: 4,
        types: &["Creature", "Imp"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "eafecb29336ca24aa9c820ee002460a4d11f756c61b7273d93b46ae597780a1f",
    },
    Identity {
        id: "onyx_goblet",
        name: "Onyx Goblet",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Artifact"],
        power: None,
        toughness: None,
        fingerprint: "18e42b8c8cd705383f0810bc0899735126a7d3e11d06c8abc455d94843a8c902",
    },
];

#[test]
fn q143_batch_identity_matches_the_pinned_bulk() {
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
fn q143_batch_fingerprints_match_the_pinned_oracle_text() {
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

#[test]
fn q143_unblockable_cards_match_the_printed_restriction() {
    for id in [
        "changeling_outcast",
        "inkfathom_infiltrator",
        "tormented_soul",
    ] {
        let card = face(id);
        let [ability] = card.static_abilities.as_slice() else {
            panic!(
                "{id}: exactly one static ability, got {:?}",
                card.static_abilities
            );
        };
        assert_eq!(ability.ability_id.as_str(), "static_01", "{id}: stable id");
        let StaticAbilityDef::SelfCombatRestriction { restriction, .. } = &ability.definition
        else {
            panic!("{id}: expected a self combat restriction");
        };
        assert!(restriction.cant_block, "{id}: can't block");
        assert!(restriction.cant_be_blocked, "{id}: can't be blocked");
        assert!(
            restriction.cant_be_blocked_by.is_empty(),
            "{id}: no per-creature evasion filter"
        );
        if id == "changeling_outcast" {
            assert_eq!(
                card.characteristic_defining_abilities,
                [CharacteristicDefiningAbility::Changeling],
                "{id}: printed changeling CDA"
            );
        } else {
            assert!(
                card.characteristic_defining_abilities.is_empty(),
                "{id}: no CDA"
            );
        }
    }
}

#[test]
fn q143_discard_cards_match_the_printed_discard_and_riders() {
    for id in ["mind_ravel", "skull_fracture", "unhinge"] {
        let card = face(id);
        let [SpellEffectKind::ChooseHandCards {
            action,
            count,
            target,
            chooser,
            optional,
            ..
        }, rest @ ..] = card.spell_effect.as_slice()
        else {
            panic!(
                "{id}: one targeted hand choice first, got {:?}",
                card.spell_effect
            );
        };
        assert_eq!(*action, HandCardAction::Discard, "{id}: discard");
        assert_eq!(*count, 1, "{id}: one card");
        assert_eq!(target.kind, TargetKind::AnyPlayer, "{id}: any player");
        assert_eq!(
            *chooser,
            HandCardChooser::AffectedPlayer,
            "{id}: the targeted player chooses"
        );
        assert!(!*optional, "{id}: mandatory discard");
        match id {
            "mind_ravel" => {
                let [SpellEffectKind::CreateDelayedTrigger {
                    subject: None,
                    ability,
                    ..
                }] = rest
                else {
                    panic!("{id}: one subjectless delayed draw, got {rest:?}");
                };
                assert_eq!(
                    ability.trigger,
                    TriggerCondition::AtBeginningOfNextTurnUpkeep,
                    "{id}: next upkeep"
                );
                assert_eq!(
                    ability.effect,
                    [SpellEffectKind::Draw {
                        who: PlayerRecipient::Controller,
                        count: Amount::Fixed(1),
                    }],
                    "{id}: controller draws one"
                );
            }
            "skull_fracture" => {
                assert!(rest.is_empty(), "{id}: no other effect");
                assert_eq!(
                    card.flashback_cost,
                    Some(cost("{3}{B}")),
                    "{id}: printed flashback cost"
                );
            }
            "unhinge" => {
                assert_eq!(
                    rest,
                    [SpellEffectKind::Draw {
                        who: PlayerRecipient::Controller,
                        count: Amount::Fixed(1),
                    }],
                    "{id}: printed draw"
                );
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn q143_life_cards_match_the_printed_tap_ability_and_tutor() {
    for id in ["blightspeaker", "cackling_imp", "onyx_goblet"] {
        let card = face(id);
        let [first, rest @ ..] = card.activated_abilities.as_slice() else {
            panic!("{id}: at least one activated ability");
        };
        assert_eq!(first.ability_id.as_str(), "activated_01", "{id}: stable id");
        assert_eq!(first.costs, [AbilityCost::Tap], "{id}: tap cost");
        let [SpellEffectKind::TargetPlayerLosesLife { amount, target }] = first.effect.as_slice()
        else {
            panic!("{id}: target player loses life, got {:?}", first.effect);
        };
        assert_eq!(*amount, 1, "{id}: printed one life");
        assert_eq!(target.kind, TargetKind::AnyPlayer, "{id}: any player");
        match id {
            "blightspeaker" => {
                let [second] = rest else {
                    panic!("{id}: exactly two activated abilities");
                };
                assert_eq!(
                    second.costs,
                    [AbilityCost::Mana(cost("{4}")), AbilityCost::Tap],
                    "{id}: printed {{4}} and tap"
                );
                let [SpellEffectKind::SearchLibrary {
                    filter,
                    destination,
                    ..
                }] = second.effect.as_slice()
                else {
                    panic!("{id}: Rebel tutor, got {:?}", second.effect);
                };
                assert_eq!(
                    *destination,
                    SearchDestination::Battlefield { tapped: false },
                    "{id}: enters untapped"
                );
                let filter = filter.as_ref().expect("typed search filter");
                assert_eq!(
                    filter.card_type,
                    Some(CardTypeFilter::NonlandPermanent),
                    "{id}: permanent card"
                );
                assert_eq!(filter.required_subtypes, ["Rebel"], "{id}: Rebel subtype");
                assert_eq!(filter.max_mana_value, Some(3), "{id}: printed cap");
            }
            "cackling_imp" => {
                assert!(rest.is_empty(), "{id}: one activated ability");
                assert!(
                    card.keywords.contains(&Keyword::Flying),
                    "{id}: printed flying"
                );
            }
            "onyx_goblet" => {
                assert!(rest.is_empty(), "{id}: one activated ability");
                assert!(card.types.iter().any(|t| t == "Artifact"), "{id}: artifact");
                assert_eq!(
                    card.colors(),
                    [Color::Black],
                    "{id}: the 2008-10-01 colored-artifact ruling"
                );
            }
            _ => unreachable!(),
        }
    }
}
