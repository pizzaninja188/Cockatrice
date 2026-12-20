//! Issue #330: Leylines begin the game on the battlefield from an opening hand (CR 103.6a)
//! through the shared `BeginGameOnBattlefield` static, beside their printed abilities.
use tricerules_cards::primitives::{
    BasicLandType, Color, Keyword, ObjectFilter, OpeningBattlefieldEntry, PermanentTypeFilter,
    SpellEffectKind, StaticAbilityDef, TargetController, TargetKind, TypeLineAddition,
};
use tricerules_cards::{AbilityCost, AbilityPresentation, CardFace};

const CARDS: [(&str, &str, &str); 2] = [
    ("leyline_axe", "Leyline Axe", "{4}"),
    (
        "leyline_of_the_guildpact",
        "Leyline of the Guildpact",
        "{G/W}{G/U}{B/G}{R/G}",
    ),
];

fn face(id: &str) -> &'static CardFace {
    let registry = tricerules_cards::registry::global();
    let card = registry.get(id).unwrap();
    assert_eq!(card.faces.len(), 1, "{id}");
    card.primary_face()
}

#[test]
fn issue_330_leylines_open_with_the_bare_begin_game_on_battlefield_profile() {
    let registry = tricerules_cards::registry::global();
    for (id, name, mana_cost) in CARDS {
        assert_eq!(registry.id_for_name(name), Some(id));
        let face = face(id);
        assert_eq!(face.face_id.as_str(), id);
        assert_eq!(face.mana_cost.to_string(), mana_cost, "{id}");
        let opening = &face.static_abilities[0];
        assert_eq!(
            opening.definition,
            StaticAbilityDef::BeginGameOnBattlefield(OpeningBattlefieldEntry::default()),
            "{id}: no restriction, counters or exile"
        );
        assert_eq!(
            opening.presentation,
            AbilityPresentation::OracleLines(vec![1])
        );
        assert!(opening.condition.is_none());
    }
}

#[test]
fn issue_330_leyline_axe_maps_its_equipped_modifier_and_equip_cost() {
    let face = face("leyline_axe");
    assert_eq!(face.types, ["Artifact", "Equipment"]);
    assert_eq!(face.static_abilities.len(), 2);
    let StaticAbilityDef::AttachedModifier {
        delta_power,
        delta_toughness,
        keywords,
        ..
    } = &face.static_abilities[1].definition
    else {
        panic!("equipped-creature modifier")
    };
    assert_eq!((*delta_power, *delta_toughness), (1, 1));
    assert_eq!(keywords, &[Keyword::DoubleStrike, Keyword::Trample]);
    assert_eq!(
        face.static_abilities[1].presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let [equip] = face.activated_abilities.as_slice() else {
        panic!("one Equip ability")
    };
    assert!(
        matches!(equip.costs.as_slice(), [AbilityCost::Mana(cost)] if cost.to_string() == "{3}")
    );
    assert!(matches!(
        equip.effect.as_slice(),
        [SpellEffectKind::Equip { .. }]
    ));
    assert_eq!(
        equip.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert!(face.triggered_abilities.is_empty());
}

#[test]
fn issue_330_leyline_of_the_guildpact_maps_its_color_and_land_type_statics() {
    let face = face("leyline_of_the_guildpact");
    assert_eq!(face.types, ["Enchantment"]);
    assert_eq!(face.static_abilities.len(), 3);
    assert_eq!(
        face.static_abilities[1].definition,
        StaticAbilityDef::SetColorsOfPermanents {
            filter: ObjectFilter {
                kind: TargetKind::AnyPermanent,
                controller: TargetController::You,
                excluded_permanent_types: vec![PermanentTypeFilter::Land],
                ..Default::default()
            },
            colors: vec![
                Color::White,
                Color::Blue,
                Color::Black,
                Color::Red,
                Color::Green
            ],
        }
    );
    assert_eq!(
        face.static_abilities[2].definition,
        StaticAbilityDef::AddTypesToPermanents {
            filter: ObjectFilter {
                kind: TargetKind::AnyPermanent,
                controller: TargetController::You,
                permanent_types: vec![PermanentTypeFilter::Land],
                ..Default::default()
            },
            addition: TypeLineAddition {
                land_types: BasicLandType::ALL.to_vec(),
                ..Default::default()
            },
        }
    );
    for (index, line) in [(1, 2), (2, 3)] {
        assert_eq!(
            face.static_abilities[index].presentation,
            AbilityPresentation::OracleLines(vec![line])
        );
    }
    assert!(face.activated_abilities.is_empty() && face.triggered_abilities.is_empty());
}

#[test]
fn issue_330_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, _) in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[..4], [id, name, id, name], "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
    }
}
