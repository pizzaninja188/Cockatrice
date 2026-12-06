//! Registry conformance for spells that send another spell off the stack (#356).
//!
//! Remand, Lapse of Certainty, Dissipate and Void Shatter counter one target spell and name
//! where the countered card goes instead of its owner's graveyard (CR 701.6a, 614.1a). Take It
//! Back returns one target spell to its owner's hand without countering it. Names, costs and
//! bodies are printed data; each fingerprint is SHA-256 of the exact pinned normalized Oracle
//! text of that face.

use tricerules_cards::primitives::{
    SpellCardDestination, SpellEffectKind, StackSpellFilter, TriggerCondition,
};
use tricerules_cards::{CharacteristicDefiningAbility, Keyword, Layout};

const COUNTERS: &[(&str, &str, &str, SpellCardDestination)] = &[
    (
        "remand",
        "Remand",
        "{1}{U}",
        SpellCardDestination::OwnersHand,
    ),
    (
        "lapse_of_certainty",
        "Lapse of Certainty",
        "{2}{W}",
        SpellCardDestination::OwnersLibraryTop,
    ),
    (
        "dissipate",
        "Dissipate",
        "{1}{U}{U}",
        SpellCardDestination::Exile,
    ),
    (
        "void_shatter",
        "Void Shatter",
        "{1}{U}{U}",
        SpellCardDestination::Exile,
    ),
];

const FINGERPRINTS: &[(&str, &str, &str, &str)] = &[
    (
        "remand",
        "Remand",
        "remand",
        "f5a9b592b84ea611dbfa6dcd6825ad9b8ce3beed46a71cbb86fc6ac2bd444db4",
    ),
    (
        "lapse_of_certainty",
        "Lapse of Certainty",
        "lapse_of_certainty",
        "98692f43b331fadfd49f56d898b68857f421570e3bae2d75c327f215f40f10a6",
    ),
    (
        "dissipate",
        "Dissipate",
        "dissipate",
        "2c5e60ceed26383d10caa765fa6dae0ba5c47670a768beaf46305d54c043ea2f",
    ),
    (
        "void_shatter",
        "Void Shatter",
        "void_shatter",
        "ff7e26bf3c5ad54d2c58e06c72c30df3b36fe4d58289510d769534970505c18a",
    ),
    (
        "spellscorn_coven_take_it_back",
        "Spellscorn Coven // Take It Back",
        "spellscorn_coven",
        "f5e95dd013293015592d3b34af7d511c1d19e067a65ceb230882042e4229ad84",
    ),
    (
        "spellscorn_coven_take_it_back",
        "Spellscorn Coven // Take It Back",
        "take_it_back",
        "1841dec9c65e02e7a1873c8a77691de2cbfd545f01c0fdf3c97386ebc666a677",
    ),
];

#[test]
fn issue_356_counters_map_their_printed_destinations() {
    let registry = tricerules_cards::registry::global();
    for &(id, name, mana, destination) in COUNTERS {
        let definition = registry.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(registry.id_for_name(name), Some(id), "{id}");
        let f = definition.primary_face();
        assert_eq!(f.face_id.as_str(), id, "{id}");
        assert_eq!(f.name, name, "{id}");
        assert_eq!(f.mana_cost.to_string(), mana, "{id}");
        assert_eq!(f.types, ["Instant"], "{id}");
        assert!(f.targeting.is_none(), "{id}: the spell target is inferred");
        let (counter, rest) = f.spell_effect.split_first().expect("a counter");
        assert_eq!(
            counter,
            &SpellEffectKind::CounterTargetSpell {
                spell_filter: StackSpellFilter::default(),
                unless_controller_pays: None,
                unless_controller_pays_by_cast_cost: None,
                destination,
            },
            "{id}"
        );
        if id == "remand" {
            assert!(
                matches!(rest, [SpellEffectKind::Draw { count, .. }] if *count == tricerules_cards::Amount::Fixed(1)),
                "Remand then draws one card"
            );
        } else {
            assert!(rest.is_empty(), "{id}");
        }
        let devoid = f
            .characteristic_defining_abilities
            .iter()
            .any(|ability| matches!(ability.definition, CharacteristicDefiningAbility::Devoid));
        assert_eq!(devoid, id == "void_shatter", "{id} devoid");
        assert_eq!(f.colors().is_empty(), id == "void_shatter", "{id} colors");
    }
}

#[test]
fn issue_356_spellscorn_coven_take_it_back_maps_both_faces() {
    let registry = tricerules_cards::registry::global();
    let id = "spellscorn_coven_take_it_back";
    let definition = registry.get(id).expect("Spellscorn Coven");
    assert_eq!(definition.layout, Layout::Adventure);
    assert_eq!(
        registry.id_for_name("Spellscorn Coven // Take It Back"),
        Some(id)
    );
    let [coven, take_it_back] = definition.faces.as_slice() else {
        panic!("an Adventure has two faces");
    };
    assert_eq!(coven.name, "Spellscorn Coven");
    assert_eq!(coven.mana_cost.to_string(), "{3}{B}");
    assert_eq!(coven.types, ["Creature", "Faerie", "Warlock"]);
    assert_eq!((coven.power, coven.toughness), (Some(2), Some(3)));
    assert_eq!(coven.keywords, [Keyword::Flying]);
    let [trigger] = coven.triggered_abilities.as_slice() else {
        panic!("one entry trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::Discard { .. }]
    ));

    assert_eq!(take_it_back.name, "Take It Back");
    assert_eq!(take_it_back.mana_cost.to_string(), "{2}{U}");
    assert_eq!(take_it_back.types, ["Instant", "Adventure"]);
    assert_eq!(
        take_it_back.spell_effect,
        [SpellEffectKind::ReturnTargetSpellToOwnersHand {
            spell_filter: StackSpellFilter::default(),
        }]
    );
}

#[test]
fn issue_356_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for &(id, name, face_id, expected) in FINGERPRINTS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t{name}\t{face_id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}/{face_id}"));
        let fields: Vec<&str> = row.trim_end().split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[4], expected, "fingerprint drift for {id}/{face_id}");
    }
}
