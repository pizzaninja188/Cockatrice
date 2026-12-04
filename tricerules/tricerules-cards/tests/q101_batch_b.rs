//! Registry conformance for the queue-v101 "affinity payloads" cohort: Furnace Hellkite,
//! Panther Robot, Lens Flare and Thoughtcast.
//!
//! Every card prints one `BattlefieldCountGenericReduction` for artifacts you control — the
//! Frogmite/Somber Hoverguard shape — plus exactly one independent payload that is *not* a
//! keyword, which is what makes this cohort a composition rather than the keyword-rider affinity
//! families queue-v95 and queue-v96 already delivered.
use tricerules_cards::primitives::{
    AbilityCost, Amount, PermanentTypeFilter, SpellCostModifier, SpellEffectKind, TargetKind,
};
use tricerules_cards::{registry, Keyword, Layout, ManaCost};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    /// Generic symbols in the printed cost, which affinity may reduce.
    generic: u32,
    keywords: &'static [Keyword],
    payload: ExpectedPayload,
    oracle_text_sha256: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ExpectedPayload {
    /// A creature with flying and a printed self pump.
    FlyingSelfPump,
    /// A creature with two printed keyword riders.
    ReachTrample,
    /// Five damage to a chosen attacking or blocking creature.
    CombatRoleFive,
    /// Draw two.
    DrawTwo,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "furnace_hellkite",
        name: "Furnace Hellkite",
        mana_cost: "{5}{R}{R}",
        mana_value: 7,
        generic: 5,
        keywords: &[Keyword::Flying],
        payload: ExpectedPayload::FlyingSelfPump,
        oracle_text_sha256: "42ca5689502a882d9a8994d753c23faf003f3dac050005610bf9a5ebdd3b2131",
    },
    ExpectedCard {
        id: "panther_robot",
        name: "Panther Robot",
        mana_cost: "{10}",
        mana_value: 10,
        generic: 10,
        keywords: &[Keyword::Reach, Keyword::Trample],
        payload: ExpectedPayload::ReachTrample,
        oracle_text_sha256: "1b48d7914d7f330d21f8223f2fb3915a75d60c49f32f56c45db66e72d64ca33c",
    },
    ExpectedCard {
        id: "lens_flare",
        name: "Lens Flare",
        mana_cost: "{4}{W}",
        mana_value: 5,
        generic: 4,
        keywords: &[],
        payload: ExpectedPayload::CombatRoleFive,
        oracle_text_sha256: "e37235783a2bf2b427143aa0d2fd8f976180d596410096810dbabdfd3b1ea169",
    },
    ExpectedCard {
        id: "thoughtcast",
        name: "Thoughtcast",
        mana_cost: "{4}{U}",
        mana_value: 5,
        generic: 4,
        keywords: &[],
        payload: ExpectedPayload::DrawTwo,
        oracle_text_sha256: "763dcb31253472b3175949c3d338e960812f32903ddef7fc2680f203c7fdf105",
    },
];

#[test]
fn q101_batch_b_maps_definitions() {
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

        // The shared entry: exactly one BattlefieldCountGenericReduction counting artifacts the
        // caster controls, one generic symbol per match, with the default Count aggregate.
        let [modifier] = face.cost_modifiers.as_slice() else {
            panic!(
                "{id}: exactly one printed cost modifier, got {:?}",
                face.cost_modifiers
            );
        };
        let SpellCostModifier::BattlefieldCountGenericReduction {
            amount_per_match,
            filter,
            aggregate,
        } = modifier
        else {
            panic!("{id}: the shared entry is the artifact affinity modifier");
        };
        // The RON omits `aggregate`, so the default Count aggregate is exercised explicitly.
        assert_eq!(
            *aggregate,
            tricerules_cards::primitives::BattlefieldAggregate::Count,
            "{id}: the default aggregate is Count"
        );
        assert_eq!(
            *amount_per_match, 1,
            "{id}: one generic symbol per artifact"
        );
        assert_eq!(
            filter.matching.permanent_types,
            [PermanentTypeFilter::Artifact],
            "{id}: the counting class is the artifact permanent type"
        );
        assert_eq!(
            filter.matching.required_subtypes,
            Vec::<String>::new(),
            "{id}: no subtype narrows the count"
        );

        // The printed keyword riders.
        assert_eq!(face.keywords, expected.keywords, "{id}: printed keywords");

        // The per-card payload.
        match expected.payload {
            ExpectedPayload::FlyingSelfPump => {
                assert_eq!(
                    (face.power, face.toughness),
                    (Some(5), Some(5)),
                    "{id}: printed body"
                );
                let [pump] = face.activated_abilities.as_slice() else {
                    panic!("{id}: one printed activated ability");
                };
                assert_eq!(
                    pump.costs,
                    [AbilityCost::Mana(
                        ManaCost::parse("{R}").expect("printed cost")
                    )],
                    "{id}: the printed pump costs {{R}}"
                );
                let [SpellEffectKind::PumpTarget {
                    power, toughness, ..
                }] = pump.effect.as_slice()
                else {
                    panic!("{id}: the printed pump, got {:?}", pump.effect);
                };
                assert_eq!(power, &1, "{id}: one power");
                assert_eq!(toughness, &0, "{id}: no toughness");
                assert!(
                    face.spell_effect.is_empty(),
                    "{id}: a creature prints no spell payload"
                );
            }
            ExpectedPayload::ReachTrample => {
                assert_eq!(
                    (face.power, face.toughness),
                    (Some(8), Some(8)),
                    "{id}: printed body"
                );
                assert!(
                    face.activated_abilities.is_empty(),
                    "{id}: no printed activated ability"
                );
                assert!(
                    face.spell_effect.is_empty(),
                    "{id}: a creature prints no spell payload"
                );
            }
            ExpectedPayload::CombatRoleFive => {
                assert_eq!(face.types, ["Instant"], "{id}: printed type line");
                let [SpellEffectKind::DamageTarget { amount, target }] =
                    face.spell_effect.as_slice()
                else {
                    panic!("{id}: one damage payload, got {:?}", face.spell_effect);
                };
                assert_eq!(amount, &Amount::Fixed(5), "{id}: printed damage");
                assert_eq!(target.kind, TargetKind::Creature, "{id}: a creature");
                assert_eq!(
                    target.combat_role,
                    Some(tricerules_cards::primitives::CombatRole::AttackingOrBlocking),
                    "{id}: the printed combat-role filter"
                );
            }
            ExpectedPayload::DrawTwo => {
                assert_eq!(face.types, ["Sorcery"], "{id}: printed type line");
                let [SpellEffectKind::Draw { count, .. }] = face.spell_effect.as_slice() else {
                    panic!("{id}: one draw payload, got {:?}", face.spell_effect);
                };
                assert_eq!(count, &Amount::Fixed(2), "{id}: the printed draw amount");
            }
        }

        assert!(face.modal_spell.is_none(), "{id}: not modal");
    }

    // The payload is a per-card parameter: all four shapes are distinct.
    let mut payloads: Vec<ExpectedPayload> = CARDS.iter().map(|card| card.payload).collect();
    payloads.sort_by_key(|payload| format!("{payload:?}"));
    payloads.dedup();
    assert_eq!(
        payloads.len(),
        CARDS.len(),
        "every member carries a distinct payload"
    );

    // The family is not a fragment of the delivered keyword-only affinity cohorts: at least one
    // member carries no keyword at all, so the shared entry cannot be a keyword.
    assert!(
        CARDS.iter().any(|card| card.keywords.is_empty()),
        "at least one member is keyword-free, so the shared entry is the modifier"
    );
}

#[test]
fn q101_batch_b_affinity_reduction_is_per_artifact_and_only_generic() {
    // CR 702.41a and CR 202.3, asserted from the typed definition rather than from a cast: the
    // modifier is a *generic* reduction, it is one symbol per match, and the printed cost keeps
    // its coloured pips, so the reduction can never reach zero total mana.
    for expected in CARDS {
        let face = registry::global()
            .get(expected.id)
            .unwrap_or_else(|| panic!("missing {}", expected.id))
            .primary_face();
        let colored = face.mana_cost.mana_value() - expected.generic;
        assert_eq!(
            colored,
            expected
                .mana_cost
                .chars()
                .filter(|c| "WUBRG".contains(*c))
                .count() as u32,
            "{}: the non-generic part of the printed cost is its coloured pips",
            expected.id
        );
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{}: the printed cost keeps its coloured pips",
            expected.id
        );
        let SpellCostModifier::BattlefieldCountGenericReduction {
            amount_per_match, ..
        } = face.cost_modifiers[0]
        else {
            panic!("{}: affinity modifier", expected.id);
        };
        assert_eq!(
            amount_per_match, 1,
            "{}: exactly one generic symbol per artifact (CR 702.41a)",
            expected.id
        );
    }
}

#[test]
fn q101_batch_b_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for expected in CARDS {
        let id = expected.id;
        let row = fingerprints
            .lines()
            .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
            .unwrap_or_else(|| panic!("{id}: missing fingerprint row"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}: fingerprint row shape");
        assert_eq!(fields[1], expected.name, "{id}: row name");
        assert_eq!(
            fields[4], expected.oracle_text_sha256,
            "{id}: pinned normalized Oracle text fingerprint"
        );
    }
}
