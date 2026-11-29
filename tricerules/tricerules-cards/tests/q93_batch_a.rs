//! Registry conformance for the queue-v93 card data.
//!
//! Module 1 covers the three "exile target nonland permanent an opponent controls until this
//! enchantment leaves the battlefield" enchantments, module 2 the three "When this creature dies,
//! you may draw a card" creatures, and module 3 the three "{<printed cost>}: This creature gains
//! first strike until end of turn" fliers. Card names, costs and numbers are printed data; the
//! shared scenarios execute every card. Each fingerprint is SHA-256 of the exact pinned normalized
//! Oracle text.

use tricerules_cards::primitives::{
    AbilityCost, CastTriggerPlayer, InstructionKind, Keyword, PermanentTypeFilter, ResolutionCost,
    SpellEffectKind, TargetController, TargetKind, TargetingSourceFilter, TriggerCondition,
};
use tricerules_cards::{AbilityPresentation, Layout};

fn face<'a>(
    registry: &'a tricerules_cards::CardRegistry,
    id: &str,
) -> &'a tricerules_cards::CardFace {
    registry
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .primary_face()
}

// ── 01 Exile until leaves ────────────────────────────────────────────────

struct ExileCase {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
}

const EXILE: &[ExileCase] = &[
    ExileCase {
        id: "conclave_tribunal",
        name: "Conclave Tribunal",
        mana: "{3}{W}",
    },
    ExileCase {
        id: "seal_from_existence",
        name: "Seal from Existence",
        mana: "{1}{W}{W}",
    },
    ExileCase {
        id: "cast_out",
        name: "Cast Out",
        mana: "{3}{W}",
    },
];

#[test]
fn q93_exile_until_leaves_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for case in EXILE {
        let definition = registry
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id));
        assert_eq!(definition.layout, Layout::Normal, "{}", case.id);
        let f = face(registry, case.id);
        assert_eq!(f.face_id.as_str(), case.id, "{}: face id", case.id);
        assert_eq!(f.name, case.name, "{}: name", case.id);
        assert_eq!(f.mana_cost.to_string(), case.mana, "{}: cost", case.id);
        assert_eq!(f.types, ["Enchantment"], "{}: types", case.id);
        assert_eq!(f.power, None, "{}: no power", case.id);
        assert_eq!(f.toughness, None, "{}: no toughness", case.id);
        assert!(
            f.static_abilities.is_empty(),
            "{}: no static ability",
            case.id
        );

        // The entry trigger is the last triggered ability; Seal's first is Ward.
        let entry = f
            .triggered_abilities
            .iter()
            .find(|ability| ability.trigger == TriggerCondition::WhenSelfEntersBattlefield)
            .unwrap_or_else(|| panic!("{}: entry trigger", case.id));
        let [SpellEffectKind::ExileUntilSourceLeaves { target }] = entry.effect.as_slice() else {
            panic!("{}: one linked exile effect", case.id);
        };
        assert_eq!(target.kind, TargetKind::AnyPermanent, "{}", case.id);
        assert_eq!(target.controller, TargetController::Opponent, "{}", case.id);
        assert_eq!(
            target.excluded_permanent_types,
            [PermanentTypeFilter::Land],
            "{}: lands are excluded",
            case.id
        );
    }
}

#[test]
fn q93_exile_until_leaves_riders_are_the_printed_ones() {
    let registry = tricerules_cards::registry::global();

    // Conclave Tribunal's static line is Convoke; it is a cast keyword, not a resolution effect.
    let tribunal = face(registry, "conclave_tribunal");
    assert_eq!(tribunal.keywords, [Keyword::Convoke], "convoke");
    assert_eq!(
        tribunal.triggered_abilities.len(),
        1,
        "conclave_tribunal has one trigger"
    );

    // Seal from Existence prints Ward {3}: a target trigger plus the entry trigger.
    let seal = face(registry, "seal_from_existence");
    assert!(seal.keywords.is_empty(), "seal has no printed keyword");
    assert_eq!(seal.triggered_abilities.len(), 2, "seal has ward and entry");
    let TriggerCondition::WheneverSelfBecomesTarget {
        source,
        source_controller,
    } = &seal.triggered_abilities[0].trigger
    else {
        panic!("seal's first trigger is Ward");
    };
    assert_eq!(
        *source,
        TargetingSourceFilter::SpellOrAbility,
        "seal's ward watches spells and abilities"
    );
    assert_eq!(
        *source_controller,
        CastTriggerPlayer::Opponent,
        "seal's ward watches only opponents"
    );
    // The printed Ward cost is the card's single static mechanical value; pin it exactly.
    let program = seal.triggered_abilities[0]
        .program
        .as_ref()
        .expect("seal's ward resolves through a program");
    assert!(
        seal.triggered_abilities[0].effect.is_empty(),
        "seal: Ward is a Program, not a legacy effect list"
    );
    assert!(
        program.body.yields.is_empty(),
        "seal: the Ward program yields nothing"
    );
    let [instruction] = program.body.steps.as_slice() else {
        panic!("seal: one Ward leaf");
    };
    let InstructionKind::Perform(effect) = &instruction.kind else {
        panic!("seal: Ward is a Perform leaf");
    };
    assert_eq!(
        **effect,
        SpellEffectKind::CounterTriggeringStackObjectUnlessPays {
            cost: ResolutionCost::Mana(tricerules_cards::ManaCost::parse("{3}").unwrap()),
        },
        "seal: the printed Ward cost is {{3}}"
    );

    // Cast Out prints Flash plus a hand-zone cycling ability.
    let cast_out = face(registry, "cast_out");
    assert_eq!(cast_out.keywords, [Keyword::Flash], "flash");
    let [cycling] = cast_out.activated_abilities.as_slice() else {
        panic!("cast_out: exactly one activated ability");
    };
    assert_eq!(cycling.ability_id.as_str(), "activated_01");
    assert_eq!(
        cycling.presentation,
        AbilityPresentation::OracleLines(vec![3]),
        "cast_out: cycling is the third printed line"
    );
    let [AbilityCost::Mana(cycling_cost), AbilityCost::DiscardSelf] = cycling.costs.as_slice()
    else {
        panic!("cast_out: cycling is mana plus discard-self");
    };
    assert_eq!(cycling_cost.to_string(), "{W}", "cast_out: cycling cost");
    assert_eq!(
        cycling.effect,
        vec![SpellEffectKind::Draw {
            who: Default::default(),
            count: tricerules_cards::primitives::Amount::Fixed(1),
        }],
        "cast_out: cycling draws one"
    );
}

// ── 02 Dies, may draw ────────────────────────────────────────────────────

struct DiesCase {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    power: u32,
    toughness: u32,
    flying: bool,
    lines: u16,
}

const DIES: &[DiesCase] = &[
    DiesCase {
        id: "surveilling_sprite",
        name: "Surveilling Sprite",
        mana: "{1}{U}",
        power: 1,
        toughness: 1,
        flying: true,
        lines: 2,
    },
    DiesCase {
        id: "oculus",
        name: "Oculus",
        mana: "{1}{U}",
        power: 1,
        toughness: 1,
        flying: false,
        lines: 1,
    },
    DiesCase {
        id: "aven_fisher",
        name: "Aven Fisher",
        mana: "{3}{U}",
        power: 2,
        toughness: 2,
        flying: true,
        lines: 2,
    },
];

#[test]
fn q93_dies_may_draw_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for case in DIES {
        let definition = registry
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id));
        assert_eq!(definition.layout, Layout::Normal, "{}", case.id);
        let f = face(registry, case.id);
        assert_eq!(f.face_id.as_str(), case.id, "{}: face id", case.id);
        assert_eq!(f.name, case.name, "{}: name", case.id);
        assert_eq!(f.mana_cost.to_string(), case.mana, "{}: cost", case.id);
        assert_eq!(f.power, Some(case.power), "{}: power", case.id);
        assert_eq!(f.toughness, Some(case.toughness), "{}: toughness", case.id);
        assert_eq!(
            f.keywords.contains(&Keyword::Flying),
            case.flying,
            "{}: flying matches the printed line",
            case.id
        );
        assert_eq!(
            f.keywords.len(),
            usize::from(case.flying),
            "{}: no other printed keyword",
            case.id
        );
        assert!(
            f.activated_abilities.is_empty(),
            "{}: no activated ability",
            case.id
        );
        assert!(
            f.static_abilities.is_empty(),
            "{}: no static ability",
            case.id
        );

        let [ability] = f.triggered_abilities.as_slice() else {
            panic!("{}: exactly one trigger", case.id);
        };
        assert_eq!(ability.ability_id.as_str(), "triggered_01", "{}", case.id);
        assert_eq!(
            ability.trigger,
            TriggerCondition::WhenSelfDies,
            "{}",
            case.id
        );
        assert!(
            ability.may,
            "{}: the printed 'you may' is an optional trigger",
            case.id
        );
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![case.lines]),
            "{}: the trigger is its printed line",
            case.id
        );
        assert_eq!(
            ability.effect,
            vec![SpellEffectKind::Draw {
                who: Default::default(),
                count: tricerules_cards::primitives::Amount::Fixed(1),
            }],
            "{}: draws exactly one card",
            case.id
        );
    }
}

// ── 03 First-strike grant ────────────────────────────────────────────────

struct StrikeCase {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    activation: &'static str,
    power: u32,
    toughness: u32,
    deathtouch: bool,
    lines: u16,
}

const STRIKE: &[StrikeCase] = &[
    StrikeCase {
        id: "emerald_dragonfly",
        name: "Emerald Dragonfly",
        mana: "{1}{G}",
        activation: "{G}{G}",
        power: 1,
        toughness: 1,
        deathtouch: false,
        lines: 2,
    },
    StrikeCase {
        id: "volcano_imp",
        name: "Volcano Imp",
        mana: "{3}{B}",
        activation: "{1}{R}",
        power: 2,
        toughness: 2,
        deathtouch: false,
        lines: 2,
    },
    StrikeCase {
        id: "pestilent_kathari",
        name: "Pestilent Kathari",
        mana: "{2}{B}",
        activation: "{2}{R}",
        power: 1,
        toughness: 1,
        deathtouch: true,
        lines: 3,
    },
];

#[test]
fn q93_first_strike_grant_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for case in STRIKE {
        let definition = registry
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id));
        assert_eq!(definition.layout, Layout::Normal, "{}", case.id);
        let f = face(registry, case.id);
        assert_eq!(f.face_id.as_str(), case.id, "{}: face id", case.id);
        assert_eq!(f.name, case.name, "{}: name", case.id);
        assert_eq!(f.mana_cost.to_string(), case.mana, "{}: card cost", case.id);
        assert_eq!(f.power, Some(case.power), "{}: power", case.id);
        assert_eq!(f.toughness, Some(case.toughness), "{}: toughness", case.id);
        assert!(
            f.keywords.contains(&Keyword::Flying),
            "{}: printed Flying",
            case.id
        );
        assert_eq!(
            f.keywords.contains(&Keyword::Deathtouch),
            case.deathtouch,
            "{}: deathtouch matches the printed line",
            case.id
        );
        assert!(
            !f.keywords.contains(&Keyword::FirstStrike),
            "{}: first strike is granted, never printed",
            case.id
        );
        assert!(
            f.triggered_abilities.is_empty(),
            "{}: no triggered ability",
            case.id
        );
        assert!(
            f.static_abilities.is_empty(),
            "{}: no static ability",
            case.id
        );

        let [ability] = f.activated_abilities.as_slice() else {
            panic!("{}: exactly one activated ability", case.id);
        };
        assert_eq!(ability.ability_id.as_str(), "activated_01", "{}", case.id);
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![case.lines]),
            "{}: the activation is the last printed line",
            case.id
        );
        let [AbilityCost::Mana(mana)] = ability.costs.as_slice() else {
            panic!("{}: one printed mana cost", case.id);
        };
        assert_eq!(
            mana.to_string(),
            case.activation,
            "{}: printed activation cost",
            case.id
        );
        assert_eq!(
            ability.effect,
            vec![SpellEffectKind::GrantKeywords {
                subject: tricerules_cards::primitives::EffectSubject::Source,
                keywords: vec![Keyword::FirstStrike],
            }],
            "{}: grants first strike to the source",
            case.id
        );
    }
}

// ── Fingerprints ─────────────────────────────────────────────────────────

/// Every row asserts the exact pinned SHA-256 of the normalized Oracle text, the card and face
/// names, and the four-field identity the presentation loader expects.
const FINGERPRINTS: &[(&str, &str, &str)] = &[
    (
        "conclave_tribunal",
        "Conclave Tribunal",
        "dde21adf459f7491c354bcde76b9567932609ec068203cf0426aed44452ab6cb",
    ),
    (
        "seal_from_existence",
        "Seal from Existence",
        "f461763b32fbccfd61282e7d1061ee39316ac5419fe759d19cf07bde1da4ade4",
    ),
    (
        "cast_out",
        "Cast Out",
        "c101637d8e708fe04fa197b23cf8ebd1a5c558dbf81c070e801e1411b04210f9",
    ),
    (
        "surveilling_sprite",
        "Surveilling Sprite",
        "cc8ccd8852037cb131fe4c4bb20523de16bb556e83d1e5c41ccb73b43a035e9f",
    ),
    (
        "oculus",
        "Oculus",
        "a754a5201f5939da642a82cb86e41130437771fa0d3d0ebe807eef1d6c5b9897",
    ),
    (
        "aven_fisher",
        "Aven Fisher",
        "3fad6a9b1dfb4f9fd4549bb9bc0c62c39e101c6791a33d5e904bc32a7a6d5551",
    ),
    (
        "emerald_dragonfly",
        "Emerald Dragonfly",
        "1aef23822cefb26f8e618e74a6c687f03d121bd1981c6b99fa1b89dea95bd515",
    ),
    (
        "volcano_imp",
        "Volcano Imp",
        "cda2fef70f3d97ea33ce088b6e22a64136f4cbe1c5314c1ac5cc8067d24a9758",
    ),
    (
        "pestilent_kathari",
        "Pestilent Kathari",
        "285ede11bed0d894935f40e7f4649880c972fb29218bc89bed46e02208b519b5",
    ),
];

#[test]
fn q93_batch_fingerprints_match_the_pinned_oracle_text() {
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
        assert_eq!(fields[2], id);
        assert_eq!(fields[3], name);
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}
