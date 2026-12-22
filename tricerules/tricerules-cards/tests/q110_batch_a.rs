//! Registry conformance for the queue-v110 `typecycling riders` family:
//! Noble Templar, Shoreline Ranger, Furnace Host Charger and Twisted Abomination.
//!
//! Every name, cost, type line, body and number below is printed data taken from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`.
//!
//! The shared typed entry is the hand-zone typecycling action: mana {2} plus discarding this exact
//! card, then searching for one card with the printed basic land subtype. Each member adds exactly one
//! further printed entry, and the four entries are deliberately four different shapes, so the family
//! proves the search parameter and the rider separation rather than one subtype four times.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, SearchDestination, SpellEffectKind,
};
use tricerules_cards::{registry, Keyword, Layout};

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

fn definition(id: &str) -> &'static tricerules_cards::CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static tricerules_cards::CardFace {
    definition(id).primary_face()
}

struct TypecyclingRider {
    id: &'static str,
    name: &'static str,
    face_id: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    keywords: &'static [Keyword],
    /// The printed basic land subtype the hand-zone search uses.
    subtype: &'static str,
    /// The index of the hand-zone ability among the face's activated abilities.
    hand_ability_index: u32,
    oracle_text_sha256: &'static str,
}

const TYPECYCLING_RIDERS: &[TypecyclingRider] = &[
    TypecyclingRider {
        id: "noble_templar",
        name: "Noble Templar",
        face_id: "noble_templar",
        mana_cost: "{5}{W}",
        mana_value: 6,
        types: &["Creature", "Human", "Cleric", "Soldier"],
        power: 3,
        toughness: 6,
        keywords: &[Keyword::Vigilance],
        subtype: "Plains",
        hand_ability_index: 0,
        oracle_text_sha256: "0bcc8ec26d707aaa36660c4d4c56b185f63ea2839c616bd84917f27b6a2a0468",
    },
    TypecyclingRider {
        id: "shoreline_ranger",
        name: "Shoreline Ranger",
        face_id: "shoreline_ranger",
        mana_cost: "{5}{U}",
        mana_value: 6,
        types: &["Creature", "Bird", "Soldier", "Ranger"],
        power: 3,
        toughness: 4,
        keywords: &[Keyword::Flying],
        subtype: "Island",
        hand_ability_index: 0,
        oracle_text_sha256: "d6395d26b656fcc6296239b05710c6d2b2303eac47ee7bf9b61ab2da653c9443",
    },
    TypecyclingRider {
        id: "furnace_host_charger",
        name: "Furnace Host Charger",
        face_id: "furnace_host_charger",
        mana_cost: "{5}{R}",
        mana_value: 6,
        types: &["Creature", "Phyrexian", "Giant"],
        power: 5,
        toughness: 5,
        keywords: &[Keyword::Haste],
        subtype: "Mountain",
        hand_ability_index: 0,
        oracle_text_sha256: "e056485459c01fcfb6841daa13026169a13ee3edf4c2fe20dedb14a790ada741",
    },
    TypecyclingRider {
        id: "twisted_abomination",
        name: "Twisted Abomination",
        face_id: "twisted_abomination",
        mana_cost: "{5}{B}",
        mana_value: 6,
        types: &["Creature", "Zombie", "Mutant"],
        power: 5,
        toughness: 3,
        keywords: &[],
        subtype: "Swamp",
        hand_ability_index: 1,
        oracle_text_sha256: "2a4b9f6e94023c26789fdb563d541bf27cc838b1432f14683252cf76222f3fa4",
    },
];

#[test]
fn q110_typecycling_riders_map_definitions_and_print_exactly_one_typecycling_line() {
    for expected in TYPECYCLING_RIDERS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: registry id equals slugify(name)",
            expected.id
        );
        let f = face(expected.id);
        assert_eq!(f.face_id.as_str(), expected.face_id, "{}", expected.id);
        assert_eq!(f.name, expected.name, "{}", expected.id);
        assert_eq!(
            f.mana_cost.to_string(),
            expected.mana_cost,
            "{}: printed cost",
            expected.id
        );
        assert_eq!(
            f.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        assert_eq!(f.types, expected.types, "{}: printed types", expected.id);
        assert_eq!(f.power, Some(expected.power), "{}: power", expected.id);
        assert_eq!(
            f.toughness,
            Some(expected.toughness),
            "{}: toughness",
            expected.id
        );
        assert_eq!(f.keywords, expected.keywords, "{}: keywords", expected.id);
        assert!(
            f.protections.is_empty(),
            "{}: no protection is printed",
            expected.id
        );
        assert!(
            f.evasions.is_empty(),
            "{}: no landwalk is printed",
            expected.id
        );
        assert!(
            f.static_abilities.is_empty(),
            "{}: the rider is a keyword or an activation, never a static",
            expected.id
        );
        assert!(
            f.triggered_abilities.is_empty(),
            "{}: no trigger is printed",
            expected.id
        );
        assert!(
            f.spell_effect.is_empty(),
            "{}: the family is creatures, not spells",
            expected.id
        );
        assert!(
            f.modal_spell.is_none(),
            "{}: the family is not modal",
            expected.id
        );
        assert!(
            f.spell_program.is_none(),
            "{}: the family has no spell program",
            expected.id
        );

        // Exactly one hand-zone typecycling ability, at its printed index.
        let hand_abilities: Vec<_> = f
            .activated_abilities
            .iter()
            .filter(|ability| ability.source_zone == AbilitySourceZone::Hand)
            .collect();
        let [cycling] = hand_abilities.as_slice() else {
            panic!("{}: exactly one hand-zone typecycling", expected.id);
        };
        assert_eq!(
            f.activated_abilities[expected.hand_ability_index as usize].source_zone,
            AbilitySourceZone::Hand,
            "{}: the printed hand-zone ability index",
            expected.id
        );
        assert!(
            matches!(
                cycling.costs.as_slice(),
                [AbilityCost::Mana(mana), AbilityCost::DiscardSelf]
                    if mana.to_string() == "{2}"
            ),
            "{}: printed {{2}} plus discarding this card, got {:?}",
            expected.id,
            cycling.costs
        );
        assert!(
            matches!(
                cycling.effect.as_slice(),
                [SpellEffectKind::SearchLibrary {
                    filter: Some(filter),
                    destination: SearchDestination::Hand,
                    shuffle: true,
                    reveal: true,
                    ..
                }] if filter.card_type.is_none()
                    && filter.required_subtypes == [expected.subtype]
            ),
            "{}: the whole effect is the printed {} subtype search, got {:?}",
            expected.id,
            expected.subtype,
            cycling.effect
        );
    }
}

#[test]
fn q110_typecycling_riders_use_four_distinct_land_subtypes() {
    // A definition that copied one subtype into all four members would still satisfy the per-card
    // assertion if it also changed the expected table, so assert the distribution itself.
    let mut subtypes: Vec<&str> = TYPECYCLING_RIDERS.iter().map(|card| card.subtype).collect();
    assert_eq!(
        subtypes,
        vec!["Plains", "Island", "Mountain", "Swamp"],
        "the family covers four printed land subtypes, not one four times"
    );
    subtypes.sort_unstable();
    assert_eq!(
        subtypes,
        vec!["Island", "Mountain", "Plains", "Swamp"],
        "four distinct subtypes"
    );
    // Twisted Abomination's second printed entry is the {B} regenerate, which is a battlefield
    // ability and must not be reachable through the hand-zone path.
    let f = face("twisted_abomination");
    assert_eq!(f.activated_abilities.len(), 2);
    assert!(matches!(
        f.activated_abilities[0].effect.as_slice(),
        [SpellEffectKind::Regenerate {
            subject: tricerules_cards::primitives::EffectSubject::Source
        }]
    ));
    assert_eq!(
        f.activated_abilities[0].source_zone,
        AbilitySourceZone::Battlefield
    );
}

#[test]
fn q110_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in TYPECYCLING_RIDERS {
        // The row must describe a card that is actually implemented, so this guard cannot pass in a
        // state where the definition is missing.
        assert!(
            registry::global().get(expected.id).is_some(),
            "{}: the fingerprint row must describe an implemented card",
            expected.id
        );
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: row names the card", expected.id);
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
}
