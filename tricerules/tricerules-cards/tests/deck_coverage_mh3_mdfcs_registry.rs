//! Registry and typed-definition checks for the two Modern Horizons 3 land MDFCs.
//!
//! Source checked 2026-09-27. CR 712.11b-c / 712.12 govern modal-face choice, CR 614.1c
//! the life-paid tapped-entry replacement, CR 118.3b life payment, CR 701.14 fight, CR
//! 701.23-24 searching and shuffling, and CR 509.1b / 611.2a-c the temporary dynamic block
//! restriction.

use tricerules_cards::primitives::{
    CombatRestriction, CombatRestrictionScope, EffectSubject, ObjectFilter, PlayerRecipient,
    SearchDestination, SpellEffectKind, TargetController, TargetKind, TargetSchema,
};
use tricerules_cards::Keyword;

const BRIDGEWORKS: &str = "bridgeworks_battle_tanglespan_bridgeworks";
const SUNDERING: &str = "sundering_eruption_volcanic_fissure";

#[test]
fn bridgeworks_front_requires_its_controller_target_and_keeps_fight_optional() {
    let face = tricerules_cards::registry::global()
        .get(BRIDGEWORKS)
        .expect("Bridgeworks Battle")
        .primary_face();
    assert_eq!(
        face.spell_effect,
        [
            SpellEffectKind::PumpTarget {
                power: 2,
                toughness: 2,
                scale: None,
                subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                    kind: TargetKind::Creature,
                    controller: TargetController::You,
                    ..ObjectFilter::default()
                })),
            },
            SpellEffectKind::Fight {
                first: EffectSubject::Chosen(Box::new(ObjectFilter {
                    kind: TargetKind::Creature,
                    controller: TargetController::You,
                    ..ObjectFilter::default()
                })),
                second: EffectSubject::Chosen(Box::new(ObjectFilter {
                    kind: TargetKind::Creature,
                    controller: TargetController::Opponent,
                    ..ObjectFilter::default()
                })),
            },
        ]
    );
    let groups = &face.targeting.as_ref().expect("two target groups").groups;
    assert_eq!(groups.len(), 2);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].prompt, "Choose target creature you control");
    assert_eq!(groups[0].effect_indices, [0, 1]);
    assert_eq!((groups[1].min, groups[1].max), (0, 1));
    assert_eq!(
        groups[1].prompt,
        "Choose up to one target creature you don't control"
    );
    assert_eq!(groups[1].effect_indices, [1]);
    assert_eq!(groups[0].distinct_from, [1]);
    assert_eq!(groups[1].distinct_from, [0]);
    TargetSchema::compile(&face.spell_effect, face.targeting.as_ref())
        .expect("the required and optional groups bind the pump and both fight subjects");
}

#[test]
fn sundering_front_keeps_target_controller_search_and_dynamic_restriction_ordered() {
    let face = tricerules_cards::registry::global()
        .get(SUNDERING)
        .expect("Sundering Eruption")
        .primary_face();
    assert_eq!(face.spell_effect.len(), 3);
    assert!(matches!(
        &face.spell_effect[0],
        SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        } if filter.kind == TargetKind::AnyPermanent
            && filter.permanent_types == [tricerules_cards::PermanentTypeFilter::Land]
    ));
    assert!(matches!(
        &face.spell_effect[1],
        SpellEffectKind::SearchLibrary {
            who: PlayerRecipient::ControllerOfTargetGroup { group_index: 0 },
            optional: true,
            destination: SearchDestination::Battlefield { tapped: true },
            shuffle: true,
            ..
        }
    ));
    let SpellEffectKind::SearchLibrary { filter, .. } = &face.spell_effect[1] else {
        unreachable!()
    };
    assert!(
        format!("{filter:?}").contains("BasicLand"),
        "the search is restricted to basic lands"
    );
    assert!(matches!(
        &face.spell_effect[2],
        SpellEffectKind::ApplyCombatRestriction {
            scope: CombatRestrictionScope::Matching(filter),
            restriction: CombatRestriction { cant_block: true, .. },
            ..
        } if filter.kind == TargetKind::Creature
            && filter.excluded_keywords == [Keyword::Flying]
    ));
    let groups = &face.targeting.as_ref().expect("target land").groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, [0]);
    let schema = TargetSchema::compile(&face.spell_effect, face.targeting.as_ref())
        .expect("the destroy effect is the sole required target");
    assert_eq!(schema.groups[0].prompt, "Choose target land");
}
