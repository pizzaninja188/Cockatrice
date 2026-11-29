//! Registry conformance for the issue #418 reviewed direct-RON cards Hexing Squelcher and
//! Purging Stormbrood // Absorb Essence.
//!
//! Both print `Ward—Pay 2 life.` Exact Scryfall records were checked 2026-11-29 against the
//! pinned snapshot; Hexing Squelcher's only ruling concerns can't-be-countered spells still being
//! legal counterspell targets, and Purging Stormbrood's rulings are the general Omen rulings.
//! CR 702.21a (ward), 118.12 (unless costs), 119.4 (paying life), 101.2 / 701.6 (can't be
//! countered), 613.1f (granted abilities), and 720 (Omen) govern.

use tricerules_cards::primitives::{
    EffectSubject, InstructionKind, ObjectFilter, ResolutionCost, SpellEffectKind,
    StaticAbilityDef, TargetController, TargetKind, TargetObjectExclusion, TriggerCondition,
};
use tricerules_cards::{AbilityPresentation, Keyword, Layout};

fn pay_life_ward(ability: &tricerules_cards::primitives::TriggeredAbilityDef) {
    assert_eq!(
        ability.trigger,
        TriggerCondition::WheneverSelfBecomesTarget {
            source: tricerules_cards::primitives::TargetingSourceFilter::SpellOrAbility,
            source_controller: tricerules_cards::CastTriggerPlayer::Opponent,
        }
    );
    assert!(ability.effect.is_empty(), "Ward is a Program");
    let program = ability.program.as_ref().expect("Ward Program");
    let [instruction] = program.body.steps.as_slice() else {
        panic!("Ward has one Program leaf");
    };
    let InstructionKind::Perform(effect) = &instruction.kind else {
        panic!("Ward is a Perform leaf");
    };
    assert_eq!(
        **effect,
        SpellEffectKind::CounterTriggeringStackObjectUnlessPays {
            cost: ResolutionCost::PayLife { amount: 2 },
        }
    );
    assert!(ability.targeting.is_none());
}

#[test]
fn issue_418_hexing_squelcher_maps_uncounterable_ward_and_granted_ward() {
    let registry = tricerules_cards::registry::global();
    let definition = registry.get("hexing_squelcher").expect("registered");
    assert_eq!(definition.name, "Hexing Squelcher");
    assert_eq!(definition.layout, Layout::Normal);
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{1}{R}");
    assert_eq!(face.types, ["Creature", "Goblin", "Sorcerer"]);
    assert_eq!((face.power, face.toughness), (Some(2), Some(2)));
    assert!(face.keywords.is_empty());

    let [ward] = face.triggered_abilities.as_slice() else {
        panic!("Hexing Squelcher has exactly its own Ward trigger");
    };
    assert_eq!(ward.presentation, AbilityPresentation::OracleLines(vec![2]));
    pay_life_ward(ward);

    let [uncounterable, controller_spells, grant] = face.static_abilities.as_slice() else {
        panic!("Hexing Squelcher has exactly three statics");
    };
    assert_eq!(
        uncounterable.definition,
        StaticAbilityDef::SpellCannotBeCountered
    );
    assert!(matches!(
        controller_spells.definition,
        StaticAbilityDef::ControllerSpellsCannotBeCountered { .. }
    ));
    let StaticAbilityDef::GrantTriggeredAbilityToPermanents {
        filter,
        condition,
        triggered_abilities,
    } = &grant.definition
    else {
        panic!("line 4 grants a triggered ability");
    };
    assert!(condition.is_none());
    assert_eq!(
        *filter,
        ObjectFilter {
            kind: TargetKind::Creature,
            controller: TargetController::You,
            excluded_objects: vec![TargetObjectExclusion::Source],
            ..ObjectFilter::default()
        },
        "the grant covers other creatures its controller controls"
    );
    let [granted] = triggered_abilities.as_slice() else {
        panic!("one granted Ward");
    };
    pay_life_ward(granted);
}

#[test]
fn issue_418_purging_stormbrood_maps_both_omen_faces() {
    let registry = tricerules_cards::registry::global();
    let definition = registry
        .get("purging_stormbrood_absorb_essence")
        .expect("registered");
    assert_eq!(definition.layout, Layout::Omen);
    assert_eq!(definition.face_count(), 2);

    let creature = definition.face(0).expect("creature face");
    assert_eq!(creature.name, "Purging Stormbrood");
    assert_eq!(creature.mana_cost.to_string(), "{4}{B}");
    assert_eq!((creature.power, creature.toughness), (Some(4), Some(4)));
    assert_eq!(creature.keywords, [Keyword::Flying]);
    let [ward, entry] = creature.triggered_abilities.as_slice() else {
        panic!("Ward and entry triggers");
    };
    pay_life_ward(ward);
    assert_eq!(entry.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        entry.effect,
        [SpellEffectKind::RemoveAllCounters {
            counter: None,
            subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                kind: TargetKind::Creature,
                ..ObjectFilter::default()
            })),
        }]
    );
    let [group] = entry
        .targeting
        .as_ref()
        .expect("entry trigger targets")
        .groups
        .as_slice()
    else {
        panic!("one target group");
    };
    assert_eq!((group.min, group.max), (0, 1), "up to one target creature");

    let omen = definition.face(1).expect("Omen face");
    assert_eq!(omen.name, "Absorb Essence");
    assert_eq!(omen.mana_cost.to_string(), "{1}{W}");
    assert_eq!(omen.types, ["Instant", "Omen"]);
    assert_eq!(omen.spell_effect.len(), 2);
    assert!(matches!(
        &omen.spell_effect[1],
        SpellEffectKind::GrantKeywords { keywords, .. }
            if keywords == &[Keyword::Lifelink, Keyword::Hexproof]
    ));
}

#[test]
fn issue_418_direct_ron_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, face_id, face_name, fingerprint) in [
        (
            "hexing_squelcher",
            "hexing_squelcher",
            "Hexing Squelcher",
            "5740fb631b40db863c407f822fa725a26543381f03e40476c805dbabd539470d",
        ),
        (
            "purging_stormbrood_absorb_essence",
            "purging_stormbrood",
            "Purging Stormbrood",
            "1ac1b688aaa3900bd39985bf2c0975fb4bad21acb0aa2d0c3c1b2cb1df93946e",
        ),
        (
            "purging_stormbrood_absorb_essence",
            "absorb_essence",
            "Absorb Essence",
            "a70299a3226229083b8986f1d91f69afa4ee08e0d0c8744bf631990164bf2596",
        ),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| {
                line.starts_with(&format!("{id}\t")) && line.contains(&format!("\t{face_id}\t"))
            })
            .unwrap_or_else(|| panic!("missing fingerprint row for {face_id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields[0], id);
        assert_eq!(fields[2], face_id);
        assert_eq!(fields[3], face_name);
        assert_eq!(fields[4], fingerprint, "pinned fingerprint for {face_id}");
    }
}
