//! Issue #330 cohort: "If [an object] would be put into a graveyard, exile it instead" maps to
//! the typed `ExileInsteadOfGraveyard` static (CR 614.1a, 614.6) with the printed scope.
use tricerules_cards::primitives::{
    CardTypeFilter, ExileInsteadOfGraveyard, RelativePlayerSet, StaticAbilityDef, ZoneCardFilter,
};
use tricerules_cards::{AbilityPresentation, CardFace};

fn face(id: &str, name: &str, mana_cost: &str) -> &'static CardFace {
    let registry = tricerules_cards::registry::global();
    assert_eq!(registry.id_for_name(name), Some(id));
    let card = registry.get(id).unwrap();
    assert_eq!(card.faces.len(), 1, "{id}");
    let face = card.primary_face();
    assert_eq!(face.mana_cost.to_string(), mana_cost, "{id}");
    face
}

fn replacement(face: &CardFace, index: usize, line: u16) -> &ExileInsteadOfGraveyard {
    let ability = &face.static_abilities[index];
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![line])
    );
    assert!(ability.condition.is_none());
    let StaticAbilityDef::ExileInsteadOfGraveyard(replacement) = &ability.definition else {
        panic!("{}: graveyard replacement", face.face_id.as_str())
    };
    replacement
}

#[test]
fn issue_330_from_anywhere_cards_scope_graveyards_tokens_and_card_types() {
    let leyline = face("leyline_of_the_void", "Leyline of the Void", "{2}{B}{B}");
    assert_eq!(leyline.static_abilities.len(), 2);
    assert_eq!(
        replacement(leyline, 1, 2),
        &ExileInsteadOfGraveyard::FromAnywhere {
            graveyards: RelativePlayerSet::Opponents,
            include_tokens: false,
            filter: None,
        }
    );
    let rest = face("rest_in_peace", "Rest in Peace", "{1}{W}");
    assert_eq!(rest.triggered_abilities.len(), 1);
    assert_eq!(
        replacement(rest, 0, 2),
        &ExileInsteadOfGraveyard::FromAnywhere {
            graveyards: RelativePlayerSet::All,
            include_tokens: true,
            filter: None,
        }
    );
    let militant = face("dryad_militant", "Dryad Militant", "{G/W}");
    assert_eq!((militant.power, militant.toughness), (Some(2), Some(1)));
    assert_eq!(
        replacement(militant, 0, 2),
        &ExileInsteadOfGraveyard::FromAnywhere {
            graveyards: RelativePlayerSet::All,
            include_tokens: false,
            filter: Some(ZoneCardFilter {
                card_type: Some(CardTypeFilter::InstantOrSorcery),
                ..Default::default()
            }),
        }
    );
}

#[test]
fn issue_330_self_dies_creatures_exile_only_themselves() {
    for (id, name, mana_cost, line) in [
        ("possessed_skaab", "Possessed Skaab", "{3}{U}{B}", 2),
        ("gloomshrieker", "Gloomshrieker", "{1}{B}{G}", 3),
        ("wildwood_escort", "Wildwood Escort", "{4}{G}", 2),
    ] {
        let face = face(id, name, mana_cost);
        assert_eq!(face.static_abilities.len(), 1, "{id}");
        assert_eq!(
            replacement(face, 0, line),
            &ExileInsteadOfGraveyard::SelfDies,
            "{id}"
        );
        assert_eq!(face.triggered_abilities.len(), 1, "{id}: entry return");
    }
}
