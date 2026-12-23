//! Registry conformance for the issue #359 reviewed direct-RON Spree pair.
//!
//! Explosive Derailment (`b23dc81d-01bb-4bf0-9932-5d32a6b22cf7`) and Unfortunate Accident
//! (`011558f3-3c23-430e-a08b-8f91238e7971`) were promoted after complete-definition review
//! against the pinned Scryfall snapshot. Both print `Spree` and two mutually exclusive modes,
//! each inseparably linked to its own additional mana cost (CR 702.171, CR 700.2h). The exact
//! Scryfall records and `rulings_uri` were fetched 2026-09-20; both returned the 2024-04-12
//! spree rulings, including mode-local targeting and mode-by-mode resolution order.

use tricerules_cards::primitives::{
    Amount, CastCostOptionDef, CastCostOptionRef, EffectSubject, ManaCostChoiceKind, ObjectFilter,
    SpellEffectKind, TargetGroupDef, TargetKind, TargetingDef,
};
use tricerules_cards::{AbilityPresentation, ChoiceId, Color, Layout, ModeId};

fn single_group(targeting: &TargetingDef) -> &TargetGroupDef {
    let [group] = targeting.groups.as_slice() else {
        panic!("expected exactly one authored target group");
    };
    group
}

fn mana_option(
    group: &tricerules_cards::primitives::CastCostGroupDef,
    index: usize,
) -> (&ChoiceId, ManaCostChoiceKind, String) {
    let CastCostOptionDef::Mana {
        option_id,
        kind,
        cost,
        ..
    } = &group.options[index]
    else {
        panic!("expected a mana cast-cost option");
    };
    (option_id, *kind, cost.to_string())
}

fn linked(option_id: &str) -> CastCostOptionRef {
    CastCostOptionRef {
        group_id: ChoiceId::new("spree").expect("stable spree group"),
        option_id: ChoiceId::new(option_id).expect("stable spree option"),
    }
}

#[test]
fn issue_359_unfortunate_accident_maps_every_printed_clause() {
    let registry = tricerules_cards::registry::global();
    let definition = registry.get("unfortunate_accident").expect("registered");
    assert_eq!(definition.name, "Unfortunate Accident");
    assert_eq!(
        registry.id_for_name("Unfortunate Accident"),
        Some("unfortunate_accident")
    );
    assert_eq!(definition.layout, Layout::Normal);
    assert_eq!(definition.face_count(), 1);
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "unfortunate_accident");
    assert_eq!(face.mana_cost.to_string(), "{B}");
    assert_eq!(face.types, ["Instant"]);
    assert_eq!(face.colors(), vec![Color::Black]);
    assert!(face.keywords.is_empty());
    assert!(face.spell_effect.is_empty());
    assert!(face.triggered_abilities.is_empty());
    assert!(face.activated_abilities.is_empty());
    assert!(face.static_abilities.is_empty());
    assert!(face.custom_effect.is_none());
    assert!(face.targeting.is_none());

    let [group] = face.cast_cost_groups.as_slice() else {
        panic!("Unfortunate Accident has exactly one spree group");
    };
    assert_eq!(group.group_id, ChoiceId::new("spree").unwrap());
    assert_eq!((group.min, group.max), (1, 2));
    let (destroy_cost, _, destroy_pips) = mana_option(group, 0);
    assert_eq!(
        *destroy_cost,
        ChoiceId::new("destroy_creature_cost").unwrap()
    );
    assert_eq!(destroy_pips, "{2}{B}");
    let (mercenary_cost, _, mercenary_pips) = mana_option(group, 1);
    assert_eq!(*mercenary_cost, ChoiceId::new("mercenary_cost").unwrap());
    assert_eq!(mercenary_pips, "{1}");

    let modal = face.modal_spell.as_ref().expect("Spree is modal");
    assert_eq!((modal.min_modes, modal.max_modes), (1, 2));
    let [destroy_mode, mercenary_mode] = modal.modes.as_slice() else {
        panic!("two printed modes");
    };
    assert_eq!(
        destroy_mode.mode_id,
        ModeId::new("destroy_creature").unwrap()
    );
    assert_eq!(
        destroy_mode.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        destroy_mode.linked_cast_cost,
        Some(linked("destroy_creature_cost"))
    );
    assert_eq!(
        destroy_mode.effects,
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                kind: TargetKind::Creature,
                ..ObjectFilter::default()
            })),
        }]
    );
    let destroy_targeting = destroy_mode.targeting.as_ref().expect("creature target");
    single_group(destroy_targeting);
    assert_eq!(
        crate::common::compiled_legacy_target_prompt(
            &destroy_mode.effects,
            Some(destroy_targeting),
            0,
        ),
        "Choose target creature"
    );

    assert_eq!(mercenary_mode.mode_id, ModeId::new("mercenary").unwrap());
    assert_eq!(
        mercenary_mode.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        mercenary_mode.linked_cast_cost,
        Some(linked("mercenary_cost"))
    );
    assert_eq!(
        mercenary_mode.effects,
        [SpellEffectKind::CreateTokens {
            token: "mercenary_r_1_1".into(),
            count: Amount::Fixed(1),
            who: tricerules_cards::primitives::PlayerRecipient::Controller,
            tapped: false,
            sacrifice_timing: None,
            power_toughness: None,
        }]
    );
    assert!(mercenary_mode.targeting.is_none());
    assert!(registry.is_token("mercenary_r_1_1"));
}
