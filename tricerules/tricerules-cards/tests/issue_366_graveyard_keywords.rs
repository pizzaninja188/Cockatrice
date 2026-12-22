//! Issue #366: the reviewed mappings of the cards that give flashback, harmonize or embalm to cards
//! in a graveyard, and the registry's checks on that vocabulary.
use tricerules_cards::primitives::{
    GameCondition, GraveyardKeyword, GraveyardKeywordCost, SpellEffectKind, StaticAbilityDef,
};
use tricerules_cards::{CardFace, Keyword, ManaCost};

type Row = (
    &'static str,
    &'static str,
    &'static str,
    Option<(i32, i32)>,
    &'static [Keyword],
);

const CARDS: [Row; 5] = [
    ("flashback", "Flashback", "{R}", None, &[]),
    (
        "sphinx_of_forgotten_lore",
        "Sphinx of Forgotten Lore",
        "{2}{U}{U}",
        Some((3, 3)),
        &[Keyword::Flash, Keyword::Flying],
    ),
    (
        "songcrafter_mage",
        "Songcrafter Mage",
        "{G}{U}{R}",
        Some((3, 2)),
        &[Keyword::Flash],
    ),
    (
        "cursecloth_wrappings",
        "Cursecloth Wrappings",
        "{2}{B}{B}",
        None,
        &[],
    ),
    (
        "iroh,_grand_lotus",
        "Iroh, Grand Lotus",
        "{3}{G}{U}{R}",
        Some((5, 5)),
        &[],
    ),
];

fn face(id: &str) -> &'static CardFace {
    tricerules_cards::registry::global()
        .get(id)
        .unwrap()
        .primary_face()
}

#[test]
fn issue_366_cards_map_their_printed_identity() {
    let registry = tricerules_cards::registry::global();
    for (id, name, cost, pt, keywords) in CARDS {
        assert_eq!(registry.id_for_name(name), Some(id));
        assert_eq!(registry.get(id).unwrap().faces.len(), 1, "{id}");
        let face = face(id);
        assert_eq!(face.mana_cost.to_string(), cost, "{id}");
        assert_eq!(
            (face.power, face.toughness),
            (pt.map(|pt| pt.0), pt.map(|pt| pt.1)),
            "{id}"
        );
        assert_eq!(face.keywords, keywords, "{id}");
    }
}

#[test]
fn issue_366_cards_grant_the_printed_keyword_for_the_printed_cost() {
    use GraveyardKeyword::{Embalm, Flashback, Harmonize};
    let grants = |effects: &[SpellEffectKind], expected| {
        matches!(effects, [SpellEffectKind::GrantGraveyardKeyword { keyword, cost, .. }]
            if *keyword == expected && *cost == GraveyardKeywordCost::ManaCost)
    };
    assert!(grants(&face("flashback").spell_effect, Flashback));
    for (id, keyword) in [
        ("sphinx_of_forgotten_lore", Flashback),
        ("songcrafter_mage", Harmonize),
    ] {
        let [trigger] = face(id).triggered_abilities.as_slice() else {
            panic!("{id}: one trigger");
        };
        assert!(grants(&trigger.effect, keyword), "{id}");
    }
    let [ability] = face("cursecloth_wrappings").activated_abilities.as_slice() else {
        panic!("one activated ability");
    };
    assert!(grants(&ability.effect, Embalm));

    let statics: Vec<_> = face("iroh,_grand_lotus")
        .static_abilities
        .iter()
        .map(|ability| {
            assert!(matches!(
                ability.condition,
                Some(GameCondition::ActivePlayer { .. })
            ));
            let StaticAbilityDef::GrantGraveyardKeyword {
                filter,
                keyword: Flashback,
                cost,
            } = &ability.definition
            else {
                panic!("a flashback grant");
            };
            (
                filter.required_subtypes.clone(),
                filter.excluded_subtypes.clone(),
                cost.clone(),
            )
        })
        .collect();
    let lesson = vec!["Lesson".to_string()];
    assert_eq!(
        statics,
        [
            (vec![], lesson.clone(), GraveyardKeywordCost::ManaCost),
            (
                lesson,
                vec![],
                GraveyardKeywordCost::Fixed(ManaCost::parse("{1}").unwrap())
            ),
        ]
    );
}

#[test]
fn issue_366_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, ..) in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[1], name, "{id}");
        assert_eq!(fields[2], id.replace(',', ""), "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
    }
}
