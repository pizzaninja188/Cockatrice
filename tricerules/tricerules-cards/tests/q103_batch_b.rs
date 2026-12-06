//! Registry conformance for the queue-v103 "any-color rocks" cohort: Signpost Scarecrow,
//! Energy Refractor and Crossroads Candleguide.
//!
//! Every card prints the shared reviewed `{2}: Add one mana of any color.` mana ability (the
//! Prismite / Letter of Acceptance shape) and exactly one shipped rider. Each expectation below is
//! a printed Oracle value or a Comprehensive Rules citation, never a value read back from the
//! engine definition it is checking.
use tricerules_cards::primitives::{AbilityCost, Keyword, SpellEffectKind, TriggerCondition};
use tricerules_cards::{registry, AbilityPresentation, Layout, ManaCost};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    /// Printed normalized Oracle line for the mana ability.
    mana_line: u16,
    oracle_text_sha256: &'static str,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "signpost_scarecrow",
        name: "Signpost Scarecrow",
        mana_cost: "{4}",
        mana_value: 4,
        types: &["Artifact", "Creature", "Scarecrow"],
        power: Some(2),
        toughness: Some(4),
        keywords: &[Keyword::Vigilance],
        mana_line: 2,
        oracle_text_sha256: "9291591f91d7c4fad916b7361363dd92459338f16461e85762b178a450557bd0",
    },
    ExpectedCard {
        id: "energy_refractor",
        name: "Energy Refractor",
        mana_cost: "{2}",
        mana_value: 2,
        types: &["Artifact"],
        power: None,
        toughness: None,
        keywords: &[],
        mana_line: 2,
        oracle_text_sha256: "697905e3b7b88cbbe07215576e1e8867d27dc4720883844c4d4ec1e121cacc57",
    },
    ExpectedCard {
        id: "crossroads_candleguide",
        name: "Crossroads Candleguide",
        mana_cost: "{4}",
        mana_value: 4,
        types: &["Artifact", "Creature", "Scarecrow"],
        power: Some(3),
        toughness: Some(4),
        keywords: &[],
        mana_line: 2,
        oracle_text_sha256: "53a9ea02b27215a8b808a86dd4630fa3c1f1ec5fc99298b689574baa3c6cd5cd",
    },
];

#[test]
fn q103_any_color_rocks_maps_definitions() {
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
        assert_eq!(
            (face.power, face.toughness),
            (expected.power, expected.toughness),
            "{id}: printed body"
        );
        assert_eq!(face.keywords, expected.keywords, "{id}: printed keywords");

        // The shared entry: exactly one activated ability, and it is the five-color mana ability
        // for {2} with no tap symbol (CR 118.3).
        let [ability] = face.activated_abilities.as_slice() else {
            panic!("{id}: one printed activated ability");
        };
        assert_eq!(ability.ability_id.as_str(), "activated_01", "{id}");
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![expected.mana_line]),
            "{id}: the mapped line is the printed mana ability"
        );
        assert_eq!(
            ability.costs,
            [AbilityCost::Mana(
                ManaCost::parse("{2}").expect("printed cost")
            )],
            "{id}: CR 118.3 the printed cost is exactly {{2}} and taps nothing"
        );
        let [SpellEffectKind::ProduceMana { options, .. }] = ability.effect.as_slice() else {
            panic!("{id}: one ProduceMana effect, got {:?}", ability.effect);
        };
        assert_eq!(
            options.len(),
            5,
            "{id}: CR 106.1a one mana of any of the five colors"
        );
        // Each option is exactly one mana of one distinct color, and the set covers all five.
        let mut colors = Vec::new();
        for option in options {
            assert_eq!(option.c, 0, "{id}: no colorless option");
            let amounts = [option.w, option.u, option.b, option.r, option.g];
            let nonzero = amounts.iter().filter(|amount| **amount > 0).count();
            assert_eq!(nonzero, 1, "{id}: exactly one color per option");
            assert_eq!(
                amounts.iter().sum::<u32>(),
                1,
                "{id}: exactly one mana per option"
            );
            colors.push(amounts);
        }
        for (index, expected) in [
            [1, 0, 0, 0, 0],
            [0, 1, 0, 0, 0],
            [0, 0, 1, 0, 0],
            [0, 0, 0, 1, 0],
            [0, 0, 0, 0, 1],
        ]
        .into_iter()
        .enumerate()
        {
            assert!(
                colors.contains(&expected),
                "{id}: option {index} must produce its own color, got {colors:?}"
            );
        }
        assert!(
            ability.targeting.is_none(),
            "{id}: CR 605.1a the mana ability takes no target"
        );
        assert!(
            ability.program.is_none(),
            "{id}: the legacy effect list is the whole ability"
        );
    }
}

#[test]
fn q103_any_color_rocks_riders_are_the_printed_ones() {
    // Each member adds exactly one shipped rider on top of the shared mana ability.
    let scarecrow = registry::global()
        .get("signpost_scarecrow")
        .expect("Signpost Scarecrow")
        .primary_face();
    assert_eq!(scarecrow.keywords, [Keyword::Vigilance]);

    let refractor = registry::global()
        .get("energy_refractor")
        .expect("Energy Refractor")
        .primary_face();
    let [trigger] = refractor.triggered_abilities.as_slice() else {
        panic!("Energy Refractor: one printed enters trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        trigger.effect,
        [SpellEffectKind::Draw {
            who: tricerules_cards::primitives::PlayerRecipient::Controller,
            count: tricerules_cards::primitives::Amount::Fixed(1),
        }],
        "the printed rider is a single draw"
    );
    assert!(trigger.targeting.is_none(), "the draw takes no target");

    let candleguide = registry::global()
        .get("crossroads_candleguide")
        .expect("Crossroads Candleguide")
        .primary_face();
    let [trigger] = candleguide.triggered_abilities.as_slice() else {
        panic!("Crossroads Candleguide: one printed enters trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    let [SpellEffectKind::MoveGraveyardCards { destination, .. }] = trigger.effect.as_slice()
    else {
        panic!(
            "Crossroads Candleguide: one graveyard exile, got {:?}",
            trigger.effect
        );
    };
    assert_eq!(
        *destination,
        tricerules_cards::primitives::GraveyardDestination::Exile
    );
    // CR 115.1: "up to one target card", so the group admits zero targets.
    let targeting = trigger
        .targeting
        .as_ref()
        .expect("the exile is a targeted trigger");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!(
        (targeting.groups[0].min, targeting.groups[0].max),
        (0, 1),
        "the printed wording is up to one target"
    );
    // CR 603.6a: a targeted trigger chooses its target as it is put on the stack, not on entry.
    assert_eq!(
        trigger.effect,
        [SpellEffectKind::MoveGraveyardCards {
            filter: tricerules_cards::primitives::GraveyardFilter {
                owner: tricerules_cards::primitives::GraveyardOwner::AnyPlayer,
                ..Default::default()
            },
            destination: tricerules_cards::primitives::GraveyardDestination::Exile,
            linked_exile_id: None,
            entry_modifiers: Vec::new(),
        }],
        "any player's graveyard, no card-type restriction, plain exile"
    );
}

#[test]
fn q103_any_color_rocks_fingerprints_match_the_pinned_oracle_text() {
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
