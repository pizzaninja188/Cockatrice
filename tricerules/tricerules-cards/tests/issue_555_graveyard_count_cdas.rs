//! Issue #555: Enigma Drake, Haughty Djinn and Spellheart Chimera, whose power-defining
//! abilities count instant and sorcery cards in "your" graveyard (CR 604.3, 613.4a). The printed
//! `*` power is left to the ability (CR 208.2a); Haughty Djinn also reduces its controller's
//! instant and sorcery spells by {1} (CR 601.2f).
use tricerules_cards::primitives::{
    Amount, CardTypeFilter, Cohort, CohortAggregate, CountExpression, RelativePlayerSet,
    SpellCostFilter, StaticAbilityDef, ZoneCardFilter,
};
use tricerules_cards::{
    AbilityPresentation, CardFace, CharacteristicDefiningAbility, Keyword, Layout,
};

struct Expected {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    types: &'static [&'static str],
    keywords: &'static [Keyword],
    toughness: i32,
}

const CARDS: [Expected; 3] = [
    Expected {
        id: "enigma_drake",
        name: "Enigma Drake",
        mana_cost: "{1}{U}{R}",
        types: &["Creature", "Drake"],
        keywords: &[Keyword::Flying],
        toughness: 4,
    },
    Expected {
        id: "haughty_djinn",
        name: "Haughty Djinn",
        mana_cost: "{1}{U}{U}",
        types: &["Creature", "Djinn"],
        keywords: &[Keyword::Flying],
        toughness: 4,
    },
    Expected {
        id: "spellheart_chimera",
        name: "Spellheart Chimera",
        mana_cost: "{1}{U}{R}",
        types: &["Creature", "Chimera"],
        keywords: &[Keyword::Flying, Keyword::Trample],
        toughness: 3,
    },
];

fn check_face(expected: &Expected) -> &'static CardFace {
    let id = expected.id;
    let definition = tricerules_cards::registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"));
    assert_eq!(definition.name, expected.name, "{id}");
    assert_eq!(definition.layout, Layout::Normal, "{id}");
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), id, "{id}");
    assert_eq!(face.mana_cost.to_string(), expected.mana_cost, "{id}");
    assert_eq!(
        face.types.iter().map(String::as_str).collect::<Vec<_>>(),
        expected.types,
        "{id}"
    );
    assert_eq!(face.keywords, expected.keywords, "{id}");
    assert_eq!(
        (face.power, face.toughness),
        (None, Some(expected.toughness)),
        "{id}: the printed `*` power is defined by the ability"
    );
    assert!(face.activated_abilities.is_empty(), "{id}");
    assert!(face.triggered_abilities.is_empty(), "{id}");
    let [cda] = face.characteristic_defining_abilities.as_slice() else {
        panic!("{id}: one characteristic-defining ability");
    };
    assert_eq!(
        cda.presentation,
        AbilityPresentation::OracleLines(vec![2]),
        "{id}"
    );
    assert_eq!(
        cda.definition,
        CharacteristicDefiningAbility::CountScaledPowerToughness {
            count: CountExpression::Cohort {
                cohort: Cohort::Graveyard {
                    owners: RelativePlayerSet::Controller,
                    filter: Some(ZoneCardFilter {
                        card_type: Some(CardTypeFilter::InstantOrSorcery),
                        ..ZoneCardFilter::default()
                    }),
                },
                aggregate: CohortAggregate::Count,
            },
            power_per_match: 1,
            toughness_per_match: 0,
        },
        "{id}"
    );
    face
}

#[test]
fn issue_555_maps_the_graveyard_instant_and_sorcery_count_power_cdas() {
    for expected in &CARDS {
        let face = check_face(expected);
        if expected.id != "haughty_djinn" {
            assert!(face.static_abilities.is_empty(), "{}", expected.id);
        }
    }
}

#[test]
fn issue_555_haughty_djinn_maps_its_instant_and_sorcery_cost_reduction() {
    let face = check_face(&CARDS[1]);
    let [reduction] = face.static_abilities.as_slice() else {
        panic!("one static ability");
    };
    assert_eq!(
        reduction.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        reduction.definition,
        StaticAbilityDef::SpellGenericReduction {
            casters: RelativePlayerSet::Controller,
            spell_filter: Some(SpellCostFilter {
                card_type: Some(CardTypeFilter::InstantOrSorcery),
                ..SpellCostFilter::default()
            }),
            amount: Amount::Fixed(1),
        }
    );
}

#[test]
fn issue_555_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for expected in &CARDS {
        let (id, name) = (expected.id, expected.name);
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[..4], [id, name, id, name], "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
        assert!(
            fields[4].chars().all(|ch| ch.is_ascii_hexdigit()),
            "fingerprint digest for {id}"
        );
    }
}
