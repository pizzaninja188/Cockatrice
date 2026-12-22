//! Registry conformance for the queue-v146 delivered batch:
//!
//! * `q146-01-artifact-count-cda`: three artifact bodies with an artifact-count P/T CDA;
//! * `q146-03-aura-permanent-lock`: three Auras that lock an artifact or creature.
//!
//! The `q146-02-graveyard-spell-cda` family is blocked by the graveyard card-count CDA recursion
//! in issue #555 and is not part of this file.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{
    Cohort, CohortAggregate, CountExpression, EffectSubject, Keyword, PermanentTypeFilter,
    RelativePlayerSet, SpellEffectKind, StaticAbilityDef, TargetController, TargetKind,
    TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityCost, AbilityPresentation, CardDefinition, CardFace,
    CharacteristicDefiningAbility, Layout, ManaCost, ObjectContributionKind,
    ObjectPaymentConstraint,
};

fn fingerprint_row(id: &str) -> Vec<&'static str> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let row = fingerprints
        .lines()
        .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .unwrap_or_else(|| panic!("{id}: missing fingerprint row"));
    let fields: Vec<&str> = row.split('\t').collect();
    assert_eq!(fields.len(), 5, "{id}: fingerprint row shape");
    fields
}

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

fn cost(text: &str) -> ManaCost {
    ManaCost::parse(text).expect("printed mana cost")
}

struct Identity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    supertypes: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    // q146-01 artifact-count P/T CDA
    Identity {
        id: "brotherhood_vertibird",
        name: "Brotherhood Vertibird",
        cost: "{3}",
        mana_value: 3,
        types: &["Artifact", "Vehicle"],
        supertypes: &[],
        power: None,
        toughness: Some(4),
        keywords: &[Keyword::Flying],
        fingerprint: "fc4c030c2d5c04c9e3498370aaf12ffca0cd71e77051b7f02961594ee4ae00d6",
    },
    Identity {
        id: "cephalopod_sentry",
        name: "Cephalopod Sentry",
        cost: "{2}{W}{U}",
        mana_value: 4,
        types: &["Artifact", "Creature", "Phyrexian", "Squid"],
        supertypes: &[],
        power: None,
        toughness: Some(5),
        keywords: &[Keyword::Flying],
        fingerprint: "155d71e4a766c9e4addd8988ad9543ec80444827a7db5fedc5dde0f22c12dadb",
    },
    Identity {
        id: "filigree_attendant",
        name: "Filigree Attendant",
        cost: "{2}{U}{U}",
        mana_value: 4,
        types: &["Artifact", "Creature", "Homunculus"],
        supertypes: &[],
        power: None,
        toughness: Some(3),
        keywords: &[Keyword::Flying],
        fingerprint: "7cf6fe9eada8e1451fe8a2e64efb139a4b1e10efdff12eea2c82ab807204a6a8",
    },
    // q146-03 Aura permanent lock
    Identity {
        id: "coma_veil",
        name: "Coma Veil",
        cost: "{4}{U}",
        mana_value: 5,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "80197139ea92768f8d31dc9e3b79dcb361accbfae27d49f8894646205185e2f5",
    },
    Identity {
        id: "ice_over",
        name: "Ice Over",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "80197139ea92768f8d31dc9e3b79dcb361accbfae27d49f8894646205185e2f5",
    },
    Identity {
        id: "malfunction",
        name: "Malfunction",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "3f9903ed3a3f8e157b60d82b83f1bc0d36d0f3d00e322ba97f0b95ef2e4ece8d",
    },
];

#[test]
fn q146_batch_identity_matches_the_pinned_bulk() {
    for expected in CARDS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}: name", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
        let card = face(expected.id);
        assert_eq!(
            card.face_id.as_str(),
            expected.id,
            "{}: face id",
            expected.id
        );
        assert_eq!(
            card.mana_cost,
            cost(expected.cost),
            "{}: printed mana cost",
            expected.id
        );
        assert_eq!(
            card.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        let types: Vec<&str> = card.types.iter().map(String::as_str).collect();
        assert_eq!(types, expected.types, "{}: printed types", expected.id);
        let supertypes: Vec<&str> = card.supertypes.iter().map(String::as_str).collect();
        assert_eq!(
            supertypes, expected.supertypes,
            "{}: printed supertypes",
            expected.id
        );
        assert_eq!(card.power, expected.power, "{}: base power", expected.id);
        assert_eq!(
            card.toughness, expected.toughness,
            "{}: base toughness",
            expected.id
        );
        assert_eq!(
            card.keywords, expected.keywords,
            "{}: printed keywords",
            expected.id
        );
    }
}

#[test]
fn q146_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(row[2], expected.id, "{}: fingerprint face id", expected.id);
        assert_eq!(
            row[3], expected.name,
            "{}: fingerprint face name",
            expected.id
        );
        assert_eq!(
            row[4], expected.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}

fn single_cda(id: &str) -> (&'static CharacteristicDefiningAbility, i32, i32) {
    let card = face(id);
    let [ability] = card.characteristic_defining_abilities.as_slice() else {
        panic!("{id}: exactly one CDA");
    };
    let CharacteristicDefiningAbility::CountScaledPowerToughness {
        power_per_match,
        toughness_per_match,
        ..
    } = &ability.definition
    else {
        panic!("{id}: expected a count-scaled P/T CDA");
    };
    (&ability.definition, *power_per_match, *toughness_per_match)
}

#[test]
fn q146_artifact_count_cards_match_the_printed_cda() {
    let cases = [
        ("brotherhood_vertibird", "characteristic_01", 2, 4),
        ("cephalopod_sentry", "characteristic_01", 2, 5),
        ("filigree_attendant", "characteristic_01", 2, 3),
    ];
    for (id, ability_id, oracle_line, toughness) in cases {
        let (definition, power_per_match, toughness_per_match) = single_cda(id);
        assert_eq!(
            (power_per_match, toughness_per_match),
            (1, 0),
            "{id}: power-only multiplier"
        );
        assert_eq!(
            face(id).toughness,
            Some(toughness),
            "{id}: printed toughness"
        );
        let ability = &face(id).characteristic_defining_abilities[0];
        assert_eq!(ability.ability_id.as_str(), ability_id, "{id}: stable id");
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![oracle_line]),
            "{id}: CDA presentation line"
        );
        let CharacteristicDefiningAbility::CountScaledPowerToughness { count, .. } = definition
        else {
            unreachable!();
        };
        let CountExpression::Cohort { cohort, aggregate } = count else {
            panic!("{id}: expected a battlefield cohort, got {count:?}");
        };
        assert_eq!(*aggregate, CohortAggregate::Count, "{id}: a plain count");
        let Cohort::Battlefield(filter) = cohort else {
            panic!("{id}: expected a battlefield cohort, got {cohort:?}");
        };
        assert_eq!(
            filter.controllers,
            RelativePlayerSet::Controller,
            "{id}: counts artifacts you control"
        );
        assert!(!filter.exclude_source, "{id}: counts the source itself");
        assert_eq!(
            filter.matching.kind,
            TargetKind::AnyPermanent,
            "{id}: any permanent kind, narrowed by the type filter"
        );
        assert_eq!(
            filter.matching.permanent_types,
            [PermanentTypeFilter::Artifact],
            "{id}: artifacts"
        );
    }

    let vertibird = face("brotherhood_vertibird");
    let [crew] = vertibird.activated_abilities.as_slice() else {
        panic!("brotherhood_vertibird: exactly one activated ability");
    };
    assert_eq!(
        crew.presentation,
        AbilityPresentation::OracleLines(vec![3]),
        "brotherhood_vertibird: Crew 2 presentation line"
    );
    assert_eq!(
        crew.effect,
        [SpellEffectKind::AddTypes {
            subject: EffectSubject::Source,
            addition: tricerules_cards::primitives::TypeLineAddition {
                card_types: vec![PermanentTypeFilter::Creature],
                ..Default::default()
            },
        }],
        "brotherhood_vertibird: Crew adds the creature type"
    );
    let [AbilityCost::TapPermanents {
        constraint,
        filter,
        exclude_source,
    }] = crew.costs.as_slice()
    else {
        panic!("brotherhood_vertibird: Crew 2 is an aggregate tap payment");
    };
    assert_eq!(
        *constraint,
        ObjectPaymentConstraint::AggregateMinimum {
            minimum: 2,
            contribution: ObjectContributionKind::CurrentPower,
        },
        "brotherhood_vertibird: Crew 2"
    );
    assert_eq!(filter.kind, TargetKind::Creature, "brotherhood_vertibird");
    assert_eq!(
        filter.controller,
        TargetController::You,
        "brotherhood_vertibird: you control the payers"
    );
    assert!(
        *exclude_source,
        "brotherhood_vertibird: the Vehicle cannot crew itself"
    );
}

#[test]
fn q146_aura_lock_cards_match_the_printed_restriction() {
    let cases = [
        ("coma_veil", false),
        ("ice_over", false),
        ("malfunction", true),
    ];
    for (id, taps_on_entry) in cases {
        let card = face(id);
        assert!(
            card.keywords.is_empty(),
            "{id}: Enchant is the Aura attach rule, not a Keyword"
        );
        let [SpellEffectKind::AuraAttach { target }] = card.spell_effect.as_slice() else {
            panic!("{id}: exactly one AuraAttach");
        };
        let branches = target.any_of.as_ref().expect("{id}: Artifact or creature");
        assert_eq!(branches.len(), 2, "{id}: two alternatives");
        assert_eq!(branches[0].kind, TargetKind::AnyPermanent, "{id}: artifact");
        assert_eq!(
            branches[0].permanent_types,
            [PermanentTypeFilter::Artifact],
            "{id}: artifact type"
        );
        assert_eq!(branches[1].kind, TargetKind::Creature, "{id}: creature");

        let [static_ability] = card.static_abilities.as_slice() else {
            panic!("{id}: exactly one static ability");
        };
        let StaticAbilityDef::AttachedModifier {
            doesnt_untap_during_untap_step,
            ..
        } = &static_ability.definition
        else {
            panic!("{id}: expected an attached modifier");
        };
        assert!(*doesnt_untap_during_untap_step, "{id}: CR 502.3 untap lock");
        assert_eq!(
            static_ability.presentation,
            AbilityPresentation::OracleLines(vec![if taps_on_entry { 3 } else { 2 }]),
            "{id}: lock presentation line"
        );

        if taps_on_entry {
            let [trigger] = card.triggered_abilities.as_slice() else {
                panic!("{id}: exactly one entry trigger");
            };
            assert_eq!(
                trigger.trigger,
                TriggerCondition::WhenSelfEntersBattlefield,
                "{id}"
            );
            assert_eq!(
                trigger.effect,
                [SpellEffectKind::Tap {
                    subject: EffectSubject::AttachedObject,
                }],
                "{id}: taps the enchanted permanent"
            );
        } else {
            assert!(
                card.triggered_abilities.is_empty(),
                "{id}: no entry trigger"
            );
        }
    }
}
