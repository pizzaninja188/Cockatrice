//! Registry conformance for the queue-v181 cohorts.
//!
//! * `q181-01-etb-target-player-mill`: Merrow Witsniper, Desperate Bloodseeker,
//!   Drownyard Amalgam.
//! * `q181-02-up-to-n-cant-block`: Panic Attack, Unearthly Blizzard, Markov Warlord.
//! * `q181-03-heroic-simple-effects`: Centaur Battlemaster, Setessan Battle Priest,
//!   Triton Fortune Hunter, Chorus of the Tides, Labyrinth Champion.
//!
//! Expected values are printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
#![allow(unused_imports)]
use tricerules_cards::primitives::{
    AbilityCost, Amount, CardTypeFilter, CastTriggerPlayer, CombatRestriction,
    CombatRestrictionScope, CounterKind, EffectSubject, Keyword, ObjectFilter, PlayerRecipient,
    SpellEffectKind, TargetKind, TargetingSourceFilter, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Layout, ManaCost,
};

fn fingerprint_rows(id: &str) -> Vec<Vec<&'static str>> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    fingerprints
        .lines()
        .filter(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .map(|line| line.split('\t').collect())
        .collect()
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

struct NormalIdentity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    colors: &'static [Color],
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    triggers: usize,
    activated: usize,
    spells: usize,
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "merrow_witsniper",
        face_id: "merrow_witsniper",
        name: "Merrow Witsniper",
        cost: "{U}",
        mana_value: 1,
        colors: &[Color::Blue],
        types: &["Creature", "Merfolk", "Rogue"],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        triggers: 1,
        activated: 0,
        spells: 0,
        fingerprint: "ae0ba9441efe814110109b96b1dbd59e59df3c6f45ad629399bec97d8063520a",
    },
    NormalIdentity {
        id: "desperate_bloodseeker",
        face_id: "desperate_bloodseeker",
        name: "Desperate Bloodseeker",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        types: &["Creature", "Vampire"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Lifelink],
        triggers: 1,
        activated: 0,
        spells: 0,
        fingerprint: "d1b1782835a4ece4a5658778576de786922d88690eb4d8b8137db4225ac2314d",
    },
    NormalIdentity {
        id: "drownyard_amalgam",
        face_id: "drownyard_amalgam",
        name: "Drownyard Amalgam",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        types: &["Creature", "Zombie", "Horror"],
        power: Some(3),
        toughness: Some(6),
        keywords: &[],
        triggers: 1,
        activated: 1,
        spells: 0,
        fingerprint: "e9b8a352d7427e8c1790861da0e761a3e196f7935fef5c0ba9e4babed2e6e13b",
    },
    NormalIdentity {
        id: "panic_attack",
        face_id: "panic_attack",
        name: "Panic Attack",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 1,
        fingerprint: "b55b3f81941e3c68feff79ca85accdef9ef22f30e95bac3a56b040dc20852033",
    },
    NormalIdentity {
        id: "unearthly_blizzard",
        face_id: "unearthly_blizzard",
        name: "Unearthly Blizzard",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        types: &["Sorcery", "Arcane"],
        power: None,
        toughness: None,
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 1,
        fingerprint: "b55b3f81941e3c68feff79ca85accdef9ef22f30e95bac3a56b040dc20852033",
    },
    NormalIdentity {
        id: "markov_warlord",
        face_id: "markov_warlord",
        name: "Markov Warlord",
        cost: "{5}{R}",
        mana_value: 6,
        colors: &[Color::Red],
        types: &["Creature", "Vampire", "Warrior"],
        power: Some(4),
        toughness: Some(4),
        keywords: &[Keyword::Haste],
        triggers: 1,
        activated: 0,
        spells: 0,
        fingerprint: "89db24defe3007ef3561a27ee69e2ff4aeca4a9a5c38f1935a7b193faa3a3b77",
    },
    NormalIdentity {
        id: "centaur_battlemaster",
        face_id: "centaur_battlemaster",
        name: "Centaur Battlemaster",
        cost: "{3}{G}{G}",
        mana_value: 5,
        colors: &[Color::Green],
        types: &["Creature", "Centaur", "Warrior"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        triggers: 1,
        activated: 0,
        spells: 0,
        fingerprint: "28ce4ee594c95437951b998b3fc74faf453aef3381646cfeee73d4544e04b9a5",
    },
    NormalIdentity {
        id: "setessan_battle_priest",
        face_id: "setessan_battle_priest",
        name: "Setessan Battle Priest",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        types: &["Creature", "Human", "Cleric"],
        power: Some(1),
        toughness: Some(3),
        keywords: &[],
        triggers: 1,
        activated: 0,
        spells: 0,
        fingerprint: "a98c97ebdf273951f04f27cc829b470fb283bc3a8948f38013929496f7a88106",
    },
    NormalIdentity {
        id: "triton_fortune_hunter",
        face_id: "triton_fortune_hunter",
        name: "Triton Fortune Hunter",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        types: &["Creature", "Merfolk", "Soldier"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        triggers: 1,
        activated: 0,
        spells: 0,
        fingerprint: "5716d0ef6a39960723e45b364d66668ab3f9f5f4bd7c418f1be70c62d3cb7aae",
    },
    NormalIdentity {
        id: "chorus_of_the_tides",
        face_id: "chorus_of_the_tides",
        name: "Chorus of the Tides",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        types: &["Creature", "Siren"],
        power: Some(3),
        toughness: Some(2),
        keywords: &[Keyword::Flying],
        triggers: 1,
        activated: 0,
        spells: 0,
        fingerprint: "6e810a95380115304c43790ba0baf00cf8c0a077e8f80894923a6f4711932f24",
    },
    NormalIdentity {
        id: "labyrinth_champion",
        face_id: "labyrinth_champion",
        name: "Labyrinth Champion",
        cost: "{3}{R}",
        mana_value: 4,
        colors: &[Color::Red],
        types: &["Creature", "Human", "Warrior"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        triggers: 1,
        activated: 0,
        spells: 0,
        fingerprint: "90ccfa1572cfb578e9b6c013ed5796909109d91c549152fbaf070ed12414eb4d",
    },
];

fn assert_identity(case: &NormalIdentity) {
    let card = definition(case.id);
    assert_eq!(card.name, case.name, "{}: name", case.id);
    assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
    assert_eq!(card.face_count(), 1, "{}: single face", case.id);
    let f = face(case.id);
    assert_eq!(f.face_id.as_str(), case.face_id, "{}: face id", case.id);
    assert_eq!(f.name, case.name, "{}: face name", case.id);
    assert_eq!(
        f.mana_cost,
        cost(case.cost),
        "{}: printed mana cost",
        case.id
    );
    assert_eq!(
        f.mana_cost.mana_value(),
        case.mana_value,
        "{}: mana value",
        case.id
    );
    assert_eq!(f.colors(), case.colors, "{}: printed colors", case.id);
    assert_eq!(
        card.color_identity(),
        case.colors,
        "{}: color identity",
        case.id
    );
    assert!(f.supertypes.is_empty(), "{}: supertypes", case.id);
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: printed types",
        case.id
    );
    assert_eq!(f.power, case.power, "{}: printed power", case.id);
    assert_eq!(
        f.toughness, case.toughness,
        "{}: printed toughness",
        case.id
    );
    assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
    assert_eq!(
        f.activated_abilities.len(),
        case.activated,
        "{}: activated ability count",
        case.id
    );
    assert_eq!(
        f.triggered_abilities.len(),
        case.triggers,
        "{}: trigger count",
        case.id
    );
    assert!(
        f.static_abilities.is_empty(),
        "{}: no static abilities",
        case.id
    );
    assert_eq!(
        f.spell_effect.len(),
        case.spells,
        "{}: spell effect count",
        case.id
    );
    assert!(f.spell_program.is_none(), "{}: no spell program", case.id);
    assert!(f.modal_spell.is_none(), "{}: no modal spell", case.id);
    assert!(
        registry::global().id_for_name(case.name) == Some(case.id),
        "{}: registry resolves printed name",
        case.id
    );
}

#[test]
fn q181_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

struct MillShape {
    id: &'static str,
    line: u16,
    keywords: &'static [Keyword],
    mill_count: u32,
    activated_unblockable: bool,
}

const ETB_MILL: &[MillShape] = &[
    MillShape {
        id: "merrow_witsniper",
        line: 1,
        keywords: &[],
        mill_count: 1,
        activated_unblockable: false,
    },
    MillShape {
        id: "desperate_bloodseeker",
        line: 2,
        keywords: &[Keyword::Lifelink],
        mill_count: 2,
        activated_unblockable: false,
    },
    MillShape {
        id: "drownyard_amalgam",
        line: 1,
        keywords: &[],
        mill_count: 3,
        activated_unblockable: true,
    },
];

#[test]
fn q181_etb_mill_creatures_match_printed_shapes() {
    for case in ETB_MILL {
        let f = face(case.id);
        assert_eq!(f.keywords, case.keywords, "{}", case.id);
        assert_eq!(f.triggered_abilities.len(), 1, "{}", case.id);
        let trigger = &f.triggered_abilities[0];
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![case.line]),
            "{}: printed ability line",
            case.id
        );
        assert!(
            matches!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield),
            "{}: entry trigger",
            case.id
        );
        assert!(
            trigger.targeting.is_none(),
            "{}: legacy target derived",
            case.id
        );
        assert!(!trigger.may, "{}: mandatory trigger", case.id);
        assert!(trigger.intervening_if.is_none(), "{}", case.id);
        assert!(
            matches!(
                trigger.effect.as_slice(),
                [SpellEffectKind::MillTargetPlayer { count, target }]
                    if *count == case.mill_count && target.kind == TargetKind::AnyPlayer
            ),
            "{}: one AnyPlayer MillTargetPlayer with printed count",
            case.id
        );
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        assert!(
            f.activated_abilities.len() == usize::from(case.activated_unblockable),
            "{}: printed activated ability count",
            case.id
        );
        if case.activated_unblockable {
            let ability = &f.activated_abilities[0];
            assert_eq!(
                ability.presentation,
                AbilityPresentation::OracleLines(vec![2]),
                "{}: printed activated line",
                case.id
            );
            assert_eq!(
                ability.costs,
                vec![AbilityCost::Mana(cost("{2}{U}"))],
                "{}: exact printed activation cost",
                case.id
            );
            assert!(ability.targeting.is_none(), "{}", case.id);
            assert!(ability.program.is_none(), "{}", case.id);
            assert!(
                matches!(
                    ability.effect.as_slice(),
                    [SpellEffectKind::ApplyCombatRestriction {
                        scope: CombatRestrictionScope::Source,
                        restriction,
                    }] if restriction == &CombatRestriction {
                        cant_be_blocked: true,
                        ..Default::default()
                    }
                ),
                "{}: source-only can't-be-blocked restriction",
                case.id
            );
        }
    }
}

struct CantBlockShape {
    id: &'static str,
    max_targets: u32,
    is_spell: bool,
    keywords: &'static [Keyword],
    line: u16,
}

const CANT_BLOCK: &[CantBlockShape] = &[
    CantBlockShape {
        id: "panic_attack",
        max_targets: 3,
        is_spell: true,
        keywords: &[],
        line: 1,
    },
    CantBlockShape {
        id: "unearthly_blizzard",
        max_targets: 3,
        is_spell: true,
        keywords: &[],
        line: 1,
    },
    CantBlockShape {
        id: "markov_warlord",
        max_targets: 2,
        is_spell: false,
        keywords: &[Keyword::Haste],
        line: 2,
    },
];

fn assert_cant_block_effect(effect: &[SpellEffectKind], max_targets: u32, id: &str) {
    assert_eq!(effect.len(), 1, "{id}: one effect");
    match &effect[0] {
        SpellEffectKind::ApplyCombatRestriction { scope, restriction } => {
            assert!(
                matches!(
                    scope,
                    CombatRestrictionScope::Chosen(filter) if filter.kind == TargetKind::Creature
                ),
                "{id}: chosen creature scope"
            );
            assert_eq!(
                restriction,
                &CombatRestriction {
                    cant_block: true,
                    ..Default::default()
                },
                "{id}: cant_block restriction"
            );
            let _ = max_targets;
        }
        other => panic!("{id}: expected ApplyCombatRestriction, got {other:?}"),
    }
}

fn assert_group(
    targeting: &Option<tricerules_cards::primitives::TargetingDef>,
    min: u32,
    max: u32,
    id: &str,
) {
    let targeting = targeting
        .as_ref()
        .unwrap_or_else(|| panic!("{id}: targeting groups"));
    assert_eq!(targeting.groups.len(), 1, "{id}: one target group");
    let group = &targeting.groups[0];
    assert_eq!((group.min, group.max), (min, max), "{id}: target bounds");
    assert_eq!(group.effect_indices, vec![0], "{id}: effect index");
}

#[test]
fn q181_cant_block_cards_match_printed_shapes() {
    for case in CANT_BLOCK {
        let f = face(case.id);
        assert_eq!(f.keywords, case.keywords, "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        assert!(f.spell_program.is_none(), "{}", case.id);
        if case.is_spell {
            assert_eq!(f.triggered_abilities.len(), 0, "{}", case.id);
            assert_cant_block_effect(&f.spell_effect, case.max_targets, case.id);
            assert_group(&f.targeting, 0, case.max_targets, case.id);
        } else {
            assert!(f.spell_effect.is_empty(), "{}", case.id);
            assert_eq!(f.triggered_abilities.len(), 1, "{}", case.id);
            let trigger = &f.triggered_abilities[0];
            assert_eq!(
                trigger.presentation,
                AbilityPresentation::OracleLines(vec![case.line]),
                "{}: printed ability line",
                case.id
            );
            assert!(
                matches!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield),
                "{}: entry trigger",
                case.id
            );
            assert_cant_block_effect(&trigger.effect, case.max_targets, case.id);
            assert_group(&trigger.targeting, 0, case.max_targets, case.id);
            assert!(!trigger.may, "{}", case.id);
            assert!(trigger.intervening_if.is_none(), "{}", case.id);
        }
    }
}

enum HeroicEffect {
    Counters { count: u32 },
    GainLife { amount: u32 },
    Draw { count: u32 },
    Scry { count: u32 },
    DamageAnyTarget { amount: u32 },
}

struct HeroicShape {
    id: &'static str,
    line: u16,
    keywords: &'static [Keyword],
    effect: HeroicEffect,
    targets_any: bool,
}

const HEROIC: &[HeroicShape] = &[
    HeroicShape {
        id: "centaur_battlemaster",
        line: 1,
        keywords: &[],
        effect: HeroicEffect::Counters { count: 3 },
        targets_any: false,
    },
    HeroicShape {
        id: "setessan_battle_priest",
        line: 1,
        keywords: &[],
        effect: HeroicEffect::GainLife { amount: 2 },
        targets_any: false,
    },
    HeroicShape {
        id: "triton_fortune_hunter",
        line: 1,
        keywords: &[],
        effect: HeroicEffect::Draw { count: 1 },
        targets_any: false,
    },
    HeroicShape {
        id: "chorus_of_the_tides",
        line: 2,
        keywords: &[Keyword::Flying],
        effect: HeroicEffect::Scry { count: 1 },
        targets_any: false,
    },
    HeroicShape {
        id: "labyrinth_champion",
        line: 1,
        keywords: &[],
        effect: HeroicEffect::DamageAnyTarget { amount: 2 },
        targets_any: true,
    },
];

#[test]
fn q181_heroic_cards_match_printed_shapes() {
    for case in HEROIC {
        let f = face(case.id);
        assert_eq!(f.keywords, case.keywords, "{}", case.id);
        assert_eq!(f.triggered_abilities.len(), 1, "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        let trigger = &f.triggered_abilities[0];
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![case.line]),
            "{}: printed ability line",
            case.id
        );
        assert!(
            matches!(
                trigger.trigger,
                TriggerCondition::WheneverSelfBecomesTarget {
                    source: TargetingSourceFilter::SpellCast,
                    source_controller: CastTriggerPlayer::Controller,
                }
            ),
            "{}: controller's cast spell targeting this creature",
            case.id
        );
        assert!(!trigger.may, "{}", case.id);
        assert!(trigger.intervening_if.is_none(), "{}", case.id);
        assert_eq!(trigger.effect.len(), 1, "{}", case.id);
        match (&trigger.effect[0], &case.effect) {
            (
                SpellEffectKind::PutCounters {
                    counter,
                    count,
                    subject,
                },
                HeroicEffect::Counters { count: expected },
            ) => {
                assert_eq!(*counter, CounterKind::PlusOnePlusOne, "{}", case.id);
                assert_eq!(*count, Amount::Fixed(*expected), "{}", case.id);
                assert_eq!(*subject, EffectSubject::Source, "{}", case.id);
            }
            (
                SpellEffectKind::GainLife { amount, who },
                HeroicEffect::GainLife { amount: expected },
            ) => {
                assert_eq!(*amount, Amount::Fixed(*expected), "{}", case.id);
                assert_eq!(*who, PlayerRecipient::Controller, "{}", case.id);
            }
            (SpellEffectKind::Draw { who, count }, HeroicEffect::Draw { count: expected }) => {
                assert_eq!(*who, PlayerRecipient::Controller, "{}", case.id);
                assert_eq!(*count, Amount::Fixed(*expected), "{}", case.id);
            }
            (SpellEffectKind::Scry { count }, HeroicEffect::Scry { count: expected }) => {
                assert_eq!(*count, Amount::Fixed(*expected), "{}", case.id);
            }
            (
                SpellEffectKind::DamageTarget { amount, target },
                HeroicEffect::DamageAnyTarget { amount: expected },
            ) => {
                assert_eq!(*amount, Amount::Fixed(*expected), "{}", case.id);
                assert_eq!(target.kind, TargetKind::AnyTarget, "{}", case.id);
            }
            (effect, _) => panic!("{}: unexpected heroic effect {effect:?}", case.id),
        }
        if case.targets_any {
            assert_group(&trigger.targeting, 1, 1, case.id);
        } else {
            assert!(
                trigger.targeting.is_none(),
                "{}: untargeted trigger",
                case.id
            );
        }
    }
}

#[test]
fn q181_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let rows = fingerprint_rows(case.id);
        assert_eq!(rows.len(), 1, "{}: one fingerprint row", case.id);
        let row = &rows[0];
        assert_eq!(row.len(), 5, "{}: fingerprint row shape", case.id);
        assert_eq!(row[1], case.name, "{}: fingerprint name", case.id);
        assert_eq!(row[2], case.face_id, "{}: fingerprint face id", case.id);
        assert_eq!(row[3], case.name, "{}: fingerprint face name", case.id);
        assert_eq!(
            row[4], case.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            case.id
        );
    }
}
