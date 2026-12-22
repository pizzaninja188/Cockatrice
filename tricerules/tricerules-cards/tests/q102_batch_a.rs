//! Registry conformance for the queue-v102 "devoid exile" cohort: Complete Disregard, Oblivion
//! Strike and Fanged Flames.
//!
//! Every card prints the face-level devoid CDA and one shipped exile/damage payload. Each
//! expectation below is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine definition it is checking.
use tricerules_cards::primitives::{EffectSubject, SpellEffectKind, TargetKind};
use tricerules_cards::{registry, CharacteristicDefiningAbility, Layout, ManaCost};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    oracle_text_sha256: &'static str,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "complete_disregard",
        name: "Complete Disregard",
        mana_cost: "{2}{B}",
        mana_value: 3,
        types: &["Instant"],
        oracle_text_sha256: "cf4cf5257d87cb89277cdc4175f129a74a76008fb0529c7fbf380b041481a363",
    },
    ExpectedCard {
        id: "oblivion_strike",
        name: "Oblivion Strike",
        mana_cost: "{3}{B}",
        mana_value: 4,
        types: &["Sorcery"],
        oracle_text_sha256: "1584d1ec7272382755fc31e9e8e72d641ee02f804151120e0016d470519f401c",
    },
    ExpectedCard {
        id: "fanged_flames",
        name: "Fanged Flames",
        mana_cost: "{1}{R}",
        mana_value: 2,
        types: &["Sorcery"],
        oracle_text_sha256: "a4a0a34fc1245f9eaf1371e58209b0394f99bb9a5cd79e4bd955ba4a9f8c74e6",
    },
];

#[test]
fn q102_devoid_exile_maps_definitions() {
    // CR 702.114a: devoid is a characteristic-defining ability that makes the object colorless in
    // every zone. CR 903.4: the colored mana symbols still count for Commander color identity.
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
            "{id}: printed mana value"
        );
        assert_eq!(
            face.types,
            expected
                .types
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>(),
            "{id}: printed card types"
        );

        // The shared entry: exactly one devoid CDA, and nothing else.
        assert_eq!(
            face.characteristic_defining_abilities.len(),
            1,
            "{id}: exactly one printed CDA"
        );
        assert_eq!(
            face.characteristic_defining_abilities[0].definition,
            CharacteristicDefiningAbility::Devoid,
            "{id}: the printed CDA is devoid"
        );
        assert!(
            face.colors().is_empty(),
            "{id}: CR 702.114a - a devoid face is colorless in every zone"
        );
        assert!(
            !face.mana_cost.colors().is_empty(),
            "{id}: CR 903.4 - the printed colored pip still gives a color identity"
        );

        match id {
            "complete_disregard" => {
                let [SpellEffectKind::Exile { subject, .. }] = face.spell_effect.as_slice() else {
                    panic!("{id}: one exile effect, got {:?}", face.spell_effect);
                };
                let EffectSubject::Chosen(filter) = subject else {
                    panic!("{id}: the exiled object is the chosen target");
                };
                assert_eq!(filter.kind, TargetKind::Creature, "{id}");
                assert_eq!(
                    filter.power,
                    Some(tricerules_cards::primitives::PowerComparison::AtMost(3)),
                    "{id}: the printed power limit is 3 or less"
                );
            }
            "oblivion_strike" => {
                let [SpellEffectKind::Exile { subject, .. }] = face.spell_effect.as_slice() else {
                    panic!("{id}: one exile effect, got {:?}", face.spell_effect);
                };
                let EffectSubject::Chosen(filter) = subject else {
                    panic!("{id}: the exiled object is the chosen target");
                };
                assert_eq!(filter.kind, TargetKind::Creature, "{id}");
                assert_eq!(filter.power, None, "{id}: no printed power limit");
            }
            "fanged_flames" => {
                let [SpellEffectKind::DamageTarget { amount, target }, SpellEffectKind::ExileIfWouldDieThisTurn {
                    subject: tricerules_cards::primitives::ExileInsteadSubject::Target(exile_target),
                }] = face.spell_effect.as_slice()
                else {
                    panic!(
                        "{id}: damage then turn-scoped exile, got {:?}",
                        face.spell_effect
                    );
                };
                assert_eq!(
                    *amount,
                    tricerules_cards::primitives::Amount::Fixed(4),
                    "{id}"
                );
                // The printed target is the disjunction "creature or planeswalker" on both entries,
                // sharing one target group.
                for filter in [target, exile_target] {
                    let branches = filter
                        .any_of
                        .as_ref()
                        .expect("{id}: printed creature-or-planeswalker disjunction");
                    assert_eq!(branches.len(), 2, "{id}: two printed branches");
                    assert_eq!(branches[0].kind, TargetKind::Creature, "{id}: creature leg");
                    assert_eq!(
                        branches[1].permanent_types,
                        [tricerules_cards::primitives::PermanentTypeFilter::Planeswalker],
                        "{id}: planeswalker leg"
                    );
                }
                let targeting = face.targeting.as_ref().expect("{id}: one target group");
                assert_eq!(targeting.groups.len(), 1, "{id}");
                assert_eq!(
                    targeting.groups[0].effect_indices,
                    [0, 1],
                    "{id}: both entries read the one shared target"
                );
            }
            other => panic!("unhandled {other}"),
        }
    }
}

#[test]
fn q102_devoid_exile_fingerprints_match_the_pinned_oracle_text() {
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
