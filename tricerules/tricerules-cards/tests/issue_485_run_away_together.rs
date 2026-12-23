//! Registry conformance for Run Away Together (#485) and the typed target-group relation it
//! shares with the "from a single graveyard" cards. CR 115.1a/601.2c govern the relation; the
//! printed Oracle values are independent expectations.
use tricerules_cards::primitives::TargetGroupRelation;
use tricerules_cards::CardDefinition;

fn definition(id: &str) -> &'static CardDefinition {
    tricerules_cards::registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
}

#[test]
fn issue_485_single_graveyard_cards_keep_their_relation_after_migration() {
    let registry = tricerules_cards::registry::global();
    for id in [
        "arashin_sunshield",
        "griffnaut_tracker",
        "qutrub_forayer",
        "soul-shackled_zombie",
    ] {
        let definition = definition(id);
        let mut relations = Vec::new();
        let mut collect = |targeting: Option<&tricerules_cards::primitives::TargetingDef>| {
            relations.extend(
                targeting
                    .into_iter()
                    .flat_map(|targeting| &targeting.groups)
                    .filter_map(|group| group.relation),
            );
        };
        for face in definition.faces_iter() {
            collect(face.targeting.as_ref());
            for ability in &face.triggered_abilities {
                collect(ability.targeting.as_ref());
                if let Some(modal) = &ability.modal {
                    for mode in &modal.modes {
                        collect(mode.targeting.as_ref());
                    }
                }
            }
            for ability in &face.activated_abilities {
                collect(ability.targeting.as_ref());
            }
        }
        assert_eq!(
            relations,
            [TargetGroupRelation::SameGraveyard],
            "{id} keeps exactly one single-graveyard group"
        );
        assert!(registry.get(id).is_some());
    }
}
