//! Issue #320: `CardFace::plot_cost` (CR 702.170a), `TriggerCondition::WhenSelfBecomesPlotted`
//! with `AbilitySourceZone::Exile`, and the first Plot cards. Each fingerprint is SHA-256 of the
//! exact pinned normalized Oracle text.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    AbilitySourceZone, EffectSubject, ObjectFilter, SpellEffectKind, TargetKind,
    TargetObjectExclusion, TriggerCondition,
};
use tricerules_cards::{AbilityPresentation, CardFace, Keyword};

/// (id, name, face id, mana cost, plot cost, types, keywords, power/toughness, fingerprint)
type PlotCard = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static [Keyword],
    (i32, i32),
    &'static str,
);

const CARDS: [PlotCard; 11] = [
    (
        "djinn_of_fools_fall",
        "Djinn of Fool's Fall",
        "djinn_of_fool_s_fall",
        "{4}{U}",
        "{3}{U}",
        &["Creature", "Djinn"],
        &[Keyword::Flying],
        (4, 3),
        "d2765479fbf411700ae4fa8d4ccf613112a400cd28a54c72b191ffa00d42bf84",
    ),
    (
        "spinewoods_paladin",
        "Spinewoods Paladin",
        "spinewoods_paladin",
        "{4}{G}",
        "{3}{G}",
        &["Creature", "Human", "Knight"],
        &[Keyword::Trample],
        (5, 4),
        "d8a665b443d42ec7005414184f888c492dfc9a2e54008d0f2e61be8e14144204",
    ),
    (
        "stagecoach_security",
        "Stagecoach Security",
        "stagecoach_security",
        "{4}{W}",
        "{3}{W}",
        &["Creature", "Human", "Soldier"],
        &[],
        (4, 5),
        "eaae18b31cd8db3d3df0e45a31dd3d97c51dfa6d0279bc69a5bd268666f26157",
    ),
    (
        "cunning_coyote",
        "Cunning Coyote",
        "cunning_coyote",
        "{1}{R}",
        "{1}{R}",
        &["Creature", "Coyote"],
        &[Keyword::Haste],
        (2, 2),
        "69eb2188c6581723fe744f5883ef45d3ed769457d8d886bd9a3a711620f04506",
    ),
    (
        "beastbond_outcaster",
        "Beastbond Outcaster",
        "beastbond_outcaster",
        "{2}{G}",
        "{1}{G}",
        &["Creature", "Human", "Druid"],
        &[],
        (3, 3),
        "a1fd21987efc01318f92e5ed09092c96f86fd6b1437104fe0cf990cbf2cace5e",
    ),
    (
        "rictus_robber",
        "Rictus Robber",
        "rictus_robber",
        "{3}{B}",
        "{2}{B}",
        &["Creature", "Zombie", "Rogue"],
        &[],
        (4, 3),
        "d839274a70be83e26586c10bfcb01077a6de36813eaa53d1ac3021ee05a2d6f1",
    ),
    (
        "loan_shark",
        "Loan Shark",
        "loan_shark",
        "{3}{U}",
        "{3}{U}",
        &["Creature", "Shark", "Rogue"],
        &[],
        (3, 4),
        "104015b5510b0bcc60ad43e2ba31cd03e337d97074f214165d14f9756c3b3728",
    ),
    (
        "slickshot_show-off",
        "Slickshot Show-Off",
        "slickshot_show_off",
        "{1}{R}",
        "{1}{R}",
        &["Creature", "Bird", "Wizard"],
        &[Keyword::Flying, Keyword::Haste],
        (1, 2),
        "abab029af8f225c9bcedc64865e6e926ba2d6f5e5bc865ef168364e5f36d0fe6",
    ),
    (
        "irascible_wolverine",
        "Irascible Wolverine",
        "irascible_wolverine",
        "{2}{R}",
        "{2}{R}",
        &["Creature", "Wolverine"],
        &[],
        (3, 2),
        "0ecac9e4ee7e3bd2ad84b6c90b2e023e0212f523acd5c687f9e662c29d88637c",
    ),
    (
        "longhorn_sharpshooter",
        "Longhorn Sharpshooter",
        "longhorn_sharpshooter",
        "{2}{R}",
        "{3}{R}",
        &["Creature", "Minotaur", "Rogue"],
        &[Keyword::Reach],
        (3, 3),
        "f4011a211260385d1e204d1c5f6ebea890a045dfbd0ce8818e39b3ecd69af4f2",
    ),
    (
        "aloe_alchemist",
        "Aloe Alchemist",
        "aloe_alchemist",
        "{1}{G}",
        "{1}{G}",
        &["Creature", "Plant", "Warlock"],
        &[Keyword::Trample],
        (3, 2),
        "4bd1fa4539521d82b6e6c4287e1450035940ada63f4415a22f0c65ec6da055e8",
    ),
];

/// Assert `actual` equals the typed value `expected` parses to, so omitted defaults don't matter.
fn assert_ron<T>(actual: &T, expected: &str, context: &str)
where
    T: PartialEq + std::fmt::Debug + for<'de> serde::Deserialize<'de>,
{
    let expected: T = ron::from_str(expected).unwrap_or_else(|error| panic!("{context}: {error}"));
    assert_eq!(actual, &expected, "{context}");
}

fn face(id: &str) -> &'static CardFace {
    let &(id, name, face_id, mana_cost, plot_cost, types, keywords, body, _) = CARDS
        .iter()
        .find(|card| card.0 == id)
        .unwrap_or_else(|| panic!("{id} is in the cohort"));
    let face = FaceExpectation {
        id,
        name,
        face_id,
        mana_cost,
        types,
        keywords,
        power_toughness: Some(body),
    }
    .check();
    assert_eq!(
        face.plot_cost.as_ref().map(ToString::to_string).as_deref(),
        Some(plot_cost),
        "{id}"
    );
    face
}

fn one_trigger(id: &str) -> &'static tricerules_cards::primitives::TriggeredAbilityDef {
    let face = face(id);
    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("{id}: one triggered ability");
    };
    assert!(face.activated_abilities.is_empty(), "{id}");
    assert!(face.static_abilities.is_empty(), "{id}");
    ability
}

fn enters_trigger(
    id: &str,
    line: u16,
) -> &'static tricerules_cards::primitives::TriggeredAbilityDef {
    let ability = one_trigger(id);
    assert_eq!(
        ability.trigger,
        TriggerCondition::WhenSelfEntersBattlefield,
        "{id}"
    );
    assert_eq!(ability.source_zone, AbilitySourceZone::Battlefield, "{id}");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![line]),
        "{id}"
    );
    ability
}

#[test]
fn issue_320_plot_cards_map_identity_body_keywords_and_plot_cost() {
    let registry = tricerules_cards::registry::global();
    for &(id, name, ..) in &CARDS {
        assert_eq!(registry.id_for_name(name), Some(id), "{id}");
        let face = face(id);
        assert!(
            face.spell_effect.is_empty() && face.targeting.is_none(),
            "{id}"
        );
        assert!(face.disguise_cost.is_none(), "{id}");
    }
    let djinn = face("djinn_of_fools_fall");
    assert!(djinn.static_abilities.is_empty());
    assert!(djinn.activated_abilities.is_empty());
    assert!(djinn.triggered_abilities.is_empty());
}

#[test]
fn issue_320_plot_cost_round_trips_and_is_rejected_on_lands() {
    const LAND: &str = r#"(id: "plotted_land", name: "Plotted Land",
        face_id: "plotted_land", mana_cost: "", plot_cost: Some("{2}"),
        types: ["Land"])"#;
    let error = tricerules_card_model::CardRegistry::from_chunks_and_tokens(&[LAND], &[])
        .expect_err("a land can't be cast, so it can't be plotted");
    assert!(
        error.to_string().contains("Plot requires a nonland face"),
        "{error}"
    );
    assert_eq!(
        ron::from_str::<TriggerCondition>("WhenSelfBecomesPlotted").expect("deserialize"),
        TriggerCondition::WhenSelfBecomesPlotted
    );
    assert_eq!(
        ron::from_str::<AbilitySourceZone>("Exile").expect("deserialize"),
        AbilitySourceZone::Exile
    );
}

#[test]
fn issue_320_becomes_plotted_triggers_must_function_from_exile_and_only_they_may() {
    const BATTLEFIELD_PLOTTED: &str = r#"(id: "misplaced_plotter", name: "Misplaced Plotter",
        face_id: "misplaced_plotter", mana_cost: "{1}", plot_cost: Some("{1}"),
        types: ["Creature"], power: 1, toughness: 1,
        triggered_abilities: [(ability_id: "triggered_01", presentation: OracleLines([1]),
            trigger: WhenSelfBecomesPlotted, effect: [GainLife(amount: 1)])])"#;
    let error =
        tricerules_card_model::CardRegistry::from_chunks_and_tokens(&[BATTLEFIELD_PLOTTED], &[])
            .expect_err("a becomes-plotted trigger can't function from the battlefield");
    assert!(
        error
            .to_string()
            .contains("a becomes-plotted trigger functions from exile"),
        "{error}"
    );

    const EXILE_ENTERS: &str = r#"(id: "exiled_enterer", name: "Exiled Enterer",
        face_id: "exiled_enterer", mana_cost: "{1}", types: ["Creature"], power: 1, toughness: 1,
        triggered_abilities: [(ability_id: "triggered_01", presentation: OracleLines([1]),
            trigger: WhenSelfEntersBattlefield, source_zone: Exile, effect: [GainLife(amount: 1)])])"#;
    let error = tricerules_card_model::CardRegistry::from_chunks_and_tokens(&[EXILE_ENTERS], &[])
        .expect_err("only a becomes-plotted trigger functions from exile");
    assert!(
        error
            .to_string()
            .contains("an exile triggered ability requires the becomes-plotted trigger"),
        "{error}"
    );

    const EXILE_ACTIVATED: &str = r#"(id: "exiled_activator", name: "Exiled Activator",
        face_id: "exiled_activator", mana_cost: "{1}", types: ["Creature"], power: 1, toughness: 1,
        activated_abilities: [(ability_id: "activated_01", presentation: OracleLines([1]), costs: [Mana("{1}")],
            source_zone: Exile, effect: [GainLife(amount: 1)])])"#;
    let error =
        tricerules_card_model::CardRegistry::from_chunks_and_tokens(&[EXILE_ACTIVATED], &[])
            .expect_err("activated abilities do not function from exile");
    assert!(
        error
            .to_string()
            .contains("activated abilities do not yet function from exile"),
        "{error}"
    );
}

#[test]
fn issue_320_longhorn_sharpshooter_maps_two_damage_when_it_becomes_plotted() {
    let ability = one_trigger("longhorn_sharpshooter");
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfBecomesPlotted);
    assert_eq!(ability.source_zone, AbilitySourceZone::Exile);
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let [SpellEffectKind::DamageTarget { target, .. }] = ability.effect.as_slice() else {
        panic!("one DamageTarget effect");
    };
    assert_eq!(target.kind, TargetKind::AnyTarget);
    assert_ron(
        &ability.effect,
        "[DamageTarget(amount: 2, target: ())]",
        "longhorn",
    );
    let targeting = ability.targeting.as_ref().expect("targeted");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
}

#[test]
fn issue_320_aloe_alchemist_maps_a_targeted_pump_when_it_becomes_plotted() {
    let ability = one_trigger("aloe_alchemist");
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfBecomesPlotted);
    assert_eq!(ability.source_zone, AbilitySourceZone::Exile);
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let [SpellEffectKind::PumpTarget {
        power: 3,
        toughness: 2,
        subject: pumped,
        ..
    }, SpellEffectKind::GrantKeywords {
        subject: granted,
        keywords,
    }] = ability.effect.as_slice()
    else {
        panic!("a pump and a trample grant: {:?}", ability.effect);
    };
    let creature = EffectSubject::Chosen(Box::new(ObjectFilter {
        kind: TargetKind::Creature,
        ..ObjectFilter::default()
    }));
    assert_eq!((pumped, granted), (&creature, &creature));
    assert_eq!(keywords, &[Keyword::Trample]);
    let targeting = ability.targeting.as_ref().expect("targeted");
    assert_eq!(targeting.groups[0].effect_indices, vec![0, 1]);
}

#[test]
fn issue_320_enters_triggers_map_their_printed_effects() {
    assert_ron(
        &enters_trigger("spinewoods_paladin", 2).effect,
        "[GainLife(amount: 3)]",
        "spinewoods_paladin",
    );
    let security = enters_trigger("stagecoach_security", 1);
    assert!(matches!(
        security.effect.as_slice(),
        [
            SpellEffectKind::PumpAll { power: 1, toughness: 1, .. },
            SpellEffectKind::GrantKeywordsAll { keywords, .. },
        ] if keywords == &[Keyword::Vigilance]
    ));

    let coyote = enters_trigger("cunning_coyote", 2);
    let [SpellEffectKind::PumpTarget {
        power: 1,
        toughness: 1,
        subject: pumped,
        ..
    }, SpellEffectKind::GrantKeywords {
        subject: granted,
        keywords,
    }] = coyote.effect.as_slice()
    else {
        panic!("a pump and a haste grant: {:?}", coyote.effect);
    };
    let another_creature_you_control = EffectSubject::Chosen(Box::new(ObjectFilter {
        kind: TargetKind::Creature,
        controller: tricerules_cards::primitives::TargetController::You,
        excluded_objects: vec![TargetObjectExclusion::Source],
        ..ObjectFilter::default()
    }));
    assert_eq!(
        (pumped, granted),
        (&another_creature_you_control, &another_creature_you_control)
    );
    assert_eq!(keywords, &[Keyword::Haste]);

    assert_ron(
        &enters_trigger("irascible_wolverine", 1).effect,
        "[ExileTopWithPlayPermission(player: Controller, duration: ThisTurn)]",
        "irascible_wolverine",
    );
}

#[test]
fn issue_320_intervening_if_enters_triggers_map_their_conditions() {
    for (id, condition, effect) in [
        (
            "beastbond_outcaster",
            "Quantity(count: BattlefieldMaximum(filter: (controllers: Controller, matching: (kind: Creature)), characteristic: Power), min: Some(4))",
            "[Draw(count: 1)]",
        ),
        (
            "rictus_robber",
            "Quantity(count: CreatureDeathsThisTurn, min: Some(1))",
            r#"[CreateTokens(token: "zombie_rogue_ub_2_2", count: 1)]"#,
        ),
        (
            "loan_shark",
            "Quantity(count: SpellsCastThisTurn(players: Relative(Controller)), min: Some(2))",
            "[Draw(count: 1)]",
        ),
    ] {
        let ability = enters_trigger(id, 1);
        assert_ron(&ability.intervening_if, &format!("Some({condition})"), id);
        assert_ron(&ability.effect, effect, id);
    }
    let token = tricerules_cards::registry::global()
        .get("zombie_rogue_ub_2_2")
        .expect("Zombie Rogue token")
        .primary_face();
    assert_eq!(token.types, ["Creature", "Zombie", "Rogue"]);
    assert_eq!((token.power, token.toughness), (Some(2), Some(2)));
}

#[test]
fn issue_320_slickshot_show_off_maps_a_noncreature_cast_pump() {
    let ability = one_trigger("slickshot_show-off");
    assert_ron(
        &ability.trigger,
        "WheneverPlayerCastsSpell(caster: Controller, filter: (card_type: Some(Noncreature)))",
        "slickshot_show-off",
    );
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_ron(
        &ability.effect,
        "[PumpTarget(power: 2, toughness: 0, subject: Source)]",
        "slickshot_show-off",
    );
}

#[test]
fn issue_320_plot_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for &(id, name, face_id, .., expected) in &CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[..4], [id, name, face_id, name], "{id}");
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}
