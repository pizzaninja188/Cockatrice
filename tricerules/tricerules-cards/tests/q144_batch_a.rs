//! Registry conformance for the queue-v144 three-family batch:
//!
//! * `q144-01-power-threshold-block`: Brassclaw Orcs, Ironclaw Buzzardiers, Ironclaw Orcs;
//! * `q144-02-linked-exile-etb`: Alabaster Host Intercessor, Banisher Priest, Fairgrounds Warden;
//! * `q144-03-aura-shrink-strip`: Duskmourn's Domination, Fresh Start, Mystic Subdual.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, EffectSubject, Keyword, PowerComparison, SearchDestination, SpellEffectKind,
    StaticAbilityDef, TargetController, TargetKind, TriggerCondition,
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
    // q144-01 can't block creatures with power 2 or greater
    Identity {
        id: "brassclaw_orcs",
        name: "Brassclaw Orcs",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Creature", "Orc"],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "31cb273ec195b121fe8053ac227bfc98f21cccb0f9424768b360820b564cf406",
    },
    Identity {
        id: "ironclaw_buzzardiers",
        name: "Ironclaw Buzzardiers",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Creature", "Orc", "Scout"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "ef20634e8d2f214804ba034a50fd00d06b2920ccf287b5af38f55727c4026b80",
    },
    Identity {
        id: "ironclaw_orcs",
        name: "Ironclaw Orcs",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Creature", "Orc"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "31cb273ec195b121fe8053ac227bfc98f21cccb0f9424768b360820b564cf406",
    },
    // q144-02 exile target creature until this creature leaves
    Identity {
        id: "alabaster_host_intercessor",
        name: "Alabaster Host Intercessor",
        cost: "{5}{W}",
        mana_value: 6,
        types: &["Creature", "Phyrexian", "Samurai"],
        power: Some(3),
        toughness: Some(4),
        fingerprint: "e900157dbfa2da57f0fe18436b94109fcdbf337f027d484149ffbc35a969ae71",
    },
    Identity {
        id: "banisher_priest",
        name: "Banisher Priest",
        cost: "{1}{W}{W}",
        mana_value: 3,
        types: &["Creature", "Human", "Cleric"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "34fcfa039a9f50454fc9748a4e6a92edfdb654adfbcbde25d31ca569d71be75f",
    },
    Identity {
        id: "fairgrounds_warden",
        name: "Fairgrounds Warden",
        cost: "{2}{W}",
        mana_value: 3,
        types: &["Creature", "Dwarf", "Soldier"],
        power: Some(1),
        toughness: Some(3),
        fingerprint: "34fcfa039a9f50454fc9748a4e6a92edfdb654adfbcbde25d31ca569d71be75f",
    },
    // q144-03 Aura shrink and remove abilities
    Identity {
        id: "duskmourns_domination",
        name: "Duskmourn's Domination",
        cost: "{4}{U}{U}",
        mana_value: 6,
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "2c4e64f08780b24e0d741636cb345e274e2f775abeeb4ffc9a352cc10f6becbe",
    },
    Identity {
        id: "fresh_start",
        name: "Fresh Start",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "1296a3e7b2f5953bf773551acd5fc483c7011e0e843a7e9330b15a5f06826c11",
    },
    Identity {
        id: "mystic_subdual",
        name: "Mystic Subdual",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "0935bd82d28dbdc4c7bfcf4b7c925d19141318d476189bed26e74a03e2cf6f16",
    },
];

#[test]
fn q144_batch_identity_matches_the_pinned_bulk() {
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
fn q144_batch_fingerprints_match_the_pinned_oracle_text() {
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
fn q144_power_cards_match_the_printed_restriction() {
    for id in ["brassclaw_orcs", "ironclaw_buzzardiers", "ironclaw_orcs"] {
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
        assert!(
            !restriction.cant_block,
            "{id}: the restriction is selective"
        );
        let [filter] = restriction.cant_block_creatures_matching.as_slice() else {
            panic!("{id}: one prohibited blocker filter");
        };
        assert_eq!(filter.kind, TargetKind::Creature, "{id}: creatures");
        assert_eq!(
            filter.power,
            Some(PowerComparison::AtLeast(2)),
            "{id}: power 2 or greater"
        );
        if id == "ironclaw_buzzardiers" {
            let [activated] = card.activated_abilities.as_slice() else {
                panic!("{id}: exactly one activated ability");
            };
            assert_eq!(
                activated.costs,
                [AbilityCost::Mana(cost("{R}"))],
                "{id}: printed {{R}}"
            );
            let [SpellEffectKind::GrantKeywords { subject, keywords }] =
                activated.effect.as_slice()
            else {
                panic!("{id}: flying grant, got {:?}", activated.effect);
            };
            assert_eq!(*subject, EffectSubject::Source, "{id}: the source");
            assert_eq!(keywords, &[Keyword::Flying], "{id}: flying");
        } else {
            assert!(
                card.activated_abilities.is_empty(),
                "{id}: no activated ability"
            );
        }
    }
}

#[test]
fn q144_exile_cards_match_the_printed_entry_trigger() {
    for id in [
        "alabaster_host_intercessor",
        "banisher_priest",
        "fairgrounds_warden",
    ] {
        let card = face(id);
        let [ability] = card.triggered_abilities.as_slice() else {
            panic!("{id}: exactly one triggered ability");
        };
        assert_eq!(
            ability.trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{id}: entry trigger"
        );
        let [SpellEffectKind::ExileUntilSourceLeaves { target }] = ability.effect.as_slice() else {
            panic!("{id}: linked exile, got {:?}", ability.effect);
        };
        assert_eq!(target.kind, TargetKind::Creature, "{id}: creature only");
        assert_eq!(
            target.controller,
            TargetController::Opponent,
            "{id}: an opponent's creature"
        );
        assert!(
            ability.targeting.is_some(),
            "{id}: the printed target is chosen as the trigger goes on the stack"
        );
        if id == "alabaster_host_intercessor" {
            let [activated] = card.activated_abilities.as_slice() else {
                panic!("{id}: exactly one activated ability");
            };
            assert_eq!(
                activated.costs,
                [AbilityCost::Mana(cost("{2}")), AbilityCost::DiscardSelf],
                "{id}: printed Plainscycling cost"
            );
            let [SpellEffectKind::SearchLibrary {
                filter,
                destination,
                reveal,
                ..
            }] = activated.effect.as_slice()
            else {
                panic!("{id}: Plains search, got {:?}", activated.effect);
            };
            let filter = filter.as_ref().expect("typed search filter");
            assert_eq!(filter.required_subtypes, ["Plains"], "{id}: Plains only");
            assert_eq!(
                *destination,
                SearchDestination::Hand,
                "{id}: the found card goes to hand"
            );
            assert!(*reveal, "{id}: the found card is revealed");
        } else {
            assert!(
                card.activated_abilities.is_empty(),
                "{id}: no activated ability"
            );
        }
    }
}

#[test]
fn q144_aura_cards_match_the_printed_attached_modifier() {
    for (id, delta_power, controls) in [
        ("duskmourns_domination", -3, true),
        ("fresh_start", -5, false),
        ("mystic_subdual", -2, false),
    ] {
        let card = face(id);
        let [SpellEffectKind::AuraAttach { target }] = card.spell_effect.as_slice() else {
            panic!("{id}: Aura attach, got {:?}", card.spell_effect);
        };
        assert_eq!(target.kind, TargetKind::Creature, "{id}: enchant creature");
        assert_eq!(
            target.controller,
            TargetController::Any,
            "{id}: any controller's creature"
        );
        assert_eq!(target.tapped, None, "{id}: tapped is not constrained");
        assert_eq!(target.not_color, None, "{id}: no excluded color");
        assert_eq!(target.is_color, None, "{id}: no required color");
        assert_eq!(target.min_colors, None, "{id}: no minimum color count");
        assert_eq!(target.max_colors, None, "{id}: no maximum color count");
        assert!(target.required_subtypes.is_empty(), "{id}: no subtype");
        assert!(
            target.excluded_subtypes.is_empty(),
            "{id}: no excluded subtype"
        );
        assert!(target.permanent_types.is_empty(), "{id}: no extra type");
        let modifiers: Vec<_> = card
            .static_abilities
            .iter()
            .filter(|ability| {
                matches!(
                    ability.definition,
                    StaticAbilityDef::AttachedModifier { .. }
                )
            })
            .collect();
        let [modifier] = modifiers.as_slice() else {
            panic!("{id}: exactly one attached modifier");
        };
        let StaticAbilityDef::AttachedModifier {
            delta_power: printed_delta,
            delta_toughness,
            remove_all_abilities,
            ..
        } = &modifier.definition
        else {
            unreachable!();
        };
        assert_eq!(*printed_delta, delta_power, "{id}: printed power delta");
        assert_eq!(*delta_toughness, 0, "{id}: printed zero toughness delta");
        assert!(*remove_all_abilities, "{id}: loses all abilities");
        let control_entries = card
            .static_abilities
            .iter()
            .filter(|ability| matches!(ability.definition, StaticAbilityDef::ControlsAttached))
            .count();
        assert_eq!(
            control_entries,
            usize::from(controls),
            "{id}: control-changing static entry"
        );
        assert!(
            card.keywords.contains(&Keyword::Flash) == (id != "duskmourns_domination"),
            "{id}: printed flash"
        );
    }
}
