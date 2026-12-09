//! Registry conformance for mana chosen while a spell or stack ability resolves: Chromatic
//! Sphere (an activated ability that draws, so not a mana ability under the November 6, 2026
//! CR 605.1a), Manamorphose (an instant, CR 605.5b) and Traitorous Greed (a Threaten whose
//! last instruction adds two mana of any one color). Each fingerprint is SHA-256 of the exact
//! pinned normalized Oracle text.

use tricerules_cards::primitives::{
    AbilityCost, Amount, ManaRetention, PlayerRecipient, SpellEffectKind,
};
use tricerules_cards::{AbilityPresentation, Layout, ManaAmount, ManaCost};

const FINGERPRINTS: [(&str, &str, &str); 3] = [
    (
        "chromatic_sphere",
        "Chromatic Sphere",
        "ae7e755323db76f8781531c76fc7fac02814a481205c8de5d72ae5285426ad71",
    ),
    (
        "manamorphose",
        "Manamorphose",
        "a277364a1c209d447283b4b41220a1d7b543a65c1b7b87d3a1a2e5f095941b30",
    ),
    (
        "traitorous_greed",
        "Traitorous Greed",
        "6b1d6f4d290adf3fb7251925c86089decdb4b4f1135a775e0589d5dfca9d32bb",
    ),
];

fn amount(counts: [u32; 5]) -> ManaAmount {
    let [w, u, b, r, g] = counts;
    ManaAmount {
        w,
        u,
        b,
        r,
        g,
        c: 0,
    }
}

fn draw_one(effect: &SpellEffectKind) -> bool {
    matches!(
        effect,
        SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }
    )
}

#[test]
fn chosen_mana_maps_chromatic_sphere() {
    let registry = tricerules_cards::registry::global();
    let definition = registry.get("chromatic_sphere").expect("registered");
    assert_eq!(definition.layout, Layout::Normal);
    assert_eq!(
        registry.id_for_name("Chromatic Sphere"),
        Some("chromatic_sphere")
    );
    let f = definition.primary_face();
    assert_eq!(f.name, "Chromatic Sphere");
    assert_eq!(f.mana_cost.to_string(), "{1}");
    assert_eq!(f.types, ["Artifact"]);
    assert_eq!((f.power, f.toughness), (None, None));
    assert!(f.keywords.is_empty() && f.spell_effect.is_empty());
    assert!(f.triggered_abilities.is_empty() && f.static_abilities.is_empty());

    let [ability] = f.activated_abilities.as_slice() else {
        panic!("exactly one activated ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        ability.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{1}").unwrap()),
            AbilityCost::Tap,
            AbilityCost::SacrificeSelf,
        ]
    );
    assert!(ability.targeting.is_none());
    assert!(
        !ability.is_mana_ability(),
        "drawing makes it a stack ability"
    );
    let [SpellEffectKind::AddChosenMana { options, retention }, draw] = ability.effect.as_slice()
    else {
        panic!("choose a color, then draw");
    };
    assert_eq!(
        options,
        &[
            amount([1, 0, 0, 0, 0]),
            amount([0, 1, 0, 0, 0]),
            amount([0, 0, 1, 0, 0]),
            amount([0, 0, 0, 1, 0]),
            amount([0, 0, 0, 0, 1]),
        ]
    );
    assert_eq!(*retention, ManaRetention::EndOfStep);
    assert!(draw_one(draw));
}

#[test]
fn chosen_mana_maps_manamorphose() {
    let registry = tricerules_cards::registry::global();
    let definition = registry.get("manamorphose").expect("registered");
    assert_eq!(definition.layout, Layout::Normal);
    assert_eq!(registry.id_for_name("Manamorphose"), Some("manamorphose"));
    let f = definition.primary_face();
    assert_eq!(f.name, "Manamorphose");
    assert_eq!(f.mana_cost.to_string(), "{1}{R/G}");
    assert_eq!(f.types, ["Instant"]);
    assert!(f.targeting.is_none());
    assert!(f.activated_abilities.is_empty() && f.triggered_abilities.is_empty());

    let [SpellEffectKind::AddChosenMana { options, retention }, draw] = f.spell_effect.as_slice()
    else {
        panic!("choose a combination, then draw");
    };
    let mut expected = Vec::new();
    for first in 0..5 {
        for second in first..5 {
            let mut counts = [0; 5];
            counts[first] += 1;
            counts[second] += 1;
            expected.push(amount(counts));
        }
    }
    assert_eq!(
        options, &expected,
        "all fifteen two-mana color combinations"
    );
    assert_eq!(*retention, ManaRetention::EndOfStep);
    assert!(draw_one(draw));
}

#[test]
fn chosen_mana_maps_traitorous_greed() {
    use tricerules_cards::primitives::{EffectSubject, TargetKind};
    use tricerules_cards::{GainControlDuration, Keyword};

    let registry = tricerules_cards::registry::global();
    let definition = registry.get("traitorous_greed").expect("registered");
    assert_eq!(definition.layout, Layout::Normal);
    assert_eq!(
        registry.id_for_name("Traitorous Greed"),
        Some("traitorous_greed")
    );
    let f = definition.primary_face();
    assert_eq!(f.name, "Traitorous Greed");
    assert_eq!(f.mana_cost.to_string(), "{3}{R}");
    assert_eq!(f.types, ["Sorcery"]);
    assert!(f.targeting.is_none(), "the default single creature target");
    assert!(f.activated_abilities.is_empty() && f.triggered_abilities.is_empty());

    let [SpellEffectKind::GainControl { duration, .. }, SpellEffectKind::Untap {
        subject: EffectSubject::Chosen(untap_filter),
    }, SpellEffectKind::GrantKeywords {
        subject: EffectSubject::Chosen(grant_filter),
        keywords,
    }, SpellEffectKind::AddChosenMana { options, retention }] = f.spell_effect.as_slice()
    else {
        panic!(
            "threaten, then two mana of any one color: {:?}",
            f.spell_effect
        );
    };
    assert_eq!(*duration, GainControlDuration::UntilEndOfTurn);
    assert_eq!(untap_filter.kind, TargetKind::Creature);
    assert_eq!(grant_filter.kind, TargetKind::Creature);
    assert_eq!(keywords, &[Keyword::Haste]);
    assert_eq!(
        options,
        &[
            amount([2, 0, 0, 0, 0]),
            amount([0, 2, 0, 0, 0]),
            amount([0, 0, 2, 0, 0]),
            amount([0, 0, 0, 2, 0]),
            amount([0, 0, 0, 0, 2]),
        ]
    );
    assert_eq!(*retention, ManaRetention::EndOfStep);
}

#[test]
fn chosen_mana_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, fingerprint) in FINGERPRINTS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!((fields[0], fields[1], fields[2]), (id, name, id));
        assert_eq!(fields[4], fingerprint, "fingerprint drift for {id}");
    }
}
