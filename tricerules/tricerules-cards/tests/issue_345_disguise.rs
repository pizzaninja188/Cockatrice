//! Issue #345: `CardFace::disguise_cost` (CR 702.168), `TriggerCondition::WhenSelfTurnedFaceUp`
//! (CR 708.8), the rules-owned face-down ward {2} definition, and the first disguise cards.
//! Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    CombatRestriction, EffectSubject, InstructionKind, ObjectFilter, PowerComparison,
    SpellEffectKind, StaticAbilityDef, TargetKind, TargetObjectExclusion, TriggerCondition,
};
use tricerules_cards::{AbilityPresentation, CardFace, Keyword};

/// (id, name, face id, mana cost, disguise cost, types, keywords, power/toughness, fingerprint)
type DisguiseCard = (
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

const CARDS: [DisguiseCard; 8] = [
    (
        "riftburst_hellion",
        "Riftburst Hellion",
        "riftburst_hellion",
        "{5}{R}{G}",
        "{4}{R/G}{R/G}",
        &["Creature", "Hellion"],
        &[Keyword::Reach],
        (6, 7),
        "fa7eb233cfa94caf658dd82cf72670800ec917aff7a08f23eb43753c85f7911f",
    ),
    (
        "bolrac-clan_basher",
        "Bolrac-Clan Basher",
        "bolrac_clan_basher",
        "{4}{R}{R}",
        "{3}{R}{R}",
        &["Creature", "Cyclops", "Warrior"],
        &[Keyword::DoubleStrike, Keyword::Trample],
        (3, 2),
        "9d6b0baf85adc2e69d44234171c922f9bca2afa96d833c3772a6491aef40c1d6",
    ),
    (
        "defenestrated_phantom",
        "Defenestrated Phantom",
        "defenestrated_phantom",
        "{4}{W}{W}",
        "{4}{W}",
        &["Creature", "Spirit"],
        &[Keyword::Flying],
        (4, 3),
        "32fba67dc6ce89c8520bbdcacc56ce91613937dff78188e8fde6254fb4ded3ba",
    ),
    (
        "dog_walker",
        "Dog Walker",
        "dog_walker",
        "{R}{W}",
        "{R/W}{R/W}",
        &["Creature", "Human", "Citizen"],
        &[Keyword::Vigilance],
        (3, 1),
        "b19a012d328b1be08d65e10ab6f94964ff1aa6424e6ef42d8e7e736328b3114c",
    ),
    (
        "alley_assailant",
        "Alley Assailant",
        "alley_assailant",
        "{2}{B}",
        "{4}{B}{B}",
        &["Creature", "Vampire", "Rogue"],
        &[],
        (3, 3),
        "871de5c21aebf6911de8b114053f3d44b8f0fd76b1b4cc34776fb4e74515172d",
    ),
    (
        "nightdrinker_moroii",
        "Nightdrinker Moroii",
        "nightdrinker_moroii",
        "{3}{B}",
        "{B}{B}",
        &["Creature", "Vampire"],
        &[Keyword::Flying],
        (4, 2),
        "130d68cbf3d3d0effee4806df244ca6733e70ab9abb2a4fd2717560dc63e996a",
    ),
    (
        "exit_specialist",
        "Exit Specialist",
        "exit_specialist",
        "{1}{U}",
        "{1}{U}",
        &["Creature", "Human", "Detective"],
        &[],
        (2, 1),
        "ecf5e3d2b063380a48afc6925f7633fa8698b04dd1b0851eea4ff4f5bd67c95c",
    ),
    (
        "museum_nightwatch",
        "Museum Nightwatch",
        "museum_nightwatch",
        "{3}{W}",
        "{1}{W}",
        &["Creature", "Centaur", "Soldier"],
        &[],
        (3, 2),
        "0c93179f7b7f0dc11d72f697753cffbe47e0f88a8ea1587ce9edefdfd19406f7",
    ),
];

fn face(id: &str) -> &'static CardFace {
    let &(id, name, face_id, mana_cost, disguise_cost, types, keywords, body, _) = CARDS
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
        face.disguise_cost
            .as_ref()
            .map(ToString::to_string)
            .as_deref(),
        Some(disguise_cost),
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
    ability
}

#[test]
fn issue_345_disguise_cards_map_identity_body_keywords_and_disguise_cost() {
    let registry = tricerules_cards::registry::global();
    for &(id, name, ..) in &CARDS {
        assert_eq!(registry.id_for_name(name), Some(id), "{id}");
        let face = face(id);
        assert!(
            face.spell_effect.is_empty() && face.targeting.is_none(),
            "{id}"
        );
    }
    for id in [
        "riftburst_hellion",
        "bolrac-clan_basher",
        "defenestrated_phantom",
    ] {
        let face = face(id);
        assert!(face.static_abilities.is_empty(), "{id}");
        assert!(face.activated_abilities.is_empty(), "{id}");
        assert!(face.triggered_abilities.is_empty(), "{id}");
    }
}

#[test]
fn issue_345_disguise_cost_round_trips_and_is_rejected_off_single_face_permanents() {
    const SORCERY: &str = r#"(id: "disguised_sorcery", name: "Disguised Sorcery",
        face_id: "disguised_sorcery", mana_cost: "{1}", disguise_cost: Some("{2}"),
        types: ["Sorcery"], spell_effect: [Draw(count: 1)])"#;
    let error = tricerules_card_model::CardRegistry::from_chunks_and_tokens(&[SORCERY], &[])
        .expect_err("a nonpermanent card has no face-down cast");
    assert!(
        error
            .to_string()
            .contains("Disguise requires a single-face permanent card"),
        "{error}"
    );
    assert_eq!(
        ron::from_str::<TriggerCondition>("WhenSelfTurnedFaceUp").expect("deserialize"),
        TriggerCondition::WhenSelfTurnedFaceUp
    );
}

#[test]
fn issue_345_face_down_ward_definition_is_rules_owned_ward_two() {
    let registry = tricerules_cards::registry::global();
    let id = tricerules_card_model::face_down::FACE_DOWN_WARD_2_ID;
    assert!(registry.is_token(id), "never a deck card");
    let face = registry
        .get(id)
        .expect("face-down ward definition")
        .primary_face();
    assert_eq!((face.power, face.toughness), (Some(2), Some(2)));
    let [ward] = face.triggered_abilities.as_slice() else {
        panic!("one ward ability");
    };
    assert_eq!(
        ron::to_string(&ward.trigger).expect("trigger"),
        "WheneverSelfBecomesTarget(source:SpellOrAbility,source_controller:Opponent)"
    );
    let program = ward.program.as_ref().expect("ward Program");
    let [step] = program.body.steps.as_slice() else {
        panic!("one instruction");
    };
    let InstructionKind::Perform(effect) = &step.kind else {
        panic!("a Perform step");
    };
    assert_eq!(
        ron::to_string(effect.as_ref()).expect("effect"),
        r#"CounterTriggeringStackObjectUnlessPays(cost:Mana("{2}"))"#
    );
}

#[test]
fn issue_345_dog_walker_maps_two_tapped_dogs_when_turned_face_up() {
    let ability = one_trigger("dog_walker");
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfTurnedFaceUp);
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        ron::to_string(&ability.effect).expect("effect"),
        r#"[CreateTokens(token:"dog_w_1_1",count:2,who:Controller,tapped:true,sacrifice_timing:None)]"#
    );
    assert!(face("dog_walker").static_abilities.is_empty());
}

#[test]
fn issue_345_alley_assailant_maps_enters_tapped_and_a_face_up_drain() {
    let face = face("alley_assailant");
    let [entry] = face.static_abilities.as_slice() else {
        panic!("one static ability");
    };
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        entry.definition,
        StaticAbilityDef::EntersTapped { .. }
    ));
    let ability = one_trigger("alley_assailant");
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfTurnedFaceUp);
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::DrainTarget { amount: 3, target }]
            if target.kind == TargetKind::OpponentPlayer
    ));
}

#[test]
fn issue_345_nightdrinker_moroii_maps_an_enters_life_loss() {
    let ability = one_trigger("nightdrinker_moroii");
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ron::to_string(&ability.effect).expect("effect"),
        "[LoseLife(amount:Fixed(3),who:Controller)]"
    );
}

#[test]
fn issue_345_exit_specialist_maps_evasion_and_another_target_bounce() {
    let face = face("exit_specialist");
    let [restriction] = face.static_abilities.as_slice() else {
        panic!("one static ability");
    };
    assert_eq!(
        restriction.definition,
        StaticAbilityDef::SelfCombatRestriction {
            restriction: CombatRestriction {
                cant_be_blocked_by: vec![ObjectFilter {
                    kind: TargetKind::Creature,
                    power: Some(PowerComparison::AtLeast(3)),
                    ..ObjectFilter::default()
                }],
                ..CombatRestriction::default()
            },
            condition: None,
        }
    );
    let ability = one_trigger("exit_specialist");
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfTurnedFaceUp);
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        ability.effect,
        vec![SpellEffectKind::ReturnToOwnersHand {
            subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                kind: TargetKind::Creature,
                excluded_objects: vec![TargetObjectExclusion::Source],
                ..ObjectFilter::default()
            })),
        }]
    );
    let targeting = ability.targeting.as_ref().expect("targeted");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
}

#[test]
fn issue_345_museum_nightwatch_maps_a_detective_when_it_dies() {
    let ability = one_trigger("museum_nightwatch");
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfDies);
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        ron::to_string(&ability.effect).expect("effect"),
        r#"[CreateTokens(token:"detective_wu_2_2",count:1,who:Controller,tapped:false,sacrifice_timing:None)]"#
    );
}

#[test]
fn issue_345_disguise_fingerprints_match_the_pinned_oracle_text() {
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
