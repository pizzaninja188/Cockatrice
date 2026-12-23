use tricerules_cards::primitives::{CardTypeFilter, LibraryLookRemainderPolicy, SpellEffectKind};
use tricerules_cards::{Color, Layout};

#[test]
fn deploy_the_gatewatch_complete_definition_and_identity_are_exact() {
    let registry = tricerules_cards::registry::global();
    let card = registry.get("deploy_the_gatewatch").unwrap();
    assert_eq!(
        registry.id_for_name("Deploy the Gatewatch"),
        Some("deploy_the_gatewatch")
    );
    assert_eq!(card.face_count(), 1);
    assert_eq!(card.layout, Layout::Normal);
    assert_eq!(card.color_identity(), [Color::White]);
    let face = card.primary_face();
    assert_eq!(face.face_id.as_str(), "deploy_the_gatewatch");
    assert_eq!(face.mana_cost.to_string(), "{4}{W}{W}");
    assert_eq!(face.types, ["Sorcery"]);
    assert_eq!(face.colors(), [Color::White]);
    assert!(
        face.activated_abilities.is_empty()
            && face.static_abilities.is_empty()
            && face.triggered_abilities.is_empty()
    );
    assert!(face.targeting.is_none());
    assert_eq!(
        face.spell_effect,
        [SpellEffectKind::LookChooseBattlefield {
            count: 7,
            filter: CardTypeFilter::Planeswalker,
            max_selected: 2,
            remainder: LibraryLookRemainderPolicy::RandomBottom,
            reveal: false,
        }]
    );
    face.spell_effect[0]
        .validate(tricerules_cards::EffectContext::Spell)
        .unwrap();
}

// Myriad Landscape adds a relation between cards in the shared land-search family.
use tricerules_cards::primitives::*;

const SEARCH: &str = "SearchLibrary(count:2, filter:Some((card_type:Some(BasicLand))), selection_constraint:Some(SharedLandType), destination:Battlefield(tapped:true))";

#[test]
fn shared_land_search_constraint_is_typed_and_round_trips() {
    let effect: SpellEffectKind = ron::from_str(SEARCH).expect("typed Myriad search");
    effect.validate(EffectContext::Ability).unwrap();
    let saved = ron::to_string(&effect).unwrap();
    assert!(
        saved.contains("selection_constraint:Some(SharedLandType)"),
        "the relation must survive authored data, not be ignored: {saved}"
    );
    let restored: SpellEffectKind = ron::from_str(&saved).unwrap();
    assert_eq!(effect, restored);
}

#[test]
fn shared_land_search_rejects_every_unsupported_shape() {
    let invalid = [
        SEARCH.replace("count:2", "count:1"),
        SEARCH.replace("count:2", "count:0"),
        SEARCH.replace("count:2", "count:3"),
        SEARCH.replace("count:2", "optional:true,count:2"),
        SEARCH.replace("count:2", "who:EachPlayer,count:2"),
        SEARCH.replace("filter:Some((card_type:Some(BasicLand)))", "filter:None"),
        SEARCH.replace("BasicLand", "Land"),
        SEARCH.replace("destination:Battlefield(tapped:true)", "destination:Hand"),
        SEARCH.replace("tapped:true", "tapped:false"),
        SEARCH.replace("count:2", "zones:Fixed([Graveyard]),count:2"),
        SEARCH.replace("count:2", "zones:Fixed([Library,Hand]),count:2"),
        SEARCH.replace("count:2", "zones:PlayerChoice([Library]),count:2"),
        SEARCH.replace("count:2", "count:CastCost(cast_cost:(group_id:\"kicker\",option_id:\"paid\",expected_selected:true),when_true:2,otherwise:1)"),
        SEARCH.replace("count:2", "slots:[(slot_id:\"basic\",presentation:OracleLines([1]),filter:(card_type:Some(BasicLand)))],count:2"),
        SEARCH.replace("count:2", "conditional_destination:Some((condition:ControllerLibraryEmpty,destination:Hand)),count:2"),
    ];
    for source in invalid {
        let effect: SpellEffectKind = ron::from_str(&source).expect(&source);
        assert!(
            effect.validate(EffectContext::Ability).is_err(),
            "must reject: {source}"
        );
    }
}

#[test]
fn ordinary_searches_keep_their_default_schema_and_semantics() {
    let effect: SpellEffectKind = ron::from_str("SearchLibrary(filter:Some((card_type:Some(BasicLand))),destination:Battlefield(tapped:true))").unwrap();
    effect.validate(EffectContext::Ability).unwrap();
    let round_trip: SpellEffectKind = ron::from_str(&ron::to_string(&effect).unwrap()).unwrap();
    assert_eq!(effect, round_trip);
}

#[test]
fn chaos_warp_complete_definition_has_exact_face_cost_identity_and_permanent_target() {
    let registry = tricerules_cards::registry::global();
    let card = registry.get("chaos_warp").unwrap();
    assert_eq!(registry.id_for_name("Chaos Warp"), Some("chaos_warp"));
    assert_eq!(card.face_count(), 1);
    assert_eq!(card.layout, Layout::Normal);
    assert_eq!(card.color_identity(), [Color::Red]);
    let face = card.primary_face();
    assert_eq!(face.face_id.as_str(), "chaos_warp");
    assert_eq!(face.mana_cost.to_string(), "{2}{R}");
    assert_eq!(face.types, ["Instant"]);
    assert_eq!(face.colors(), [Color::Red]);
    assert!(
        face.activated_abilities.is_empty()
            && face.static_abilities.is_empty()
            && face.triggered_abilities.is_empty()
            && face.modal_spell.is_none()
    );
    assert_eq!(face.spell_effect, [SpellEffectKind::ChaosWarp]);
    face.spell_effect[0]
        .validate(tricerules_cards::EffectContext::Spell)
        .unwrap();
    let groups = &face.targeting.as_ref().unwrap().groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, [0]);
    assert_eq!(face.spell_effect[0].target_roles().len(), 1);
}
