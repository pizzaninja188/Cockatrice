//! Registry and presentation conformance for issue #316.
//!
//! The six exact generator templates must register the seven reviewed Standard identities with
//! their complete typed payloads: CR 115 target predicates, CR 603 entry and cast triggers, CR 701
//! destroy/exile actions, CR 702.7 first strike, and the Adventure/Omen two-face structure.

use tricerules_cards::primitives::{
    EffectSubject, ObjectFilter, PermanentTypeFilter, SpellEffectKind, TargetGroupDef, TargetKind,
    TargetSchema,
};
use tricerules_cards::{
    AbilityPresentation, CharacteristicDefiningAbility, Color, Keyword, Layout, TriggerCondition,
};

fn single_group(targeting: &tricerules_cards::primitives::TargetingDef) -> &TargetGroupDef {
    let [group] = targeting.groups.as_slice() else {
        panic!("expected exactly one authored target group");
    };
    group
}

#[test]
fn issue_316_rip_the_seams_adventure_face_destroys_only_tapped_creatures() {
    let definition = tricerules_cards::registry::global()
        .get("threadbind_clique_rip_the_seams")
        .expect("Threadbind Clique // Rip the Seams");
    assert_eq!(definition.layout, Layout::Adventure);

    let creature = definition.primary_face();
    assert_eq!(creature.face_id.as_str(), "threadbind_clique");
    assert_eq!(creature.mana_cost.to_string(), "{3}{U}");
    assert_eq!(creature.types, ["Creature", "Faerie"]);
    assert_eq!((creature.power, creature.toughness), (Some(3), Some(3)));
    assert_eq!(creature.colors(), vec![Color::Blue]);
    assert_eq!(creature.keywords, [Keyword::Flying]);
    assert!(creature.spell_effect.is_empty());
    assert!(creature.triggered_abilities.is_empty());

    let adventure = definition.face(1).expect("Rip the Seams face");
    assert_eq!(adventure.face_id.as_str(), "rip_the_seams");
    assert_eq!(adventure.mana_cost.to_string(), "{2}{W}");
    assert_eq!(adventure.types, ["Instant", "Adventure"]);
    assert_eq!(adventure.colors(), vec![Color::White]);
    assert_eq!(
        adventure.spell_effect,
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                kind: TargetKind::Creature,
                tapped: Some(true),
                ..ObjectFilter::default()
            })),
        }]
    );
    let targeting = adventure.targeting.as_ref().expect("Rip the Seams targets");
    let group = single_group(targeting);
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(group.prompt, "Choose target tapped creature");
    assert_eq!(group.effect_indices, [0]);
    assert!(group.relation.is_none());
    assert!(TargetSchema::compile(&adventure.spell_effect, Some(targeting)).is_ok());
}

#[test]
fn issue_316_chomping_changeling_keeps_changeling_and_optional_destroy() {
    let definition = tricerules_cards::registry::global()
        .get("chomping_changeling")
        .expect("Chomping Changeling");
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "chomping_changeling");
    assert_eq!(face.mana_cost.to_string(), "{2}{G}");
    assert_eq!(face.types, ["Creature", "Shapeshifter"]);
    assert_eq!((face.power, face.toughness), (Some(1), Some(2)));
    assert_eq!(face.colors(), vec![Color::Green]);
    assert!(face.keywords.is_empty());

    let [changeling] = face.characteristic_defining_abilities.as_slice() else {
        panic!("Chomping Changeling must keep exactly one Changeling CDA");
    };
    assert_eq!(changeling.ability_id.as_str(), "characteristic_01");
    assert_eq!(
        changeling.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        changeling.definition,
        CharacteristicDefiningAbility::Changeling
    );

    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Chomping Changeling must have exactly one triggered ability");
    };
    assert_eq!(ability.ability_id.as_str(), "triggered_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(!ability.may);
    assert!(ability.intervening_if.is_none());
    assert_eq!(
        ability.effect,
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![
                    PermanentTypeFilter::Artifact,
                    PermanentTypeFilter::Enchantment,
                ],
                ..ObjectFilter::default()
            })),
        }]
    );
    let targeting = ability.targeting.as_ref().expect("ETB targets optionally");
    let group = single_group(targeting);
    assert_eq!((group.min, group.max), (0, 1));
    assert_eq!(
        group.prompt,
        "Choose up to one target artifact or enchantment"
    );
    assert_eq!(group.effect_indices, [0]);
    assert!(group.relation.is_none());
    assert!(TargetSchema::compile(&ability.effect, Some(targeting)).is_ok());
}
