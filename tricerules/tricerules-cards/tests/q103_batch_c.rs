//! Registry conformance for the queue-v103 "end-step elementals" cohort: Arc Runner, Groundbreaker
//! and Spark Trooper.
//!
//! Every card prints the shared reviewed end-step sacrifice trigger (`AtBeginningOfEndStep` plus
//! `Sacrifice(Source)`, shipped by Ball Lightning) and otherwise only printed keywords. Each
//! expectation below is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine definition it is checking.
use tricerules_cards::primitives::{
    CastTriggerPlayer, EffectSubject, Keyword, SpellEffectKind, TriggerCondition,
};
use tricerules_cards::{registry, AbilityPresentation, Layout, ManaCost};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    keywords: &'static [Keyword],
    /// Normalized Oracle line that carries the end-step sacrifice.
    sacrifice_line: u16,
    oracle_text_sha256: &'static str,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "arc_runner",
        name: "Arc Runner",
        mana_cost: "{2}{R}",
        mana_value: 3,
        types: &["Creature", "Elemental", "Ox"],
        power: 5,
        toughness: 1,
        keywords: &[Keyword::Haste],
        sacrifice_line: 2,
        oracle_text_sha256: "ae260dccc81ea65508b9d41ca33b0ed48b5120cc423b673d1619aa6b1e7954b8",
    },
    ExpectedCard {
        id: "groundbreaker",
        name: "Groundbreaker",
        mana_cost: "{G}{G}{G}",
        mana_value: 3,
        types: &["Creature", "Elemental"],
        power: 6,
        toughness: 1,
        keywords: &[Keyword::Trample, Keyword::Haste],
        sacrifice_line: 2,
        oracle_text_sha256: "e4811bc21fb2eb7ab195f2ae971c5e2d9fa9b32e1ecfd40d9b2768f1ce129da9",
    },
    ExpectedCard {
        id: "spark_trooper",
        name: "Spark Trooper",
        mana_cost: "{1}{R}{R}{W}",
        mana_value: 4,
        types: &["Creature", "Elemental", "Soldier"],
        power: 6,
        toughness: 1,
        keywords: &[Keyword::Trample, Keyword::Lifelink, Keyword::Haste],
        sacrifice_line: 2,
        oracle_text_sha256: "bd56d794a9176c04ff9740ff3cf33ffc7f09dbddd178a04821da8f182d954220",
    },
];

#[test]
fn q103_end_step_elementals_maps_definitions() {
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
            (Some(expected.power), Some(expected.toughness)),
            "{id}: printed body"
        );
        assert_eq!(face.keywords, expected.keywords, "{id}: printed keywords");

        // The shared entry: exactly one triggered ability, no costs, one unconditional effect.
        let [ability] = face.triggered_abilities.as_slice() else {
            panic!("{id}: one printed triggered ability");
        };
        assert_eq!(ability.ability_id.as_str(), "triggered_01", "{id}");
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![expected.sacrifice_line]),
            "{id}: the mapped line is the printed sacrifice sentence"
        );
        assert_eq!(
            ability.trigger,
            TriggerCondition::AtBeginningOfEndStep {
                player: CastTriggerPlayer::AnyPlayer,
            },
            "{id}: CR 513.1a beginning of the end step, any player's turn"
        );
        assert_eq!(
            ability.effect,
            [SpellEffectKind::Sacrifice {
                subject: EffectSubject::Source,
            }],
            "{id}: the trigger sacrifices its own source"
        );
        assert!(
            ability.intervening_if.is_none(),
            "{id}: the printed trigger has no intervening-if"
        );
        assert!(
            ability.targeting.is_none(),
            "{id}: no player chooses a target or a sacrificed permanent"
        );
        assert!(
            ability.program.is_none(),
            "{id}: the legacy effect list is the whole printed trigger"
        );
        assert!(
            face.activated_abilities.is_empty(),
            "{id}: no printed activated ability"
        );
    }
}

#[test]
fn q103_end_step_elementals_cards_are_red_green_and_white_only() {
    // CR 903.4 identity check: each printed pip set is exactly its card's colors.
    for (id, colors) in [
        ("arc_runner", vec![tricerules_cards::Color::Red]),
        ("groundbreaker", vec![tricerules_cards::Color::Green]),
        (
            "spark_trooper",
            vec![tricerules_cards::Color::Red, tricerules_cards::Color::White],
        ),
    ] {
        let face = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .primary_face();
        let actual = face.mana_cost.colors();
        assert_eq!(actual.len(), colors.len(), "{id}: printed number of colors");
        for color in colors {
            assert!(
                actual.contains(&color),
                "{id}: {color:?} is one of the printed pips"
            );
        }
    }
}

#[test]
fn q103_end_step_elementals_fingerprints_match_the_pinned_oracle_text() {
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
        assert_eq!(fields[3], expected.name, "{id}: row face name");
        assert_eq!(
            fields[4], expected.oracle_text_sha256,
            "{id}: pinned normalized Oracle text fingerprint"
        );
    }
}
