//! Issue #557: the five Preparation cards admitted once the source check classified
//! Scryfall's `prepare` layout. Each inset spell reuses the reviewed single-face definition of the
//! same effect, so the registry test compares against that analogue instead of restating it.
//! Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.

use tricerules_cards::primitives::{SpellEffectKind, StaticAbilityDef};
use tricerules_cards::{CardFace, Keyword, Layout};

struct Card {
    id: &'static str,
    name: &'static str,
    creature: Face,
    keywords: &'static [Keyword],
    enters_prepared_line: u32,
    inset: Face,
}

struct Face {
    face_id: &'static str,
    name: &'static str,
    mana: &'static str,
    types: &'static [&'static str],
    body: Option<(i32, i32)>,
}

const fn face(
    face_id: &'static str,
    name: &'static str,
    mana: &'static str,
    types: &'static [&'static str],
    body: Option<(i32, i32)>,
) -> Face {
    Face {
        face_id,
        name,
        mana,
        types,
        body,
    }
}

const CARDS: &[Card] = &[
    Card {
        id: "goblin_glasswright_craft_with_pride",
        name: "Goblin Glasswright // Craft with Pride",
        creature: face(
            "goblin_glasswright",
            "Goblin Glasswright",
            "{1}{R}",
            &["Creature", "Goblin", "Sorcerer"],
            Some((2, 2)),
        ),
        keywords: &[],
        enters_prepared_line: 1,
        inset: face(
            "craft_with_pride",
            "Craft with Pride",
            "{R}",
            &["Sorcery"],
            None,
        ),
    },
    Card {
        id: "landscape_painter_vibrant_idea",
        name: "Landscape Painter // Vibrant Idea",
        creature: face(
            "landscape_painter",
            "Landscape Painter",
            "{1}{U}",
            &["Creature", "Merfolk", "Wizard"],
            Some((2, 1)),
        ),
        keywords: &[],
        enters_prepared_line: 1,
        inset: face("vibrant_idea", "Vibrant Idea", "{4}{U}", &["Sorcery"], None),
    },
    Card {
        id: "honorbound_page_forums_favor",
        name: "Honorbound Page // Forum's Favor",
        creature: face(
            "honorbound_page",
            "Honorbound Page",
            "{3}{W}",
            &["Creature", "Cat", "Cleric"],
            Some((3, 3)),
        ),
        keywords: &[Keyword::FirstStrike],
        enters_prepared_line: 2,
        inset: face("forums_favor", "Forum's Favor", "{W}", &["Sorcery"], None),
    },
    Card {
        id: "cheerful_osteomancer_raise_dead",
        name: "Cheerful Osteomancer // Raise Dead",
        creature: face(
            "cheerful_osteomancer",
            "Cheerful Osteomancer",
            "{3}{B}",
            &["Creature", "Orc", "Warlock"],
            Some((4, 2)),
        ),
        keywords: &[],
        enters_prepared_line: 1,
        inset: face("raise_dead", "Raise Dead", "{B}", &["Sorcery"], None),
    },
    Card {
        id: "studious_first-year_rampant_growth",
        name: "Studious First-Year // Rampant Growth",
        creature: face(
            "studious_first_year",
            "Studious First-Year",
            "{G}",
            &["Creature", "Bear", "Wizard"],
            Some((1, 1)),
        ),
        keywords: &[],
        enters_prepared_line: 1,
        inset: face(
            "rampant_growth",
            "Rampant Growth",
            "{1}{G}",
            &["Sorcery"],
            None,
        ),
    },
];

fn ron<T: serde::Serialize>(value: &T) -> String {
    ron::to_string(value).expect("serialize")
}

fn assert_identity(actual: &CardFace, expected: &Face, id: &str) {
    assert_eq!(actual.face_id.as_str(), expected.face_id, "{id}");
    assert_eq!(actual.name, expected.name, "{id}");
    assert_eq!(actual.mana_cost.to_string(), expected.mana, "{id}");
    assert_eq!(
        actual.types.iter().map(String::as_str).collect::<Vec<_>>(),
        expected.types,
        "{id}"
    );
    assert!(actual.supertypes.is_empty(), "{id}");
    assert_eq!(
        (actual.power, actual.toughness),
        expected
            .body
            .map_or((None, None), |(p, t)| (Some(p), Some(t))),
        "{id}"
    );
}

#[test]
fn issue_557_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for card in CARDS {
        let id = card.id;
        let definition = registry.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Preparation, "{id}");
        assert_eq!(definition.name, card.name, "{id}");
        assert_eq!(registry.id_for_name(card.name), Some(id), "{id}");
        assert_eq!(definition.faces.len(), 2, "{id}");

        let creature = &definition.faces[0];
        assert_identity(creature, &card.creature, id);
        assert_eq!(creature.keywords, card.keywords, "{id}");
        assert_eq!(creature.static_abilities.len(), 1, "{id}");
        let prepared = &creature.static_abilities[0];
        assert_eq!(prepared.ability_id.as_str(), "enters_prepared", "{id}");
        assert!(
            matches!(prepared.definition, StaticAbilityDef::EntersPrepared),
            "{id}"
        );
        assert_eq!(
            ron(&prepared.presentation),
            format!("OracleLines([{}])", card.enters_prepared_line),
            "{id}"
        );
        assert!(creature.spell_effect.is_empty() && creature.spell_program.is_none());
        assert!(creature.triggered_abilities.is_empty(), "{id}");
        assert!(creature.activated_abilities.is_empty(), "{id}");

        let inset = &definition.faces[1];
        assert_identity(inset, &card.inset, id);
        assert!(inset.keywords.is_empty() && inset.static_abilities.is_empty());
    }
}

/// Each inset spell is exactly the reviewed single-face definition of the same Oracle effect.
#[test]
fn issue_557_inset_spells_reuse_their_reviewed_single_face_definitions() {
    let registry = tricerules_cards::registry::global();
    let inset = |id: &str| registry.get(id).expect(id).faces[1].clone();
    let primary = |id: &str| registry.get(id).expect(id).primary_face().clone();

    for (card, analogue) in [
        ("goblin_glasswright_craft_with_pride", "strike_it_rich"),
        ("landscape_painter_vibrant_idea", "divination"),
        ("cheerful_osteomancer_raise_dead", "raise_dead"),
    ] {
        let (inset, analogue) = (inset(card), primary(analogue));
        assert_eq!(
            ron(&inset.spell_effect),
            ron(&analogue.spell_effect),
            "{card}"
        );
        assert!(
            inset.spell_program.is_none() && inset.targeting.is_none(),
            "{card}"
        );
    }

    let growth = inset("studious_first-year_rampant_growth");
    assert!(growth.spell_effect.is_empty());
    assert_eq!(
        ron(&growth.spell_program),
        ron(&primary("rampant_growth").spell_program)
    );

    let favor = inset("honorbound_page_forums_favor");
    let blessing = primary("angelic_blessing");
    assert!(matches!(
        favor.spell_effect.as_slice(),
        [
            SpellEffectKind::PumpTarget {
                power: 1,
                toughness: 0,
                scale: None,
                ..
            },
            SpellEffectKind::GrantKeywords { .. },
        ]
    ));
    assert_eq!(
        ron(&favor.spell_effect[1]),
        ron(&blessing.spell_effect[1]),
        "the same Chosen creature gains flying"
    );
    let (
        SpellEffectKind::PumpTarget { subject, .. },
        SpellEffectKind::PumpTarget {
            subject: expected, ..
        },
    ) = (&favor.spell_effect[0], &blessing.spell_effect[0])
    else {
        unreachable!("both pump a target");
    };
    assert_eq!(ron(subject), ron(expected));
    assert_eq!(
        ron(&favor.targeting),
        ron(&blessing.targeting),
        "one shared target"
    );
}
