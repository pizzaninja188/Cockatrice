//! Issue #542: static combat-damage prevention with attached, controller-scoped and
//! source-filtered subjects, dealt to and/or by them (CR 120.2a-b, 611.3a, 615.1a). Expected
//! faces are the printed Oracle values of the pinned snapshot, written out independently of the
//! RON definitions.

use tricerules_cards::primitives::{
    AbilityCost, CombatRole, CreatureScopeController, CreatureScopeFilter, DamageClass,
    DamagePreventionDirection, DamagePreventionSubject, ObjectFilter, PreventedDamageSourceFilter,
    SpellEffectKind, StaticAbilityDef, StaticDamagePreventionAmount, TargetController, TargetKind,
};
use tricerules_cards::{AbilityPresentation, CardRegistry, Keyword, Layout, ManaCost};

fn prevent(
    subject: DamagePreventionSubject,
    direction: DamagePreventionDirection,
    dealt_by: Option<PreventedDamageSourceFilter>,
) -> StaticAbilityDef {
    StaticAbilityDef::PreventDamage {
        subject,
        amount: StaticDamagePreventionAmount::All,
        damage: DamageClass::Combat,
        direction,
        dealt_by,
        additional_effect: None,
    }
}

fn creatures_you_control(matching: Option<ObjectFilter>) -> DamagePreventionSubject {
    let mut scope = CreatureScopeFilter {
        controller: Some(CreatureScopeController::YouControl),
        ..CreatureScopeFilter::default()
    };
    if let Some(matching) = matching {
        scope.matching = Box::new(matching);
    }
    DamagePreventionSubject::Creatures(scope)
}

struct Expected {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    types: &'static [&'static str],
    body: Option<(i32, i32)>,
    keywords: &'static [Keyword],
    /// Static abilities in order: Oracle line and definition.
    statics: Vec<(u16, StaticAbilityDef)>,
}

fn cohort() -> Vec<Expected> {
    use DamagePreventionDirection::{DealtBy, DealtTo, DealtToAndBy};
    use DamagePreventionSubject::{AttachedObject, Source};
    let aura_to_and_by = || vec![(2, prevent(AttachedObject, DealtToAndBy, None))];
    vec![
        Expected {
            id: "fog_bank",
            name: "Fog Bank",
            mana: "{1}{U}",
            types: &["Creature", "Wall"],
            body: Some((0, 2)),
            keywords: &[Keyword::Defender, Keyword::Flying],
            statics: vec![(3, prevent(Source, DealtToAndBy, None))],
        },
        Expected {
            id: "sandskin",
            name: "Sandskin",
            mana: "{2}{W}",
            types: &["Enchantment", "Aura"],
            body: None,
            keywords: &[],
            statics: aura_to_and_by(),
        },
        Expected {
            id: "gaseous_form",
            name: "Gaseous Form",
            mana: "{2}{U}",
            types: &["Enchantment", "Aura"],
            body: None,
            keywords: &[],
            statics: aura_to_and_by(),
        },
        Expected {
            id: "ghostly_possession",
            name: "Ghostly Possession",
            mana: "{2}{W}",
            types: &["Enchantment", "Aura"],
            body: None,
            keywords: &[],
            statics: vec![
                (2, attached("AttachedModifier(keywords: [Flying])")),
                (3, prevent(AttachedObject, DealtToAndBy, None)),
            ],
        },
        Expected {
            id: "demonic_torment",
            name: "Demonic Torment",
            mana: "{2}{B}",
            types: &["Enchantment", "Aura"],
            body: None,
            keywords: &[],
            statics: vec![
                (
                    2,
                    attached("AttachedModifier(restriction: (cant_attack: true))"),
                ),
                (3, prevent(AttachedObject, DealtBy, None)),
            ],
        },
        Expected {
            id: "generals_kabuto",
            name: "General's Kabuto",
            mana: "{4}",
            types: &["Artifact", "Equipment"],
            body: None,
            keywords: &[],
            statics: vec![
                (1, attached("AttachedModifier(keywords: [Shroud])")),
                (2, prevent(AttachedObject, DealtTo, None)),
            ],
        },
        Expected {
            id: "statecraft",
            name: "Statecraft",
            mana: "{3}{U}",
            types: &["Enchantment"],
            body: None,
            keywords: &[],
            statics: vec![(1, prevent(creatures_you_control(None), DealtToAndBy, None))],
        },
        Expected {
            id: "dolmen_gate",
            name: "Dolmen Gate",
            mana: "{2}",
            types: &["Artifact"],
            body: None,
            keywords: &[],
            statics: vec![(
                1,
                prevent(
                    creatures_you_control(Some(ObjectFilter {
                        kind: TargetKind::Creature,
                        combat_role: Some(CombatRole::Attacking),
                        ..ObjectFilter::default()
                    })),
                    DealtTo,
                    None,
                ),
            )],
        },
        Expected {
            id: "armored_transport",
            name: "Armored Transport",
            mana: "{3}",
            types: &["Artifact", "Creature", "Construct"],
            body: Some((2, 1)),
            keywords: &[],
            statics: vec![(
                1,
                prevent(
                    Source,
                    DealtTo,
                    Some(PreventedDamageSourceFilter::BlockingRecipient),
                ),
            )],
        },
    ]
}

/// The attached grant lines reuse the shipped `AttachedModifier` form (Flight, Cage of Hands,
/// Swiftfoot Boots); only the prevention lines are new.
fn attached(definition: &str) -> StaticAbilityDef {
    ron::from_str(definition).expect("attached modifier")
}

#[test]
fn issue_542_cohort_maps_printed_faces_and_static_prevention_subjects() {
    let registry = tricerules_cards::registry::global();
    for expected in cohort() {
        let id = expected.id;
        assert_eq!(registry.id_for_name(expected.name), Some(id));
        let definition = registry.get(id).expect("registered");
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.face_count(), 1, "{id}");
        let face = definition.primary_face();
        assert_eq!(face.face_id.as_str(), id);
        assert_eq!(face.mana_cost.to_string(), expected.mana, "{id}");
        assert!(face.supertypes.is_empty(), "{id}");
        assert_eq!(face.types, expected.types, "{id}");
        assert_eq!(
            (face.power, face.toughness),
            expected
                .body
                .map_or((None, None), |(p, t)| (Some(p), Some(t))),
            "{id}"
        );
        assert_eq!(face.keywords, expected.keywords, "{id}");
        assert!(face.triggered_abilities.is_empty(), "{id}");
        assert_eq!(face.is_aura, expected.types.contains(&"Aura"), "{id}");
        if id == "generals_kabuto" {
            let [equip] = face.activated_abilities.as_slice() else {
                panic!("{id}: exactly one activated ability");
            };
            assert_eq!(
                equip.presentation,
                AbilityPresentation::OracleLines(vec![3])
            );
            assert_eq!(
                equip.costs,
                [AbilityCost::Mana(
                    ManaCost::parse("{2}").expect("Equip {2}")
                )],
                "{id}"
            );
            assert_eq!(
                equip.effect,
                [SpellEffectKind::Equip {
                    target: ObjectFilter {
                        kind: TargetKind::Creature,
                        controller: TargetController::You,
                        ..ObjectFilter::default()
                    }
                }],
                "{id}"
            );
            assert!(equip.is_equip(), "{id}");
        } else {
            assert!(face.activated_abilities.is_empty(), "{id}");
        }
        assert_eq!(
            face.static_abilities.len(),
            expected.statics.len(),
            "{id}: static ability count"
        );
        for (index, (ability, (line, definition))) in face
            .static_abilities
            .iter()
            .zip(&expected.statics)
            .enumerate()
        {
            assert_eq!(
                ability.ability_id.as_str(),
                format!("static_{:02}", index + 1),
                "{id}"
            );
            assert_eq!(
                ability.presentation,
                AbilityPresentation::OracleLines(vec![*line]),
                "{id}"
            );
            assert_eq!(&ability.definition, definition, "{id} static {index}");
        }
    }
}

fn single_static(types: &str, definition: &str, extra: &str) -> String {
    format!(
        "(id: \"test\", name: \"Test\", face_id: \"test\", mana_cost: \"{{W}}\", types: [{types}]{extra}, static_abilities: [(ability_id: \"static_01\", presentation: Fallback, definition: {definition})])"
    )
}

fn rejection(ron: &str) -> String {
    match CardRegistry::from_chunks_and_tokens(&[ron], &[]) {
        Err(tricerules_cards::registry::RegistryError::InvalidCard { reason, .. }) => reason,
        other => panic!("expected an invalid card, got {other:?}"),
    }
}

#[test]
fn issue_542_static_prevention_rejects_unattached_attachment_subjects_and_misplaced_filters() {
    let reason = rejection(&single_static(
        "\"Enchantment\"",
        "PreventDamage(subject: AttachedObject, amount: All, damage: Combat)",
        "",
    ));
    assert!(reason.contains("Aura or Equipment"), "{reason}");

    for direction in ["DealtBy", "DealtToAndBy"] {
        let reason = rejection(&single_static(
            "\"Creature\"",
            &format!(
                "PreventDamage(subject: Source, amount: All, damage: Combat, direction: {direction}, dealt_by: Some(BlockingRecipient))"
            ),
            ", power: 1, toughness: 1",
        ));
        assert!(reason.contains("dealt to the subject"), "{reason}");
    }

    // The source of noncombat damage may have left the battlefield, and the subject alone owns
    // player relations.
    for (damage, filter, expected) in [
        (
            "Any",
            "kind: Creature, enchanted: Some(true)",
            "requires combat damage",
        ),
        (
            "Combat",
            "kind: Creature, controller: Opponent",
            "without controller",
        ),
        ("Combat", "kind: AnyPlayer", "is a permanent"),
    ] {
        let reason = rejection(&single_static(
            "\"Creature\"",
            &format!(
                "PreventDamage(subject: Source, amount: All, damage: {damage}, dealt_by: Some(Matching(({filter}))))"
            ),
            ", power: 1, toughness: 1",
        ));
        assert!(reason.contains(expected), "{reason}");
    }

    let reason = rejection(&single_static(
        "\"Enchantment\"",
        "PreventDamage(subject: Creatures((controller: Some(TargetedPlayer(group_index: 0, kind: AnyPlayer)))), amount: All, damage: Combat)",
        "",
    ));
    assert!(reason.contains("no targets"), "{reason}");

    let reason = rejection(&single_static(
        "\"Enchantment\"",
        "PreventDamage(subject: Creatures((matching: (kind: AnyPermanent))), amount: All, damage: Combat)",
        "",
    ));
    assert!(reason.contains("kind: Creature"), "{reason}");
}

/// Whether a permanent is enchanted depends on another object's subtype, so an anthem in layers
/// 6-7 may ask it ("creatures you control that are enchanted get +1/+1", Guardian's Magemark) and
/// a color or type effect may not.
#[test]
fn issue_542_enchanted_scopes_are_read_only_after_layer_five() {
    let scope =
        "filter: (controller: YouControl, matching: (kind: Creature, enchanted: Some(true)))";
    let load = |definition: &str| {
        CardRegistry::from_chunks_and_tokens(
            &[&single_static("\"Enchantment\"", definition, "")],
            &[],
        )
    };
    load(&format!(
        "AnthemPt({scope}, delta_power: 1, delta_toughness: 1)"
    ))
    .expect("layer 7");
    for early in [
        "SetColorsOfPermanents(filter: (kind: Creature, enchanted: Some(true)), colors: [White])",
        "AddTypesToPermanents(filter: (kind: Creature, enchanted: Some(true)), addition: (creature_types: [\"Elf\"]))",
    ] {
        match load(early) {
            Err(tricerules_cards::registry::RegistryError::InvalidCard { reason, .. }) => {
                assert!(reason.contains("cannot read battlefield"), "{reason}");
            }
            other => panic!("{early}: expected an invalid card, got {other:?}"),
        }
    }
}

#[test]
fn issue_542_default_direction_is_dealt_to_and_is_not_serialized() {
    let definition: StaticAbilityDef =
        ron::from_str("PreventDamage(subject: Source, amount: All, damage: Combat)")
            .expect("legacy spelling parses");
    let StaticAbilityDef::PreventDamage {
        direction,
        dealt_by,
        ..
    } = &definition
    else {
        panic!("static prevention");
    };
    assert_eq!(*direction, DamagePreventionDirection::DealtTo);
    assert_eq!(*dealt_by, None);
    let written = ron::to_string(&definition).expect("serializes");
    assert!(
        !written.contains("direction") && !written.contains("dealt_by"),
        "{written}"
    );
}
