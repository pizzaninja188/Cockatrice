//! Registry conformance for the queue-v101 "uncounterable red" cohort: Heated Debate,
//! Inescapable Blaze, Tears of Valakut, Volcanic Fallout and Lightning Mare.
//!
//! Every card prints the reviewed `SpellCannotBeCountered` static and exactly one independent
//! payload. Lightning Mare is a creature, so its two other printed entries are asserted
//! separately: the colour-declared blocking restriction and the printed activated pump.
//! Names, costs and numbers are printed data; each fingerprint is SHA-256 of the exact pinned
//! normalized Oracle text and is asserted against the refreshed `oracle_fingerprints.tsv`.
use tricerules_cards::primitives::{
    AbilityCost, Amount, EffectSubject, MassPlayerSet, PermanentTypeFilter, SpellEffectKind,
    StaticAbilityDef, TargetKind,
};
use tricerules_cards::{registry, Layout, ManaCost};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    payload: ExpectedPayload,
    oracle_text_sha256: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ExpectedPayload {
    /// Four to a chosen creature or planeswalker.
    CreatureOrPlaneswalkerFour,
    /// Six to any target.
    AnyTargetSix,
    /// Five to a chosen creature with flying.
    FlyingCreatureFive,
    /// Two to each creature and each player.
    EachCreatureAndPlayerTwo,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "heated_debate",
        name: "Heated Debate",
        mana_cost: "{2}{R}",
        mana_value: 3,
        payload: ExpectedPayload::CreatureOrPlaneswalkerFour,
        oracle_text_sha256: "81ec953f5b26b5dd4ec0f930b3f31703ac5e106561c876d0bb17e7fd6265451e",
    },
    ExpectedCard {
        id: "inescapable_blaze",
        name: "Inescapable Blaze",
        mana_cost: "{4}{R}{R}",
        mana_value: 6,
        payload: ExpectedPayload::AnyTargetSix,
        oracle_text_sha256: "716510f8baf8abed007b88b9648ebeed98e2e35009a4521671e31d8ef9824d2a",
    },
    ExpectedCard {
        id: "tears_of_valakut",
        name: "Tears of Valakut",
        mana_cost: "{1}{R}",
        mana_value: 2,
        payload: ExpectedPayload::FlyingCreatureFive,
        oracle_text_sha256: "c922735c9e6e8b3609f25fd21f4f1dc96cc90076a03716545148d44f4359d48e",
    },
    ExpectedCard {
        id: "volcanic_fallout",
        name: "Volcanic Fallout",
        mana_cost: "{1}{R}{R}",
        mana_value: 3,
        payload: ExpectedPayload::EachCreatureAndPlayerTwo,
        oracle_text_sha256: "67239df09ff0f19f51fda298e383111bbb41772951f477f51497ad7cafc84dbe",
    },
];

#[test]
fn q101_batch_a_maps_definitions() {
    for expected in CARDS {
        let id = expected.id;
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, expected.name, "{id}");
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(id),
            "{id}"
        );
        let face = definition.primary_face();
        assert_eq!(
            face.mana_cost,
            ManaCost::parse(expected.mana_cost).expect("printed cost"),
            "{id}: printed mana cost"
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{id}: mana value"
        );
        assert_eq!(face.types, ["Instant"], "{id}: printed type line");

        // The shared entry every member prints.
        let [static_ability] = face.static_abilities.as_slice() else {
            panic!(
                "{id}: exactly one printed static entry, got {:?}",
                face.static_abilities
            );
        };
        assert_eq!(
            static_ability.definition,
            StaticAbilityDef::SpellCannotBeCountered,
            "{id}: the printed uncounterable static"
        );

        match expected.payload {
            ExpectedPayload::CreatureOrPlaneswalkerFour => {
                let [SpellEffectKind::DamageTarget { amount, target }] =
                    face.spell_effect.as_slice()
                else {
                    panic!("{id}: one damage payload, got {:?}", face.spell_effect);
                };
                assert_eq!(amount, &Amount::Fixed(4), "{id}: printed damage");
                let branches = target
                    .any_of
                    .as_ref()
                    .unwrap_or_else(|| panic!("{id}: the printed filter is a disjunction"));
                assert_eq!(branches.len(), 2, "{id}: exactly two filter branches");
                assert!(
                    branches
                        .iter()
                        .any(|leaf| leaf.kind == TargetKind::Creature),
                    "{id}: one branch is a creature"
                );
                assert!(
                    branches.iter().any(|leaf| {
                        leaf.permanent_types == [PermanentTypeFilter::Planeswalker]
                    }),
                    "{id}: one branch is a planeswalker"
                );
            }
            ExpectedPayload::AnyTargetSix => {
                let [SpellEffectKind::DamageTarget { amount, target }] =
                    face.spell_effect.as_slice()
                else {
                    panic!("{id}: one damage payload, got {:?}", face.spell_effect);
                };
                assert_eq!(amount, &Amount::Fixed(6), "{id}: printed damage");
                assert_eq!(target.kind, TargetKind::AnyTarget, "{id}: any target");
            }
            ExpectedPayload::FlyingCreatureFive => {
                let [SpellEffectKind::DamageTarget { amount, target }] =
                    face.spell_effect.as_slice()
                else {
                    panic!("{id}: one damage payload, got {:?}", face.spell_effect);
                };
                assert_eq!(amount, &Amount::Fixed(5), "{id}: printed damage");
                assert_eq!(target.kind, TargetKind::Creature, "{id}: a creature");
                assert_eq!(
                    target.required_keywords,
                    [tricerules_cards::primitives::Keyword::Flying],
                    "{id}: the printed flying filter"
                );
            }
            ExpectedPayload::EachCreatureAndPlayerTwo => {
                // One simultaneous damage event to each creature and each player (CR 120.2).
                let [SpellEffectKind::DamageAll {
                    amount,
                    players,
                    kind,
                    and_players,
                }] = face.spell_effect.as_slice()
                else {
                    panic!("{id}: one damage payload, got {:?}", face.spell_effect);
                };
                assert_eq!(amount, &Amount::Fixed(2), "{id}: printed damage");
                assert_eq!(players, &MassPlayerSet::All, "{id}: every controller");
                assert_eq!(kind.kind, TargetKind::Creature, "{id}: creatures");
                assert_eq!(and_players, &Some(MassPlayerSet::All), "{id}: each player");
            }
        }

        assert!(
            face.modal_spell.is_none(),
            "{id}: this cohort has no modal member"
        );
    }

    // The payload is a per-card parameter: all four shapes are distinct.
    let mut payloads: Vec<ExpectedPayload> = CARDS.iter().map(|card| card.payload).collect();
    payloads.sort_by_key(|payload| format!("{payload:?}"));
    payloads.dedup();
    assert_eq!(
        payloads.len(),
        CARDS.len(),
        "every spell member carries a distinct printed payload"
    );
}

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

#[test]
fn q101_batch_a_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let mare = ExpectedCard {
        id: "lightning_mare",
        name: "Lightning Mare",
        mana_cost: "{R}{R}",
        mana_value: 2,
        payload: ExpectedPayload::AnyTargetSix,
        oracle_text_sha256: "2bb95182fc4bef9e1a9252cc335157941c588091d126c02faa0c9c8f902a527e",
    };
    for expected in CARDS.iter().chain(std::iter::once(&mare)) {
        let id = expected.id;
        let row = fingerprints
            .lines()
            .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
            .unwrap_or_else(|| panic!("{id}: missing fingerprint row"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}: fingerprint row shape");
        assert_eq!(fields[1], expected.name, "{id}: fingerprint row name");
        assert_eq!(
            fields[4], expected.oracle_text_sha256,
            "{id}: pinned normalized Oracle text fingerprint"
        );
    }
}
