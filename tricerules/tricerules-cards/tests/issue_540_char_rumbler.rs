//! Issue #540: Char-Rumbler's printed -1/3 is authored as a signed printed characteristic
//! (CR 208.1). Oracle 758aeca5-6ef3-4463-a65a-66b39289cc86: double strike and
//! "{R}: This creature gets +1/+0 until end of turn."

use tricerules_cards::primitives::{AbilityCost, EffectSubject, SpellEffectKind};
use tricerules_cards::{AbilityPresentation, Keyword, Layout, ManaCost};

#[test]
fn issue_540_char_rumbler_maps_the_signed_printed_definition() {
    let registry = tricerules_cards::registry::global();
    assert_eq!(registry.id_for_name("Char-Rumbler"), Some("char-rumbler"));
    let definition = registry
        .get("char-rumbler")
        .expect("Char-Rumbler is registered");
    assert_eq!(definition.layout, Layout::Normal);
    assert_eq!(definition.face_count(), 1);
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "char_rumbler");
    assert_eq!(face.name, "Char-Rumbler");
    assert_eq!(face.mana_cost.to_string(), "{2}{R}{R}");
    assert_eq!(face.types, ["Creature", "Elemental"]);
    assert_eq!(
        (face.power, face.toughness),
        (Some(-1), Some(3)),
        "the printed power is negative"
    );
    assert_eq!(face.keywords, [Keyword::DoubleStrike]);
    assert!(face.spell_effect.is_empty() && face.triggered_abilities.is_empty());
    assert!(face.static_abilities.is_empty());

    let [ability] = face.activated_abilities.as_slice() else {
        panic!("exactly one activated ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.costs,
        vec![AbilityCost::Mana(ManaCost::parse("{R}").unwrap())]
    );
    assert!(
        matches!(
            ability.effect.as_slice(),
            [SpellEffectKind::PumpTarget {
                power: 1,
                toughness: 0,
                scale: None,
                subject: EffectSubject::Source,
            }]
        ),
        "{:?}",
        ability.effect
    );
    assert!(ability.targeting.is_none());
}

#[test]
fn issue_540_char_rumbler_fingerprint_matches_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let row = fingerprints
        .lines()
        .find(|line| line.starts_with("char-rumbler\t"))
        .expect("fingerprint row for char-rumbler");
    assert_eq!(
        row.split('\t').collect::<Vec<_>>(),
        [
            "char-rumbler",
            "Char-Rumbler",
            "char_rumbler",
            "Char-Rumbler",
            "c5b558025df3e2a59cb1d42dbf7e1746e8af490b134690f54c75d2589af4d505",
        ]
    );
}
