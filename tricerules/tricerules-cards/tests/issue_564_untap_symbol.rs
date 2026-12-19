//! Issue #564: the untap symbol `{Q}` (`AbilityCost::Untap`, CR 107.6), announced untap costs
//! (`AbilityCost::UntapPermanents`) and their first complete cards.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    Amount, EffectSubject, SpellEffectKind, StaticAbilityDef, TargetKind,
};
use tricerules_cards::{
    AbilityCost, AbilityPresentation, ActivatedAbilityDef, CardRegistry, Keyword,
    ObjectPaymentConstraint,
};

/// The single activated ability of `face`, with its printed mana and `{Q}` costs checked.
fn untap_ability<'a>(
    abilities: &'a [ActivatedAbilityDef],
    mana: &str,
    line: u16,
) -> &'a ActivatedAbilityDef {
    let [ability] = abilities else {
        panic!("one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![line])
    );
    assert!(
        matches!(ability.costs.as_slice(),
            [AbilityCost::Mana(cost), AbilityCost::Untap] if cost.to_string() == mana),
        "{mana}, {{Q}}: {:?}",
        ability.costs
    );
    ability
}

fn single_target(ability: &ActivatedAbilityDef) {
    let targeting = ability.targeting.as_ref().expect("one target group");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
}

#[test]
fn issue_564_patrol_signaler_maps_untap_symbol_kithkin_soldier_token() {
    let face = FaceExpectation {
        id: "patrol_signaler",
        name: "Patrol Signaler",
        face_id: "patrol_signaler",
        mana_cost: "{1}{W}",
        types: &["Creature", "Kithkin", "Soldier"],
        keywords: &[],
        power_toughness: Some((1, 1)),
    }
    .check();
    let ability = untap_ability(&face.activated_abilities, "{1}{W}", 1);
    assert!(matches!(ability.effect.as_slice(),
        [SpellEffectKind::CreateTokens { token, count: Amount::Fixed(1), .. }] if token == "kithkin_soldier_w_1_1"));
    let registry = tricerules_cards::registry::global();
    assert!(registry.is_token("kithkin_soldier_w_1_1"));
    let token = registry
        .get("kithkin_soldier_w_1_1")
        .expect("Kithkin Soldier token")
        .primary_face();
    assert_eq!(token.name, "Kithkin Soldier");
    assert_eq!(token.types, ["Creature", "Kithkin", "Soldier"]);
    assert_eq!(
        token.colors_override,
        Some(vec![tricerules_cards::Color::White])
    );
    assert_eq!((token.power, token.toughness), (Some(1), Some(1)));
}

#[test]
fn issue_564_self_untap_cards_map_their_printed_costs_and_effects() {
    let sentry = FaceExpectation {
        id: "safehold_sentry",
        name: "Safehold Sentry",
        face_id: "safehold_sentry",
        mana_cost: "{1}{W}",
        types: &["Creature", "Elf", "Warrior"],
        keywords: &[],
        power_toughness: Some((2, 2)),
    }
    .check();
    let ability = untap_ability(&sentry.activated_abilities, "{2}{W}", 1);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 0,
            toughness: 2,
            ..
        }]
    ));

    let breakers = FaceExpectation {
        id: "merrow_wavebreakers",
        name: "Merrow Wavebreakers",
        face_id: "merrow_wavebreakers",
        mana_cost: "{4}{U}",
        types: &["Creature", "Merfolk", "Soldier"],
        keywords: &[],
        power_toughness: Some((3, 3)),
    }
    .check();
    let ability = untap_ability(&breakers.activated_abilities, "{1}{U}", 1);
    assert!(matches!(ability.effect.as_slice(),
        [SpellEffectKind::GrantKeywords { keywords, .. }] if keywords == &[Keyword::Flying]));

    let gleaner = FaceExpectation {
        id: "farmstead_gleaner",
        name: "Farmstead Gleaner",
        face_id: "farmstead_gleaner",
        mana_cost: "{3}",
        types: &["Artifact", "Creature", "Scarecrow"],
        keywords: &[],
        power_toughness: Some((2, 2)),
    }
    .check();
    let [restriction] = gleaner.static_abilities.as_slice() else {
        panic!("one static ability");
    };
    assert_eq!(
        restriction.definition,
        StaticAbilityDef::SelfDoesntUntapDuringUntapStep
    );
    let ability = untap_ability(&gleaner.activated_abilities, "{2}", 2);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: tricerules_cards::CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }]
    ));

    let pala = FaceExpectation {
        id: "pili-pala",
        name: "Pili-Pala",
        face_id: "pili_pala",
        mana_cost: "{2}",
        types: &["Artifact", "Creature", "Scarecrow"],
        keywords: &[Keyword::Flying],
        power_toughness: Some((1, 1)),
    }
    .check();
    let ability = untap_ability(&pala.activated_abilities, "{2}", 2);
    assert!(ability.is_mana_ability(), "CR 605.1a");
    assert!(matches!(ability.effect.as_slice(),
        [SpellEffectKind::ProduceMana { options, .. }] if options.len() == 5));

    let captain = FaceExpectation {
        id: "duergar_mine-captain",
        name: "Duergar Mine-Captain",
        face_id: "duergar_mine_captain",
        mana_cost: "{2}{R/W}",
        types: &["Creature", "Dwarf", "Soldier"],
        keywords: &[],
        power_toughness: Some((2, 1)),
    }
    .check();
    let ability = untap_ability(&captain.activated_abilities, "{1}{R/W}", 1);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PumpAll {
            power: 1,
            toughness: 0,
            ..
        }]
    ));
}

#[test]
fn issue_564_targeted_untap_cards_map_their_printed_costs_and_targets() {
    let blotter = FaceExpectation {
        id: "merrow_grimeblotter",
        name: "Merrow Grimeblotter",
        face_id: "merrow_grimeblotter",
        mana_cost: "{3}{U/B}",
        types: &["Creature", "Merfolk", "Wizard"],
        keywords: &[],
        power_toughness: Some((2, 2)),
    }
    .check();
    let ability = untap_ability(&blotter.activated_abilities, "{1}{U/B}", 1);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: -2,
            toughness: 0,
            ..
        }]
    ));
    single_target(ability);

    let faerie = FaceExpectation {
        id: "silkbind_faerie",
        name: "Silkbind Faerie",
        face_id: "silkbind_faerie",
        mana_cost: "{2}{W/U}",
        types: &["Creature", "Faerie", "Rogue"],
        keywords: &[Keyword::Flying],
        power_toughness: Some((1, 3)),
    }
    .check();
    let ability = untap_ability(&faerie.activated_abilities, "{1}{W/U}", 2);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::Tap { .. }]
    ));
    single_target(ability);

    let bairn = FaceExpectation {
        id: "gilder_bairn",
        name: "Gilder Bairn",
        face_id: "gilder_bairn",
        mana_cost: "{1}{G/U}{G/U}",
        types: &["Creature", "Ouphe"],
        keywords: &[],
        power_toughness: Some((1, 3)),
    }
    .check();
    let ability = untap_ability(&bairn.activated_abilities, "{2}{G/U}", 1);
    assert!(matches!(ability.effect.as_slice(),
        [SpellEffectKind::DoubleCounters { target }] if target.kind == TargetKind::AnyPermanent));
    single_target(ability);

    let order = FaceExpectation {
        id: "order_of_whiteclay",
        name: "Order of Whiteclay",
        face_id: "order_of_whiteclay",
        mana_cost: "{1}{W}{W}",
        types: &["Creature", "Kithkin", "Cleric"],
        keywords: &[],
        power_toughness: Some((1, 4)),
    }
    .check();
    let ability = untap_ability(&order.activated_abilities, "{1}{W}{W}", 1);
    assert!(matches!(ability.effect.as_slice(),
        [SpellEffectKind::MoveGraveyardCards { filter, .. }]
            if filter.card.as_ref().is_some_and(|card| card.max_mana_value == Some(3))));

    let flayer = FaceExpectation {
        id: "hateflayer",
        name: "Hateflayer",
        face_id: "hateflayer",
        mana_cost: "{5}{R}{R}",
        types: &["Creature", "Elemental"],
        keywords: &[Keyword::Wither],
        power_toughness: Some((5, 5)),
    }
    .check();
    let ability = untap_ability(&flayer.activated_abilities, "{2}{R}", 2);
    assert!(matches!(ability.effect.as_slice(),
        [SpellEffectKind::DamageTarget { target, .. }] if target.kind == TargetKind::AnyTarget));
}

#[test]
fn issue_564_umbral_mantle_grants_an_untap_symbol_ability_and_equips_for_zero() {
    let mantle = FaceExpectation {
        id: "umbral_mantle",
        name: "Umbral Mantle",
        face_id: "umbral_mantle",
        mana_cost: "{3}",
        types: &["Artifact", "Equipment"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    let [grant] = mantle.static_abilities.as_slice() else {
        panic!("one static ability");
    };
    let StaticAbilityDef::AttachedModifier {
        activated_abilities,
        ..
    } = &grant.definition
    else {
        panic!("an attached activated-ability grant");
    };
    let [granted] = activated_abilities.as_slice() else {
        panic!("one granted ability");
    };
    assert!(matches!(granted.costs.as_slice(),
        [AbilityCost::Mana(cost), AbilityCost::Untap] if cost.to_string() == "{3}"));
    assert!(matches!(
        granted.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 2,
            ..
        }]
    ));
    let [equip] = mantle.activated_abilities.as_slice() else {
        panic!("one Equip ability");
    };
    assert!(matches!(equip.costs.as_slice(),
        [AbilityCost::Mana(cost)] if cost.to_string() == "{0}"));
    assert!(matches!(
        equip.effect.as_slice(),
        [SpellEffectKind::Equip { .. }]
    ));
}

#[test]
fn issue_564_crackleburr_maps_mirrored_tap_and_untap_cohort_costs() {
    let face = FaceExpectation {
        id: "crackleburr",
        name: "Crackleburr",
        face_id: "crackleburr",
        mana_cost: "{1}{U/R}{U/R}",
        types: &["Creature", "Elemental"],
        keywords: &[],
        power_toughness: Some((2, 2)),
    }
    .check();
    let [damage, bounce] = face.activated_abilities.as_slice() else {
        panic!("two activated abilities");
    };
    let [AbilityCost::Mana(mana), AbilityCost::Tap, AbilityCost::TapPermanents {
        constraint: ObjectPaymentConstraint::ExactCount(2),
        filter,
        exclude_source: true,
    }] = damage.costs.as_slice()
    else {
        panic!("{{U/R}}{{U/R}}, {{T}}, tap two other untapped red creatures");
    };
    assert_eq!(mana.to_string(), "{U/R}{U/R}");
    assert_eq!(filter.is_color, Some(tricerules_cards::Color::Red));
    assert!(matches!(damage.effect.as_slice(),
        [SpellEffectKind::DamageTarget { target, .. }] if target.kind == TargetKind::AnyTarget));

    let [AbilityCost::Mana(mana), AbilityCost::Untap, AbilityCost::UntapPermanents { count: 2, filter }] =
        bounce.costs.as_slice()
    else {
        panic!("{{U/R}}{{U/R}}, {{Q}}, untap two tapped blue creatures");
    };
    assert_eq!(mana.to_string(), "{U/R}{U/R}");
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(filter.is_color, Some(tricerules_cards::Color::Blue));
    assert!(matches!(
        bounce.effect.as_slice(),
        [SpellEffectKind::ReturnToOwnersHand { .. }]
    ));
    single_target(bounce);
}

fn fixture(body: &str) -> String {
    format!(
        r#"(id: "untap_cost_fixture", name: "Untap Cost Fixture", face_id: "untap_cost_fixture",
            mana_cost: "{{1}}", types: ["Artifact"], {body})"#
    )
}

#[test]
fn issue_564_registry_rejects_unsupported_untap_cost_shapes() {
    for (body, reason) in [
        (
            r#"activated_abilities: [(ability_id: "activated_01", presentation: Fallback,
                source_zone: Graveyard, costs: [Untap], effect: [Draw(count: 1)])]"#,
            "battlefield source",
        ),
        (
            r#"activated_abilities: [(ability_id: "activated_01", presentation: Fallback,
                costs: [UntapPermanents(count: 0, filter: (kind: Creature, controller: You))],
                effect: [Draw(count: 1)])]"#,
            "positive count",
        ),
        (
            r#"activated_abilities: [(ability_id: "activated_01", presentation: Fallback,
                costs: [UntapPermanents(count: 1, filter: (kind: Creature, controller: Opponent))],
                effect: [Draw(count: 1)])]"#,
            "controller: You",
        ),
    ] {
        let error = match CardRegistry::from_chunks_and_tokens(&[&fixture(body)], &[]) {
            Ok(_) => panic!("{body} must be rejected"),
            Err(error) => error.to_string(),
        };
        assert!(error.contains(reason), "{body}: {error}");
    }
}

#[test]
fn issue_564_untap_costs_round_trip_through_ron() {
    let costs = vec![
        AbilityCost::Untap,
        AbilityCost::UntapPermanents {
            count: 2,
            filter: tricerules_cards::primitives::ObjectFilter {
                kind: TargetKind::Creature,
                controller: tricerules_cards::primitives::TargetController::You,
                ..Default::default()
            },
        },
    ];
    let written = ron::to_string(&costs).expect("serialize");
    let read: Vec<AbilityCost> = ron::from_str(&written).expect("deserialize");
    assert_eq!(read, costs);
    assert!(
        written.starts_with("[Untap,UntapPermanents(count:2,"),
        "{written}"
    );
}

#[test]
fn issue_564_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, face_id) in [
        ("patrol_signaler", "Patrol Signaler", "patrol_signaler"),
        ("safehold_sentry", "Safehold Sentry", "safehold_sentry"),
        (
            "merrow_wavebreakers",
            "Merrow Wavebreakers",
            "merrow_wavebreakers",
        ),
        (
            "merrow_grimeblotter",
            "Merrow Grimeblotter",
            "merrow_grimeblotter",
        ),
        ("silkbind_faerie", "Silkbind Faerie", "silkbind_faerie"),
        (
            "duergar_mine-captain",
            "Duergar Mine-Captain",
            "duergar_mine_captain",
        ),
        (
            "farmstead_gleaner",
            "Farmstead Gleaner",
            "farmstead_gleaner",
        ),
        ("pili-pala", "Pili-Pala", "pili_pala"),
        ("gilder_bairn", "Gilder Bairn", "gilder_bairn"),
        (
            "order_of_whiteclay",
            "Order of Whiteclay",
            "order_of_whiteclay",
        ),
        ("hateflayer", "Hateflayer", "hateflayer"),
        ("umbral_mantle", "Umbral Mantle", "umbral_mantle"),
        ("crackleburr", "Crackleburr", "crackleburr"),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[..4], [id, name, face_id, name], "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
        assert!(
            fields[4].chars().all(|ch| ch.is_ascii_hexdigit()),
            "fingerprint digest for {id}"
        );
    }
}
