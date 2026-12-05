//! Registry conformance for the queue-v101 "forestcycling" cohort: Elvish Aberration,
//! Timberland Ancient and Wirewood Guardian.
//!
//! Every card prints one hand-zone activated ability whose cost is `{2}` plus discarding the card
//! itself and whose effect is the Forest-subtype library search — Generous Ent's reviewed
//! Forestcycling action. The printed riders differ per member and all three are already shipped.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, SpellEffectKind, ZoneCardFilter,
};
use tricerules_cards::{registry, Keyword, Layout, ManaCost};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    body: (i32, i32),
    keywords: &'static [Keyword],
    /// Index of the hand-zone forestcycling ability among the face's activated abilities.
    forestcycling_index: usize,
    /// Whether the face also prints the `{T}: Add {G}{G}{G}` battlefield mana ability.
    has_battlefield_mana_ability: bool,
    oracle_text_sha256: &'static str,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "elvish_aberration",
        name: "Elvish Aberration",
        mana_cost: "{5}{G}",
        mana_value: 6,
        body: (4, 5),
        keywords: &[],
        forestcycling_index: 1,
        has_battlefield_mana_ability: true,
        oracle_text_sha256: "f981d6ee8ee19573c41d43f63573056543c7113ba58a129fb83d48fa9579bd64",
    },
    ExpectedCard {
        id: "timberland_ancient",
        name: "Timberland Ancient",
        mana_cost: "{4}{G}{G}",
        mana_value: 6,
        body: (6, 5),
        keywords: &[Keyword::Reach, Keyword::Trample],
        forestcycling_index: 0,
        has_battlefield_mana_ability: false,
        oracle_text_sha256: "dda99e6cfcc52aad395d9e6452b7cb05ed61ff6ab8ed5c9aff3c44316978f5b3",
    },
    ExpectedCard {
        id: "wirewood_guardian",
        name: "Wirewood Guardian",
        mana_cost: "{5}{G}{G}",
        mana_value: 7,
        body: (6, 6),
        keywords: &[],
        forestcycling_index: 0,
        has_battlefield_mana_ability: false,
        oracle_text_sha256: "4c8a00384b0da3f40b57bdbe3df8451d4ba8efadc377663dc10146232964b51e",
    },
];

#[test]
fn q101_batch_c_maps_definitions() {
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
            "{id}: mana value"
        );
        assert_eq!(
            (face.power, face.toughness),
            (Some(expected.body.0), Some(expected.body.1)),
            "{id}: printed body"
        );
        assert_eq!(face.keywords, expected.keywords, "{id}: printed keywords");

        // The shared entry: a hand-zone activated ability costing {2} plus discarding itself and
        // searching the library for a Forest-subtype card, revealed.
        let cycling = &face.activated_abilities[expected.forestcycling_index];
        assert_eq!(
            cycling.source_zone,
            AbilitySourceZone::Hand,
            "{id}: forestcycling functions from the hand (CR 702.29)"
        );
        assert_eq!(
            cycling.costs,
            [
                AbilityCost::Mana(ManaCost::parse("{2}").expect("printed cost")),
                AbilityCost::DiscardSelf,
            ],
            "{id}: the printed forestcycling cost is {{2}} and discarding this card"
        );
        let [SpellEffectKind::SearchLibrary { filter, reveal, .. }] = cycling.effect.as_slice()
        else {
            panic!("{id}: one library search, got {:?}", cycling.effect);
        };
        assert!(*reveal, "{id}: forestcycling reveals the found card");
        let Some(ZoneCardFilter {
            required_subtypes, ..
        }) = filter
        else {
            panic!("{id}: forestcycling is not an unrestricted tutor");
        };
        assert_eq!(
            required_subtypes,
            &["Forest".to_string()],
            "{id}: the search is restricted to the Forest land type"
        );

        // The printed battlefield mana ability belongs to exactly one member.
        let battlefield_abilities = face
            .activated_abilities
            .iter()
            .filter(|ability| ability.source_zone == AbilitySourceZone::Battlefield)
            .count();
        assert_eq!(
            battlefield_abilities > 0,
            expected.has_battlefield_mana_ability,
            "{id}: printed battlefield mana ability"
        );
        if expected.has_battlefield_mana_ability {
            let mana = face
                .activated_abilities
                .iter()
                .find(|ability| ability.source_zone == AbilitySourceZone::Battlefield)
                .expect("printed mana ability");
            assert_eq!(
                mana.costs,
                [AbilityCost::Tap],
                "{id}: the printed mana ability costs only {{T}}"
            );
            let [SpellEffectKind::ProduceMana { options, .. }] = mana.effect.as_slice() else {
                panic!("{id}: the printed mana ability produces mana");
            };
            assert_eq!(options.len(), 1, "{id}: one printed production option");
            assert_eq!(
                options[0].g, 3,
                "{id}: the printed ability adds three green"
            );
        }
    }

    // The riders are genuinely independent, and the family does not collapse to a keyword list:
    // one member prints a battlefield mana ability, one prints reach and trample, one prints
    // nothing beyond the shared forestcycling entry. Two empty keyword sets are expected, so the
    // distinguishing axis is the printed rider shape as a whole, not the keyword set alone.
    let mana_ability_members = CARDS
        .iter()
        .filter(|card| card.has_battlefield_mana_ability)
        .count();
    let keyword_members = CARDS
        .iter()
        .filter(|card| !card.keywords.is_empty())
        .count();
    let bare_members = CARDS
        .iter()
        .filter(|card| card.keywords.is_empty() && !card.has_battlefield_mana_ability)
        .count();
    assert_eq!(mana_ability_members, 1, "one member prints a mana ability");
    assert_eq!(keyword_members, 1, "one member prints keyword riders");
    assert_eq!(bare_members, 1, "one member prints only the shared entry");
}

#[test]
fn q101_batch_c_forestcycling_is_not_a_draw() {
    // The printed distinction the pinned rulings keep returning to: forestcycling searches, it does
    // not draw. The typed effect must be a SearchLibrary with no Draw entry anywhere on the face.
    for expected in CARDS {
        let face = registry::global()
            .get(expected.id)
            .unwrap_or_else(|| panic!("missing {}", expected.id))
            .primary_face();
        for ability in &face.activated_abilities {
            for effect in &ability.effect {
                assert!(
                    !matches!(effect, SpellEffectKind::Draw { .. }),
                    "{}: forestcycling and its riders never draw",
                    expected.id
                );
            }
        }
        assert!(
            face.spell_effect.is_empty(),
            "{}: a creature prints no spell payload",
            expected.id
        );
    }
}

#[test]
fn q101_batch_c_fingerprints_match_the_pinned_oracle_text() {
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
