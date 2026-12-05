//! Registry conformance for the queue-v100 tutor cohort: Diabolic Tutor, Razaketh's Rite and
//! Diabolic Intent.
//!
//! Every card is a normal-layout sorcery whose spell program performs exactly one unrestricted
//! library search into its owner's hand. The family parameter is the rider: nothing, printed
//! cycling, or a mandatory additional sacrifice. Names, costs and numbers are printed data; each
//! fingerprint is SHA-256 of the exact pinned normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, AdditionalCost, Amount, InstructionKind, SearchDestination,
    SearchSelectionBounds, SpellEffectKind, TargetController, TargetKind,
};
use tricerules_cards::{registry, Layout};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    /// Printed rider, described by the shape the test re-derives from the definition.
    rider: ExpectedRider,
    oracle_text_sha256: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ExpectedRider {
    None,
    Cycling,
    SacrificeCreature,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "diabolic_tutor",
        name: "Diabolic Tutor",
        mana_cost: "{2}{B}{B}",
        mana_value: 4,
        rider: ExpectedRider::None,
        oracle_text_sha256: "e759f75c52513ff4702fecc196ac14e3c579969a34c8470c7f44ded97a3560bd",
    },
    ExpectedCard {
        id: "razakeths_rite",
        name: "Razaketh's Rite",
        mana_cost: "{3}{B}{B}",
        mana_value: 5,
        rider: ExpectedRider::Cycling,
        oracle_text_sha256: "225e00369219bef91f0099ab856f4137d394a7166f50238a8cd53c674ad5ec9d",
    },
    ExpectedCard {
        id: "diabolic_intent",
        name: "Diabolic Intent",
        mana_cost: "{1}{B}",
        mana_value: 2,
        rider: ExpectedRider::SacrificeCreature,
        oracle_text_sha256: "8b3882e50101d0f0d683f243fc68c4422ca3a2bd030e14975ed53791c2b4d3f9",
    },
];

/// The shared search, re-derived from the definition: exactly one `SearchLibrary` step whose
/// destination is the default (hand), whose filter is unrestricted, and which shuffles.
fn assert_unrestricted_tutor_to_hand(id: &str) {
    let definition = registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"));
    let face = definition.primary_face();
    let program = face
        .spell_program
        .as_ref()
        .unwrap_or_else(|| panic!("{id}: the card has an authored spell program"));
    let [instruction] = program.body.steps.as_slice() else {
        panic!(
            "{id}: exactly one program step, got {:?}",
            program.body.steps
        );
    };
    let InstructionKind::Perform(effect) = &instruction.kind else {
        panic!("{id}: the step is a Perform, got {:?}", instruction.kind);
    };
    let SpellEffectKind::SearchLibrary {
        filter,
        selection_bounds,
        destination,
        shuffle,
        reveal,
        ..
    } = effect.as_ref()
    else {
        panic!("{id}: the step is a library search, got {effect:?}");
    };
    assert!(
        filter.is_none(),
        "{id}: the printed search matches any card, so the filter is unrestricted"
    );
    assert_eq!(
        selection_bounds,
        &Some(SearchSelectionBounds { min: 1, max: 1 }),
        "{id}: the printed search finds exactly one card"
    );
    assert_eq!(
        destination,
        &SearchDestination::Hand,
        "{id}: the printed destination is the player's hand"
    );
    assert!(
        *shuffle,
        "{id}: the printed search shuffles the library (CR 701.24a)"
    );
    assert!(
        !*reveal,
        "{id}: a card found into a hidden zone is not revealed (CR 701.23e)"
    );
}

#[test]
fn q100_batch_b_maps_definitions() {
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
            face.face_id.as_str(),
            expected.id.replace('-', "_"),
            "{id}: face id"
        );
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{id}: printed mana cost"
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{id}: mana value"
        );
        assert_eq!(face.types, ["Sorcery"], "{id}: printed type line");

        // The shared typed entry: one unrestricted search into hand.
        assert_unrestricted_tutor_to_hand(id);

        // The family parameter: the printed rider, and nothing beyond it.
        match expected.rider {
            ExpectedRider::None => {
                assert!(
                    face.additional_costs.is_empty(),
                    "{id}: the printed card has no additional cost"
                );
                assert!(
                    face.activated_abilities.is_empty(),
                    "{id}: the printed card has no activated ability"
                );
            }
            ExpectedRider::Cycling => {
                assert!(
                    face.additional_costs.is_empty(),
                    "{id}: cycling is not an additional cost"
                );
                let [ability] = face.activated_abilities.as_slice() else {
                    panic!("{id}: exactly one activated ability (cycling)");
                };
                assert_eq!(
                    ability.source_zone,
                    AbilitySourceZone::Hand,
                    "{id}: cycling activates from the hand (CR 702.29a)"
                );
                assert_eq!(
                    ability.costs.len(),
                    2,
                    "{id}: cycling pays its printed mana and the card itself"
                );
                assert!(
                    ability.costs.contains(&AbilityCost::DiscardSelf),
                    "{id}: one cycling cost is discarding this card"
                );
                let printed_manas: Vec<String> = ability
                    .costs
                    .iter()
                    .filter_map(|cost| match cost {
                        AbilityCost::Mana(mana) => Some(mana.to_string()),
                        _ => None,
                    })
                    .collect();
                assert_eq!(
                    printed_manas,
                    ["{B}"],
                    "{id}: cycling costs exactly the printed {{B}}, not a different amount"
                );
                let [SpellEffectKind::Draw { count, .. }] = ability.effect.as_slice() else {
                    panic!("{id}: cycling draws one card, got {:?}", ability.effect);
                };
                assert_eq!(
                    count,
                    &Amount::Fixed(1),
                    "{id}: cycling draws exactly one card (CR 121.1)"
                );
            }
            ExpectedRider::SacrificeCreature => {
                let [AdditionalCost::SacrificePermanent { filter }] =
                    face.additional_costs.as_slice()
                else {
                    panic!(
                        "{id}: exactly one additional sacrifice cost, got {:?}",
                        face.additional_costs
                    );
                };
                assert_eq!(
                    filter.kind,
                    TargetKind::Creature,
                    "{id}: the additional cost sacrifices a creature"
                );
                assert_eq!(
                    filter.controller,
                    TargetController::You,
                    "{id}: the sacrificed creature is one the caster controls"
                );
                assert!(
                    face.activated_abilities.is_empty(),
                    "{id}: the printed card has no activated ability"
                );
            }
        }

        // No member of this cohort is modal or carries an unrelated second payload.
        assert!(
            face.modal_spell.is_none(),
            "{id}: a tutor in this cohort is not modal"
        );
        assert!(
            face.cast_cost_groups.is_empty(),
            "{id}: the printed additional cost is mandatory, so it is not an announced group"
        );
    }

    // The rider is a per-card parameter: all three shapes are represented.
    let mut riders: Vec<ExpectedRider> = CARDS.iter().map(|card| card.rider).collect();
    riders.sort_by_key(|rider| format!("{rider:?}"));
    riders.dedup();
    assert_eq!(
        riders.len(),
        CARDS.len(),
        "every rider shape is represented"
    );
}

#[test]
fn q100_batch_b_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for expected in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(expected.id))
            .unwrap_or_else(|| panic!("{}: missing fingerprint row", expected.id));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{}: fingerprint row shape", expected.id);
        assert_eq!(fields[1], expected.name, "{}: row name", expected.id);
        assert_eq!(
            fields[4], expected.oracle_text_sha256,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}
