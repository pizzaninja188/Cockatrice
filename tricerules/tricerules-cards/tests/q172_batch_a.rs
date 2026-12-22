//! Registry conformance for the queue-v172 cohorts.
//!
//! * `q172-01-activated-sacrifice-damage`: Divebomber Griffin, Dive Bomber, Expendable Troops.
//! * `q172-02-rg-etb-return`: Horned Kavu, Sparkcaster, Shivan Wurm.
//! * `q172-03-opponent-or-planeswalker-damage`: Inferno Jet, Burning Fields, Searing Flesh.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, ActivationTiming, Amount, CombatRole, EffectSubject, InstructionKind, Keyword,
    ObjectFilter, PermanentTypeFilter, SpellEffectKind, TargetController, TargetKind,
    TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, AbilitySourceZone, CardDefinition, CardFace, Color, Layout,
    ManaCost,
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

struct NormalIdentity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    colors: &'static [Color],
    color_identity: &'static [Color],
    supertypes: &'static [&'static str],
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "divebomber_griffin",
        face_id: "divebomber_griffin",
        name: "Divebomber Griffin",
        cost: "{3}{W}{W}",
        mana_value: 5,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Griffin"],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "ce7ffba57df57a1008a853a6180c5c1878d2b16b801792ba66a3213db200552d",
    },
    NormalIdentity {
        id: "dive_bomber",
        face_id: "dive_bomber",
        name: "Dive Bomber",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Bird", "Soldier"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "ff4269cf84119d88352c778c8ffe1b18f07c995ee4570c04a87b9da7cffe36e5",
    },
    NormalIdentity {
        id: "expendable_troops",
        face_id: "expendable_troops",
        name: "Expendable Troops",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Soldier"],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "0d1a93ab2abb26165e6422ae2976dc56c6bcabded5cb3ac4b69c0f8bd18e7289",
    },
    NormalIdentity {
        id: "horned_kavu",
        face_id: "horned_kavu",
        name: "Horned Kavu",
        cost: "{R}{G}",
        mana_value: 2,
        colors: &[Color::Red, Color::Green],
        color_identity: &[Color::Red, Color::Green],
        supertypes: &[],
        types: &["Creature", "Kavu"],
        power: Some(3),
        toughness: Some(4),
        fingerprint: "c70e415fe2e6861c5177149ebd74755eb2a0284bd8c031f49459070978702970",
    },
    NormalIdentity {
        id: "sparkcaster",
        face_id: "sparkcaster",
        name: "Sparkcaster",
        cost: "{2}{R}{G}",
        mana_value: 4,
        colors: &[Color::Red, Color::Green],
        color_identity: &[Color::Red, Color::Green],
        supertypes: &[],
        types: &["Creature", "Kavu"],
        power: Some(5),
        toughness: Some(3),
        fingerprint: "40939182f2464cbb43a21a2706fae0a73c9e44648753c40d3dc05aeb8aa82901",
    },
    NormalIdentity {
        id: "shivan_wurm",
        face_id: "shivan_wurm",
        name: "Shivan Wurm",
        cost: "{3}{R}{G}",
        mana_value: 5,
        colors: &[Color::Red, Color::Green],
        color_identity: &[Color::Red, Color::Green],
        supertypes: &[],
        types: &["Creature", "Wurm"],
        power: Some(7),
        toughness: Some(7),
        fingerprint: "db551e4d2f75f375b0966d2a671d23c63cf84855887bcf2ef5498a7642aec55c",
    },
    NormalIdentity {
        id: "inferno_jet",
        face_id: "inferno_jet",
        name: "Inferno Jet",
        cost: "{5}{R}",
        mana_value: 6,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "5f974ef5b6e7729275f75d920c22520a9e64c50afd0c8d8ea43f141ff3413b66",
    },
    NormalIdentity {
        id: "burning_fields",
        face_id: "burning_fields",
        name: "Burning Fields",
        cost: "{4}{R}",
        mana_value: 5,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "d5f033edf9c180c3d67bc1face62fd69f0e47355407df09c28e71290bbe88672",
    },
    NormalIdentity {
        id: "searing_flesh",
        face_id: "searing_flesh",
        name: "Searing Flesh",
        cost: "{6}{R}",
        mana_value: 7,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "c971ed2bb710db0771d21bfc5e9bbf0e4500404cde0fee8e2e1de73d4c7e83cc",
    },
];

fn assert_identity(case: &NormalIdentity) {
    let card = definition(case.id);
    assert_eq!(card.name, case.name, "{}: name", case.id);
    assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
    assert_eq!(card.face_count(), 1, "{}: single face", case.id);
    assert_eq!(
        card.color_identity().as_slice(),
        case.color_identity,
        "{}: color identity",
        case.id
    );
    let f = face(case.id);
    assert_eq!(f.face_id.as_str(), case.face_id, "{}: face id", case.id);
    assert_eq!(f.name, case.name, "{}: face name", case.id);
    assert_eq!(
        f.mana_cost,
        ManaCost::parse(case.cost).expect("printed mana cost"),
        "{}: printed mana cost",
        case.id
    );
    assert_eq!(
        f.mana_cost.mana_value(),
        case.mana_value,
        "{}: printed mana value",
        case.id
    );
    assert_eq!(f.colors(), case.colors, "{}: printed colors", case.id);
    assert_eq!(
        f.supertypes.iter().map(String::as_str).collect::<Vec<_>>(),
        case.supertypes,
        "{}: printed supertypes",
        case.id
    );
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
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: registry resolves printed name to canonical id",
        case.id
    );
}

#[test]
fn q172_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q172_activated_sacrifice_damage_matches_printed_shape() {
    let cases = [
        ("divebomber_griffin", 2u16, 3u32, Keyword::Flying),
        ("dive_bomber", 2, 2, Keyword::Flying),
        ("expendable_troops", 1, 2, Keyword::Flying),
    ];
    for (id, line, damage, flying) in cases {
        let card = face(id);
        assert!(card.spell_effect.is_empty(), "{id}");
        assert!(card.spell_program.is_none(), "{id}");
        assert!(card.triggered_abilities.is_empty(), "{id}");
        assert!(card.static_abilities.is_empty(), "{id}");
        assert!(card.targeting.is_none(), "{id}");
        assert!(card.evasions.is_empty(), "{id}");
        assert!(card.protections.is_empty(), "{id}");
        assert_eq!(
            card.keywords.contains(&flying),
            id != "expendable_troops",
            "{id}: printed Flying"
        );
        let [ability] = card.activated_abilities.as_slice() else {
            panic!("{id}: one activated ability");
        };
        assert_eq!(ability.ability_id.as_str(), "activated_01", "{id}");
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![line]),
            "{id}: printed activated line"
        );
        assert_eq!(ability.source_zone, AbilitySourceZone::Battlefield, "{id}");
        assert_eq!(
            ability.costs,
            vec![AbilityCost::Tap, AbilityCost::SacrificeSelf],
            "{id}: tap and sacrifice are costs"
        );
        assert_eq!(ability.timing, ActivationTiming::Normal, "{id}");
        assert!(ability.conditions.is_empty(), "{id}");
        assert!(ability.program.is_none(), "{id}");
        assert!(ability.modal.is_none(), "{id}");
        let [SpellEffectKind::DamageTarget { amount, target }] = ability.effect.as_slice() else {
            panic!("{id}: one DamageTarget effect");
        };
        assert_eq!(*amount, Amount::Fixed(damage), "{id}");
        assert_eq!(target.kind, TargetKind::Creature, "{id}");
        assert_eq!(
            target.combat_role,
            Some(CombatRole::AttackingOrBlocking),
            "{id}"
        );
        assert_eq!(target.controller, TargetController::Any, "{id}");
        assert!(target.any_of.is_none(), "{id}");
        let targeting = ability.targeting.as_ref().expect("targeting");
        let [group] = targeting.groups.as_slice() else {
            panic!("{id}: one target group");
        };
        assert_eq!((group.min, group.max), (1, 1), "{id}");
        assert_eq!(
            group.prompt, "Choose target attacking or blocking creature",
            "{id}"
        );
        assert_eq!(group.effect_indices, [0], "{id}");
    }
}

#[test]
fn q172_rg_etb_return_matches_printed_programs_and_second_trigger() {
    let cases = [
        ("horned_kavu", vec![1u16], false, false),
        ("sparkcaster", vec![1, 2], false, true),
        ("shivan_wurm", vec![2], true, false),
    ];
    for (id, lines, trample, has_damage_trigger) in cases {
        let card = face(id);
        assert!(card.spell_effect.is_empty(), "{id}");
        assert!(card.spell_program.is_none(), "{id}");
        assert!(card.activated_abilities.is_empty(), "{id}");
        assert!(card.static_abilities.is_empty(), "{id}");
        assert!(card.targeting.is_none(), "{id}");
        assert!(card.evasions.is_empty(), "{id}");
        assert!(card.protections.is_empty(), "{id}");
        assert_eq!(
            card.keywords.contains(&Keyword::Trample),
            trample,
            "{id}: printed Trample"
        );
        let triggers = card.triggered_abilities.as_slice();
        assert_eq!(
            triggers.len(),
            if has_damage_trigger { 2 } else { 1 },
            "{id}: printed triggered abilities"
        );
        let return_trigger = &triggers[0];
        assert_eq!(return_trigger.ability_id.as_str(), "triggered_01", "{id}");
        assert_eq!(
            return_trigger.presentation,
            AbilityPresentation::OracleLines(vec![lines[0]]),
            "{id}: return trigger presentation line"
        );
        assert_eq!(
            return_trigger.trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{id}"
        );
        assert!(return_trigger.effect.is_empty(), "{id}");
        assert!(return_trigger.targeting.is_none(), "{id}: not targeted");
        assert!(!return_trigger.may, "{id}");
        let program = return_trigger
            .program
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: return program"));
        let [choose_step, return_step] = program.body.steps.as_slice() else {
            panic!("{id}: exactly choose then return");
        };
        let InstructionKind::Perform(choose) = &choose_step.kind else {
            panic!("{id}: first instruction is ChoosePermanents");
        };
        let SpellEffectKind::ChoosePermanents {
            filter, min, max, ..
        } = choose.as_ref()
        else {
            panic!("{id}: expected ChoosePermanents, got {choose:?}");
        };
        assert_eq!((*min, *max), (1, 1), "{id}: mandatory singleton");
        let branches = filter
            .any_of
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: red-or-green any_of"));
        assert_eq!(branches.len(), 2, "{id}: two color alternatives");
        let red = ObjectFilter {
            kind: TargetKind::Creature,
            controller: TargetController::You,
            is_color: Some(Color::Red),
            ..ObjectFilter::default()
        };
        let green = ObjectFilter {
            kind: TargetKind::Creature,
            controller: TargetController::You,
            is_color: Some(Color::Green),
            ..ObjectFilter::default()
        };
        assert!(
            branches.iter().any(|branch| branch == &red),
            "{id}: red creature you control branch"
        );
        assert!(
            branches.iter().any(|branch| branch == &green),
            "{id}: green creature you control branch"
        );
        assert!(
            branches.iter().all(|branch| branch.any_of.is_none()),
            "{id}: flat leaves"
        );
        let InstructionKind::Perform(return_instruction) = &return_step.kind else {
            panic!("{id}: second instruction returns the choice");
        };
        assert!(
            matches!(
                return_instruction.as_ref(),
                SpellEffectKind::ReturnToOwnersHand {
                    subject: EffectSubject::PreviousEffectObject
                }
            ),
            "{id}: returns the chosen permanent"
        );

        if has_damage_trigger {
            let damage_trigger = &triggers[1];
            assert_eq!(damage_trigger.ability_id.as_str(), "triggered_02", "{id}");
            assert_eq!(
                damage_trigger.presentation,
                AbilityPresentation::OracleLines(vec![lines[1]]),
                "{id}: damage trigger presentation line"
            );
            assert_eq!(
                damage_trigger.trigger,
                TriggerCondition::WhenSelfEntersBattlefield,
                "{id}"
            );
            assert!(damage_trigger.program.is_none(), "{id}");
            let [SpellEffectKind::DamageTarget { amount, target }] =
                damage_trigger.effect.as_slice()
            else {
                panic!("{id}: one DamageTarget effect");
            };
            assert_eq!(*amount, Amount::Fixed(1), "{id}");
            let branches = target
                .any_of
                .as_ref()
                .expect("player-or-planeswalker any_of");
            assert_eq!(branches.len(), 2, "{id}");
            let player = ObjectFilter {
                kind: TargetKind::AnyPlayer,
                ..ObjectFilter::default()
            };
            let walker = ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![PermanentTypeFilter::Planeswalker],
                ..ObjectFilter::default()
            };
            assert!(branches.iter().any(|branch| branch == &player), "{id}");
            assert!(branches.iter().any(|branch| branch == &walker), "{id}");
            let targeting = damage_trigger.targeting.as_ref().expect("targeting");
            let [group] = targeting.groups.as_slice() else {
                panic!("{id}: one target group");
            };
            assert_eq!((group.min, group.max), (1, 1), "{id}");
            assert_eq!(group.prompt, "Choose target player or planeswalker", "{id}");
            assert_eq!(group.effect_indices, [0], "{id}");
        }
    }
}

#[test]
fn q172_opponent_or_planeswalker_damage_matches_printed_shape() {
    let cases = [
        ("burning_fields", 5u32),
        ("inferno_jet", 6),
        ("searing_flesh", 7),
    ];
    for (id, damage) in cases {
        let card = face(id);
        assert!(card.keywords.is_empty(), "{id}");
        assert!(card.static_abilities.is_empty(), "{id}");
        assert!(card.triggered_abilities.is_empty(), "{id}");
        assert!(card.spell_program.is_none(), "{id}");
        let [SpellEffectKind::DamageTarget { amount, target }] = card.spell_effect.as_slice()
        else {
            panic!("{id}: one DamageTarget spell effect");
        };
        assert_eq!(*amount, Amount::Fixed(damage), "{id}");
        let branches = target
            .any_of
            .as_ref()
            .expect("opponent-or-planeswalker any_of");
        assert_eq!(branches.len(), 2, "{id}");
        let opponent = ObjectFilter {
            kind: TargetKind::OpponentPlayer,
            ..ObjectFilter::default()
        };
        let walker = ObjectFilter {
            kind: TargetKind::AnyPermanent,
            permanent_types: vec![PermanentTypeFilter::Planeswalker],
            ..ObjectFilter::default()
        };
        assert!(
            branches.iter().any(|branch| branch == &opponent),
            "{id}: target opponent branch"
        );
        assert!(
            branches.iter().any(|branch| branch == &walker),
            "{id}: unrestricted planeswalker branch"
        );
        assert!(
            branches
                .iter()
                .all(|branch| branch.controller == TargetController::Any
                    && branch.owner == tricerules_cards::primitives::TargetOwner::Any),
            "{id}: any plane/walker controller is legal"
        );
        let targeting = card.targeting.as_ref().expect("targeting");
        let [group] = targeting.groups.as_slice() else {
            panic!("{id}: one target group");
        };
        assert_eq!((group.min, group.max), (1, 1), "{id}");
        assert_eq!(
            group.prompt, "Choose target opponent or planeswalker",
            "{id}"
        );
        assert_eq!(group.effect_indices, [0], "{id}");
        assert_eq!(
            card.activated_abilities.len(),
            if id == "inferno_jet" { 1 } else { 0 },
            "{id}: cycling only on Inferno Jet"
        );
    }

    let jet = face("inferno_jet");
    let [cycling] = jet.activated_abilities.as_slice() else {
        panic!("Inferno Jet: one cycling ability");
    };
    assert_eq!(cycling.ability_id.as_str(), "activated_01");
    assert_eq!(
        cycling.presentation,
        AbilityPresentation::OracleLines(vec![2]),
        "Inferno Jet: cycling line"
    );
    assert_eq!(cycling.source_zone, AbilitySourceZone::Hand);
    assert_eq!(
        cycling.costs,
        vec![
            AbilityCost::Mana(ManaCost::parse("{2}").expect("printed cycling cost")),
            AbilityCost::DiscardSelf
        ]
    );
    assert_eq!(cycling.timing, ActivationTiming::Normal);
    assert!(cycling.program.is_none());
    assert!(cycling.modal.is_none());
    assert!(cycling.targeting.is_none());
    assert!(
        matches!(
            cycling.effect.as_slice(),
            [SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            }]
        ),
        "Inferno Jet: cycling draws one card"
    );
}

#[test]
fn q172_cards_fingerprint_match_pinned_oracle_text() {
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
