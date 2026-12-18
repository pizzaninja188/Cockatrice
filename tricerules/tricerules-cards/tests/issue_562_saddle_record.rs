//! Issue #562: the turn record of creatures that saddled a Mount or crewed a Vehicle (CR
//! 702.171c, 702.122b-c), "becomes saddled" triggers (CR 702.171b), "saddles a Mount or crews a
//! Vehicle" triggers on the paying creature, and Kolodin, Triumph Caster.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    Amount, EffectSubject, GameCondition, ObjectFilter, SpellEffectKind, TargetKind,
    TriggerCondition,
};
use tricerules_cards::{
    AbilityPresentation, ActivatedKeyword, CardFace, CardRegistry, CounterKind, Keyword,
};

const SADDLE_OR_CREW: [ActivatedKeyword; 2] = [ActivatedKeyword::Saddle, ActivatedKeyword::Crew];

fn saddle_ability(face: &CardFace, line: u16) {
    let [saddle] = face.activated_abilities.as_slice() else {
        panic!("{}: one activated ability", face.face_id.as_str());
    };
    assert_eq!(saddle.keyword, Some(ActivatedKeyword::Saddle));
    assert!(ActivatedKeyword::Saddle.matches_expanded_form(saddle));
    assert_eq!(
        saddle.presentation,
        AbilityPresentation::OracleLines(vec![line])
    );
}

fn your_main_phase_trigger(face: &CardFace) -> &[SpellEffectKind] {
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("{}: one trigger", face.face_id.as_str());
    };
    assert_eq!(
        trigger.trigger,
        TriggerCondition::WheneverSelfTappedForKeywordCost {
            keywords: SADDLE_OR_CREW.to_vec(),
        }
    );
    // "during your main phase" qualifies the trigger event (CR 603.2), not an intervening if.
    assert!(matches!(
        trigger.while_condition.as_ref(),
        Some(GameCondition::AllOf(conditions)) if conditions.len() == 2
    ));
    assert!(trigger.intervening_if.is_none() && trigger.targeting.is_none());
    &trigger.effect
}

#[test]
fn issue_562_giant_beaver_targets_a_creature_that_saddled_it_this_turn() {
    let face = FaceExpectation {
        id: "giant_beaver",
        name: "Giant Beaver",
        face_id: "giant_beaver",
        mana_cost: "{3}{G}",
        types: &["Creature", "Beaver", "Mount"],
        keywords: &[Keyword::Vigilance],
        power_toughness: Some((4, 4)),
    }
    .check();
    saddle_ability(face, 3);
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("one attack trigger");
    };
    assert!(trigger.while_condition.is_some() && trigger.intervening_if.is_none());
    let [SpellEffectKind::PutCounters {
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        subject: EffectSubject::Chosen(target),
        ..
    }] = trigger.effect.as_slice()
    else {
        panic!("a +1/+1 counter on the chosen saddler");
    };
    assert_eq!(
        **target,
        ObjectFilter {
            kind: TargetKind::Creature,
            tapped_for_source_keyword: Some(ActivatedKeyword::Saddle),
            ..ObjectFilter::default()
        }
    );
    let groups = &trigger.targeting.as_ref().expect("targets").groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
}

#[test]
fn issue_562_stubborn_burrowfiend_triggers_the_first_time_it_becomes_saddled_each_turn() {
    let face = FaceExpectation {
        id: "stubborn_burrowfiend",
        name: "Stubborn Burrowfiend",
        face_id: "stubborn_burrowfiend",
        mana_cost: "{1}{G}",
        types: &["Creature", "Badger", "Beast", "Mount"],
        keywords: &[],
        power_toughness: Some((2, 2)),
    }
    .check();
    saddle_ability(face, 2);
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("one trigger");
    };
    assert_eq!(
        trigger.trigger,
        TriggerCondition::WheneverSelfBecomesSaddled {
            first_time_each_turn: true
        }
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [
            SpellEffectKind::Mill { .. },
            SpellEffectKind::PumpTarget {
                power: 0,
                toughness: 0,
                subject: EffectSubject::Source,
                scale: Some(_),
            },
        ]
    ));
}

#[test]
fn issue_562_canyon_vaulter_and_reckless_velocitaur_affect_what_they_saddle_or_crew() {
    let vaulter = FaceExpectation {
        id: "canyon_vaulter",
        name: "Canyon Vaulter",
        face_id: "canyon_vaulter",
        mana_cost: "{1}{W}",
        types: &["Creature", "Kor", "Pilot"],
        keywords: &[],
        power_toughness: Some((3, 1)),
    }
    .check();
    assert_eq!(
        your_main_phase_trigger(vaulter),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::TriggerObject,
            keywords: vec![Keyword::Flying],
        }]
    );

    let velocitaur = FaceExpectation {
        id: "reckless_velocitaur",
        name: "Reckless Velocitaur",
        face_id: "reckless_velocitaur",
        mana_cost: "{3}{R}",
        types: &["Creature", "Minotaur", "Pilot"],
        keywords: &[],
        power_toughness: Some((3, 3)),
    }
    .check();
    assert_eq!(
        your_main_phase_trigger(velocitaur),
        [
            SpellEffectKind::PumpTarget {
                power: 2,
                toughness: 0,
                subject: EffectSubject::TriggerObject,
                scale: None,
            },
            SpellEffectKind::GrantKeywords {
                subject: EffectSubject::TriggerObject,
                keywords: vec![Keyword::Trample],
            },
        ]
    );
}

#[test]
fn issue_562_kolodin_hastes_saddles_and_animates_what_enters_under_your_control() {
    let face = FaceExpectation {
        id: "kolodin,_triumph_caster",
        name: "Kolodin, Triumph Caster",
        face_id: "kolodin_triumph_caster",
        mana_cost: "{R}{W}",
        types: &["Creature", "Human", "Pilot"],
        keywords: &[],
        power_toughness: Some((2, 3)),
    }
    .check();
    assert_eq!(face.supertypes, ["Legendary"]);
    assert_eq!(face.static_abilities.len(), 1);
    let [saddle, animate] = face.triggered_abilities.as_slice() else {
        panic!("two entry observers");
    };
    for (ability, subtype) in [(saddle, "Mount"), (animate, "Vehicle")] {
        assert!(matches!(
            &ability.trigger,
            TriggerCondition::WheneverPermanentEntersBattlefield { filter, .. }
                if filter.required_subtypes == [subtype]
        ));
    }
    assert_eq!(
        saddle.effect,
        [SpellEffectKind::BecomeSaddled {
            subject: EffectSubject::TriggerObject
        }]
    );
    assert!(matches!(
        animate.effect.as_slice(),
        [SpellEffectKind::AddTypes {
            subject: EffectSubject::TriggerObject,
            ..
        }]
    ));
}

/// Every Saddle and Crew ability must carry its keyword marker: the payer record (CR 702.171c,
/// 702.122b-c) is written only for marked abilities, so an unmarked expanded form would silently
/// never record its saddlers or crew.
#[test]
fn issue_562_every_saddle_and_crew_ability_is_marked() {
    let mut marked = 0;
    for definition in tricerules_cards::registry::global().definitions() {
        for face in definition.faces_iter() {
            for ability in &face.activated_abilities {
                for keyword in SADDLE_OR_CREW {
                    if keyword.matches_expanded_form(ability) {
                        assert_eq!(
                            ability.keyword,
                            Some(keyword),
                            "{} {} is an unmarked {}",
                            definition.id,
                            ability.ability_id.as_str(),
                            keyword.label()
                        );
                        marked += 1;
                    }
                }
            }
        }
    }
    assert!(marked >= 49, "found {marked} Saddle and Crew abilities");
}

const SADDLE_ABILITY: &str = r#"(ability_id: "saddle", keyword: Some(Saddle), presentation: Fallback, costs: [TapPermanents(constraint: AggregateMinimum(minimum: 1, contribution: CurrentPower), filter: (kind: Creature, controller: You), exclude_source: true)], effect: [BecomeSaddled(subject: Source)], timing: SorcerySpeed)"#;

fn mount(activated: &str, triggered: &str) -> String {
    format!(
        r#"(id: "keyword_fixture", name: "Keyword fixture", face_id: "keyword_fixture", types: ["Creature", "Mount"], power: 1, toughness: 1, activated_abilities: [{activated}], triggered_abilities: [{triggered}])"#
    )
}

fn reject(raw: &str, reason: &str) {
    let error = CardRegistry::from_chunks_and_tokens(&[raw], &[])
        .unwrap_err()
        .to_string();
    assert!(error.contains(reason), "{error}");
}

#[test]
fn issue_562_keyword_markers_must_match_the_expanded_form() {
    CardRegistry::from_chunks_and_tokens(&[&mount(SADDLE_ABILITY, "")], &[])
        .expect("Saddle 1 registers");
    let reason = "keyword ability must be exactly one";
    reject(
        &mount(&SADDLE_ABILITY.replace("SorcerySpeed", "Normal"), ""),
        reason,
    );
    reject(
        &mount(&SADDLE_ABILITY.replace("Some(Saddle)", "Some(Crew)"), ""),
        reason,
    );
    reject(
        &mount(
            &SADDLE_ABILITY.replace("controller: You", "controller: Any"),
            "",
        ),
        reason,
    );
    reject(
        &mount(
            &SADDLE_ABILITY.replace("exclude_source: true", "exclude_source: false"),
            "",
        ),
        reason,
    );
}

#[test]
fn issue_562_payer_filters_need_a_source_identified_selection() {
    let mass = r#"(ability_id: "mass", presentation: Fallback, trigger: WheneverSelfAttacks(minimum_other_attackers: 0), effect: [DestroyAll(kind: (kind: Creature, tapped_for_source_keyword: Some(Saddle)))])"#;
    reject(&mount(SADDLE_ABILITY, mass), "tapped_for_source_keyword");

    let land_target = r#"(ability_id: "target", presentation: Fallback, trigger: WheneverSelfAttacks(minimum_other_attackers: 0), effect: [DamageTarget(amount: 1, target: (kind: AnyTarget, tapped_for_source_keyword: Some(Saddle)))], targeting: Some((groups: [(min: 1, max: 1, prompt: "Choose any target", effect_indices: [0])])))"#;
    reject(&mount(SADDLE_ABILITY, land_target), "keyword-payer filter");

    let repeated = r#"(ability_id: "pilot", presentation: Fallback, trigger: WheneverSelfTappedForKeywordCost(keywords: [Crew, Crew]), effect: [Draw(count: 1)])"#;
    reject(
        &mount(SADDLE_ABILITY, repeated),
        "WheneverSelfTappedForKeywordCost needs distinct keywords",
    );
}

#[test]
fn issue_562_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, face_id) in [
        ("canyon_vaulter", "Canyon Vaulter", "canyon_vaulter"),
        ("giant_beaver", "Giant Beaver", "giant_beaver"),
        (
            "kolodin,_triumph_caster",
            "Kolodin, Triumph Caster",
            "kolodin_triumph_caster",
        ),
        (
            "reckless_velocitaur",
            "Reckless Velocitaur",
            "reckless_velocitaur",
        ),
        (
            "stubborn_burrowfiend",
            "Stubborn Burrowfiend",
            "stubborn_burrowfiend",
        ),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[..4], [id, name, face_id, name], "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
    }
}
