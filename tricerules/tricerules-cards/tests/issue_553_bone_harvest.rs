//! Issue #553: Bone Harvest maps its any-number graveyard move to the top of its owner's library,
//! arranged privately by that owner under CR 401.4, and its next-upkeep delayed draw.
use tricerules_cards::primitives::{Amount, CardTypeFilter, GraveyardDestination, SpellEffectKind};
use tricerules_cards::{AbilityPresentation, Layout, TriggerCondition};

#[test]
fn issue_553_bone_harvest_maps_its_graveyard_move_and_next_upkeep_draw() {
    let registry = tricerules_cards::registry::global();
    let definition = registry.get("bone_harvest").expect("Bone Harvest");
    assert_eq!(registry.id_for_name("Bone Harvest"), Some("bone_harvest"));
    assert_eq!(definition.layout, Layout::Normal);
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "bone_harvest");
    assert_eq!(face.mana_cost.to_string(), "{2}{B}");
    assert_eq!(face.types, ["Instant"]);

    let [SpellEffectKind::MoveGraveyardCards {
        filter,
        destination: GraveyardDestination::LibraryTop,
        linked_exile_id: None,
        entry_modifiers,
    }, SpellEffectKind::CreateDelayedTrigger {
        subject: None,
        affected_player: None,
        ability,
    }] = face.spell_effect.as_slice()
    else {
        panic!("Bone Harvest moves cards to the library top, then creates a delayed draw");
    };
    assert!(entry_modifiers.is_empty());
    assert_eq!(
        filter.card.as_ref().and_then(|card| card.card_type),
        Some(CardTypeFilter::Creature)
    );
    assert_eq!(
        ability.trigger,
        TriggerCondition::AtBeginningOfNextTurnUpkeep
    );
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(ability.program.is_none());
    let [SpellEffectKind::Draw {
        count: Amount::Fixed(1),
        ..
    }] = ability.effect.as_slice()
    else {
        panic!("the delayed ability draws one card");
    };

    let targeting = face.targeting.as_ref().expect("graveyard targets");
    let [group] = targeting.groups.as_slice() else {
        panic!("one target group");
    };
    assert_eq!((group.min, group.max), (0, u32::MAX));
    assert_eq!(group.effect_indices, [0]);
}

#[test]
fn issue_553_bone_harvest_fingerprint_matches_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let row = fingerprints
        .lines()
        .find(|line| line.starts_with("bone_harvest\t"))
        .expect("Bone Harvest fingerprint row");
    let fields: Vec<&str> = row.split('\t').collect();
    assert_eq!(
        fields,
        [
            "bone_harvest",
            "Bone Harvest",
            "bone_harvest",
            "Bone Harvest",
            "c39afd0fd79e35bec4fc2ea3305185238ee5d755d5aa4e47c30a441589215995",
        ]
    );
}
