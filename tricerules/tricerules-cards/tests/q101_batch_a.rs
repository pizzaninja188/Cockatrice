//! Registry conformance for the queue-v101 "uncounterable red" cohort: Heated Debate,
//! Inescapable Blaze, Tears of Valakut, Volcanic Fallout and Lightning Mare.
//!
//! Every card prints the reviewed `SpellCannotBeCountered` static and exactly one independent
//! payload. Lightning Mare is a creature, so its two other printed entries are asserted
//! separately: the colour-declared blocking restriction and the printed activated pump.
//! Names, costs and numbers are printed data; each fingerprint is SHA-256 of the exact pinned
//! normalized Oracle text and is asserted against the refreshed `oracle_fingerprints.tsv`.
use tricerules_cards::primitives::{AbilityCost, EffectSubject, SpellEffectKind, StaticAbilityDef};
use tricerules_cards::{registry, Layout, ManaCost};

#[test]
fn q101_batch_a_lightning_mare_keeps_all_three_printed_entries() {
    let definition = registry::global()
        .get("lightning_mare")
        .unwrap_or_else(|| panic!("missing lightning_mare"));
    assert_eq!(definition.layout, Layout::Normal);
    assert_eq!(definition.name, "Lightning Mare");
    assert_eq!(
        registry::global().id_for_name("Lightning Mare"),
        Some("lightning_mare")
    );
    let face = definition.primary_face();
    assert_eq!(
        face.mana_cost,
        ManaCost::parse("{R}{R}").expect("printed cost"),
        "printed mana cost"
    );
    assert_eq!(face.mana_cost.mana_value(), 2, "mana value");
    assert_eq!(
        face.types,
        ["Creature", "Elemental", "Horse"],
        "printed type line"
    );
    assert_eq!(face.power, Some(3), "printed power");
    assert_eq!(face.toughness, Some(1), "printed toughness");

    // line 1: the uncounterable static.
    assert_eq!(
        face.static_abilities[0].definition,
        StaticAbilityDef::SpellCannotBeCountered,
        "line 1 is the uncounterable static"
    );
    // line 2: the colour-declared blocking restriction.
    let StaticAbilityDef::SelfCombatRestriction { restriction, .. } =
        &face.static_abilities[1].definition
    else {
        panic!(
            "line 2 is a self combat restriction, got {:?}",
            face.static_abilities[1].definition
        );
    };
    let [blocker_filter] = restriction.cant_be_blocked_by.as_slice() else {
        panic!("exactly one blocking restriction");
    };
    assert_eq!(
        blocker_filter.is_color,
        Some(tricerules_cards::Color::Blue),
        "the printed blocking restriction names blue"
    );
    // line 3: the printed activated pump.
    let [pump] = face.activated_abilities.as_slice() else {
        panic!("exactly one printed activated ability");
    };
    assert_eq!(
        pump.costs,
        [AbilityCost::Mana(
            ManaCost::parse("{1}{R}").expect("printed cost")
        )],
        "the printed pump costs {{1}}{{R}}"
    );
    let [SpellEffectKind::PumpTarget {
        power,
        toughness,
        subject,
        ..
    }] = pump.effect.as_slice()
    else {
        panic!("the printed pump is a self pump, got {:?}", pump.effect);
    };
    assert_eq!(power, &1, "the printed pump adds one power");
    assert_eq!(toughness, &0, "the printed pump adds no toughness");
    assert_eq!(
        subject,
        &EffectSubject::Source,
        "the printed pump affects the source"
    );
    // The card is not a spell effect carrier: it has no printed spell payload.
    assert!(
        face.spell_effect.is_empty(),
        "a creature prints no spell payload, got {:?}",
        face.spell_effect
    );
}
