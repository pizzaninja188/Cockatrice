//! Issue #564: the untap symbol `{Q}` (`AbilityCost::Untap`, CR 107.6), announced untap costs
//! (`AbilityCost::UntapPermanents`) and their first complete cards.

use crate::common;
use common::FaceExpectation;
use tricerules_cards::primitives::{Amount, SpellEffectKind, TargetKind};
use tricerules_cards::{AbilityCost, AbilityPresentation, ActivatedAbilityDef, CardRegistry};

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

/// The shared contracts behind the last five cards reject authoring that has no meaning.
#[test]
fn issue_564_effect_contracts_reject_meaningless_authoring() {
    use tricerules_cards::primitives::{EffectContext, SpellEffectKind};
    let valid = |effect: &str| {
        ron::from_str::<SpellEffectKind>(effect)
            .unwrap_or_else(|error| panic!("{effect}: {error}"))
            .validate(EffectContext::Ability)
            .is_ok()
    };
    let target = "subject: Chosen((kind: Creature))";
    let chosen = "protection: Choose([Color(White), Color(Red)])";
    let theirs = "chooser: ControllerOfTargetGroup(group_index: 0)";
    assert!(valid(&format!("GrantProtection({target}, {chosen})")));
    assert!(valid(&format!(
        "GrantProtection({target}, {chosen}, {theirs})"
    )));
    assert!(!valid(&format!(
        "GrantProtection({target}, protection: Fixed(Color(Red)), {theirs})"
    )));
    assert!(!valid(&format!(
        "GrantProtection({target}, {chosen}, chooser: EachOpponent)"
    )));
    assert!(!valid(
        "ExileTopWithPlayPermission(player: Controller, granted_to: Controller)"
    ));

    let vikya = include_str!("../data/vikya,_scorching_stalwart.ron");
    let loads = |from: &str, to: &str| {
        assert!(vikya.contains(from), "{from}");
        CardRegistry::from_chunks_and_tokens(&[&vikya.replace(from, to)], &[]).is_ok()
    };
    assert!(loads(
        "minimum_other_attackers: 1",
        "minimum_other_attackers: 2"
    ));
    assert!(!loads(
        "minimum_other_attackers: 1",
        "minimum_other_attackers: 0"
    ));
    assert!(loads(
        r#"result: "excess_to_creatures""#,
        r#"result: "excess""#
    ));
    assert!(!loads(
        r#"result: "excess_to_creatures""#,
        r#"result: "damaged""#
    ));
    assert!(!loads("min: Some(1)", "min: None"));
    assert!(!loads("min: Some(1)", "min: Some(2), max: Some(1)"));

    let wayfarer = include_str!("../data/pale_wayfarer.ron");
    let wrong_group = wayfarer.replace(
        "ControllerOfTargetGroup(group_index: 0)",
        "ControllerOfTargetGroup(group_index: 1)",
    );
    assert_ne!(wayfarer, wrong_group);
    assert!(CardRegistry::from_chunks_and_tokens(&[&wrong_group], &[]).is_err());
}
