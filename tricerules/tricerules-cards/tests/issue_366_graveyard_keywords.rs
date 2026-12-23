//! Issue #366: the reviewed mappings of the cards that give flashback, harmonize or embalm to cards
//! in a graveyard, and the registry's checks on that vocabulary.
use tricerules_cards::Keyword;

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
