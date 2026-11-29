//! Registry conformance for the queue-v96 card data.
//!
//! Module 1 covers the eight affinity parameter cases, module 2 the four Changeling
//! characteristic-defining-ability creatures with one printed keyword, and module 3 the three
//! Cycling creatures with printed keyword riders. Card names, costs and numbers are printed data;
//! the shared scenarios execute every card. Each fingerprint is SHA-256 of the exact pinned
//! normalized Oracle text and is asserted against the refreshed `oracle_fingerprints.tsv`.

use tricerules_cards::primitives::{
    BattlefieldAggregate, BattlefieldPermanentFilter, RelativePlayerSet, SpellCostModifier,
};
use tricerules_cards::{registry, AbilityPresentation, CardFace, Keyword, Layout, SpellKeyword};

fn face(id: &str) -> &'static CardFace {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .primary_face()
}

/// `id` is `slugify(name)` and keeps hyphens and commas; `face_id` is canonical snake_case. The
/// relationship is exactly "the id with every non-alphanumeric run folded to one underscore".
fn expected_face_id(id: &str) -> String {
    id.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

fn assert_identity(id: &str, name: &str, mana: &str, types: &[&str], power: u32, toughness: u32) {
    assert_identity_with_supertypes(id, name, mana, &[], types, power, toughness);
}

fn assert_identity_with_supertypes(
    id: &str,
    name: &str,
    mana: &str,
    supertypes: &[&str],
    types: &[&str],
    power: u32,
    toughness: u32,
) {
    let definition = registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"));
    assert_eq!(definition.layout, Layout::Normal, "{id}");
    assert_eq!(registry::global().id_for_name(name), Some(id), "{id}");
    let f = face(id);
    assert_eq!(f.face_id.as_str(), expected_face_id(id), "{id}: face id");
    assert_eq!(f.name, name, "{id}: name");
    assert_eq!(f.mana_cost.to_string(), mana, "{id}: cost");
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        types,
        "{id}: types"
    );
    assert_eq!(
        (f.power, f.toughness),
        (Some(power), Some(toughness)),
        "{id}: body"
    );
    assert_eq!(
        f.supertypes.iter().map(String::as_str).collect::<Vec<_>>(),
        supertypes,
        "{id}: supertypes"
    );
    assert!(f.spell_effect.is_empty(), "{id}: no spell effect");
    assert!(f.targeting.is_none(), "{id}: no targeting");
    assert!(f.triggered_abilities.is_empty(), "{id}: no triggers");
    assert!(f.protections.is_empty(), "{id}: no protection line");
    assert!(f.evasions.is_empty(), "{id}: no evasion line");
}

// ── 01 Affinity parameter extension ──────────────────────────────────────

struct AffinityCase {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    types: &'static [&'static str],
    supertypes: &'static [&'static str],
    body: (u32, u32),
    keywords: &'static [Keyword],
    spell_keywords: &'static [SpellKeyword],
    /// Every controlled permanent must have one of these subtypes to count.
    required_subtypes: &'static [&'static str],
    /// Otherwise the count needs one of these card types.
    permanent_types: &'static [&'static str],
    /// The counting predicate is the unfiltered creature kind.
    creature_kind: bool,
    /// The counting predicate is the five-branch outlaw disjunction.
    outlaw_any_of: bool,
    fingerprint: &'static str,
}

const AFFINITY: &[AffinityCase] = &[
    AffinityCase {
        id: "spire_golem",
        name: "Spire Golem",
        mana: "{6}",
        types: &["Artifact", "Creature", "Golem"],
        supertypes: &[],
        body: (2, 4),
        keywords: &[Keyword::Flying],
        spell_keywords: &[],
        required_subtypes: &["Island"],
        permanent_types: &[],
        creature_kind: false,
        outlaw_any_of: false,
        fingerprint: "4d5cc25c5dbd32f0abb6de2163aa135a4cb7981b289116b6874f383844440242",
    },
    AffinityCase {
        id: "angelic_observer",
        name: "Angelic Observer",
        mana: "{5}{W}",
        types: &["Creature", "Angel", "Advisor"],
        supertypes: &[],
        body: (3, 3),
        keywords: &[Keyword::Flying],
        spell_keywords: &[],
        required_subtypes: &["Citizen"],
        permanent_types: &[],
        creature_kind: false,
        outlaw_any_of: false,
        fingerprint: "1e427039ca60f48536046c1ccdc15c0f8105c32ebd5c42bd8e3449e0460a426e",
    },
    AffinityCase {
        id: "sky-blessed_samurai",
        name: "Sky-Blessed Samurai",
        mana: "{6}{W}",
        types: &["Enchantment", "Creature", "Human", "Samurai"],
        supertypes: &[],
        body: (4, 4),
        keywords: &[Keyword::Flying],
        spell_keywords: &[],
        required_subtypes: &[],
        permanent_types: &["Enchantment"],
        creature_kind: false,
        outlaw_any_of: false,
        fingerprint: "c810144865b3e331c5bb255453991da11790b0c07b2bf95db0d9c4067e4ed441",
    },
    AffinityCase {
        id: "argivian_phalanx",
        name: "Argivian Phalanx",
        mana: "{5}{W}",
        types: &["Creature", "Human", "Kor", "Soldier"],
        supertypes: &[],
        body: (4, 4),
        keywords: &[Keyword::Vigilance],
        spell_keywords: &[],
        required_subtypes: &[],
        permanent_types: &[],
        creature_kind: true,
        outlaw_any_of: false,
        fingerprint: "094e4dde22909ce4c77a9dc77627b31220237e4cc8aa52872416ce356ecc13b1",
    },
    AffinityCase {
        id: "oxidda_finisher",
        name: "Oxidda Finisher",
        mana: "{5}{R}{R}",
        types: &["Creature", "Ogre", "Rebel"],
        supertypes: &[],
        body: (7, 5),
        keywords: &[Keyword::Trample],
        spell_keywords: &[],
        required_subtypes: &["Equipment"],
        permanent_types: &[],
        creature_kind: false,
        outlaw_any_of: false,
        fingerprint: "0c6f4df654b91ce34e7079f16d720a448e16e87230143d647f0429dda01f840f",
    },
    AffinityCase {
        id: "hellspur_brute",
        name: "Hellspur Brute",
        mana: "{4}{R}",
        types: &["Creature", "Minotaur", "Mercenary"],
        supertypes: &[],
        body: (5, 4),
        keywords: &[Keyword::Trample],
        spell_keywords: &[],
        required_subtypes: &[],
        permanent_types: &[],
        creature_kind: false,
        outlaw_any_of: true,
        fingerprint: "c71b359d56dc3b56f2132730256746b82af09a6f58d9c21118f550e1c444029e",
    },
    AffinityCase {
        id: "leonardo,_worldly_warrior",
        name: "Leonardo, Worldly Warrior",
        mana: "{7}{W}",
        types: &["Creature", "Mutant", "Ninja", "Turtle"],
        supertypes: &["Legendary"],
        body: (5, 5),
        keywords: &[Keyword::DoubleStrike],
        spell_keywords: &[],
        required_subtypes: &[],
        permanent_types: &[],
        creature_kind: true,
        outlaw_any_of: false,
        fingerprint: "5d76758365386a53583f9cc238413454215fb186b05cc8e715a2698a823aa633",
    },
    AffinityCase {
        id: "ethersworn_sphinx",
        name: "Ethersworn Sphinx",
        mana: "{7}{W}{U}",
        types: &["Artifact", "Creature", "Sphinx"],
        supertypes: &[],
        body: (4, 4),
        keywords: &[Keyword::Flying],
        spell_keywords: &[SpellKeyword::Cascade],
        required_subtypes: &[],
        permanent_types: &["Artifact"],
        creature_kind: false,
        outlaw_any_of: false,
        fingerprint: "be7d92ba1422877cef3bab249199cee206a74fc4734628924fbb17250b5905f1",
    },
];

/// The five printed outlaw subtypes, in the order the Oracle parenthesis lists them.
const OUTLAW_SUBTYPES: &[&str] = &["Assassin", "Mercenary", "Pirate", "Rogue", "Warlock"];

#[test]
fn q96_affinity_cards_map_definitions_and_their_one_cost_modifier() {
    for case in AFFINITY {
        let id = case.id;
        assert_identity_with_supertypes(
            id,
            case.name,
            case.mana,
            case.supertypes,
            case.types,
            case.body.0,
            case.body.1,
        );
        let f = face(id);
        assert_eq!(f.keywords, case.keywords, "{id}: printed keywords");
        assert_eq!(
            f.spell_keywords, case.spell_keywords,
            "{id}: printed spell keywords"
        );
        assert!(f.static_abilities.is_empty(), "{id}: no static abilities");
        assert!(f.cast_cost_groups.is_empty(), "{id}: no cast-cost groups");
        assert!(
            f.characteristic_defining_abilities.is_empty(),
            "{id}: no CDAs"
        );
        assert!(f.activated_abilities.is_empty(), "{id}: no activations");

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

        if case.outlaw_any_of {
            // Hellspur Brute: a five-branch disjunction whose branches carry no other predicate.
            assert!(
                filter.matching.kind == tricerules_cards::primitives::TargetKind::AnyPermanent,
                "{id}: the outer node carries the default permanent kind"
            );
            let branches = filter
                .any_of
                .as_ref()
                .unwrap_or_else(|| panic!("{id}: the outlaw predicate is a disjunction"));
            assert_eq!(branches.len(), 5, "{id}: five outlaw subtypes");
            let mut seen: Vec<&str> = Vec::new();
            for branch in branches {
                assert_eq!(
                    branch.controllers,
                    RelativePlayerSet::Controller,
                    "{id}: every branch is controller-scoped"
                );
                assert!(branch.any_of.is_none(), "{id}: flat disjunction");
                assert_eq!(
                    branch
                        .matching
                        .required_subtypes
                        .iter()
                        .map(String::as_str)
                        .collect::<Vec<_>>(),
                    vec![branch_label(branch)],
                    "{id}: one subtype per branch"
                );
                seen.push(
                    branch
                        .matching
                        .required_subtypes
                        .first()
                        .expect("branch subtype"),
                );
            }
            let mut expected = OUTLAW_SUBTYPES.to_vec();
            expected.sort_unstable();
            seen.sort_unstable();
            assert_eq!(seen, expected, "{id}: exactly the five printed subtypes");
            // "Outlaw is not a creature type" (pinned 2024-04-12): no branch may name it.
            assert!(
                !branches.iter().any(|branch| branch
                    .matching
                    .required_subtypes
                    .iter()
                    .any(|subtype| subtype == "Outlaw")),
                "{id}: Outlaw is not a creature type"
            );
        } else {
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
                filter
                    .matching
                    .permanent_types
                    .iter()
                    .map(|t| t.as_str())
                    .collect::<Vec<_>>(),
                case.permanent_types,
                "{id}: card-type predicate"
            );
            assert_eq!(
                filter.matching.kind,
                if case.creature_kind {
                    tricerules_cards::primitives::TargetKind::Creature
                } else {
                    tricerules_cards::primitives::TargetKind::AnyPermanent
                },
                "{id}: counting kind"
            );
        }
    }
}

fn branch_label(branch: &BattlefieldPermanentFilter) -> &str {
    branch
        .matching
        .required_subtypes
        .first()
        .map(String::as_str)
        .expect("branch subtype")
}

#[test]
fn q96_affinity_cards_keep_every_colored_pip_above_the_reducible_generic() {
    // CR 702.41a and the pinned affinity rulings on ethersworn_sphinx and argivian_phalanx: the
    // reduction applies only to the generic component, so the colored pips always remain payable
    // and the mana value (CR 202.3) never moves. A family member with no generic component would
    // make the modifier unobservable.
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

#[test]
fn q96_affinity_cards_author_the_exact_printed_counting_predicate() {
    // Every card in this family is a *distinct* authored parameter value at the source level, even
    // where two cards share a predicate but print different riders (artifacts, creatures). Assert
    // the literal predicate per card against the printed affinity class, so a copy-paste slip that
    // moved one card's predicate onto another cannot pass on a rider difference.
    const EXPECTED: &[(&str, &str)] = &[
        ("spire_golem", "subtype:Island"),
        ("angelic_observer", "subtype:Citizen"),
        ("sky-blessed_samurai", "type:Enchantment"),
        ("argivian_phalanx", "kind:Creature"),
        ("oxidda_finisher", "subtype:Equipment"),
        (
            "hellspur_brute",
            "outlaw-or:Assassin,Mercenary,Pirate,Rogue,Warlock",
        ),
        ("leonardo,_worldly_warrior", "kind:Creature"),
        ("ethersworn_sphinx", "type:Artifact"),
    ];
    // The one legitimate duplicate in this family. Artifacts is not a duplicate here: Myr Enforcer
    // and friends shipped in q95.
    const DUPLICATES: &[&str] = &["kind:Creature"];
    assert_eq!(
        EXPECTED.len(),
        AFFINITY.len(),
        "every family member must have an expected predicate"
    );
    for (id, expected) in EXPECTED {
        let case = AFFINITY
            .iter()
            .find(|case| case.id == *id)
            .unwrap_or_else(|| panic!("{id} is not in the affinity table"));
        let f = face(id);
        let [SpellCostModifier::BattlefieldCountGenericReduction { filter, .. }] =
            f.cost_modifiers.as_slice()
        else {
            panic!("{id}: one modifier");
        };
        let actual = if let Some(branches) = &filter.any_of {
            // Read the authored disjunction itself. Deriving this from the test-table flag would
            // make the assertion vacuous: any cost modifier at all would report "outlaw-or".
            assert!(
                case.outlaw_any_of,
                "{id}: a disjunction is only expected on Hellspur Brute"
            );
            let mut subtypes: Vec<String> = branches
                .iter()
                .flat_map(|branch| branch.matching.required_subtypes.iter().cloned())
                .collect();
            subtypes.sort();
            format!("outlaw-or:{}", subtypes.join(","))
        } else if !filter.matching.required_subtypes.is_empty() {
            format!("subtype:{}", filter.matching.required_subtypes.join(","))
        } else if !filter.matching.permanent_types.is_empty() {
            format!(
                "type:{}",
                filter
                    .matching
                    .permanent_types
                    .iter()
                    .map(|t| t.as_str())
                    .collect::<Vec<_>>()
                    .join(",")
            )
        } else {
            format!("kind:{:?}", filter.matching.kind)
        };
        assert_eq!(&actual, expected, "{id}: authored counting predicate");
    }
    for predicate in DUPLICATES {
        let ids: Vec<&str> = EXPECTED
            .iter()
            .filter(|(_, expected)| expected == predicate)
            .map(|(id, _)| *id)
            .collect();
        assert_eq!(
            ids.len(),
            2,
            "the documented duplicate {predicate} must occur exactly twice"
        );
        // The two cards must genuinely differ, or they are one card authored twice.
        let riders: Vec<(Vec<Keyword>, Vec<SpellKeyword>)> = ids
            .iter()
            .map(|id| {
                let f = face(id);
                (f.keywords.clone(), f.spell_keywords.clone())
            })
            .collect();
        assert_ne!(
            riders[0], riders[1],
            "the duplicate {predicate} is only legitimate if {ids:?} print different riders"
        );
    }
}

// ── 02 Changeling plus one keyword ───────────────────────────────────────

struct ChangelingCase {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    body: (u32, u32),
    keyword: Keyword,
    fingerprint: &'static str,
}

const CHANGELING: &[ChangelingCase] = &[
    ChangelingCase {
        id: "avian_changeling",
        name: "Avian Changeling",
        mana: "{2}{W}",
        body: (2, 2),
        keyword: Keyword::Flying,
        fingerprint: "8b77ae56379c586a8d39a1fd9e041d9b1247d8fb64dcbf2dc071df54844b69b8",
    },
    ChangelingCase {
        id: "changeling_sentinel",
        name: "Changeling Sentinel",
        mana: "{3}{W}",
        body: (3, 2),
        keyword: Keyword::Vigilance,
        fingerprint: "35363a4047e836ff71601e4180388619379e8c9ff0384628257212f952cfdb0e",
    },
    ChangelingCase {
        id: "game-trail_changeling",
        name: "Game-Trail Changeling",
        mana: "{3}{G}{G}",
        body: (4, 4),
        keyword: Keyword::Trample,
        fingerprint: "def1a05d42d52a3791ab45e14c390a26239adba3f8897b5387a28fff73d20808",
    },
    ChangelingCase {
        id: "venomous_changeling",
        name: "Venomous Changeling",
        mana: "{2}{B}",
        body: (1, 3),
        keyword: Keyword::Deathtouch,
        fingerprint: "7cbb09db4ca04b58fdc56566570637b7247e30ff3125fb9805751ab552e5749f",
    },
];

#[test]
fn q96_changeling_cards_map_the_cda_and_their_one_keyword() {
    for case in CHANGELING {
        let id = case.id;
        assert_identity(
            id,
            case.name,
            case.mana,
            &["Creature", "Shapeshifter"],
            case.body.0,
            case.body.1,
        );
        let f = face(id);
        assert_eq!(f.keywords, vec![case.keyword], "{id}: one printed keyword");
        assert!(f.spell_keywords.is_empty(), "{id}: no spell keywords");
        assert!(f.cost_modifiers.is_empty(), "{id}: no cost modifier");
        assert!(f.static_abilities.is_empty(), "{id}: no static abilities");
        assert!(f.cast_cost_groups.is_empty(), "{id}: no cast-cost groups");
        assert!(f.activated_abilities.is_empty(), "{id}: no activations");

        // Changeling is a characteristic-defining ability, not a `keywords` entry. `Keyword` has no
        // Changeling variant at all, so the risk is a wrong CDA variant rather than a keyword.
        let [cda] = f.characteristic_defining_abilities.as_slice() else {
            panic!("{id}: exactly one characteristic-defining ability");
        };
        assert_eq!(
            cda.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{id}: changeling is Oracle line 1"
        );
        assert!(
            matches!(
                cda.definition,
                tricerules_cards::CharacteristicDefiningAbility::Changeling
            ),
            "{id}: the CDA is Changeling, not a keyword: {:?}",
            cda.definition
        );
    }
}

#[test]
fn q96_changeling_cards_present_the_changeling_line_exactly_once() {
    // The printed text is two lines: the Changeling CDA and one keyword. Only the CDA carries a
    // presentation node (the keyword is a `keywords` entry, as on every shipped analogue), so this
    // asserts the CDA's line index is exactly 1 with no duplicate. Line 2 is pinned by the exact
    // keyword-vector equality in the map test.
    fn lines(presentation: &AbilityPresentation) -> Vec<u16> {
        match presentation {
            AbilityPresentation::OracleLines(lines) => lines.clone(),
            other => panic!("expected whole Oracle lines, got {other:?}"),
        }
    }
    for case in CHANGELING {
        let f = face(case.id);
        let presented: Vec<u16> = f
            .characteristic_defining_abilities
            .iter()
            .flat_map(|entry| lines(&entry.presentation))
            .collect();
        assert_eq!(presented, vec![1], "{}: presented Oracle lines", case.id);
    }
}

// ── 03 Cycling plus printed keywords ─────────────────────────────────────

struct CyclingCase {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    types: &'static [&'static str],
    body: (u32, u32),
    keywords: &'static [Keyword],
    cycling: &'static str,
    /// One-based Oracle line carrying the cycling ability.
    cycling_line: u16,
    fingerprint: &'static str,
}

const CYCLING: &[CyclingCase] = &[
    CyclingCase {
        id: "jungle_weaver",
        name: "Jungle Weaver",
        mana: "{5}{G}{G}",
        types: &["Creature", "Spider"],
        body: (5, 6),
        keywords: &[Keyword::Reach],
        cycling: "{2}",
        cycling_line: 2,
        fingerprint: "6212e7b12ff9b69b91d27725533e62544e193f595217dbdca92e5192e5106ccb",
    },
    CyclingCase {
        id: "shimmering_barrier",
        name: "Shimmering Barrier",
        mana: "{1}{W}",
        types: &["Creature", "Wall"],
        body: (1, 3),
        keywords: &[Keyword::Defender, Keyword::FirstStrike],
        cycling: "{2}",
        cycling_line: 3,
        fingerprint: "362bbecd7250ce1938a904553589dac30efedff532a2fa7f3498efe4f7beefc5",
    },
    CyclingCase {
        id: "striped_riverwinder",
        name: "Striped Riverwinder",
        mana: "{6}{U}",
        types: &["Creature", "Serpent"],
        body: (5, 5),
        keywords: &[Keyword::Hexproof],
        cycling: "{U}",
        cycling_line: 2,
        fingerprint: "dcc25e50da8f403b9a5702c55834a05770a0594e9d0cdce0604ce36b3b497f10",
    },
];

#[test]
fn q96_cycling_cards_map_the_hand_zone_ability_and_their_keywords() {
    for case in CYCLING {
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
        assert!(f.cost_modifiers.is_empty(), "{id}: no cost modifier");
        assert!(f.static_abilities.is_empty(), "{id}: no static abilities");
        assert!(f.cast_cost_groups.is_empty(), "{id}: no cast-cost groups");
        assert!(
            f.characteristic_defining_abilities.is_empty(),
            "{id}: no CDAs"
        );

        let [entry] = f.activated_abilities.as_slice() else {
            panic!("{id}: exactly one activated ability");
        };
        assert_eq!(
            entry.source_zone,
            tricerules_cards::AbilitySourceZone::Hand,
            "{id}: cycling is a hand-zone ability"
        );
        assert_eq!(
            entry.presentation,
            AbilityPresentation::OracleLines(vec![case.cycling_line]),
            "{id}: the ability is its printed line"
        );
        let [tricerules_cards::primitives::AbilityCost::Mana(mana), rest @ ..] =
            entry.costs.as_slice()
        else {
            panic!("{id}: cycling starts with its mana cost");
        };
        assert_eq!(mana.to_string(), case.cycling, "{id}: printed cycling cost");
        assert_eq!(rest.len(), 1, "{id}: one further cost component");
        assert!(
            matches!(
                rest[0],
                tricerules_cards::primitives::AbilityCost::DiscardSelf
            ),
            "{id}: cycling discards this card"
        );
        assert_eq!(
            entry.effect.len(),
            1,
            "{id}: cycling resolves exactly one instruction"
        );
        assert!(
            matches!(
                entry.effect[0],
                tricerules_cards::primitives::SpellEffectKind::Draw {
                    count: tricerules_cards::primitives::Amount::Fixed(1),
                    ..
                }
            ),
            "{id}: cycling draws one card"
        );
    }
}

#[test]
fn q96_cycling_costs_are_the_printed_parameters_not_one_normalized_value() {
    // `shape_line` collapses a keyword's parameters, so a normalization-only grouping would treat
    // `Cycling {2}` and `Cycling {U}` as one shape. Read the *authored* cost back from each card's
    // own ability so this compares card data rather than the test's own table, and assert the
    // family really contains both a generic and a non-generic cost.
    let mut printed: Vec<String> = Vec::new();
    for case in CYCLING {
        let f = face(case.id);
        let [entry] = f.activated_abilities.as_slice() else {
            panic!("{}: one activated ability", case.id);
        };
        let tricerules_cards::primitives::AbilityCost::Mana(mana) = &entry.costs[0] else {
            panic!("{}: cycling starts with mana", case.id);
        };
        printed.push(mana.to_string());
    }
    assert!(
        printed
            .iter()
            .any(|cost| cost.matches(['W', 'U', 'B', 'R', 'G']).count() > 0),
        "the family must include a non-generic cycling cost"
    );
    assert!(
        printed.iter().any(|cost| {
            cost.split('}')
                .filter_map(|part| part.trim_start_matches('{').parse::<u32>().ok())
                .sum::<u32>()
                > 0
        }),
        "the family must include a generic cycling cost"
    );
}

// ── Fingerprints ─────────────────────────────────────────────────────────

#[test]
fn q96_batch_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let mut checked = 0usize;
    for (id, name, expected) in AFFINITY
        .iter()
        .map(|case| (case.id, case.name, case.fingerprint))
        .chain(
            CHANGELING
                .iter()
                .map(|case| (case.id, case.name, case.fingerprint)),
        )
        .chain(
            CYCLING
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
        // `id` is `slugify(name)` and keeps hyphens and commas; `face_id` is canonical snake_case.
        // The relationship must be exactly "the id with every non-alphanumeric run folded to one
        // underscore". A copy-paste slip in the RON face_id would break this even though
        // `id_for_name` would still resolve.
        let expected_face = id
            .split(|ch: char| !ch.is_ascii_alphanumeric())
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("_");
        assert_eq!(
            fields[2], expected_face,
            "{id}: face id is the id in canonical snake_case"
        );
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
        checked += 1;
    }
    assert_eq!(checked, 15, "every admitted card is covered");
}
