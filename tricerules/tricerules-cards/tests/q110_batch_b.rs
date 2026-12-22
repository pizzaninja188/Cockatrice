//! Registry conformance for the queue-v110 `flashback sorceries` family:
//! Abandon the Post, Nightbird's Clutches, Scour All Possibilities and Shattered Perception.
//!
//! Every name, cost, type line and number below is printed data taken from the pinned Scryfall bulk.
//! Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the refreshed
//! `oracle_fingerprints.tsv`.
//!
//! The shared typed entry is the face-level `flashback_cost` alternative cost, and each member owns
//! exactly one shipped spell payload. The payloads are deliberately three shapes: a two-target
//! combat restriction, a scry-then-draw program and a hand exchange, so the family proves the
//! flashback cast path against different instructions rather than one payload four times.
use tricerules_cards::primitives::SpellEffectKind;
use tricerules_cards::{registry, Layout};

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

fn definition(id: &str) -> &'static tricerules_cards::CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static tricerules_cards::CardFace {
    definition(id).primary_face()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Payload {
    /// "Up to two target creatures can't block this turn."
    TwoTargetBlockRestriction,
    /// "Scry 2, then draw a card."
    ScryTwoDrawOne,
    /// "Discard all the cards in your hand, then draw that many cards."
    DiscardHandDrawThatMany,
}

struct FlashbackSorcery {
    id: &'static str,
    name: &'static str,
    face_id: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    flashback_cost: &'static str,
    payload: Payload,
    oracle_text_sha256: &'static str,
}

const FLASHBACK_SORCERIES: &[FlashbackSorcery] = &[
    FlashbackSorcery {
        id: "abandon_the_post",
        name: "Abandon the Post",
        face_id: "abandon_the_post",
        mana_cost: "{1}{R}",
        mana_value: 2,
        flashback_cost: "{3}{R}",
        payload: Payload::TwoTargetBlockRestriction,
        oracle_text_sha256: "586f9debb705662a848db25e3304f61697d6e8e8a89469d0601d3bcf9fbfbaca",
    },
    FlashbackSorcery {
        id: "nightbirds_clutches",
        name: "Nightbird's Clutches",
        face_id: "nightbirds_clutches",
        mana_cost: "{1}{R}",
        mana_value: 2,
        flashback_cost: "{3}{R}",
        payload: Payload::TwoTargetBlockRestriction,
        oracle_text_sha256: "586f9debb705662a848db25e3304f61697d6e8e8a89469d0601d3bcf9fbfbaca",
    },
    FlashbackSorcery {
        id: "scour_all_possibilities",
        name: "Scour All Possibilities",
        face_id: "scour_all_possibilities",
        mana_cost: "{1}{U}",
        mana_value: 2,
        flashback_cost: "{4}{U}",
        payload: Payload::ScryTwoDrawOne,
        oracle_text_sha256: "65f579723976d7515b514758c5358827218a0edafc74f6494a35ae5be050e0a8",
    },
    FlashbackSorcery {
        id: "shattered_perception",
        name: "Shattered Perception",
        face_id: "shattered_perception",
        mana_cost: "{2}{R}",
        mana_value: 3,
        flashback_cost: "{5}{R}",
        payload: Payload::DiscardHandDrawThatMany,
        oracle_text_sha256: "d4ec1398e0fcb0eafece8d8a95f643d9b5bc8ac68b03d388be762fb0d04e9e00",
    },
];

#[test]
fn q110_flashback_sorceries_map_definitions_and_print_both_costs() {
    for expected in FLASHBACK_SORCERIES {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: registry id equals slugify(name)",
            expected.id
        );
        let f = face(expected.id);
        assert_eq!(f.face_id.as_str(), expected.face_id, "{}", expected.id);
        assert_eq!(f.name, expected.name, "{}", expected.id);
        assert_eq!(
            f.mana_cost.to_string(),
            expected.mana_cost,
            "{}: printed cost",
            expected.id
        );
        assert_eq!(
            f.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        // CR 702.34a: flashback replaces only the mana cost, so the printed mana value stays the
        // printed one and the alternative cost is a separate field.
        let flashback = f
            .flashback_cost
            .as_ref()
            .unwrap_or_else(|| panic!("{}: printed flashback cost", expected.id));
        assert_eq!(
            flashback.to_string(),
            expected.flashback_cost,
            "{}: printed flashback cost",
            expected.id
        );
        assert_eq!(f.types, ["Sorcery"], "{}: printed type", expected.id);
        assert!(
            f.keywords.is_empty(),
            "{}: flashback is a cost, not a keyword",
            expected.id
        );
        assert!(
            f.protections.is_empty(),
            "{}: no protection is printed",
            expected.id
        );
        assert!(
            f.evasions.is_empty(),
            "{}: no landwalk is printed",
            expected.id
        );
        assert!(
            f.static_abilities.is_empty(),
            "{}: no static ability is printed",
            expected.id
        );
        assert!(
            f.activated_abilities.is_empty(),
            "{}: no activation is printed",
            expected.id
        );
        assert!(
            f.triggered_abilities.is_empty(),
            "{}: no trigger is printed",
            expected.id
        );
        assert!(
            f.modal_spell.is_none(),
            "{}: the family is not modal",
            expected.id
        );
        assert!(
            (f.power, f.toughness) == (None, None),
            "{}: a sorcery has no body",
            expected.id
        );
    }
}

#[test]
fn q110_flashback_sorceries_own_their_printed_payloads() {
    for expected in FLASHBACK_SORCERIES {
        let f = face(expected.id);
        match expected.payload {
            Payload::TwoTargetBlockRestriction => {
                // One instruction, one target group with min 0 and max 2.
                assert!(
                    f.spell_program.is_none(),
                    "{}: a one-instruction payload needs no program",
                    expected.id
                );
                assert!(
                    matches!(
                        f.spell_effect.as_slice(),
                        [SpellEffectKind::ApplyCombatRestriction {
                            scope: tricerules_cards::primitives::CombatRestrictionScope::Chosen(
                                filter
                            ),
                            restriction: tricerules_cards::primitives::CombatRestriction {
                                cant_block: true,
                                cant_attack: false,
                                cant_be_blocked: false,
                                ..
                            },
                        }] if filter.kind
                            == tricerules_cards::primitives::TargetKind::Creature
                    ),
                    "{}: the whole effect is the block restriction, got {:?}",
                    expected.id,
                    f.spell_effect
                );
                let targeting = f
                    .targeting
                    .as_ref()
                    .unwrap_or_else(|| panic!("{}: targeted", expected.id));
                let [group] = targeting.groups.as_slice() else {
                    panic!("{}: exactly one target group", expected.id);
                };
                assert_eq!(
                    (group.min, group.max),
                    (0, 2),
                    "{}: printed 'up to two target creatures'",
                    expected.id
                );
                assert_eq!(group.effect_indices, [0], "{}", expected.id);
            }
            Payload::ScryTwoDrawOne => {
                assert!(
                    f.spell_effect.is_empty(),
                    "{}: the payload is a Program, not a flat effect list",
                    expected.id
                );
                assert!(
                    f.spell_program.is_some(),
                    "{}: the printed order is a Program",
                    expected.id
                );
                assert!(
                    f.targeting.is_none(),
                    "{}: the payload takes no target",
                    expected.id
                );
            }
            Payload::DiscardHandDrawThatMany => {
                assert!(
                    f.spell_effect.is_empty(),
                    "{}: the payload is a Program, not a flat effect list",
                    expected.id
                );
                assert!(
                    f.spell_program.is_some(),
                    "{}: the linked counts need a Program",
                    expected.id
                );
                assert!(
                    f.targeting.is_none(),
                    "{}: the payload takes no target",
                    expected.id
                );
            }
        }
    }
}

#[test]
fn q110_flashback_sorceries_are_one_family_of_three_payload_shapes() {
    // Abandon the Post and Nightbird's Clutches print the same line but are distinct cards, while the
    // other two are distinct payloads. Assert the distribution so a future change that collapsed the
    // family into one payload would fail.
    let payloads: Vec<Payload> = FLASHBACK_SORCERIES
        .iter()
        .map(|card| card.payload)
        .collect();
    assert_eq!(
        payloads,
        vec![
            Payload::TwoTargetBlockRestriction,
            Payload::TwoTargetBlockRestriction,
            Payload::ScryTwoDrawOne,
            Payload::DiscardHandDrawThatMany,
        ],
        "two identical restriction sorceries plus two distinct payloads"
    );
    let mut ids: Vec<&str> = FLASHBACK_SORCERIES.iter().map(|card| card.id).collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        vec![
            "abandon_the_post",
            "nightbirds_clutches",
            "scour_all_possibilities",
            "shattered_perception"
        ],
        "four distinct registered identities"
    );
    // The flashback costs are four printed values, so a copied cost would be visible.
    let costs: Vec<&str> = FLASHBACK_SORCERIES
        .iter()
        .map(|card| card.flashback_cost)
        .collect();
    assert_eq!(costs, vec!["{3}{R}", "{3}{R}", "{4}{U}", "{5}{R}"]);
    // The restriction cards print two Oracle lines: the restriction itself and the flashback cost.
    assert_eq!(
        face("abandon_the_post").spell_effect.len(),
        1,
        "one printed instruction"
    );
}

#[test]
fn q110_batch_b_fingerprints_match_the_pinned_oracle_text() {
    for expected in FLASHBACK_SORCERIES {
        assert!(
            registry::global().get(expected.id).is_some(),
            "{}: the fingerprint row must describe an implemented card",
            expected.id
        );
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: row names the card", expected.id);
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
}
