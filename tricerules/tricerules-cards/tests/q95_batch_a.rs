//! Registry conformance for the queue-v95 card data.
//!
//! Module 1 covers the six affinity parameter cases, module 2 the four kicker entry-counter
//! creatures, and module 3 the three "This creature enters tapped." creatures with one printed
//! keyword. Card names, costs and numbers are printed data; the shared scenarios execute every
//! card. Each fingerprint is SHA-256 of the exact pinned normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`.

use tricerules_cards::primitives::{
    BattlefieldAggregate, EntersTappedAffected, EntersWithCountersAffected, ManaCostChoiceKind,
    PermanentTypeFilter, RelativePlayerSet, SpellCostModifier, StaticAbilityDef,
};
use tricerules_cards::{registry, AbilityPresentation, CardFace, Keyword, Layout};

fn face(id: &str) -> &'static CardFace {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .primary_face()
}

fn assert_identity(id: &str, name: &str, mana: &str, types: &[&str], power: u32, toughness: u32) {
    let definition = registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"));
    assert_eq!(definition.layout, Layout::Normal, "{id}");
    assert_eq!(registry::global().id_for_name(name), Some(id), "{id}");
    let f = face(id);
    assert_eq!(f.face_id.as_str(), id, "{id}: face id");
    assert_eq!(f.name, name, "{id}: name");
    assert_eq!(f.mana_cost.to_string(), mana, "{id}: cost");
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        types,
        "{id}: types"
    );
    assert!(f.supertypes.is_empty(), "{id}: no supertypes");
    assert_eq!(
        (f.power, f.toughness),
        (Some(power), Some(toughness)),
        "{id}: body"
    );
    assert!(f.spell_effect.is_empty(), "{id}: no spell effect");
    assert!(f.targeting.is_none(), "{id}: no targeting");
    assert!(f.activated_abilities.is_empty(), "{id}: no activations");
    assert!(f.triggered_abilities.is_empty(), "{id}: no triggers");
    assert!(f.protections.is_empty(), "{id}: no protection line");
    assert!(f.evasions.is_empty(), "{id}: no evasion line");
}

// ── 01 Affinity lands and enchantments ───────────────────────────────────

struct AffinityCase {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    types: &'static [&'static str],
    body: (u32, u32),
    keywords: &'static [Keyword],
    /// Every controlled permanent must have one of these subtypes to count.
    required_subtypes: &'static [&'static str],
    /// Otherwise the count needs one of these card types.
    permanent_types: &'static [PermanentTypeFilter],
    fingerprint: &'static str,
}

const AFFINITY: &[AffinityCase] = &[
    AffinityCase {
        id: "myr_enforcer",
        name: "Myr Enforcer",
        mana: "{7}",
        types: &["Artifact", "Creature", "Myr"],
        body: (4, 4),
        keywords: &[],
        required_subtypes: &[],
        permanent_types: &[PermanentTypeFilter::Artifact],
        fingerprint: "c04f9ed785603392c21c2afdf6c1857f209533560d6a5575c228cab6c4795e8a",
    },
    AffinityCase {
        id: "frogmite",
        name: "Frogmite",
        mana: "{4}",
        types: &["Artifact", "Creature", "Frog"],
        body: (2, 2),
        keywords: &[],
        required_subtypes: &[],
        permanent_types: &[PermanentTypeFilter::Artifact],
        fingerprint: "c04f9ed785603392c21c2afdf6c1857f209533560d6a5575c228cab6c4795e8a",
    },
    AffinityCase {
        id: "tangle_golem",
        name: "Tangle Golem",
        mana: "{7}",
        types: &["Artifact", "Creature", "Golem"],
        body: (5, 4),
        keywords: &[],
        required_subtypes: &["Forest"],
        permanent_types: &[],
        fingerprint: "1798d4392e85a794d047ce7a94f757a5111af9795961ea3605ce8689b0249a50",
    },
    AffinityCase {
        id: "oxidda_golem",
        name: "Oxidda Golem",
        mana: "{6}",
        types: &["Artifact", "Creature", "Golem"],
        body: (3, 2),
        keywords: &[Keyword::Haste],
        required_subtypes: &["Mountain"],
        permanent_types: &[],
        fingerprint: "ca51f023724be197156c3f70245ba83ffe37be995a113942a9b446d7eddff4c4",
    },
    AffinityCase {
        id: "razor_golem",
        name: "Razor Golem",
        mana: "{6}",
        types: &["Artifact", "Creature", "Golem"],
        body: (3, 4),
        keywords: &[Keyword::Vigilance],
        required_subtypes: &["Plains"],
        permanent_types: &[],
        fingerprint: "ded8169f368ac78045da0bd2a5aa5d5191f4cbb77540705f45554fa9f61a58c1",
    },
    AffinityCase {
        id: "brine_giant",
        name: "Brine Giant",
        mana: "{6}{U}",
        types: &["Creature", "Giant"],
        body: (5, 6),
        keywords: &[],
        required_subtypes: &[],
        permanent_types: &[PermanentTypeFilter::Enchantment],
        fingerprint: "e9702e2bf39613c5d4594e21abfd237e8fc2864ac220749e701f622da126f225",
    },
];

#[test]
fn q95_affinity_cards_map_definitions_and_their_one_cost_modifier() {
    for case in AFFINITY {
        let id = case.id;
        assert_identity(
            id,
            case.name,
            case.mana,
            case.types,
            case.body.0,
            case.body.1,
        );
        let f = face(id);
        assert_eq!(f.keywords, case.keywords, "{id}: printed keywords");
        assert!(f.static_abilities.is_empty(), "{id}: no static abilities");
        assert!(f.cast_cost_groups.is_empty(), "{id}: no cast-cost groups");

        let [SpellCostModifier::BattlefieldCountGenericReduction {
            amount_per_match,
            filter,
            aggregate,
        }] = f.cost_modifiers.as_slice()
        else {
            panic!("{id}: exactly one counted generic reduction");
        };
        assert_eq!(*amount_per_match, 1, "{id}: one generic per match");
        assert_eq!(
            *aggregate,
            BattlefieldAggregate::Count,
            "{id}: each counts once"
        );
        assert_eq!(
            filter.controllers,
            RelativePlayerSet::Controller,
            "{id}: only permanents its controller controls reduce the cost"
        );
        assert!(
            !filter.exclude_source,
            "{id}: the spell is not on the battlefield yet"
        );
        assert!(filter.any_of.is_none(), "{id}: one conjunctive predicate");
        assert_eq!(
            filter
                .matching
                .required_subtypes
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            case.required_subtypes,
            "{id}: subtype predicate"
        );
        assert_eq!(
            filter.matching.permanent_types, case.permanent_types,
            "{id}: card-type predicate"
        );
    }
}

#[test]
fn q95_affinity_cards_keep_every_colored_pip_above_the_reducible_generic() {
    // CR 702.41a and Brine Giant's pinned 2020-01-24 ruling: the reduction applies only to the
    // generic component, so the colored pips always remain payable and the mana value (CR 202.3)
    // never moves. A family member with no generic component would make the modifier unobservable;
    // one whose generic component is smaller than its colored cost would need the reduction to
    // stop at zero, which is a different shape.
    for case in AFFINITY {
        let colored = case.mana.matches(['W', 'U', 'B', 'R', 'G']).count() as u32;
        let generic: u32 = case
            .mana
            .split('}')
            .filter_map(|part| part.trim_start_matches('{').parse::<u32>().ok())
            .sum();
        assert!(
            generic > 0,
            "{}: needs generic mana for the reduction to be observable",
            case.id
        );
        assert!(
            generic >= colored,
            "{}: printed {case_mana} mixes generic {generic} with {colored} colored pips",
            case.id,
            case_mana = case.mana
        );
        // The parsed cost must reproduce the same split, so a transcription slip in the RON
        // cannot hide behind the literal string in this table.
        let parsed = face(case.id).mana_cost.to_string();
        assert_eq!(
            parsed, case.mana,
            "{}: parsed cost matches the printed cost",
            case.id
        );
    }
}

// ── 02 Kicker entry counters ─────────────────────────────────────────────

struct KickerCase {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    types: &'static [&'static str],
    body: (u32, u32),
    keywords: &'static [Keyword],
    kicker: &'static str,
    /// One-based Oracle line carrying the kicked-counter clause.
    counter_line: u16,
    fingerprint: &'static str,
}

const KICKER: &[KickerCase] = &[
    KickerCase {
        id: "academy_drake",
        name: "Academy Drake",
        mana: "{2}{U}",
        types: &["Creature", "Drake"],
        body: (2, 2),
        keywords: &[Keyword::Flying],
        kicker: "{4}",
        counter_line: 3u16,
        fingerprint: "59866c3c6c4b843b73c1a516d9b73a187c69282454bf4acba21490efcd8a1a21",
    },
    KickerCase {
        id: "shalais_acolyte",
        name: "Shalai's Acolyte",
        mana: "{4}{W}",
        types: &["Creature", "Angel"],
        body: (3, 4),
        keywords: &[Keyword::Flying],
        kicker: "{1}{G}",
        counter_line: 3u16,
        fingerprint: "25b1831a81b2b9481a46e77a5ee609137177030cf22d1e0be3962d19e7c23421",
    },
    KickerCase {
        id: "stronghold_confessor",
        name: "Stronghold Confessor",
        mana: "{B}",
        types: &["Creature", "Human", "Cleric"],
        body: (1, 1),
        keywords: &[Keyword::Menace],
        kicker: "{3}",
        counter_line: 3u16,
        fingerprint: "c012487c014dc0cb78035259c834539a2cc79693af941bcac3c1f38a98e71441",
    },
    KickerCase {
        id: "ghastly_gloomhunter",
        name: "Ghastly Gloomhunter",
        mana: "{1}{B}",
        types: &["Creature", "Zombie", "Bat"],
        body: (1, 1),
        keywords: &[Keyword::Flying, Keyword::Lifelink],
        kicker: "{3}{B}",
        counter_line: 3u16,
        fingerprint: "c54c8e34acc534b5d05f759ef08d417de19d075922f31285e251d6cd04f05a74",
    },
];

#[test]
fn q95_kicker_cards_map_kicker_and_the_linked_entry_replacement() {
    for case in KICKER {
        let id = case.id;
        assert_identity(
            id,
            case.name,
            case.mana,
            case.types,
            case.body.0,
            case.body.1,
        );
        let f = face(id);
        assert_eq!(f.keywords, case.keywords, "{id}: printed keywords");

        let [group] = f.cast_cost_groups.as_slice() else {
            panic!("{id}: exactly one cast-cost group");
        };
        assert_eq!(group.group_id.as_str(), "kicker", "{id}: group id");
        assert_eq!(
            group.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{id}: kicker is Oracle line 1"
        );
        let [option] = group.options.as_slice() else {
            panic!("{id}: exactly one kicker option");
        };
        let tricerules_cards::primitives::CastCostOptionDef::Mana { kind, cost, .. } = option
        else {
            panic!("{id}: kicker is a mana option");
        };
        assert_eq!(*kind, ManaCostChoiceKind::Kicker, "{id}: kicker kind");
        assert_eq!(cost.to_string(), case.kicker, "{id}: printed kicker fee");

        let [entry] = f.static_abilities.as_slice() else {
            panic!("{id}: exactly one static ability");
        };
        assert_eq!(
            entry.presentation,
            AbilityPresentation::OracleLines(vec![case.counter_line]),
            "{id}: the kicked-counter clause is its printed line"
        );
        let StaticAbilityDef::EntersWithCounters {
            affected,
            counter,
            amount,
            cast_cost_condition,
        } = &entry.definition
        else {
            panic!("{id}: the entry replacement is EntersWithCounters");
        };
        assert_eq!(*affected, EntersWithCountersAffected::Self_, "{id}");
        assert_eq!(
            *counter,
            tricerules_cards::CounterKind::PlusOnePlusOne,
            "{id}"
        );
        assert_eq!(
            *amount,
            tricerules_cards::primitives::Amount::Fixed(2),
            "{id}: two +1/+1 counters"
        );
        let condition = cast_cost_condition
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: the counters are kicker-conditioned"));
        assert_eq!(condition.group_id.as_str(), "kicker", "{id}: linked group");
        assert_eq!(
            condition.option_id.as_str(),
            "kicker",
            "{id}: linked option"
        );
    }
}

#[test]
fn q95_kicker_cards_present_every_oracle_line_exactly_once() {
    // Three Oracle lines each: kicker, keyword line, kicked-counter clause. A missing or
    // duplicated presentation index would silently drop or double a printed line.
    fn lines(presentation: &AbilityPresentation) -> Vec<u16> {
        match presentation {
            AbilityPresentation::OracleLines(lines) => lines.clone(),
            other => panic!("expected whole Oracle lines, got {other:?}"),
        }
    }
    for case in KICKER {
        let f = face(case.id);
        let mut presented: Vec<u16> = f
            .cast_cost_groups
            .iter()
            .flat_map(|group| lines(&group.presentation))
            .chain(
                f.static_abilities
                    .iter()
                    .flat_map(|entry| lines(&entry.presentation)),
            )
            .collect();
        presented.sort_unstable();
        assert_eq!(presented, vec![1, 3], "{}: presented Oracle lines", case.id);
    }
}

// ── 03 Enters tapped plus one keyword ────────────────────────────────────

struct TappedCase {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    types: &'static [&'static str],
    body: (u32, u32),
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const TAPPED: &[TappedCase] = &[
    TappedCase {
        id: "carrion_crow",
        name: "Carrion Crow",
        mana: "{2}{B}",
        types: &["Creature", "Zombie", "Bird"],
        body: (2, 2),
        keywords: &[Keyword::Flying],
        fingerprint: "79122856c18410524aa72c77a908d128c18a9a9d9756c7173bee0f70e5e50bea",
    },
    TappedCase {
        id: "custodian_of_the_trove",
        name: "Custodian of the Trove",
        mana: "{3}",
        types: &["Artifact", "Creature", "Golem"],
        body: (2, 5),
        keywords: &[Keyword::Defender],
        fingerprint: "9b57b64853401ab3562164b0cc6f952fb988c7a860819f5d321270bcf59da8cb",
    },
    TappedCase {
        id: "undersea_invader",
        name: "Undersea Invader",
        mana: "{4}{U}{U}",
        types: &["Creature", "Giant", "Rogue"],
        body: (5, 6),
        keywords: &[Keyword::Flash],
        fingerprint: "09c6c089be59e1aa298bde14c38e2c17aaccbd6842d1f35e5f1beacdbde6f429",
    },
];

#[test]
fn q95_enters_tapped_cards_map_the_unconditional_replacement_and_their_keyword() {
    for case in TAPPED {
        let id = case.id;
        assert_identity(
            id,
            case.name,
            case.mana,
            case.types,
            case.body.0,
            case.body.1,
        );
        let f = face(id);
        assert_eq!(f.keywords, case.keywords, "{id}: printed keyword rider");
        assert!(f.cost_modifiers.is_empty(), "{id}: no cost modifier");
        assert!(f.cast_cost_groups.is_empty(), "{id}: no cast-cost group");

        let [entry] = f.static_abilities.as_slice() else {
            panic!("{id}: exactly one static ability");
        };
        assert_eq!(
            entry.ability_id.as_str(),
            "enters_tapped",
            "{id}: ability id"
        );
        assert_eq!(
            entry.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{id}: the entry replacement is Oracle line 2"
        );
        assert_eq!(
            entry.definition,
            StaticAbilityDef::EntersTapped {
                affected: EntersTappedAffected::Self_,
                condition: None,
                unless_cost: None,
            },
            "{id}: unconditional self-only entry replacement"
        );
    }
}

// ── Fingerprints ─────────────────────────────────────────────────────────

#[test]
fn q95_batch_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let mut checked = 0usize;
    for (id, name, expected) in AFFINITY
        .iter()
        .map(|case| (case.id, case.name, case.fingerprint))
        .chain(
            KICKER
                .iter()
                .map(|case| (case.id, case.name, case.fingerprint)),
        )
        .chain(
            TAPPED
                .iter()
                .map(|case| (case.id, case.name, case.fingerprint)),
        )
    {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], name, "{id}: printed name");
        assert_eq!(fields[2], id, "{id}: face id");
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
        checked += 1;
    }
    assert_eq!(checked, 13, "every admitted card is covered");
}
