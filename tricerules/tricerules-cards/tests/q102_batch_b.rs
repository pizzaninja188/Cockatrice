//! Registry conformance for the queue-v102 "raid counters" cohort: Rigging Runner, Storm Fleet
//! Aerialist and War-Name Aspirant.
//!
//! Every card prints the raid counter static and one shipped rider. Each expectation below is a
//! printed Oracle value or a Comprehensive Rules citation, never a value read back from the engine
//! definition it is checking.
use tricerules_cards::primitives::{
    Amount, ConditionPlayerSet, CounterKind, GameCondition, PlayerPredicate, PlayerQuantifier,
    RelativePlayerSet, StaticAbilityDef,
};
use tricerules_cards::registry;
use tricerules_cards::{CharacteristicDefiningAbility, Keyword, Layout, ManaCost, PowerComparison};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    body: (i32, i32),
    types: &'static [&'static str],
    keywords: &'static [Keyword],
    /// Print order: the raid static's index within `static_abilities`.
    raid_static_index: usize,
    /// Whether the card also prints the power-declared blocker restriction.
    has_blocker_restriction: bool,
    oracle_text_sha256: &'static str,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "rigging_runner",
        name: "Rigging Runner",
        mana_cost: "{R}",
        mana_value: 1,
        body: (1, 1),
        types: &["Creature", "Goblin", "Pirate"],
        keywords: &[Keyword::FirstStrike],
        raid_static_index: 0,
        has_blocker_restriction: false,
        oracle_text_sha256: "5e773666fe49d27dfbdea846a56c5e847715618b038cb0983f0aceca1e5c31df",
    },
    ExpectedCard {
        id: "storm_fleet_aerialist",
        name: "Storm Fleet Aerialist",
        mana_cost: "{1}{U}",
        mana_value: 2,
        body: (1, 2),
        types: &["Creature", "Human", "Pirate"],
        keywords: &[Keyword::Flying],
        raid_static_index: 0,
        has_blocker_restriction: false,
        oracle_text_sha256: "b09119ca36da904ecad32366e53ba337fe1fd8ee389abd47145bf5c7c68bda37",
    },
    ExpectedCard {
        id: "war-name_aspirant",
        name: "War-Name Aspirant",
        mana_cost: "{1}{R}",
        mana_value: 2,
        body: (2, 1),
        types: &["Creature", "Human", "Warrior"],
        keywords: &[],
        raid_static_index: 0,
        has_blocker_restriction: true,
        oracle_text_sha256: "c94ee9c094d8f97877d765170174373adee80ed1c91e49f312e1ac4add7cd6d4",
    },
];

#[test]
fn q102_raid_counters_maps_definitions() {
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
            (face.power, face.toughness),
            (Some(expected.body.0), Some(expected.body.1)),
            "{id}: printed body"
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
        assert_eq!(face.keywords, expected.keywords, "{id}: printed keywords");

        // The shared entry: the reviewed raid counter static.
        let raid = &face.static_abilities[expected.raid_static_index];
        let StaticAbilityDef::EntersWithCounters {
            counter,
            amount,
            affected,
            ..
        } = &raid.definition
        else {
            panic!(
                "{id}: the shared entry is EntersWithCounters, got {:?}",
                raid.definition
            );
        };
        assert_eq!(*counter, CounterKind::PlusOnePlusOne, "{id}");
        assert_eq!(
            *affected,
            tricerules_cards::primitives::EntersWithCountersAffected::Self_,
            "{id}: the counter is on this creature"
        );
        let Amount::Conditional {
            condition,
            when_true,
            otherwise,
        } = amount
        else {
            panic!("{id}: the raid amount is conditional, got {amount:?}");
        };
        assert_eq!(
            (*when_true, *otherwise),
            (1, 0),
            "{id}: one counter, else none"
        );
        assert_eq!(
            *condition,
            GameCondition::ForPlayers {
                players: ConditionPlayerSet::Relative(RelativePlayerSet::Controller),
                quantifier: PlayerQuantifier::Any,
                predicate: PlayerPredicate::AttackedThisTurn,
            },
            "{id}: raid checks the controller attacked this turn (CR 508.1)"
        );

        // The rider belongs to the printed shape of each member.
        if expected.has_blocker_restriction {
            let restriction = &face.static_abilities[expected.raid_static_index + 1];
            assert_eq!(
                restriction.definition,
                StaticAbilityDef::SelfCombatRestriction {
                    restriction: tricerules_cards::primitives::CombatRestriction {
                        cant_be_blocked_by: vec![tricerules_cards::primitives::ObjectFilter {
                            kind: tricerules_cards::primitives::TargetKind::Creature,
                            power: Some(PowerComparison::AtMost(1)),
                            ..Default::default()
                        }],
                        ..Default::default()
                    },
                    condition: None,
                },
                "{id}: the printed blocker restriction is power 1 or less"
            );
        } else {
            assert_eq!(
                face.static_abilities.len(),
                1,
                "{id}: only the raid static is printed"
            );
        }
        assert!(
            face.characteristic_defining_abilities
                .iter()
                .all(|ability| ability.definition != CharacteristicDefiningAbility::Devoid),
            "{id}: no member is devoid"
        );
    }

    // The riders are genuinely independent: a first-strike member, a flying member and a member
    // whose rider is a combat restriction rather than a keyword.
    let keyword_members = CARDS
        .iter()
        .filter(|card| !card.keywords.is_empty())
        .count();
    let restriction_members = CARDS
        .iter()
        .filter(|card| card.has_blocker_restriction)
        .count();
    assert_eq!(keyword_members, 2, "two members print a keyword rider");
    assert_eq!(
        restriction_members, 1,
        "one member prints a restriction rider"
    );
    assert!(
        CARDS[0].keywords != CARDS[1].keywords,
        "the two keyword riders are different keywords"
    );
}

#[test]
fn q102_raid_counters_fingerprints_match_the_pinned_oracle_text() {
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
