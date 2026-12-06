//! Registry conformance for the queue-v94 card data.
//!
//! Module 1 covers the three unconditional "This creature can't be blocked" creatures,
//! module 2 the four "This creature attacks each combat if able" creatures, and module 3
//! the four "This spell can't be countered" creatures. Card names, costs and numbers are
//! printed data; the shared scenarios execute every card. Each fingerprint is SHA-256 of
//! the exact pinned normalized Oracle text.

use tricerules_cards::primitives::{Color, Keyword, ProtectionQuality, StaticAbilityDef};
use tricerules_cards::{registry, AbilityPresentation, CardFace, Layout};

fn face(id: &str) -> &'static CardFace {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .primary_face()
}

fn assert_identity(id: &str, name: &str, mana: &str, types: &[&str], power: i32, toughness: i32) {
    let definition = registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"));
    assert_eq!(definition.layout, Layout::Normal, "{id}");
    assert_eq!(registry::global().id_for_name(name), Some(id), "{id}");
    let f = face(id);
    // `id` keeps printed hyphens; `face_id` is the canonical snake_case form.
    assert_eq!(f.face_id.as_str(), id.replace('-', "_"), "{id}: face id");
    assert_eq!(f.name, name, "{id}: name");
    assert_eq!(f.mana_cost.to_string(), mana, "{id}: cost");
    // A printed "Legendary" supertype is a separate field, never an entry in `types`.
    let expected_types: Vec<&str> = types
        .iter()
        .copied()
        .filter(|t| *t != "Legendary")
        .collect();
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        expected_types,
        "{id}: types"
    );
    if types.contains(&"Legendary") {
        assert_eq!(
            f.supertypes.iter().map(String::as_str).collect::<Vec<_>>(),
            ["Legendary"],
            "{id}: supertypes"
        );
    } else {
        assert!(f.supertypes.is_empty(), "{id}: no supertypes");
    }
    assert_eq!(f.power, Some(power), "{id}: power");
    assert_eq!(f.toughness, Some(toughness), "{id}: toughness");
}

// ── 01 unblockable creatures ─────────────────────────────────────────────

#[test]
fn q94_unblockable_creatures_map_definitions() {
    for (id, name, mana, types, power, toughness) in [
        (
            "storm_fleet_sprinter",
            "Storm Fleet Sprinter",
            "{1}{U}{R}",
            ["Creature", "Human", "Pirate"].as_slice(),
            2,
            2,
        ),
        (
            "invisible_stalker",
            "Invisible Stalker",
            "{1}{U}",
            ["Creature", "Human", "Rogue"].as_slice(),
            1,
            1,
        ),
        (
            "azorius_knight-arbiter",
            "Azorius Knight-Arbiter",
            "{3}{W}{U}",
            ["Creature", "Human", "Knight"].as_slice(),
            2,
            5,
        ),
    ] {
        assert_identity(id, name, mana, types, power, toughness);
        let f = face(id);
        assert!(f.triggered_abilities.is_empty(), "{id}: no triggers");
        assert!(f.activated_abilities.is_empty(), "{id}: no activations");
        let [static_ability] = f.static_abilities.as_slice() else {
            panic!("{id}: exactly one static ability");
        };
        assert!(
            matches!(
                &static_ability.definition,
                StaticAbilityDef::SelfCombatRestriction { restriction, condition: None }
                    if restriction.cant_be_blocked
                    && !restriction.cant_block
                    && restriction.minimum_blockers.is_none()
                    && restriction.maximum_blockers.is_none()
                    && restriction.cant_be_blocked_by.is_empty()
                    && restriction.cant_block_creatures_matching.is_empty()
            ),
            "{id}: the unconditional source-only restriction: {:?}",
            static_ability.definition
        );
        // All three print "This creature can't be blocked." on Oracle line 2; line 1 is the
        // keyword line (Haste / Hexproof with its reminder / Vigilance). Pin the index, not
        // just the count, so the presentation cannot silently slide onto the keyword line.
        assert_eq!(
            static_ability.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{id}: the restriction is presented from Oracle line 2"
        );
        assert!(f.protections.is_empty(), "{id}: no protection line");
        assert!(f.evasions.is_empty(), "{id}: no evasion line");
        assert!(f.spell_effect.is_empty(), "{id}: no spell effect");
        assert!(f.targeting.is_none(), "{id}: no targeting");
    }
}

#[test]
fn q94_unblockable_creatures_keep_their_printed_keywords() {
    for (id, keyword) in [
        ("storm_fleet_sprinter", Keyword::Haste),
        ("invisible_stalker", Keyword::Hexproof),
        ("azorius_knight-arbiter", Keyword::Vigilance),
    ] {
        let f = face(id);
        assert_eq!(f.keywords, [keyword], "{id}: printed keyword");
    }
}

// ── 02 must-attack creatures ─────────────────────────────────────────────

#[test]
fn q94_must_attack_creatures_map_definitions() {
    for (id, name, mana, types, power, toughness, keyword) in [
        (
            "urborg_drake",
            "Urborg Drake",
            "{1}{U}{B}",
            ["Creature", "Drake"].as_slice(),
            2,
            3,
            Some(Keyword::Flying),
        ),
        (
            "utvara_scalper",
            "Utvara Scalper",
            "{1}{R}",
            ["Creature", "Goblin", "Scout"].as_slice(),
            1,
            2,
            Some(Keyword::Flying),
        ),
        (
            "reckless_brute",
            "Reckless Brute",
            "{2}{R}",
            ["Creature", "Ogre", "Warrior"].as_slice(),
            3,
            1,
            Some(Keyword::Haste),
        ),
        (
            "riot_piker",
            "Riot Piker",
            "{1}{R}",
            ["Creature", "Goblin", "Berserker"].as_slice(),
            2,
            1,
            Some(Keyword::FirstStrike),
        ),
    ] {
        assert_identity(id, name, mana, types, power, toughness);
        let f = face(id);
        assert!(
            crate::common::has_printed_must_attack(f),
            "{id}: must attack"
        );
        assert_eq!(
            f.static_abilities.len(),
            1,
            "{id}: only the must-attack static"
        );
        assert!(f.triggered_abilities.is_empty(), "{id}: no triggers");
        assert!(f.activated_abilities.is_empty(), "{id}: no activations");
        match keyword {
            Some(keyword) => assert_eq!(f.keywords, [keyword], "{id}: keyword"),
            None => assert!(f.keywords.is_empty(), "{id}: no keyword"),
        }
    }
}

// ── 03 uncounterable creatures ───────────────────────────────────────────

#[test]
fn q94_uncounterable_creatures_map_definitions() {
    for (id, name, mana, types, power, toughness) in [
        (
            "skylasher",
            "Skylasher",
            "{1}{G}",
            ["Creature", "Insect"].as_slice(),
            2,
            2,
        ),
        (
            "carnage_tyrant",
            "Carnage Tyrant",
            "{4}{G}{G}",
            ["Creature", "Dinosaur"].as_slice(),
            7,
            6,
        ),
        (
            "great_sable_stag",
            "Great Sable Stag",
            "{1}{G}{G}",
            ["Creature", "Elk"].as_slice(),
            3,
            3,
        ),
        (
            "hit-monkey",
            "Hit-Monkey",
            "{3}{G}",
            ["Legendary", "Creature", "Monkey", "Assassin"].as_slice(),
            3,
            3,
        ),
    ] {
        assert_identity(id, name, mana, types, power, toughness);
        let f = face(id);
        let [static_ability] = f.static_abilities.as_slice() else {
            panic!("{id}: exactly one static ability");
        };
        assert!(
            matches!(
                &static_ability.definition,
                StaticAbilityDef::SpellCannotBeCountered
            ),
            "{id}: uncounterable static"
        );
        assert!(
            matches!(
                static_ability.presentation,
                AbilityPresentation::OracleLines(_)
            ),
            "{id}: presented"
        );
    }
}

#[test]
fn q94_uncounterable_creatures_keep_their_printed_keywords_and_protections() {
    // Skylasher: Reach plus protection from blue; Flash is a printed keyword line too.
    let skylasher = face("skylasher");
    assert_eq!(
        skylasher.keywords,
        [Keyword::Reach, Keyword::Flash],
        "skylasher printed keywords"
    );
    assert_eq!(
        skylasher.protections,
        [ProtectionQuality::Color(Color::Blue)],
        "skylasher protection"
    );

    // Carnage Tyrant: Trample plus Hexproof.
    let tyrant = face("carnage_tyrant");
    assert_eq!(
        tyrant.keywords,
        [Keyword::Trample, Keyword::Hexproof],
        "carnage tyrant printed keywords"
    );
    assert!(
        tyrant.protections.is_empty(),
        "carnage tyrant has no protection"
    );

    // Great Sable Stag: protection from blue and from black, no printed keyword line.
    let stag = face("great_sable_stag");
    assert!(stag.keywords.is_empty(), "great sable stag has no keyword");
    assert_eq!(
        stag.protections,
        [
            ProtectionQuality::Color(Color::Blue),
            ProtectionQuality::Color(Color::Black),
        ],
        "great sable stag protection"
    );

    // Hit-Monkey: five printed keywords, no protection.
    let monkey = face("hit-monkey");
    assert_eq!(
        monkey.keywords,
        [
            Keyword::Reach,
            Keyword::Vigilance,
            Keyword::Deathtouch,
            Keyword::Hexproof,
            Keyword::Haste,
        ],
        "hit-monkey printed keywords"
    );
    assert!(
        monkey.protections.is_empty(),
        "hit-monkey has no protection"
    );
    assert!(monkey.evasions.is_empty(), "hit-monkey has no evasion");
}

#[test]
fn q94_uncounterable_creatures_have_no_activated_or_triggered_abilities() {
    for id in [
        "skylasher",
        "carnage_tyrant",
        "great_sable_stag",
        "hit-monkey",
    ] {
        let f = face(id);
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.evasions.is_empty(), "{id}");
    }
}

const FINGERPRINTS: &[(&str, &str, &str)] = &[
    (
        "storm_fleet_sprinter",
        "Storm Fleet Sprinter",
        "08e584f64b6c548075fe79141e00b3d1c6d329086dedea90d3fe106e0a2bc71e",
    ),
    (
        "invisible_stalker",
        "Invisible Stalker",
        "c98d94e327cb48cf7aae40e6bbd6d1f709ef52d9db17d14d73efe383edef2639",
    ),
    (
        "azorius_knight-arbiter",
        "Azorius Knight-Arbiter",
        "c3226edd7af197ea3485bcb4f8803cbbf99f3aea4c9a13a4e652bbaa8410a308",
    ),
    (
        "urborg_drake",
        "Urborg Drake",
        "e5a97d495a1b0414bd433120aa02a8d7c009e32c040f387a5057c157d4f60d12",
    ),
    (
        "utvara_scalper",
        "Utvara Scalper",
        "e5a97d495a1b0414bd433120aa02a8d7c009e32c040f387a5057c157d4f60d12",
    ),
    (
        "reckless_brute",
        "Reckless Brute",
        "d73e0e4f27e10abd147624bf6c462c333b4d62f640c71ce37369c2bd6f730c36",
    ),
    (
        "riot_piker",
        "Riot Piker",
        "63b0cbf1f1c03615200fc474e5b55eff2d50f618d2346a6ef5da01fbae7e747c",
    ),
    (
        "skylasher",
        "Skylasher",
        "3b2f4f9fce38a840e69e35239136e58fa3971bf97d05dd10fd122ade2a7e1dc8",
    ),
    (
        "carnage_tyrant",
        "Carnage Tyrant",
        "c5b53a4c25bb46428b0f70bae2ae2b28702035cd6bcade10b4ea4bd471161b0f",
    ),
    (
        "great_sable_stag",
        "Great Sable Stag",
        "e5e8df1d5fb05a6508323efb46b1f1f460d967ba5b13d0106133b57efcc05657",
    ),
    (
        "hit-monkey",
        "Hit-Monkey",
        "b10a61baecaccbb28577e2cdae11c77150ec99e43f654912cc63dc3f2198edd2",
    ),
];

#[test]
fn q94_batch_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for &(id, name, expected) in FINGERPRINTS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], name);
        // Column 2 is the canonical snake_case face id: it drops printed hyphens that `id`
        // keeps. The file stem keeps them too, since `-` is not a reserved portable character.
        assert_eq!(fields[2], id.replace('-', "_"), "{id}: face id column");
        assert_eq!(fields[3], name);
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}
