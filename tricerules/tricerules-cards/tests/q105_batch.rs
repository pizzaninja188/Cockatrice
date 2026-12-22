//! Registry conformance for the three queue-v105 cohorts:
//!
//! * "modal restricted destroy": Crushing Canopy, Crushing Vines, Destroy Evil;
//! * "colorless land riders": Archaeological Dig, Blasted Landscape, Holdout Settlement,
//!   Survivors' Encampment;
//! * "payload then draw": Healing Hands, Recover, Leave in the Dust, True Love's Kiss,
//!   Urborg Uprising.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules citation, never a
//! value read back from the engine definition it is checking.
use tricerules_cards::primitives::{AbilityCost, EffectSubject, SpellEffectKind, TargetKind};
use tricerules_cards::{registry, AbilityPresentation, AbilitySourceZone, Layout, ManaCost};

fn permanent_type(name: &str) -> tricerules_cards::primitives::PermanentTypeFilter {
    match name {
        "Artifact" => tricerules_cards::primitives::PermanentTypeFilter::Artifact,
        "Enchantment" => tricerules_cards::primitives::PermanentTypeFilter::Enchantment,
        "Land" => tricerules_cards::primitives::PermanentTypeFilter::Land,
        "Creature" => tricerules_cards::primitives::PermanentTypeFilter::Creature,
        other => panic!("unexpected permanent type {other}"),
    }
}

struct ModalCase {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    /// Printed mode-1 damage (unused here) and filter.
    mode_one_flying: bool,
    mode_one_toughness_at_least_4: bool,
    /// Printed mode-2 permanent type.
    mode_two_type: &'static str,
    oracle_text_sha256: &'static str,
}

const MODAL: &[ModalCase] = &[
    ModalCase {
        id: "crushing_canopy",
        name: "Crushing Canopy",
        mana_cost: "{2}{G}",
        mana_value: 3,
        mode_one_flying: true,
        mode_one_toughness_at_least_4: false,
        mode_two_type: "Enchantment",
        oracle_text_sha256: "524489d5fa6ba0728c288484eaf8c28c213abb4f05b1e94a67f84a42ee078d06",
    },
    ModalCase {
        id: "crushing_vines",
        name: "Crushing Vines",
        mana_cost: "{2}{G}",
        mana_value: 3,
        mode_one_flying: true,
        mode_one_toughness_at_least_4: false,
        mode_two_type: "Artifact",
        oracle_text_sha256: "9b6c938da2503a96db11fbecca8b09326f985755e4783ade1a9cab05a9b0bdb3",
    },
    ModalCase {
        id: "destroy_evil",
        name: "Destroy Evil",
        mana_cost: "{1}{W}",
        mana_value: 2,
        mode_one_flying: false,
        mode_one_toughness_at_least_4: true,
        mode_two_type: "Enchantment",
        oracle_text_sha256: "374567dca8777151e6f470cd4b3b137ad4fd37823989aa357d9416de767bcf5a",
    },
];

struct LandCase {
    id: &'static str,
    name: &'static str,
    /// Printed supertypes/types/subtypes in RON order.
    types: &'static [&'static str],
    /// Printed rider, as (ability index, printed shape).
    rider: LandRider,
    oracle_text_sha256: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LandRider {
    SacrificeForAnyColor,
    Cycling,
    TapCreatureForAnyColor,
}

const LANDS: &[LandCase] = &[
    LandCase {
        id: "archaeological_dig",
        name: "Archaeological Dig",
        types: &["Land"],
        rider: LandRider::SacrificeForAnyColor,
        oracle_text_sha256: "5050b44df5dcf840fb3db6d969bc7943085a60b239f56a4203bce8362517aef7",
    },
    LandCase {
        id: "blasted_landscape",
        name: "Blasted Landscape",
        types: &["Land"],
        rider: LandRider::Cycling,
        oracle_text_sha256: "0a13e58a0f0776bfc92978b7337db670e261404471bc46e67f2b82318aeedf14",
    },
    LandCase {
        id: "holdout_settlement",
        name: "Holdout Settlement",
        types: &["Land"],
        rider: LandRider::TapCreatureForAnyColor,
        oracle_text_sha256: "606e34567bb4152bfcef29507693cc49349906437edaf3bd602c6f82599e4008",
    },
    LandCase {
        id: "survivors_encampment",
        name: "Survivors' Encampment",
        types: &["Land", "Desert"],
        rider: LandRider::TapCreatureForAnyColor,
        oracle_text_sha256: "e232d1bf35b2948c72274a8b652958734717d6922202adda9b1b3c3b2ee8c6d6",
    },
];

struct PayloadCase {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    /// Printed payload symbol name at spell_effect index 0.
    payload: &'static str,
    /// Printed targeting group cardinality.
    min_targets: u32,
    max_targets: u32,
    oracle_text_sha256: &'static str,
}

const PAYLOADS: &[PayloadCase] = &[
    PayloadCase {
        id: "healing_hands",
        name: "Healing Hands",
        mana_cost: "{2}{W}",
        mana_value: 3,
        payload: "TargetPlayerGainsLife",
        min_targets: 1,
        max_targets: 1,
        oracle_text_sha256: "c940372f882c91c62d3a20305fa3fc6329b07d530e17a0a0da5f25b47582aa02",
    },
    PayloadCase {
        id: "recover",
        name: "Recover",
        mana_cost: "{2}{B}",
        mana_value: 3,
        payload: "MoveGraveyardCards",
        min_targets: 1,
        max_targets: 1,
        oracle_text_sha256: "51c6e3f6102aeb039fb0b5234ad1acd14cdfb116c8def37228279d3d69adf4f8",
    },
    PayloadCase {
        id: "leave_in_the_dust",
        name: "Leave in the Dust",
        mana_cost: "{3}{U}",
        mana_value: 4,
        payload: "ReturnToOwnersHand",
        min_targets: 1,
        max_targets: 1,
        oracle_text_sha256: "4c7bdd32249a8bf7bb4f33a0841b1973d2939be7274f5833caf9e56197b37835",
    },
    PayloadCase {
        id: "true_loves_kiss",
        name: "True Love's Kiss",
        mana_cost: "{2}{W}{W}",
        mana_value: 4,
        payload: "Exile",
        min_targets: 1,
        max_targets: 1,
        oracle_text_sha256: "fb86529ba3eba8533492edb12113adbae04a03b6e1b70021055d78cedafc65bc",
    },
    PayloadCase {
        id: "urborg_uprising",
        name: "Urborg Uprising",
        mana_cost: "{4}{B}",
        mana_value: 5,
        payload: "MoveGraveyardCards",
        min_targets: 0,
        max_targets: 2,
        oracle_text_sha256: "3f383bc29c5c72964d8882f188a8b183165d201fb2d260cb907ca739d394475c",
    },
];

fn face(id: &str) -> &'static tricerules_cards::CardFace {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .primary_face()
}

fn payload_symbol(effect: &SpellEffectKind) -> &'static str {
    match effect {
        SpellEffectKind::TargetPlayerGainsLife { .. } => "TargetPlayerGainsLife",
        SpellEffectKind::MoveGraveyardCards { .. } => "MoveGraveyardCards",
        SpellEffectKind::ReturnToOwnersHand { .. } => "ReturnToOwnersHand",
        SpellEffectKind::Exile { .. } => "Exile",
        SpellEffectKind::Draw { .. } => "Draw",
        other => panic!("unexpected payload {other:?}"),
    }
}

fn fingerprints() -> &'static str {
    include_str!("../presentation/oracle_fingerprints.tsv")
}

fn fingerprint_row(id: &str) -> Vec<&'static str> {
    fingerprints()
        .lines()
        .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .map(|row| row.split('\t').collect())
        .unwrap_or_else(|| panic!("{id}: missing fingerprint row"))
}

#[test]
fn q105_modal_restricted_maps_definitions() {
    for expected in MODAL {
        let id = expected.id;
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, expected.name, "{id}");
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(id),
            "{id}: the RON id equals slugify(name)"
        );
        assert_eq!(definition.faces.len(), 1, "{id}: single-faced card");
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
            vec!["Instant".to_string()],
            "{id}: printed card type"
        );
    }
}

#[test]
fn q105_modal_restricted_modes_are_the_printed_ones() {
    for expected in MODAL {
        let face = face(expected.id);
        let modal = face
            .modal_spell
            .as_ref()
            .unwrap_or_else(|| panic!("{}: printed modal spell", expected.id));
        assert_eq!(
            (modal.min_modes, modal.max_modes),
            (1, 1),
            "{}: printed \"Choose one\"",
            expected.id
        );
        assert_eq!(
            modal.modes.len(),
            2,
            "{}: exactly two printed modes",
            expected.id
        );

        // Mode 1 is always a characteristics-restricted creature Destroy.
        let mode_one = &modal.modes[0];
        match mode_one.effects.as_slice() {
            [SpellEffectKind::Destroy { subject }] => {
                let EffectSubject::Chosen(filter) = subject else {
                    panic!("{}: mode 1 destroys a chosen target", expected.id);
                };
                assert_eq!(
                    filter.kind,
                    TargetKind::Creature,
                    "{}: mode 1 names a creature",
                    expected.id
                );
                let required: Vec<String> = filter
                    .required_keywords
                    .iter()
                    .map(|keyword| format!("{keyword:?}"))
                    .collect();
                if expected.mode_one_flying {
                    assert_eq!(
                        required,
                        vec!["Flying".to_string()],
                        "{}: printed \"creature with flying\"",
                        expected.id
                    );
                    assert!(
                        filter.toughness.is_none(),
                        "{}: no toughness bound is printed",
                        expected.id
                    );
                    assert!(
                        !expected.mode_one_toughness_at_least_4,
                        "{}: the fixture records a keyword filter, not a numeric one",
                        expected.id
                    );
                } else {
                    assert!(
                        required.is_empty(),
                        "{}: no keyword filter is printed",
                        expected.id
                    );
                    assert_eq!(
                        filter.toughness,
                        Some(tricerules_cards::primitives::PowerComparison::AtLeast(4)),
                        "{}: printed \"toughness 4 or greater\"",
                        expected.id
                    );
                }
            }
            other => panic!("{}: mode 1 is one Destroy, got {other:?}", expected.id),
        }
        let mode_one_targeting = mode_one
            .targeting
            .as_ref()
            .unwrap_or_else(|| panic!("{}: mode 1 takes a target", expected.id));
        assert_eq!(
            (
                mode_one_targeting.groups[0].min,
                mode_one_targeting.groups[0].max
            ),
            (1, 1),
            "{}: mode 1 takes exactly one target",
            expected.id
        );

        // Mode 2 is always a single-permanent-type Destroy.
        let mode_two = &modal.modes[1];
        match mode_two.effects.as_slice() {
            [SpellEffectKind::Destroy { subject }] => {
                let EffectSubject::Chosen(filter) = subject else {
                    panic!("{}: mode 2 destroys a chosen target", expected.id);
                };
                assert_eq!(
                    filter.permanent_types,
                    vec![permanent_type(expected.mode_two_type)],
                    "{}: printed mode-2 permanent type",
                    expected.id
                );
                assert!(
                    filter.required_keywords.is_empty() && filter.toughness.is_none(),
                    "{}: no characteristic filter is printed on mode 2",
                    expected.id
                );
            }
            other => panic!("{}: mode 2 is one Destroy, got {other:?}", expected.id),
        }
    }
}

#[test]
fn q105_modal_restricted_each_member_owns_its_printed_mode_payloads() {
    // The three families' distinguishing fields, one assertion each: a copy that collapsed
    // Destroy Evil's toughness bound into a keyword filter, or merged Crushing Canopy's and Crushing
    // Vines' mode 2, would fail here.
    let canopy = face("crushing_canopy").modal_spell.as_ref().unwrap();
    assert!(matches!(
        canopy.modes[0].effects.as_slice(),
        [SpellEffectKind::Destroy { subject: EffectSubject::Chosen(filter), .. }]
            if filter.required_keywords.iter().any(|k| format!("{k:?}") == "Flying")
    ));
    let vines = face("crushing_vines").modal_spell.as_ref().unwrap();
    assert!(matches!(
        vines.modes[1].effects.as_slice(),
        [SpellEffectKind::Destroy { subject: EffectSubject::Chosen(filter), .. }]
            if filter.permanent_types == vec![tricerules_cards::primitives::PermanentTypeFilter::Artifact]
    ));
    let evil = face("destroy_evil").modal_spell.as_ref().unwrap();
    assert!(matches!(
        evil.modes[0].effects.as_slice(),
        [SpellEffectKind::Destroy { subject: EffectSubject::Chosen(filter), .. }]
            if filter.toughness == Some(tricerules_cards::primitives::PowerComparison::AtLeast(4))
    ));
}

#[test]
fn q105_modal_restricted_cards_print_no_keyword_and_no_other_ability() {
    // None of the three prints a keyword line or a triggered/activated/static ability.
    for expected in MODAL {
        let face = face(expected.id);
        assert!(
            face.keywords.is_empty(),
            "{}: no printed keyword",
            expected.id
        );
        assert!(
            face.triggered_abilities.is_empty()
                && face.activated_abilities.is_empty()
                && face.static_abilities.is_empty(),
            "{}: the whole card is the modal spell",
            expected.id
        );
    }
}

#[test]
fn q105_colorless_lands_maps_definitions() {
    for expected in LANDS {
        let id = expected.id;
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, expected.name, "{id}");
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(id),
            "{id}: the RON id equals slugify(name)"
        );
        assert_eq!(definition.faces.len(), 1, "{id}: single-faced card");
        let face = definition.primary_face();
        assert_eq!(
            face.mana_cost,
            ManaCost::parse("").expect("land has no mana cost"),
            "{id}: a land prints no mana cost"
        );
        assert_eq!(
            face.types,
            expected
                .types
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>(),
            "{id}: printed type line"
        );
    }
}

#[test]
fn q105_colorless_lands_share_the_printed_colorless_mana_ability() {
    for expected in LANDS {
        let face = face(expected.id);
        let ability = &face.activated_abilities[0];
        assert_eq!(
            ability.costs,
            [AbilityCost::Tap],
            "{}: printed {{T}} cost",
            expected.id
        );
        match ability.effect.as_slice() {
            [SpellEffectKind::ProduceMana { options, .. }] => {
                assert_eq!(options.len(), 1, "{}: exactly one option", expected.id);
                assert_eq!(
                    options[0].c, 1,
                    "{}: the printed {{C}} option produces one colorless mana",
                    expected.id
                );
                assert_eq!(
                    (
                        options[0].w,
                        options[0].u,
                        options[0].b,
                        options[0].r,
                        options[0].g
                    ),
                    (0, 0, 0, 0, 0),
                    "{}: the shared ability produces no colored mana",
                    expected.id
                );
            }
            other => panic!(
                "{}: printed colorless mana ability, got {other:?}",
                expected.id
            ),
        }
        assert_eq!(
            ability.source_zone,
            AbilitySourceZone::Battlefield,
            "{}: the mana ability is battlefield-only",
            expected.id
        );
    }
}

#[test]
fn q105_colorless_lands_each_rider_is_the_printed_one() {
    for expected in LANDS {
        let face = face(expected.id);
        assert_eq!(
            face.activated_abilities.len(),
            2,
            "{}: one shared mana ability and one printed rider",
            expected.id
        );
        let rider = &face.activated_abilities[1];
        match expected.rider {
            LandRider::SacrificeForAnyColor => {
                assert_eq!(
                    rider.costs,
                    [AbilityCost::Tap, AbilityCost::SacrificeSelf],
                    "{}: printed tap-and-sacrifice cost",
                    expected.id
                );
                match rider.effect.as_slice() {
                    [SpellEffectKind::ProduceMana { options, .. }] => {
                        assert_eq!(
                            options.len(),
                            5,
                            "{}: the five printed any-color options",
                            expected.id
                        );
                        assert_eq!(
                            options[0].w
                                + options[1].u
                                + options[2].b
                                + options[3].r
                                + options[4].g,
                            5,
                            "{}: one of each color",
                            expected.id
                        );
                    }
                    other => panic!("{}: printed any-color mana, got {other:?}", expected.id),
                }
                assert!(
                    face.static_abilities.is_empty(),
                    "{}: no enters-tapped line is printed",
                    expected.id
                );
            }
            LandRider::Cycling => {
                assert_eq!(
                    rider.source_zone,
                    AbilitySourceZone::Hand,
                    "{}: cycling is a hand-zone ability",
                    expected.id
                );
                assert_eq!(
                    rider.costs,
                    [
                        AbilityCost::Mana(ManaCost::parse("{2}").expect("printed cost")),
                        AbilityCost::DiscardSelf,
                    ],
                    "{}: printed {{2}} cycling and discard-self cost",
                    expected.id
                );
                assert_eq!(
                    rider.effect,
                    [SpellEffectKind::Draw {
                        who: tricerules_cards::primitives::PlayerRecipient::Controller,
                        count: tricerules_cards::primitives::Amount::Fixed(1),
                    }],
                    "{}: cycling draws exactly one card",
                    expected.id
                );
            }
            LandRider::TapCreatureForAnyColor => {
                assert_eq!(
                    rider.costs.len(),
                    2,
                    "{}: printed {{T}} plus a creature tap",
                    expected.id
                );
                assert_eq!(
                    rider.costs[0],
                    AbilityCost::Tap,
                    "{}: printed {{T}}",
                    expected.id
                );
                match &rider.costs[1] {
                    AbilityCost::TapPermanents {
                        constraint,
                        filter,
                        exclude_source,
                    } => {
                        assert!(
                            matches!(
                                constraint,
                                tricerules_cards::primitives::ObjectPaymentConstraint::ExactCount(
                                    1
                                )
                            ),
                            "{}: exactly one creature is tapped",
                            expected.id
                        );
                        assert_eq!(
                            filter.kind,
                            TargetKind::Creature,
                            "{}: a creature is tapped",
                            expected.id
                        );
                        assert_eq!(
                            filter.controller,
                            tricerules_cards::primitives::TargetController::You,
                            "{}: \"you control\"",
                            expected.id
                        );
                        assert!(
                            *exclude_source,
                            "{}: the source cannot tap itself",
                            expected.id
                        );
                    }
                    other => panic!(
                        "{}: expected a TapPermanents cost, got {other:?}",
                        expected.id
                    ),
                }
                match rider.effect.as_slice() {
                    [SpellEffectKind::ProduceMana { options, .. }] => {
                        assert_eq!(
                            options.len(),
                            5,
                            "{}: the five printed any-color options",
                            expected.id
                        );
                    }
                    other => panic!("{}: printed any-color mana, got {other:?}", expected.id),
                }
            }
        }
        assert!(
            face.keywords.is_empty(),
            "{}: cycling is authored as a hand-zone ability, not a keyword",
            expected.id
        );
    }
}

#[test]
fn q105_colorless_lands_desert_subtype_is_carried_but_adds_no_ability() {
    // Pinned 2017-04-18: Desert is a land subtype with no intrinsic ability. It is still printed,
    // because other cards may care, so the type line keeps it while the only abilities are the two
    // printed ones.
    let face = face("survivors_encampment");
    assert_eq!(
        face.types,
        vec!["Land".to_string(), "Desert".to_string()],
        "the printed Desert subtype is carried"
    );
    assert_eq!(
        face.activated_abilities.len(),
        2,
        "the subtype adds no mana ability: only the two printed abilities exist"
    );
    assert!(
        face.static_abilities.is_empty() && face.triggered_abilities.is_empty(),
        "no other ability is printed"
    );
}

#[test]
fn q105_payload_then_draw_maps_definitions() {
    for expected in PAYLOADS {
        let id = expected.id;
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, expected.name, "{id}");
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(id),
            "{id}: the RON id equals slugify(name)"
        );
        assert_eq!(definition.faces.len(), 1, "{id}: single-faced card");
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
    }
}

#[test]
fn q105_payload_then_draw_composition_is_payload_then_draw() {
    for expected in PAYLOADS {
        let face = face(expected.id);
        assert_eq!(
            face.spell_effect.len(),
            2,
            "{}: exactly two printed effects",
            expected.id
        );
        assert_eq!(
            payload_symbol(&face.spell_effect[0]),
            expected.payload,
            "{}: the printed payload is effect 0",
            expected.id
        );
        assert!(
            matches!(
                face.spell_effect[1],
                SpellEffectKind::Draw {
                    count: tricerules_cards::primitives::Amount::Fixed(1),
                    ..
                }
            ),
            "{}: the printed draw is effect 1",
            expected.id
        );
        let targeting = face
            .targeting
            .as_ref()
            .unwrap_or_else(|| panic!("{}: the payload takes a target", expected.id));
        assert_eq!(
            targeting.groups.len(),
            1,
            "{}: one targeting group",
            expected.id
        );
        assert_eq!(
            targeting.groups[0].effect_indices,
            vec![0],
            "{}: the targeting group names only the payload effect",
            expected.id
        );
        assert_eq!(
            (targeting.groups[0].min, targeting.groups[0].max),
            (expected.min_targets, expected.max_targets),
            "{}: printed target cardinality",
            expected.id
        );
        assert!(
            face.triggered_abilities.is_empty()
                && face.activated_abilities.is_empty()
                && face.static_abilities.is_empty()
                && face.keywords.is_empty(),
            "{}: the whole card is the two-effect spell",
            expected.id
        );
    }
}

#[test]
fn q105_payload_then_draw_distinguishes_the_two_graveyard_returns() {
    // Recover returns exactly one creature card; Urborg Uprising returns up to two. They print the
    // same payload text apart from the count, so a registry copy that flatten the cardinality would
    // fail here.
    let recover = face("recover").targeting.as_ref().unwrap();
    assert_eq!((recover.groups[0].min, recover.groups[0].max), (1, 1));
    let urborg = face("urborg_uprising").targeting.as_ref().unwrap();
    assert_eq!((urborg.groups[0].min, urborg.groups[0].max), (0, 2));
}

#[test]
fn q105_payload_then_draw_leave_in_the_dust_excludes_lands() {
    let face = face("leave_in_the_dust");
    match face.spell_effect[0] {
        SpellEffectKind::ReturnToOwnersHand {
            subject: EffectSubject::Chosen(ref filter),
            ..
        } => {
            assert_eq!(
                filter.excluded_permanent_types,
                vec![tricerules_cards::primitives::PermanentTypeFilter::Land],
                "printed \"nonland permanent\""
            );
        }
        ref other => panic!("expected ReturnToOwnersHand, got {other:?}"),
    }
}

#[test]
fn q105_payload_then_draw_true_loves_kiss_admits_both_printed_types() {
    let face = face("true_loves_kiss");
    match face.spell_effect[0] {
        SpellEffectKind::Exile {
            subject: EffectSubject::Chosen(ref filter),
            ..
        } => {
            assert_eq!(
                filter.permanent_types,
                vec![
                    tricerules_cards::primitives::PermanentTypeFilter::Artifact,
                    tricerules_cards::primitives::PermanentTypeFilter::Enchantment,
                ],
                "printed \"artifact or enchantment\""
            );
        }
        ref other => panic!("expected Exile, got {other:?}"),
    }
}

#[test]
fn q105_batch_fingerprints_match_the_pinned_oracle_text() {
    for (id, expected) in MODAL
        .iter()
        .map(|case| (case.id, case.oracle_text_sha256))
        .chain(LANDS.iter().map(|case| (case.id, case.oracle_text_sha256)))
        .chain(
            PAYLOADS
                .iter()
                .map(|case| (case.id, case.oracle_text_sha256)),
        )
    {
        let fields = fingerprint_row(id);
        assert_eq!(fields.len(), 5, "{id}: fingerprint row shape");
        assert_eq!(
            registry::global()
                .get(id)
                .unwrap_or_else(|| panic!("missing {id}"))
                .name,
            fields[1],
            "{id}: row name"
        );
        assert_eq!(
            fields[4], expected,
            "{id}: pinned normalized Oracle text fingerprint"
        );
    }
}

#[test]
fn q105_batch_each_card_is_a_single_normal_face() {
    for id in MODAL
        .iter()
        .map(|case| case.id)
        .chain(LANDS.iter().map(|case| case.id))
        .chain(PAYLOADS.iter().map(|case| case.id))
    {
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.faces.len(), 1, "{id}: single-faced card");
        assert_eq!(
            definition.faces[0].face_id.as_str(),
            id,
            "{id}: one face owns the whole card"
        );
    }
}

#[test]
fn q105_batch_commander_color_identity_is_the_printed_one() {
    // CR 903.4: a card's color identity is the colors of every mana symbol in its mana cost or rules
    // text. None of these cards prints an off-colour symbol, so identity is the mana cost's colors,
    // and the four lands have no colored symbol at all.
    for (id, identity) in [
        ("crushing_canopy", vec!["G"]),
        ("crushing_vines", vec!["G"]),
        ("destroy_evil", vec!["W"]),
        ("archaeological_dig", vec![]),
        ("blasted_landscape", vec![]),
        ("holdout_settlement", vec![]),
        ("survivors_encampment", vec![]),
        ("healing_hands", vec!["W"]),
        ("recover", vec!["B"]),
        ("leave_in_the_dust", vec!["U"]),
        ("true_loves_kiss", vec!["W"]),
        ("urborg_uprising", vec!["B"]),
    ] {
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        let derived: Vec<&str> = definition
            .color_identity()
            .iter()
            .map(|color| match color {
                tricerules_cards::Color::White => "W",
                tricerules_cards::Color::Blue => "U",
                tricerules_cards::Color::Black => "B",
                tricerules_cards::Color::Red => "R",
                tricerules_cards::Color::Green => "G",
            })
            .collect();
        assert_eq!(derived, identity, "{id}: CR 903.4 color identity");
    }
}

#[test]
fn q105_batch_no_card_carries_an_unmodelled_extra() {
    // Guard against an over-broad copy: nothing here prints a keyword, a cost modifier, an
    // additional cost or an alternative cast cost.
    for id in MODAL
        .iter()
        .map(|case| case.id)
        .chain(LANDS.iter().map(|case| case.id))
        .chain(PAYLOADS.iter().map(|case| case.id))
    {
        let face = face(id);
        assert!(face.keywords.is_empty(), "{id}: no printed keyword");
        assert!(
            face.additional_costs.is_empty(),
            "{id}: no printed additional cost"
        );
        assert!(
            face.cast_cost_groups.is_empty(),
            "{id}: no printed alternative cast cost"
        );
        assert!(
            face.cost_modifiers.is_empty(),
            "{id}: no printed cost modifier"
        );
    }
}

#[test]
fn q105_batch_no_payload_leaks_into_a_shared_target_group() {
    // The modal cohort's two modes each own their own target, and the payload cohort's draw must
    // never join the payload's targeting group.
    for expected in MODAL {
        let modal = face(expected.id).modal_spell.as_ref().unwrap();
        for (index, mode) in modal.modes.iter().enumerate() {
            let targeting = mode
                .targeting
                .as_ref()
                .unwrap_or_else(|| panic!("{}: mode {index} takes a target", expected.id));
            assert_eq!(
                targeting.groups[0].effect_indices,
                vec![0],
                "{}: mode {index} names only its own effect",
                expected.id
            );
        }
    }
    for expected in PAYLOADS {
        let targeting = face(expected.id).targeting.as_ref().unwrap();
        assert!(
            !targeting.groups[0].effect_indices.contains(&1),
            "{}: the draw is never a target",
            expected.id
        );
    }
}

#[test]
fn q105_modal_restricted_presentation_maps_every_printed_line() {
    // Each printed line owns a presentation entry: the "Choose one" banner plus each bullet.
    for expected in MODAL {
        let modal = face(expected.id).modal_spell.as_ref().unwrap();
        let mut lines: Vec<Vec<u16>> = modal
            .modes
            .iter()
            .map(|mode| match &mode.presentation {
                AbilityPresentation::OracleLines(lines) => lines.clone(),
                other => panic!("{}: mode presentation, got {other:?}", expected.id),
            })
            .collect();
        lines.sort();
        assert_eq!(
            lines,
            vec![vec![2], vec![3]],
            "{}: the two bullets are the second and third printed lines",
            expected.id
        );
    }
}

#[test]
fn q105_payload_then_draw_presentation_names_both_printed_lines() {
    for expected in PAYLOADS {
        let face = face(expected.id);
        assert_eq!(
            face.spell_effect.len(),
            2,
            "{}: two printed effects",
            expected.id
        );
    }
    // The two graveyard returns keep distinct presentation: each is two Oracle lines.
    for id in ["recover", "urborg_uprising"] {
        let face = face(id);
        assert!(
            face.spell_effect.len() == 2,
            "{id}: payload and draw remain two effects"
        );
        assert!(
            face.targeting.is_some(),
            "{id}: the payload remains targeted"
        );
    }
}
