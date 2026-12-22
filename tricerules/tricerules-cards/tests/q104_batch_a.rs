//! Registry conformance for the queue-v104 "pump riders" cohort: Stone Kavu, Pygmy Pyrosaur,
//! Chartooth Cougar, Tyrant of Kher Ridges and Viashivan Dragon.
//!
//! Every card shares the reviewed Sandstone Warrior `{R}: This creature gets +1/+0 until end of
//! turn.` activated pump and adds unrelated shipped riders. Each expectation below is a printed
//! Oracle value or a Comprehensive Rules citation, never a value read back from the engine
//! definition it is checking.
use tricerules_cards::primitives::{
    AbilityCost, EffectSubject, ObjectFilter, SpellEffectKind, StaticAbilityDef, TargetKind,
};
use tricerules_cards::{
    registry, AbilityPresentation, AbilitySourceZone, Keyword, Layout, ManaCost,
};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    /// Printed pump activations as (cost, power delta, toughness delta), in printed order.
    pumps: &'static [(&'static str, i32, i32)],
    oracle_text_sha256: &'static str,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "stone_kavu",
        name: "Stone Kavu",
        mana_cost: "{4}{G}",
        mana_value: 5,
        types: &["Creature", "Kavu"],
        power: 3,
        toughness: 3,
        pumps: &[("{R}", 1, 0), ("{W}", 0, 1)],
        oracle_text_sha256: "796660bcd61fc1282688444d72609ffc2bfe42668221c97f586e40f11b9f5115",
    },
    ExpectedCard {
        id: "pygmy_pyrosaur",
        name: "Pygmy Pyrosaur",
        mana_cost: "{1}{R}",
        mana_value: 2,
        types: &["Creature", "Lizard"],
        power: 1,
        toughness: 1,
        pumps: &[("{R}", 1, 0)],
        oracle_text_sha256: "87b7276e312b344794cd039d3796676fd142c05d465352d42a27df519f182612",
    },
    ExpectedCard {
        id: "chartooth_cougar",
        name: "Chartooth Cougar",
        mana_cost: "{5}{R}",
        mana_value: 6,
        types: &["Creature", "Cat", "Beast"],
        power: 4,
        toughness: 4,
        pumps: &[("{R}", 1, 0)],
        oracle_text_sha256: "2f2cd44da7978757d99bb049492ca647d701575b64b4f1f96f73038d0d38540d",
    },
    ExpectedCard {
        id: "tyrant_of_kher_ridges",
        name: "Tyrant of Kher Ridges",
        mana_cost: "{4}{R}{R}",
        mana_value: 6,
        types: &["Creature", "Dragon"],
        power: 4,
        toughness: 5,
        pumps: &[("{R}", 1, 0)],
        oracle_text_sha256: "817dd91cf9aef0c39ff3ee3eb2f8490ec1103937cab4615cf5267c8ee027b703",
    },
    ExpectedCard {
        id: "viashivan_dragon",
        name: "Viashivan Dragon",
        mana_cost: "{2}{R}{R}{G}{G}",
        mana_value: 6,
        types: &["Creature", "Dragon"],
        power: 4,
        toughness: 4,
        pumps: &[("{R}", 1, 0), ("{G}", 0, 1)],
        oracle_text_sha256: "cdd584c4d4d6b190ebe9b232b11ef727fef21da0ae8d476b79934a1fcfa9a80c",
    },
];

fn face(id: &str) -> &'static tricerules_cards::CardFace {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .primary_face()
}

#[test]
fn q104_pump_riders_maps_definitions() {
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
            "{id}: the RON id equals slugify(name)"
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
        assert_eq!(face.power, Some(expected.power), "{id}: printed power");
        assert_eq!(
            face.toughness,
            Some(expected.toughness),
            "{id}: printed toughness"
        );
    }
}

#[test]
fn q104_pump_riders_payloads_are_the_printed_ones() {
    for expected in CARDS {
        let face = face(expected.id);
        let battlefield_pumps: Vec<_> = face
            .activated_abilities
            .iter()
            .filter(|ability| ability.source_zone == AbilitySourceZone::Battlefield)
            .collect();
        assert_eq!(
            battlefield_pumps.len(),
            expected.pumps.len(),
            "{}: printed pump count",
            expected.id
        );
        for (index, (cost, power, toughness)) in expected.pumps.iter().enumerate() {
            let ability = battlefield_pumps[index];
            assert_eq!(
                ability.costs,
                [AbilityCost::Mana(
                    ManaCost::parse(cost).expect("printed cost")
                )],
                "{}: pump {index} printed cost",
                expected.id
            );
            // CR 611.2a/613.4c: the printed line says "This creature gets ...", so the subject is
            // the source itself and no CR 115 target is taken.
            assert_eq!(
                ability.effect,
                [SpellEffectKind::PumpTarget {
                    power: *power,
                    toughness: *toughness,
                    scale: None,
                    subject: EffectSubject::Source,
                }],
                "{}: pump {index} is the printed self-only pump",
                expected.id
            );
            assert!(
                ability.targeting.is_none(),
                "{}: pump {index} is untargeted",
                expected.id
            );
        }
    }
}

#[test]
fn q104_pump_riders_riders_are_the_printed_ones() {
    // Pygmy Pyrosaur prints exactly one rider, the source-only block restriction.
    let pyrosaur = face("pygmy_pyrosaur");
    assert_eq!(pyrosaur.static_abilities.len(), 1);
    assert_eq!(
        pyrosaur.static_abilities[0].definition,
        StaticAbilityDef::SelfCombatRestriction {
            restriction: tricerules_cards::primitives::CombatRestriction {
                cant_block: true,
                ..Default::default()
            },
            condition: None,
        },
        "the printed can't-block restriction is source-only"
    );
    assert!(
        pyrosaur.triggered_abilities.is_empty(),
        "no other trigger is printed"
    );

    // Chartooth Cougar prints the hand-zone Mountaincycling rider. CR 702.29a-c and 702.29e-f: it
    // discards the card and searches for a Mountain card, so the destination is the hand and the
    // filter names the Mountain subtype.
    let cougar = face("chartooth_cougar");
    let cycling = cougar
        .activated_abilities
        .iter()
        .find(|ability| ability.source_zone == AbilitySourceZone::Hand)
        .expect("the printed hand-zone Mountaincycling ability");
    assert_eq!(
        cycling.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{2}").expect("printed cost")),
            AbilityCost::DiscardSelf,
        ],
        "the printed two generic mana and discard cost"
    );
    match cycling.effect.as_slice() {
        [SpellEffectKind::SearchLibrary {
            filter: Some(filter),
            destination,
            reveal,
            shuffle,
            ..
        }] => {
            assert_eq!(
                filter.required_subtypes,
                vec!["Mountain".to_string()],
                "the printed filter names the Mountain land type"
            );
            assert_eq!(
                *destination,
                tricerules_cards::primitives::SearchDestination::Hand,
                "the printed destination is the hand"
            );
            assert!(reveal, "the printed search reveals the found card");
            assert!(shuffle, "the printed search shuffles afterwards");
        }
        other => panic!("Mountaincycling: one library search, got {other:?}"),
    }
    assert!(
        !cycling
            .effect
            .iter()
            .any(|effect| matches!(effect, SpellEffectKind::Draw { .. })),
        "CR 702.29e: the typecycling search replaces the ordinary cycling draw"
    );

    // Tyrant of Kher Ridges prints the entry damage rider. CR 603.6a plus CR 115.1d/115.4: one
    // triggered ability with one mandatory any-target group and the printed 4 damage.
    let tyrant = face("tyrant_of_kher_ridges");
    assert_eq!(
        tyrant.keywords,
        vec![Keyword::Flying],
        "the printed flying is the only keyword"
    );
    assert_eq!(
        tyrant.triggered_abilities.len(),
        1,
        "one printed entry trigger"
    );
    let entry = &tyrant.triggered_abilities[0];
    assert_eq!(
        entry.effect,
        [SpellEffectKind::DamageTarget {
            amount: tricerules_cards::primitives::Amount::Fixed(4),
            target: ObjectFilter {
                kind: TargetKind::AnyTarget,
                ..Default::default()
            },
        }],
        "the printed four damage to any target"
    );
    let targeting = entry.targeting.as_ref().expect("the printed target");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!(
        (targeting.groups[0].min, targeting.groups[0].max),
        (1, 1),
        "exactly one mandatory any-target"
    );

    // Viashivan Dragon prints only flying plus its two pumps.
    let viashivan = face("viashivan_dragon");
    assert_eq!(
        viashivan.keywords,
        vec![Keyword::Flying],
        "the printed flying is the only keyword"
    );
    assert!(
        viashivan.triggered_abilities.is_empty() && viashivan.static_abilities.is_empty(),
        "no other printed ability"
    );

    // Stone Kavu prints only its two pumps.
    let kavu = face("stone_kavu");
    assert!(
        kavu.keywords.is_empty()
            && kavu.triggered_abilities.is_empty()
            && kavu.static_abilities.is_empty(),
        "Stone Kavu prints only the two pumps"
    );
}

#[test]
fn q104_pump_riders_chartooth_cougar_prints_no_evergreen_cycling_keyword() {
    // The printed line is Mountaincycling, which this fork authors as a hand-zone activated
    // ability rather than a `Keyword` variant. A future collapse into a generic Cycling keyword
    // would lose the Mountain filter, so pin both the absence and the filter.
    let cougar = face("chartooth_cougar");
    assert!(
        cougar.keywords.is_empty(),
        "Mountaincycling is authored structurally, not as a keyword"
    );
    assert_eq!(
        cougar.activated_abilities.len(),
        2,
        "one battlefield pump and one hand-zone cycle"
    );
    assert_eq!(
        cougar.activated_abilities[0].source_zone,
        AbilitySourceZone::Battlefield,
        "the pump is the first printed ability"
    );
    assert_eq!(
        cougar.activated_abilities[1].source_zone,
        AbilitySourceZone::Hand,
        "Mountaincycling is the second printed ability"
    );
    assert_eq!(
        cougar.activated_abilities[1].presentation,
        AbilityPresentation::OracleLines(vec![2]),
        "the printed cycling line maps to the second line of Oracle text"
    );
}

#[test]
fn q104_pump_riders_fingerprints_match_the_pinned_oracle_text() {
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

#[test]
fn q104_pump_riders_each_card_is_a_single_normal_face() {
    for expected in CARDS {
        let definition = registry::global()
            .get(expected.id)
            .unwrap_or_else(|| panic!("missing {}", expected.id));
        assert_eq!(definition.layout, Layout::Normal, "{}", expected.id);
        assert_eq!(
            definition.faces.len(),
            1,
            "{}: single-faced card",
            expected.id
        );
        assert_eq!(
            definition.faces[0].face_id.as_str(),
            expected.id,
            "{}: one face owns the whole card",
            expected.id
        );
    }
}

#[test]
fn q104_pump_riders_commander_color_identity_is_the_printed_one() {
    // CR 903.4: a card's color identity is the colors of every mana symbol in its mana cost *or
    // rules text*, plus any color indicator. Stone Kavu and Viashivan Dragon print off-colour
    // activation costs, so their identity is wider than their mana cost. Assert the engine's
    // whole-card identity, which is the Commander deck-construction surface, in WUBRG order.
    for (id, identity) in [
        // {4}{G} body with {R} and {W} pumps: green + red + white.
        ("stone_kavu", vec!["W", "R", "G"]),
        // {1}{R} body, no off-colour symbols.
        ("pygmy_pyrosaur", vec!["R"]),
        // {5}{R} body with a {2} Mountaincycling cost.
        ("chartooth_cougar", vec!["R"]),
        // {4}{R}{R} body, no off-colour symbols.
        ("tyrant_of_kher_ridges", vec!["R"]),
        // {2}{R}{R}{G}{G} body whose pumps are the same two colours.
        ("viashivan_dragon", vec!["R", "G"]),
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
        assert_eq!(
            derived, identity,
            "{id}: CR 903.4 color identity includes printed rules-text symbols"
        );
    }
}

#[test]
fn q104_pump_riders_no_card_prints_an_unmodelled_type_filter() {
    // Guard against an over-broad copy: the pump cohort takes no targets, so no card may carry a
    // `TargetKind` filter from a neighbouring removal or aura analogue.
    for expected in CARDS {
        let face = face(expected.id);
        for ability in &face.activated_abilities {
            for effect in &ability.effect {
                assert!(
                    !matches!(effect, SpellEffectKind::Destroy { .. })
                        && !matches!(effect, SpellEffectKind::Exile { .. })
                        && !matches!(
                            effect,
                            SpellEffectKind::PumpTarget {
                                subject: EffectSubject::Chosen(_),
                                ..
                            }
                        ),
                    "{}: no removal or targeted-pump payload",
                    expected.id
                );
            }
        }
    }
}
