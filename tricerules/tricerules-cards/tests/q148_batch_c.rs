//! Registry conformance for the queue-v148 soft-counter family.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{Amount, CardTypeFilter, SpellEffectKind, StackSpellFilter};
use tricerules_cards::{registry, CardDefinition, CardFace, Layout, ManaCost};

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

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

fn cost(text: &str) -> ManaCost {
    ManaCost::parse(text).expect("printed mana cost")
}

struct Identity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "scatter_ray",
        name: "Scatter Ray",
        cost: "{1}{U}",
        mana_value: 2,
        fingerprint: "178e37724bd015e008d050193fc2c3e0a610cdb631c817a42efb8e767c104123",
    },
    Identity {
        id: "clash_of_wills",
        name: "Clash of Wills",
        cost: "{X}{U}",
        mana_value: 1,
        fingerprint: "9443fb4884208c8b62783e8fe5e3ad126c4c2513593aadf00ffdd79e571391ea",
    },
    Identity {
        id: "condescend",
        name: "Condescend",
        cost: "{X}{U}",
        mana_value: 1,
        fingerprint: "3443cf21ba1a56d8b453f4c21a8af9cdea1828e21dacce57d76bb1636fc2c9ea",
    },
    Identity {
        id: "overrule",
        name: "Overrule",
        cost: "{X}{W}{U}",
        mana_value: 2,
        fingerprint: "30d19596f7ab32f5599880fc4f25c99de6286457f5a690df7dcd89f7fe9e00a7",
    },
];

#[test]
fn q148_soft_counter_identity_matches_the_pinned_bulk() {
    for expected in CARDS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}: name", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
        let card = face(expected.id);
        assert_eq!(
            card.face_id.as_str(),
            expected.id,
            "{}: face id",
            expected.id
        );
        assert_eq!(
            card.mana_cost,
            cost(expected.cost),
            "{}: printed mana cost",
            expected.id
        );
        assert_eq!(
            card.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        assert!(card.supertypes.is_empty(), "{}: no supertype", expected.id);
        assert_eq!(
            card.types.iter().map(String::as_str).collect::<Vec<_>>(),
            ["Instant"],
            "{}: printed type",
            expected.id
        );
        assert_eq!(
            (card.power, card.toughness),
            (None, None),
            "{}: a spell has no body",
            expected.id
        );
        assert!(
            card.activated_abilities.is_empty(),
            "{}: no activated ability",
            expected.id
        );
        assert!(
            card.triggered_abilities.is_empty(),
            "{}: no trigger",
            expected.id
        );
    }
}

#[test]
fn q148_soft_counter_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(row[2], expected.id, "{}: fingerprint face id", expected.id);
        assert_eq!(
            row[3], expected.name,
            "{}: fingerprint face name",
            expected.id
        );
        assert_eq!(
            row[4], expected.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}

#[test]
fn q148_soft_counter_cards_match_the_printed_payment_shape() {
    struct Shape {
        id: &'static str,
        payment: Amount,
        filtered: bool,
        rider: Option<&'static str>,
    }
    let shapes = [
        Shape {
            id: "scatter_ray",
            payment: Amount::Fixed(4),
            filtered: true,
            rider: None,
        },
        Shape {
            id: "clash_of_wills",
            payment: Amount::X,
            filtered: false,
            rider: None,
        },
        Shape {
            id: "condescend",
            payment: Amount::X,
            filtered: false,
            rider: Some("scry"),
        },
        Shape {
            id: "overrule",
            payment: Amount::X,
            filtered: false,
            rider: Some("life"),
        },
    ];
    for shape in shapes {
        let card = face(shape.id);
        let Some(SpellEffectKind::CounterTargetSpell {
            spell_filter,
            unless_controller_pays,
            unless_controller_pays_by_cast_cost,
            destination: tricerules_cards::primitives::SpellCardDestination::Graveyard,
        }) = card.spell_effect.first()
        else {
            panic!("{}: expected CounterTargetSpell first", shape.id);
        };
        assert_eq!(
            *unless_controller_pays,
            Some(shape.payment.clone()),
            "{}: printed optional payment",
            shape.id
        );
        assert!(
            unless_controller_pays_by_cast_cost.is_none(),
            "{}: no receipt-conditioned payment",
            shape.id
        );
        if shape.filtered {
            assert_eq!(
                *spell_filter,
                StackSpellFilter {
                    any_of: Some(vec![
                        StackSpellFilter {
                            card_type: Some(CardTypeFilter::Artifact),
                            ..StackSpellFilter::default()
                        },
                        StackSpellFilter {
                            card_type: Some(CardTypeFilter::Creature),
                            ..StackSpellFilter::default()
                        },
                    ]),
                    ..StackSpellFilter::default()
                },
                "{}: printed artifact-or-creature spell filter",
                shape.id
            );
            let targeting = card.targeting.as_ref().expect("Scatter Ray targets");
            assert_eq!(targeting.groups.len(), 1);
            assert_eq!(targeting.groups[0].effect_indices, [0]);
        } else {
            assert_eq!(*spell_filter, StackSpellFilter::default(), "{}", shape.id);
        }

        match shape.rider {
            None => assert_eq!(
                card.spell_effect.len(),
                1,
                "{}: the counter is the only effect",
                shape.id
            ),
            Some("scry") => {
                let Some(SpellEffectKind::Scry { count }) = card.spell_effect.get(1) else {
                    panic!("{}: expected the printed scry", shape.id);
                };
                assert_eq!(*count, Amount::Fixed(2), "{}: scry 2", shape.id);
            }
            Some("life") => {
                let Some(SpellEffectKind::GainLife { amount, .. }) = card.spell_effect.get(1)
                else {
                    panic!("{}: expected the printed life gain", shape.id);
                };
                assert_eq!(*amount, Amount::X, "{}: gains X life", shape.id);
            }
            Some(other) => panic!("unknown rider {other}"),
        }
    }
}

#[test]
fn q148_soft_counter_scatter_ray_prompt_names_both_legal_spell_types() {
    let card = face("scatter_ray");
    let targeting = card.targeting.as_ref().expect("Scatter Ray targets");
    assert_eq!(
        targeting.groups[0].prompt, "Choose target artifact or creature spell",
        "the prompt must name the printed legal spell types, not the internal filter shape"
    );
    assert_eq!(targeting.groups[0].min, 1);
    assert_eq!(targeting.groups[0].max, 1);
    // The counter is a spell target, never a permanent or player.
    assert_eq!(targeting.groups[0].effect_indices, [0]);
    assert!(matches!(
        card.spell_effect.first(),
        Some(SpellEffectKind::CounterTargetSpell { .. })
    ));
}
