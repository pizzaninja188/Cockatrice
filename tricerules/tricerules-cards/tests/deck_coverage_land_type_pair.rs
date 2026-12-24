use tricerules_cards::primitives::{StaticAbilityDef, TargetKind};
use tricerules_cards::{AbilityPresentation, BasicLandType, PermanentTypeFilter};

#[test]
fn yavimaya_exact_identity_adds_forest_to_every_land_without_authored_mana() {
    let registry = tricerules_cards::registry::global();
    let id = registry
        .id_for_name("Yavimaya, Cradle of Growth")
        .expect("exact Yavimaya identity");
    assert_eq!(id, "yavimaya,_cradle_of_growth");
    let card = registry.get(id).unwrap();
    assert_eq!(card.face_count(), 1);
    let face = card.primary_face();
    assert_eq!(face.name, "Yavimaya, Cradle of Growth");
    assert_eq!(face.face_id.as_str(), "yavimaya_cradle_of_growth");
    assert_eq!(face.types, ["Land"]);
    assert_eq!(face.supertypes, ["Legendary"]);
    assert_eq!(face.mana_cost.to_string(), "");
    assert!(face.activated_abilities.is_empty());
    let [ability] = face.static_abilities.as_slice() else {
        panic!("one complete static ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    let StaticAbilityDef::AddTypesToPermanents {
        filter, addition, ..
    } = &ability.definition
    else {
        panic!("all-land subtype addition");
    };
    assert_eq!(filter.kind, TargetKind::AnyPermanent);
    assert_eq!(filter.permanent_types, [PermanentTypeFilter::Land]);
    assert!(addition.card_types.is_empty() && addition.creature_types.is_empty());
    assert_eq!(addition.land_types, [BasicLandType::Forest]);
}
