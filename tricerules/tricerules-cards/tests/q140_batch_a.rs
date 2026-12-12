//! Registry conformance for the queue-v140 three-family batch:
//!
//! * `q140-01-fetch-lands`: Arid Mesa, Bloodstained Mire, Flooded Strand, Marsh Flats,
//!   Misty Rainforest, Polluted Delta, Scalding Tarn, Verdant Catacombs, Windswept Heath,
//!   Wooded Foothills;
//! * `q140-02-kicked-counter-creatures`: Aether Figment, Baloth Gorger, Cragplate Baloth,
//!   Kavu Primarch, Llanowar Elite, Untamed Kavu;
//! * `q140-03-mill-spells`: Brain Freeze, Dream Twist, Glimpse the Unthinkable, Thought Scour.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CastCostOptionDef, CounterKind, Keyword, ManaCostChoiceKind,
    SearchDestination, SpellEffectKind, SpellKeyword, StaticAbilityDef, TargetKind, ZoneCardFilter,
};
use tricerules_cards::{registry, AbilityPresentation, CardDefinition, CardFace, Layout, ManaCost};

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

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

fn cost(text: &str) -> ManaCost {
    ManaCost::parse(text).expect("printed mana cost")
}

struct Identity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    // q140-01 fetch lands
    Identity {
        id: "arid_mesa",
        name: "Arid Mesa",
        cost: "",
        mana_value: 0,
        types: &["Land"],
        power: None,
        toughness: None,
        fingerprint: "3c15853a167e3b13a6c4a05ecec1960b644d226bd92fdda94a24dfd18af65a87",
    },
    Identity {
        id: "bloodstained_mire",
        name: "Bloodstained Mire",
        cost: "",
        mana_value: 0,
        types: &["Land"],
        power: None,
        toughness: None,
        fingerprint: "e07ddc5d1f6d637989a9b0a9063b5a57adadc932724cd8346c27d7af10039369",
    },
    Identity {
        id: "flooded_strand",
        name: "Flooded Strand",
        cost: "",
        mana_value: 0,
        types: &["Land"],
        power: None,
        toughness: None,
        fingerprint: "25e050ae7cc382b2fca7c5e01d3b18855e6ba92e1a8c8ba0f1405d9c0e0857b6",
    },
    Identity {
        id: "marsh_flats",
        name: "Marsh Flats",
        cost: "",
        mana_value: 0,
        types: &["Land"],
        power: None,
        toughness: None,
        fingerprint: "ff183f00dfa1495678c610d203472d364b374f9e6250bf261edadb1fd92aee01",
    },
    Identity {
        id: "misty_rainforest",
        name: "Misty Rainforest",
        cost: "",
        mana_value: 0,
        types: &["Land"],
        power: None,
        toughness: None,
        fingerprint: "9a27c2baeb87ce15915faabc70cc9fd0b0d6fa9a1166727664b76895932af354",
    },
    Identity {
        id: "polluted_delta",
        name: "Polluted Delta",
        cost: "",
        mana_value: 0,
        types: &["Land"],
        power: None,
        toughness: None,
        fingerprint: "27f93736df4dee4e632606c538744294578b5e9a8be28fdafc98d39868477b8a",
    },
    Identity {
        id: "scalding_tarn",
        name: "Scalding Tarn",
        cost: "",
        mana_value: 0,
        types: &["Land"],
        power: None,
        toughness: None,
        fingerprint: "8c55f43de976bc54d5784f736f7fcccdedd24914df6bb11de4929a840efe1457",
    },
    Identity {
        id: "verdant_catacombs",
        name: "Verdant Catacombs",
        cost: "",
        mana_value: 0,
        types: &["Land"],
        power: None,
        toughness: None,
        fingerprint: "2d010a81a29552814d77fce9410d02074c87458547b49471d3e3db5bde0f2f4b",
    },
    Identity {
        id: "windswept_heath",
        name: "Windswept Heath",
        cost: "",
        mana_value: 0,
        types: &["Land"],
        power: None,
        toughness: None,
        fingerprint: "ceedc9371346ae8d4d0a4b45f2680e86ccef18d0be5bd23ed275809173f88fcd",
    },
    Identity {
        id: "wooded_foothills",
        name: "Wooded Foothills",
        cost: "",
        mana_value: 0,
        types: &["Land"],
        power: None,
        toughness: None,
        fingerprint: "2594abfab4bd29e2608682641a3200be8ac7230244231c08fcd05c223522ccd4",
    },
    // q140-02 kicked counter creatures
    Identity {
        id: "aether_figment",
        name: "Aether Figment",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Creature", "Illusion"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "8843f57cfaf4b3149e62988c381344ea1e19de96ccd08016ebf54bf01147a8df",
    },
    Identity {
        id: "baloth_gorger",
        name: "Baloth Gorger",
        cost: "{2}{G}{G}",
        mana_value: 4,
        types: &["Creature", "Beast"],
        power: Some(4),
        toughness: Some(4),
        fingerprint: "4c7edc4ddea4cd4940221e5727765efffc36c4e9fc2a3d2944e72582d273ad1d",
    },
    Identity {
        id: "cragplate_baloth",
        name: "Cragplate Baloth",
        cost: "{5}{G}{G}",
        mana_value: 7,
        types: &["Creature", "Beast"],
        power: Some(6),
        toughness: Some(6),
        fingerprint: "b37482104f3044b575b1c290207f7fc73457b70f5adbd5bbef833e65b434ebe4",
    },
    Identity {
        id: "kavu_primarch",
        name: "Kavu Primarch",
        cost: "{3}{G}",
        mana_value: 4,
        types: &["Creature", "Kavu"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "5699776f1778d0238b1f713c35d5cb03b9a4521020a501bcbad5a70fc6287a36",
    },
    Identity {
        id: "llanowar_elite",
        name: "Llanowar Elite",
        cost: "{G}",
        mana_value: 1,
        types: &["Creature", "Elf"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "3bd179086e2cb77c194d6b0ed66c3cf15160865431b36282b87c5dfd9f6ba969",
    },
    Identity {
        id: "untamed_kavu",
        name: "Untamed Kavu",
        cost: "{1}{G}",
        mana_value: 2,
        types: &["Creature", "Kavu"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "972938083a495ac1267977f7e27a372390357eb7ad7294b6c463aa2b958e2bf3",
    },
    // q140-03 mill spells
    Identity {
        id: "brain_freeze",
        name: "Brain Freeze",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "de82967539baaabef127cdec851ab8a83cc3fd35ea8ab9e67851ae52bc065fbd",
    },
    Identity {
        id: "dream_twist",
        name: "Dream Twist",
        cost: "{U}",
        mana_value: 1,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "56a84b065fb40283e42c57c2859f1076a4a7add6e5e29040047d44990beae059",
    },
    Identity {
        id: "glimpse_the_unthinkable",
        name: "Glimpse the Unthinkable",
        cost: "{U}{B}",
        mana_value: 2,
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "22650a0bb03761dd6a8e6dc646c9e9e3ca7c15cf33d6f0941896c34cbd12a1a4",
    },
    Identity {
        id: "thought_scour",
        name: "Thought Scour",
        cost: "{U}",
        mana_value: 1,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "8a35d5ab9f0323bdc0442643e7975c137407a7520e7f32fd0b5f4abd8c060bab",
    },
];

#[test]
fn q140_batch_identity_matches_the_pinned_bulk() {
    for expected in CARDS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}: name", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
        let card = face(expected.id);
        assert_eq!(
            card.face_id.as_str(),
            expected.id,
            "{}: face id",
            expected.id
        );
        assert_eq!(
            card.mana_cost,
            cost(expected.cost),
            "{}: printed mana cost",
            expected.id
        );
        assert_eq!(
            card.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        let types: Vec<&str> = card.types.iter().map(String::as_str).collect();
        assert_eq!(types, expected.types, "{}: printed types", expected.id);
        assert!(card.supertypes.is_empty(), "{}: no supertypes", expected.id);
        assert_eq!(card.power, expected.power, "{}: printed power", expected.id);
        assert_eq!(
            card.toughness, expected.toughness,
            "{}: printed toughness",
            expected.id
        );
    }
}

#[test]
fn q140_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(row[2], expected.id, "{}: fingerprint face id", expected.id);
        assert_eq!(
            row[3], expected.name,
            "{}: fingerprint face name",
            expected.id
        );
        assert_eq!(
            row[4], expected.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}

const FETCHES: &[(&str, [&str; 2])] = &[
    ("arid_mesa", ["Mountain", "Plains"]),
    ("bloodstained_mire", ["Swamp", "Mountain"]),
    ("flooded_strand", ["Plains", "Island"]),
    ("marsh_flats", ["Plains", "Swamp"]),
    ("misty_rainforest", ["Forest", "Island"]),
    ("polluted_delta", ["Island", "Swamp"]),
    ("scalding_tarn", ["Island", "Mountain"]),
    ("verdant_catacombs", ["Swamp", "Forest"]),
    ("windswept_heath", ["Forest", "Plains"]),
    ("wooded_foothills", ["Mountain", "Forest"]),
];

#[test]
fn q140_fetch_lands_match_the_printed_cost_and_subtype_pairs() {
    for (id, pair) in FETCHES {
        let card = face(id);
        let [activated] = card.activated_abilities.as_slice() else {
            panic!("{id}: exactly one printed activated ability");
        };
        assert_eq!(
            activated.costs.as_slice(),
            [
                AbilityCost::Tap,
                AbilityCost::PayLife { amount: 1 },
                AbilityCost::SacrificeSelf,
            ],
            "{id}: the printed tap, pay 1 life, sacrifice cost"
        );
        assert_eq!(
            activated.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{id}: the single printed line"
        );
        let [SpellEffectKind::SearchLibrary {
            filter,
            destination,
            ..
        }] = activated.effect.as_slice()
        else {
            panic!(
                "{id}: exactly one library search, got {:?}",
                activated.effect
            );
        };
        assert_eq!(
            destination,
            &SearchDestination::Battlefield { tapped: false },
            "{id}: the found card enters untapped"
        );
        let filter = filter
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: filtered search"));
        let expected: Vec<ZoneCardFilter> = pair
            .iter()
            .map(|subtype| ZoneCardFilter {
                required_subtypes: vec![(*subtype).to_string()],
                ..Default::default()
            })
            .collect();
        assert_eq!(
            filter.any_of.as_ref(),
            Some(&expected),
            "{id}: exactly the printed subtype pair"
        );
        assert!(
            filter.exact_name.is_none()
                && filter.card_type.is_none()
                && filter.required_subtypes.is_empty()
                && filter.excluded_subtypes.is_empty(),
            "{id}: no extra filter predicate"
        );
        assert!(activated.targeting.is_none(), "{id}: no target");
    }
}

struct KickCase {
    id: &'static str,
    kicker: &'static str,
    counters: u32,
    keywords: &'static [Keyword],
}

const KICKED: &[KickCase] = &[
    KickCase {
        id: "aether_figment",
        kicker: "{3}",
        counters: 2,
        keywords: &[],
    },
    KickCase {
        id: "baloth_gorger",
        kicker: "{4}",
        counters: 3,
        keywords: &[],
    },
    KickCase {
        id: "cragplate_baloth",
        kicker: "{2}{G}",
        counters: 4,
        keywords: &[Keyword::Hexproof, Keyword::Haste],
    },
    KickCase {
        id: "kavu_primarch",
        kicker: "{4}",
        counters: 4,
        keywords: &[Keyword::Convoke],
    },
    KickCase {
        id: "llanowar_elite",
        kicker: "{8}",
        counters: 5,
        keywords: &[Keyword::Trample],
    },
    KickCase {
        id: "untamed_kavu",
        kicker: "{3}",
        counters: 3,
        keywords: &[Keyword::Vigilance, Keyword::Trample],
    },
];

#[test]
fn q140_kicked_creatures_match_the_printed_kicker_and_counters() {
    for case in KICKED {
        let card = face(case.id);
        let [group] = card.cast_cost_groups.as_slice() else {
            panic!("{}: exactly one cast-cost group", case.id);
        };
        assert_eq!(
            group.group_id.as_str(),
            "kicker",
            "{}: kicker group",
            case.id
        );
        let [CastCostOptionDef::Mana { kind, cost, .. }] = group.options.as_slice() else {
            panic!(
                "{}: one mana kicker option, got {:?}",
                case.id, group.options
            );
        };
        assert_eq!(*kind, ManaCostChoiceKind::Kicker, "{}: kicker", case.id);
        assert_eq!(cost.to_string(), case.kicker, "{}: kicker cost", case.id);

        let (kicked, other) = card
            .static_abilities
            .iter()
            .find_map(|ability| match &ability.definition {
                StaticAbilityDef::EntersWithCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    amount,
                    cast_cost_condition: Some(receipt),
                    ..
                } => Some((amount, receipt)),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{}: kicker-linked entry counters", case.id));
        assert_eq!(
            kicked,
            &Amount::Fixed(case.counters),
            "{}: printed counter amount",
            case.id
        );
        assert_eq!(
            (other.group_id.as_str(), other.option_id.as_str()),
            ("kicker", "kicker"),
            "{}: the counters follow the kicker payment",
            case.id
        );
        assert_eq!(
            card.keywords.as_slice(),
            case.keywords,
            "{}: printed keywords",
            case.id
        );
    }

    let aether = face("aether_figment");
    assert!(aether.static_abilities.iter().any(|ability| matches!(
        &ability.definition,
        StaticAbilityDef::SelfCombatRestriction { restriction, .. }
            if restriction.cant_be_blocked
    )));
    let cragplate = face("cragplate_baloth");
    assert!(cragplate
        .static_abilities
        .iter()
        .any(|ability| matches!(ability.definition, StaticAbilityDef::SpellCannotBeCountered)));
    assert!(cragplate.static_abilities.iter().any(|ability| matches!(
        &ability.definition,
        StaticAbilityDef::EntersWithCounters {
            amount: Amount::Fixed(4),
            ..
        }
    )));
}

struct MillCase {
    id: &'static str,
    count: u32,
    draws: u32,
}

const MILLS: &[MillCase] = &[
    MillCase {
        id: "brain_freeze",
        count: 3,
        draws: 0,
    },
    MillCase {
        id: "dream_twist",
        count: 3,
        draws: 0,
    },
    MillCase {
        id: "glimpse_the_unthinkable",
        count: 10,
        draws: 0,
    },
    MillCase {
        id: "thought_scour",
        count: 2,
        draws: 1,
    },
];

#[test]
fn q140_mill_spells_match_the_printed_mill_and_riders() {
    for case in MILLS {
        let card = face(case.id);
        let [mill, rest @ ..] = card.spell_effect.as_slice() else {
            panic!("{}: the printed mill effect", case.id);
        };
        assert!(
            matches!(
                mill,
                SpellEffectKind::MillTargetPlayer {
                    count,
                    target,
                } if *count == case.count && target.kind == TargetKind::AnyPlayer
            ),
            "{}: mill exactly {} to one target player, got {mill:?}",
            case.id,
            case.count
        );
        match case.draws {
            0 => assert!(rest.is_empty(), "{}: no rider, got {rest:?}", case.id),
            1 => assert!(
                matches!(
                    rest,
                    [SpellEffectKind::Draw {
                        count: Amount::Fixed(1),
                        ..
                    }]
                ),
                "{}: exactly one draw after the mill, got {rest:?}",
                case.id
            ),
            _ => unreachable!(),
        }
        // The player target is carried by the mill effect itself (Tome Scour's shipped shape),
        // so there is no separate spell targeting group.
        assert!(
            card.targeting.is_none(),
            "{}: the mill effect owns the player target, got {:?}",
            case.id,
            card.targeting
        );
    }

    assert_eq!(
        face("brain_freeze").spell_keywords.as_slice(),
        [SpellKeyword::Storm]
    );
    assert_eq!(
        face("dream_twist")
            .flashback_cost
            .as_ref()
            .map(ToString::to_string),
        Some("{1}{U}".to_string())
    );
    assert!(face("glimpse_the_unthinkable").flashback_cost.is_none());
    assert!(face("thought_scour").flashback_cost.is_none());
}
