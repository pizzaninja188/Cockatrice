//! Issues #308 and #307: the speed vocabulary and the reviewed mappings of the cards that use it.
//! "Max speed — [ability]" (CR 702.178a) is one condition on one ability, placed where that kind
//! of ability already takes its conditions.
use tricerules_cards::primitives::{
    Amount, CountExpression, DrawReplacementCondition, GameCondition, LifeAmount, PlayerPredicate,
    PlayerRecipient, RelativePlayerSet, SpellEffectKind, StaticAbilityDef, TriggerCondition,
};
use tricerules_cards::speed::{inherent_speed_ability, MAX_SPEED, SPEED_RULE_ID, SPEED_RULE_NAME};
use tricerules_cards::{CardFace, EffectContext};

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

fn face(id: &str) -> &'static CardFace {
    tricerules_cards::registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}"))
        .primary_face()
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

fn draft_error(face: &str) -> Option<String> {
    let card = format!(r#"(id: "draft", name: "Draft", face_id: "draft", {face})"#);
    tricerules_cards::registry::from_authoring_draft(&card)
        .err()
        .map(|error| error.to_string())
}

/// The primitives added for the last five cards accept their printed shape and reject the ones
/// the engine could not carry out.
#[test]
fn issue_308_new_primitives_reject_shapes_without_a_runtime_meaning() {
    let static_card = |types: &str, definition: &str| {
        format!(
            r#"mana_cost: "{{1}}", types: [{types}], static_abilities: [(
                ability_id: "static_01", presentation: Fallback, definition: {definition})]"#
        )
    };
    let modify = |modification: &str| {
        static_card(
            r#""Enchantment""#,
            &format!("ModifyDamage(sources: SourceYouControl, modification: {modification})"),
        )
    };
    let mana = |count: &str| {
        format!(
            r#"mana_cost: "{{1}}", types: ["Artifact"], activated_abilities: [(
                ability_id: "activated_01", presentation: Fallback, costs: [Tap],
                effect: [ProduceManaForEach(count: {count}, options: [(r: 1)])])]"#
        )
    };
    let copy = |controller: &str| {
        format!(
            r#"mana_cost: "{{1}}", types: ["Instant"],
                spell_effect: [CopyTargetSpell(spell_filter: (controller: {controller}))]"#
        )
    };
    let must_attack = |steps: &str| {
        format!(
            r#"mana_cost: "{{1}}", types: ["Enchantment"], triggered_abilities: [(
                ability_id: "triggered_01", presentation: Fallback, trigger: AtBeginningOfCombat(),
                program: Some((body: (steps: [{steps}]))))]"#
        )
    };
    let search = |count: &str| {
        format!(
            r#"mana_cost: "{{1}}", types: ["Sorcery"],
                spell_effect: [SearchLibrary(count: {count})]"#
        )
    };
    let flat = |scope: &str, rule: &str| {
        format!(
            r#"mana_cost: "{{1}}", types: ["Creature"], power: 1, toughness: 1,
                triggered_abilities: [(
                    ability_id: "triggered_01", presentation: Fallback,
                    trigger: AtBeginningOfCombat(),
                    effect: [ApplyCombatRestriction(scope: {scope}, restriction: ({rule}: true))])]"#
        )
    };
    let restriction = r#"kind: Perform(ApplyCombatRestriction(
        scope: CreatedTokens, restriction: (must_attack: true), duration: UntilEndOfCombat))"#;
    let tokens = r#"(id: "make", bind: ["made"], kind: Perform(CreateTokens(token: "goblin_r_1_1", count: 1)))"#;

    for (accepted, rejected) in [
        (modify("Plus(1)"), modify("Plus(0)")),
        (
            static_card(r#""Enchantment""#, "MayCastSelfFromGraveyard"),
            static_card(r#""Land""#, "MayCastSelfFromGraveyard"),
        ),
        (
            mana("SourceCounterCount(counter: Charge)"),
            mana("CreatureDeathsThisTurn"),
        ),
        (copy("You"), copy("DefendingPlayer")),
        (
            search("Count(ControllerSpeed)"),
            search("Count(AttachedObjectCounterCount)"),
        ),
        (
            search("Conditional(condition: ActivePlayer(players: Controller), when_true: 2, otherwise: 1)"),
            search("EventCount"),
        ),
        (
            must_attack(&format!(
                r#"{tokens}, (id: "go", input: Some("made"), {restriction})"#
            )),
            must_attack(&format!(r#"{tokens}, (id: "go", {restriction})"#)),
        ),
        (
            flat("Source", "cant_be_blocked"),
            flat("CreatedTokens", "must_attack"),
        ),
    ] {
        assert_eq!(draft_error(&accepted), None, "{accepted}");
        assert!(draft_error(&rejected).is_some(), "{rejected}");
    }
}
