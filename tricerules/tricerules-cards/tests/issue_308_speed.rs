//! Issues #308 and #307: the speed vocabulary and the reviewed mappings of the cards that use it.
//! "Max speed — [ability]" (CR 702.178a) is one condition on one ability, placed where that kind
//! of ability already takes its conditions.
use tricerules_cards::primitives::{
    Amount, ConditionPlayerSet, CountExpression, DrawReplacementCondition, GameCondition,
    LifeAmount, PlayerPredicate, PlayerQuantifier, PlayerRecipient, RelativePlayerSet,
    SpellEffectKind, StaticAbilityDef, TriggerCondition,
};
use tricerules_cards::speed::{inherent_speed_ability, MAX_SPEED, SPEED_RULE_ID, SPEED_RULE_NAME};
use tricerules_cards::{AbilityPresentation, AbilitySourceZone, CardFace, EffectContext, Keyword};

/// Where a card's max speed ability is authored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Max {
    None,
    Static,
    Triggered,
    Activated,
}

type Row = (
    &'static str,
    &'static str,
    &'static str,
    Option<(i32, i32)>,
    Max,
);

const CARDS: [Row; 32] = [
    (
        "glitch_ghost_surveyor",
        "Glitch Ghost Surveyor",
        "{2}{U}",
        Some((2, 2)),
        Max::Activated,
    ),
    (
        "goblin_surveyor",
        "Goblin Surveyor",
        "{2}{R}",
        Some((3, 2)),
        Max::Activated,
    ),
    (
        "leonin_surveyor",
        "Leonin Surveyor",
        "{1}{W}",
        Some((2, 2)),
        Max::Activated,
    ),
    (
        "loxodon_surveyor",
        "Loxodon Surveyor",
        "{2}{G}",
        Some((3, 3)),
        Max::Activated,
    ),
    (
        "mutant_surveyor",
        "Mutant Surveyor",
        "{2}{B}",
        Some((2, 3)),
        Max::Activated,
    ),
    (
        "walking_sarcophagus",
        "Walking Sarcophagus",
        "{2}",
        Some((2, 1)),
        Max::Static,
    ),
    (
        "nesting_bot",
        "Nesting Bot",
        "{W}",
        Some((1, 1)),
        Max::Static,
    ),
    (
        "swiftwing_assailant",
        "Swiftwing Assailant",
        "{3}{W}",
        Some((3, 3)),
        Max::Static,
    ),
    (
        "burnout_bashtronaut",
        "Burnout Bashtronaut",
        "{R}",
        Some((1, 1)),
        Max::Static,
    ),
    (
        "streaking_oilgorger",
        "Streaking Oilgorger",
        "{4}{B}",
        Some((3, 3)),
        Max::Static,
    ),
    (
        "gastal_thrillseeker",
        "Gastal Thrillseeker",
        "{B}{R}",
        Some((2, 3)),
        Max::Static,
    ),
    (
        "gastal_raider",
        "Gastal Raider",
        "{2}{B}",
        Some((2, 1)),
        Max::Static,
    ),
    (
        "gas_guzzler",
        "Gas Guzzler",
        "{B}",
        Some((2, 1)),
        Max::Activated,
    ),
    (
        "embalmed_ascendant",
        "Embalmed Ascendant",
        "{1}{W}{B}",
        Some((1, 2)),
        Max::Triggered,
    ),
    (
        "risen_necroregent",
        "Risen Necroregent",
        "{4}{B}",
        Some((5, 4)),
        Max::Triggered,
    ),
    (
        "pride_of_the_road",
        "Pride of the Road",
        "{3}{W}",
        Some((2, 5)),
        Max::Triggered,
    ),
    (
        "endrider_catalyzer",
        "Endrider Catalyzer",
        "{1}{R}",
        Some((3, 1)),
        Max::Activated,
    ),
    (
        "endrider_spikespitter",
        "Endrider Spikespitter",
        "{3}{R}",
        Some((3, 4)),
        Max::Triggered,
    ),
    (
        "muraganda_raceway",
        "Muraganda Raceway",
        "",
        None,
        Max::Activated,
    ),
    (
        "avishkar_raceway",
        "Avishkar Raceway",
        "",
        None,
        Max::Activated,
    ),
    (
        "amonkhet_raceway",
        "Amonkhet Raceway",
        "",
        None,
        Max::Activated,
    ),
    (
        "starting_column",
        "Starting Column",
        "{3}",
        None,
        Max::Activated,
    ),
    (
        "aether_syphon",
        "Aether Syphon",
        "{1}{U}{U}",
        None,
        Max::Triggered,
    ),
    (
        "racers_scoreboard",
        "Racers' Scoreboard",
        "{4}",
        None,
        Max::Static,
    ),
    (
        "kickoff_celebrations",
        "Kickoff Celebrations",
        "{1}{R}",
        None,
        Max::Activated,
    ),
    (
        "hour_of_victory",
        "Hour of Victory",
        "{2}{B}",
        None,
        Max::Activated,
    ),
    (
        "perilous_snare",
        "Perilous Snare",
        "{2}{W}",
        None,
        Max::Activated,
    ),
    (
        "the_speed_demon",
        "The Speed Demon",
        "{3}{B}{B}",
        Some((5, 5)),
        Max::None,
    ),
    (
        "zahur,_glorys_past",
        "Zahur, Glory's Past",
        "{W}{B}",
        Some((3, 2)),
        Max::Triggered,
    ),
    (
        "hazoret,_godseeker",
        "Hazoret, Godseeker",
        "{1}{R}",
        Some((5, 3)),
        Max::None,
    ),
    (
        "outpace_oblivion",
        "Outpace Oblivion",
        "{2}{R}",
        None,
        Max::None,
    ),
    (
        "vnwxt,_verbose_host",
        "Vnwxt, Verbose Host",
        "{1}{U}",
        Some((0, 4)),
        Max::Static,
    ),
];

fn max_speed() -> GameCondition {
    GameCondition::ForPlayers {
        players: ConditionPlayerSet::Relative(RelativePlayerSet::Controller),
        quantifier: PlayerQuantifier::Any,
        predicate: PlayerPredicate::HasMaxSpeed,
    }
}

fn face(id: &str) -> &'static CardFace {
    tricerules_cards::registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}"))
        .primary_face()
}

fn with_max_speed(condition: &Option<GameCondition>) -> bool {
    condition.as_ref() == Some(&max_speed())
}

#[test]
fn issue_308_cards_map_identity_and_put_max_speed_on_the_printed_ability() {
    let registry = tricerules_cards::registry::global();
    for (id, name, cost, pt, max) in CARDS {
        assert_eq!(registry.id_for_name(name), Some(id));
        let card = registry.get(id).unwrap();
        assert_eq!(card.faces.len(), 1, "{id}");
        let face = card.primary_face();
        assert_eq!(face.mana_cost.to_string(), cost, "{id}");
        assert_eq!(
            (face.power, face.toughness),
            (pt.map(|pt| pt.0), pt.map(|pt| pt.1)),
            "{id}"
        );
        assert!(face.keywords.contains(&Keyword::StartYourEngines), "{id}");

        let statics: Vec<_> = face
            .static_abilities
            .iter()
            .filter(|ability| {
                with_max_speed(&ability.condition)
                    || matches!(
                        &ability.definition,
                        StaticAbilityDef::ConditionalSelfModifier { condition, .. }
                            if *condition == max_speed()
                    )
            })
            .map(|ability| &ability.presentation)
            .collect();
        let triggered: Vec<_> = face
            .triggered_abilities
            .iter()
            .filter(|ability| with_max_speed(&ability.while_condition))
            .map(|ability| &ability.presentation)
            .collect();
        let activated: Vec<_> = face
            .activated_abilities
            .iter()
            .filter(|ability| ability.conditions == [max_speed()])
            .map(|ability| &ability.presentation)
            .collect();
        let expected = |kind| usize::from(max == kind);
        assert_eq!(statics.len(), expected(Max::Static), "{id}");
        assert_eq!(triggered.len(), expected(Max::Triggered), "{id}");
        assert_eq!(activated.len(), expected(Max::Activated), "{id}");
        // The max speed ability is always the last printed line.
        let last = [
            face.static_abilities
                .iter()
                .map(|a| &a.presentation)
                .collect::<Vec<_>>(),
            face.triggered_abilities
                .iter()
                .map(|a| &a.presentation)
                .collect(),
            face.activated_abilities
                .iter()
                .map(|a| &a.presentation)
                .collect(),
        ]
        .concat()
        .into_iter()
        .map(|presentation| match presentation {
            AbilityPresentation::OracleLines(lines) => lines[0],
            other => panic!("{id}: {other:?}"),
        })
        .max()
        .unwrap();
        for presentation in statics.into_iter().chain(triggered).chain(activated) {
            assert_eq!(
                presentation,
                &AbilityPresentation::OracleLines(vec![last]),
                "{id}"
            );
        }
    }
}

#[test]
fn issue_307_surveyor_max_speed_abilities_function_from_the_graveyard() {
    for (id, name, ..) in CARDS {
        let from_graveyard = face(id)
            .activated_abilities
            .iter()
            .filter(|ability| ability.source_zone == AbilitySourceZone::Graveyard)
            .count();
        assert_eq!(
            from_graveyard,
            usize::from(name.ends_with("Surveyor")),
            "{id}"
        );
    }
}

#[test]
fn issue_308_speed_values_and_the_missing_max_speed_player_are_typed() {
    let speed = || Amount::Count(CountExpression::ControllerSpeed);
    assert_eq!(
        face("the_speed_demon").triggered_abilities[0].effect,
        [
            SpellEffectKind::Draw {
                count: speed(),
                who: PlayerRecipient::Controller
            },
            SpellEffectKind::LoseLife {
                amount: LifeAmount::Amount(Box::new(speed())),
                who: PlayerRecipient::Controller
            },
        ]
    );
    let burn = &face("outpace_oblivion").activated_abilities[0].effect;
    assert_eq!(
        burn.as_slice(),
        [SpellEffectKind::DamagePlayer {
            amount: Amount::Fixed(2),
            who: PlayerRecipient::EachPlayerWho {
                players: RelativePlayerSet::All,
                predicate: PlayerPredicate::LacksMaxSpeed
            }
        }]
    );
    assert!(burn[0].validate(EffectContext::Ability).is_ok());
    let StaticAbilityDef::SelfCombatRestriction {
        restriction,
        condition: Some(GameCondition::Quantity { max: Some(3), .. }),
    } = &face("hazoret,_godseeker").static_abilities[0].definition
    else {
        panic!("Hazoret can't attack or block below speed 4");
    };
    assert!(restriction.cant_attack && restriction.cant_block);
    assert!(matches!(
        face("vnwxt,_verbose_host").static_abilities[1].definition,
        StaticAbilityDef::DoubleControllerDraws {
            condition: DrawReplacementCondition::Always
        }
    ));
}

#[test]
fn issue_308_the_inherent_ability_belongs_to_the_rules() {
    let ability = inherent_speed_ability();
    assert_eq!(ability.trigger, TriggerCondition::InherentSpeed);
    assert_eq!(ability.max_triggers_per_turn, Some(1));
    assert_eq!(MAX_SPEED, 4);
    assert!(matches!(
        ability.intervening_if,
        Some(GameCondition::Quantity { max: Some(3), .. })
    ));
    // Loaded beside the tokens so the stack can present it, but never as a card for a deck.
    let registry = tricerules_cards::registry::global();
    assert_eq!(registry.id_for_name(SPEED_RULE_NAME), None);
    assert!(registry.get(SPEED_RULE_ID).is_some());
    let card = r#"(
        id: "fake", name: "Fake", face_id: "fake", types: ["Enchantment"],
        triggered_abilities: [(
            ability_id: "triggered_01", presentation: Fallback,
            trigger: InherentSpeed, effect: [Draw(count: 1)],
        )],
    )"#;
    let error = match tricerules_cards::registry::from_authoring_draft(card) {
        Ok(_) => panic!("no card may author the rules' own trigger"),
        Err(error) => error.to_string(),
    };
    assert!(error.contains("belongs to a player"), "{error}");
}

#[test]
fn issue_308_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, ..) in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[1], name, "{id}");
        assert_eq!(fields[2], id.replace(',', ""), "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
    }
}
