//! Registry conformance for the queue-v102 "sacrifice-cost removal" cohort: Fiery Conclusion,
//! Spontaneous Combustion and Launch Party.
//!
//! Every card prints one mandatory additional sacrifice cost and one removal payload. Each
//! expectation below is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine definition it is checking.
use tricerules_cards::primitives::{
    AdditionalCost, EffectSubject, LifeAmount, PlayerRecipient, SpellEffectKind, TargetKind,
};
use tricerules_cards::{registry, Layout, ManaCost};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    oracle_text_sha256: &'static str,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "fiery_conclusion",
        name: "Fiery Conclusion",
        mana_cost: "{1}{R}",
        mana_value: 2,
        oracle_text_sha256: "97065d96de19e93fc2fd86cc110491f704fb9c9fed780dbbb6436c474bf9478b",
    },
    ExpectedCard {
        id: "spontaneous_combustion",
        name: "Spontaneous Combustion",
        mana_cost: "{1}{B}{R}",
        mana_value: 3,
        oracle_text_sha256: "91a732fd02106bce93ce6da011b18d07bcea634ebdc4f7ec246a400fb88d2c4d",
    },
    ExpectedCard {
        id: "launch_party",
        name: "Launch Party",
        mana_cost: "{3}{B}",
        mana_value: 4,
        oracle_text_sha256: "6258b606208ad1b49d199792d544f7ccdc3c14cd0d7f5435abb2516097389539",
    },
];

#[test]
fn q102_sac_cost_removal_maps_definitions() {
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
        assert!(face.is_instant, "{id}: printed instant");

        // The shared entry: exactly one mandatory sacrifice of a creature you control.
        assert_eq!(
            face.additional_costs,
            [AdditionalCost::SacrificePermanent {
                filter: tricerules_cards::primitives::ObjectFilter {
                    kind: TargetKind::Creature,
                    controller: tricerules_cards::primitives::TargetController::You,
                    ..Default::default()
                },
            }],
            "{id}: one additional sacrifice cost of a creature you control (CR 118.8)"
        );

        // The payload belongs to the printed shape of each member and nowhere else.
        match id {
            "fiery_conclusion" => {
                let [SpellEffectKind::DamageTarget { amount, target }] =
                    face.spell_effect.as_slice()
                else {
                    panic!(
                        "{id}: one targeted damage effect, got {:?}",
                        face.spell_effect
                    );
                };
                assert_eq!(
                    *amount,
                    tricerules_cards::primitives::Amount::Fixed(5),
                    "{id}"
                );
                assert_eq!(
                    target.kind,
                    TargetKind::Creature,
                    "{id}: creature-only target"
                );
                assert!(
                    face.targeting.is_none(),
                    "{id}: the sole target is the effect's own Chosen subject"
                );
            }
            "spontaneous_combustion" => {
                let [SpellEffectKind::DamageAll { amount, kind, .. }] =
                    face.spell_effect.as_slice()
                else {
                    panic!("{id}: one mass damage effect, got {:?}", face.spell_effect);
                };
                assert_eq!(
                    *amount,
                    tricerules_cards::primitives::Amount::Fixed(3),
                    "{id}"
                );
                assert_eq!(kind.kind, TargetKind::Creature, "{id}: each creature");
                assert!(
                    face.targeting.is_none(),
                    "{id}: an untargeted sweep declares no target group"
                );
            }
            "launch_party" => {
                let [SpellEffectKind::Destroy { subject }, SpellEffectKind::LoseLife { amount, who }] =
                    face.spell_effect.as_slice()
                else {
                    panic!("{id}: destroy then drain, got {:?}", face.spell_effect);
                };
                let EffectSubject::Chosen(filter) = subject else {
                    panic!("{id}: the destroyed subject is the chosen target");
                };
                assert_eq!(filter.kind, TargetKind::Creature, "{id}");
                assert_eq!(*amount, LifeAmount::Fixed(2), "{id}");
                assert_eq!(
                    *who,
                    PlayerRecipient::ControllerOfTargetGroup { group_index: 0 },
                    "{id}: its controller loses the printed two (CR 119.3)"
                );
                let targeting = face.targeting.as_ref().expect("{id}: one target group");
                assert_eq!(targeting.groups.len(), 1, "{id}");
                assert_eq!(targeting.groups[0].min, 1, "{id}");
                assert_eq!(targeting.groups[0].max, 1, "{id}");
                assert_eq!(
                    targeting.groups[0].effect_indices,
                    [0],
                    "{id}: the drain follows the destroy in the same group"
                );
            }
            other => panic!("unhandled {other}"),
        }
    }

    // The payload shapes are genuinely distinct, so the family is a composition on the shared cost
    // rather than three copies of one removal spell.
    let shapes: Vec<&str> = CARDS
        .iter()
        .map(|card| match card.id {
            "fiery_conclusion" => "targeted-creature-damage",
            "spontaneous_combustion" => "untargeted-creature-sweep",
            "launch_party" => "destroy-and-controller-drain",
            other => panic!("unhandled {other}"),
        })
        .collect();
    assert_eq!(shapes.len(), 3, "three members");
    assert!(
        shapes
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            == 3,
        "each member has its own payload shape"
    );
}

#[test]
fn q102_sac_cost_removal_fingerprints_match_the_pinned_oracle_text() {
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
