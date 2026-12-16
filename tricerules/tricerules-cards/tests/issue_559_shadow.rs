//! Issue #559 (Thalakos Mistfolk): `Keyword::Shadow` (CR 702.28) and its first complete cards.
//! Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    CombatRestriction, CombatRole, ConditionObjectRef, EffectSubject, GameCondition,
    InstructionKind, LibraryPlacement, ObjectFilter, ProtectionQuality, SpellEffectKind,
    StaticAbilityDef, TargetKind,
};
use tricerules_cards::{AbilityPresentation, CardFace, Color, CounterKind, Keyword};

/// (id, name, mana cost, types, power/toughness, fingerprint)
type ShadowCard = (
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    (i32, i32),
    &'static str,
);

/// Printed text "Shadow" and nothing else.
const VANILLA_FINGERPRINT: &str =
    "4f5894644dbc3cc42eea91e0fc7addcef4ef76c1acd84d7592bb1d4a5db6e96b";

const CARDS: [ShadowCard; 12] = [
    (
        "soltari_foot_soldier",
        "Soltari Foot Soldier",
        "{W}",
        &["Creature", "Soltari", "Soldier"],
        (1, 1),
        VANILLA_FINGERPRINT,
    ),
    (
        "thalakos_sentry",
        "Thalakos Sentry",
        "{1}{U}",
        &["Creature", "Thalakos", "Soldier"],
        (1, 2),
        VANILLA_FINGERPRINT,
    ),
    (
        "dauthi_marauder",
        "Dauthi Marauder",
        "{2}{B}",
        &["Creature", "Dauthi", "Minion"],
        (3, 1),
        VANILLA_FINGERPRINT,
    ),
    (
        "soltari_monk",
        "Soltari Monk",
        "{W}{W}",
        &["Creature", "Soltari", "Monk", "Cleric"],
        (2, 1),
        "af8ae9874bafb2abff5957fda17325d42a7996e61e87ed192b167575ba36e3e3",
    ),
    (
        "soltari_priest",
        "Soltari Priest",
        "{W}{W}",
        &["Creature", "Soltari", "Cleric"],
        (2, 1),
        "0450c4598b69f0eb20047a0a28d77d49304948fa43dc6fa7893d74c1713a905b",
    ),
    (
        "dauthi_mercenary",
        "Dauthi Mercenary",
        "{2}{B}",
        &["Creature", "Dauthi", "Knight", "Mercenary"],
        (2, 1),
        "8490896cc88f5b4e86df76bbea897619cbc5b37564c3fc1149e0f6826e5fb352",
    ),
    (
        "soltari_crusader",
        "Soltari Crusader",
        "{2}{W}",
        &["Creature", "Soltari", "Knight"],
        (2, 1),
        "c56b017b0ca1dfe499ab28d9bab8ed59863dffff9f13800bf1fabdce1013f422",
    ),
    (
        "dauthi_horror",
        "Dauthi Horror",
        "{1}{B}",
        &["Creature", "Dauthi", "Horror"],
        (2, 1),
        "374303e6c8926978b6787eff53e19ccb2397e99737f6fa09b261426128e2985b",
    ),
    (
        "dauthi_cutthroat",
        "Dauthi Cutthroat",
        "{1}{B}",
        &["Creature", "Dauthi", "Minion"],
        (1, 1),
        "4c07d9be36a2498894ee4353104cc32479dbed51048ced44eee591cbf15b094d",
    ),
    (
        "soltari_lancer",
        "Soltari Lancer",
        "{2}{W}",
        &["Creature", "Soltari", "Knight"],
        (2, 2),
        "e02cad7a5ea6bab8a47a2e0b123ddd3ade2529f750860e04a957063676aac67a",
    ),
    (
        "dauthi_slayer",
        "Dauthi Slayer",
        "{B}{B}",
        &["Creature", "Dauthi", "Soldier"],
        (2, 2),
        "f9ac0c44e26b9f42f3f5f3bdb58bae74c9d2964b956a7ef5405a2b660932f687",
    ),
    (
        "thalakos_mistfolk",
        "Thalakos Mistfolk",
        "{2}{U}",
        &["Creature", "Thalakos", "Illusion"],
        (2, 1),
        "26f74656a5a9b917bc94cda01e22d19f2e2fafd375d6abecc58f3cad5590b6bb",
    ),
];

fn face(id: &str) -> &'static CardFace {
    let &(id, name, mana_cost, types, body, _) = CARDS
        .iter()
        .find(|card| card.0 == id)
        .unwrap_or_else(|| panic!("{id} is in the cohort"));
    FaceExpectation {
        id,
        name,
        face_id: id,
        mana_cost,
        types,
        keywords: &[Keyword::Shadow],
        power_toughness: Some(body),
    }
    .check()
}

fn one_static(id: &str) -> &'static StaticAbilityDef {
    let face = face(id);
    let [ability] = face.static_abilities.as_slice() else {
        panic!("{id}: one static ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2]),
        "{id}"
    );
    assert!(face.activated_abilities.is_empty(), "{id}");
    assert!(face.triggered_abilities.is_empty(), "{id}");
    &ability.definition
}

#[test]
fn issue_559_shadow_keyword_round_trips_and_is_a_counter_kind() {
    assert_eq!(Keyword::Shadow.as_str(), "Shadow");
    let ron = ron::to_string(&Keyword::Shadow).expect("serialize");
    assert_eq!(ron, "Shadow");
    assert_eq!(
        ron::from_str::<Keyword>("Shadow").expect("deserialize"),
        Keyword::Shadow
    );
    // CR 122.1b lists shadow among the keyword-counter kinds.
    assert!(Keyword::Shadow.can_be_keyword_counter());
    assert_eq!(CounterKind::Keyword(Keyword::Shadow).validate(), Ok(()));
    // Published next to the other evasion keywords.
    assert_eq!(
        Keyword::Shadow.permanent_presentation_rank(),
        Keyword::Fear
            .permanent_presentation_rank()
            .map(|rank| rank + 1)
    );
}

#[test]
fn issue_559_shadow_cards_map_identity_body_and_printed_shadow() {
    let registry = tricerules_cards::registry::global();
    for &(id, name, ..) in &CARDS {
        assert_eq!(registry.id_for_name(name), Some(id), "{id}");
        let face = face(id);
        assert!(
            face.spell_effect.is_empty() && face.targeting.is_none(),
            "{id}"
        );
    }
    for id in ["soltari_foot_soldier", "thalakos_sentry", "dauthi_marauder"] {
        let face = face(id);
        assert!(face.protections.is_empty(), "{id}");
        assert!(face.static_abilities.is_empty(), "{id}");
        assert!(face.activated_abilities.is_empty(), "{id}");
        assert!(face.triggered_abilities.is_empty(), "{id}");
    }
}

#[test]
fn issue_559_soltari_monk_and_priest_map_protection_from_a_color() {
    for (id, color) in [
        ("soltari_monk", Color::Black),
        ("soltari_priest", Color::Red),
    ] {
        let face = face(id);
        assert_eq!(
            face.protections,
            vec![ProtectionQuality::Color(color)],
            "{id}"
        );
        assert!(face.static_abilities.is_empty(), "{id}");
        assert!(face.activated_abilities.is_empty(), "{id}");
        assert!(face.triggered_abilities.is_empty(), "{id}");
    }
}

#[test]
fn issue_559_shadow_pumps_map_one_power_for_their_mana() {
    for (id, cost) in [
        ("dauthi_mercenary", r#"[Mana("{1}{B}")]"#),
        ("soltari_crusader", r#"[Mana("{1}{W}")]"#),
    ] {
        let face = face(id);
        let [ability] = face.activated_abilities.as_slice() else {
            panic!("{id}: one activated ability");
        };
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{id}"
        );
        assert_eq!(ron::to_string(&ability.costs).expect("costs"), cost, "{id}");
        assert!(
            matches!(
                ability.effect.as_slice(),
                [SpellEffectKind::PumpTarget {
                    power: 1,
                    toughness: 0,
                    scale: None,
                    subject: EffectSubject::Source,
                    ..
                }]
            ),
            "{id}: {:?}",
            ability.effect
        );
        assert!(face.static_abilities.is_empty(), "{id}");
        assert!(face.triggered_abilities.is_empty(), "{id}");
    }
}

#[test]
fn issue_559_dauthi_horror_maps_cant_be_blocked_by_white_creatures() {
    assert_eq!(
        one_static("dauthi_horror"),
        &StaticAbilityDef::SelfCombatRestriction {
            restriction: CombatRestriction {
                cant_be_blocked_by: vec![ObjectFilter {
                    kind: TargetKind::Creature,
                    is_color: Some(Color::White),
                    ..ObjectFilter::default()
                }],
                ..CombatRestriction::default()
            },
            condition: None,
        }
    );
}

#[test]
fn issue_559_dauthi_cutthroat_maps_a_tapped_destroy_of_a_shadow_creature() {
    let face = face("dauthi_cutthroat");
    let [ability] = face.activated_abilities.as_slice() else {
        panic!("one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ron::to_string(&ability.costs).expect("costs"),
        r#"[Mana("{1}{B}"),Tap]"#
    );
    assert_eq!(
        ability.effect,
        vec![SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                kind: TargetKind::Creature,
                required_keywords: vec![Keyword::Shadow],
                ..ObjectFilter::default()
            })),
        }]
    );
    assert!(face.static_abilities.is_empty());
    assert!(face.triggered_abilities.is_empty());
}

#[test]
fn issue_559_soltari_lancer_maps_first_strike_while_attacking() {
    let StaticAbilityDef::ConditionalSelfModifier {
        condition,
        keywords,
        delta_power,
        delta_toughness,
        ..
    } = one_static("soltari_lancer")
    else {
        panic!("a self-scoped conditional modifier");
    };
    assert_eq!(
        condition,
        &GameCondition::ObjectInCombat {
            object: ConditionObjectRef::Source,
            role: CombatRole::Attacking,
        }
    );
    assert_eq!(keywords, &vec![Keyword::FirstStrike]);
    assert_eq!((*delta_power, *delta_toughness), (0, 0));
}

#[test]
fn issue_559_dauthi_slayer_maps_attacks_each_combat() {
    assert_eq!(
        one_static("dauthi_slayer"),
        &StaticAbilityDef::SelfCombatRestriction {
            restriction: CombatRestriction {
                must_attack: true,
                ..CombatRestriction::default()
            },
            condition: None,
        }
    );
}

#[test]
fn issue_559_thalakos_mistfolk_maps_u_put_this_creature_on_top() {
    let face = face("thalakos_mistfolk");
    let [ability] = face.activated_abilities.as_slice() else {
        panic!("one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ron::to_string(&ability.costs).expect("costs"),
        r#"[Mana("{U}")]"#
    );
    assert!(ability.effect.is_empty(), "Program owner");
    assert!(ability.targeting.is_none(), "untargeted");
    let program = ability.program.as_ref().expect("program");
    let [step] = program.body.steps.as_slice() else {
        panic!("one instruction");
    };
    assert!(matches!(
        &step.kind,
        InstructionKind::Perform(effect)
            if matches!(
                effect.as_ref(),
                SpellEffectKind::PutInOwnersLibrary {
                    subject: EffectSubject::Source,
                    placement: LibraryPlacement::Top,
                }
            )
    ));
    assert!(face.static_abilities.is_empty());
    assert!(face.triggered_abilities.is_empty());
}

#[test]
fn issue_559_shadow_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for &(id, name, _, _, _, expected) in &CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[..4], [id, name, id, name], "{id}");
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}
