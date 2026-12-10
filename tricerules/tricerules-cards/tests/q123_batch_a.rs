#![allow(unused_imports)]
//! Registry conformance for the queue-v123 three-family batch:
//!
//! * `q123-01-pump-keyword`: Daring Leap, Sangrite Surge, Uncaged Fury, Sudden Breakthrough;
//! * `q123-02-modal-two-mode`: Artistic Refusal, Run Ashore, Shredded Sails;
//! * `q123-03-resource-doubling`: Anointed Procession, Parallel Lives, Boon Reflection,
//!   Mr. Spock, Science Officer.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. Expectations never derive from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, DrawReplacementCondition, EffectSubject, Keyword, PermanentTypeFilter,
    SpellEffectKind, StaticAbilityDef, TargetKind,
};
use tricerules_cards::{registry, AbilityPresentation, CardDefinition, CardFace, Layout, ManaCost};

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

struct Identity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    supertypes: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "daring_leap",
        face_id: "daring_leap",
        name: "Daring Leap",
        cost: "{1}{W}{U}",
        mana_value: 3,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "bb9a948dd89f192ca5f344c0f435dfb4b5b6c8b34c36318e1afaf35f1f420199",
    },
    Identity {
        id: "sangrite_surge",
        face_id: "sangrite_surge",
        name: "Sangrite Surge",
        cost: "{4}{R}{G}",
        mana_value: 6,
        types: &["Sorcery"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "3e85349691e430427a19b6a3a18585b0fd0d15a5e001a138a789565aaca35b3e",
    },
    Identity {
        id: "uncaged_fury",
        face_id: "uncaged_fury",
        name: "Uncaged Fury",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "57bae8067811b93369a35a287288a16a84c6ac98c13ce67ecbe42372c2dc7d69",
    },
    Identity {
        id: "sudden_breakthrough",
        face_id: "sudden_breakthrough",
        name: "Sudden Breakthrough",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "ea1727245558617793fb493f96ec17f9bbd63beab6d05799cd72bd8d5b47fc83",
    },
    Identity {
        id: "artistic_refusal",
        face_id: "artistic_refusal",
        name: "Artistic Refusal",
        cost: "{4}{U}{U}",
        mana_value: 6,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "e3aabb588bc4cf5512326517d0732e99f298f1cdcd1b398bf2dc74685fdab9b9",
    },
    Identity {
        id: "run_ashore",
        face_id: "run_ashore",
        name: "Run Ashore",
        cost: "{4}{U}{U}",
        mana_value: 6,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "1be59d07a74ef162851f26c1f4d645827b0b09787af0a8b094132388262cb74b",
    },
    Identity {
        id: "shredded_sails",
        face_id: "shredded_sails",
        name: "Shredded Sails",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "a70619dfa0a80e81f5805fe61362763d6a27aa3521d2ca38d3249ead7ccb51ed",
    },
    Identity {
        id: "anointed_procession",
        face_id: "anointed_procession",
        name: "Anointed Procession",
        cost: "{3}{W}",
        mana_value: 4,
        types: &["Enchantment"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "a774995cbdf7ee2d73679ae422bfdcb2205735dc4753330e3435a16be8e2e07b",
    },
    Identity {
        id: "parallel_lives",
        face_id: "parallel_lives",
        name: "Parallel Lives",
        cost: "{3}{G}",
        mana_value: 4,
        types: &["Enchantment"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "a774995cbdf7ee2d73679ae422bfdcb2205735dc4753330e3435a16be8e2e07b",
    },
    Identity {
        id: "boon_reflection",
        face_id: "boon_reflection",
        name: "Boon Reflection",
        cost: "{4}{W}",
        mana_value: 5,
        types: &["Enchantment"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "6ca7e954c18ff46e3ce795d462f08e046db35992e6116ec25f2101b93c3e00b4",
    },
    Identity {
        id: "mr._spock,_science_officer",
        face_id: "mr_spock_science_officer",
        name: "Mr. Spock, Science Officer",
        cost: "{2}{U}{U}",
        mana_value: 4,
        types: &["Creature", "Vulcan", "Human", "Scientist"],
        supertypes: &["Legendary"],
        power: Some(2),
        toughness: Some(4),
        fingerprint: "e6a9c7dbae663370144064519261569ea60209cb91ca4d37f5b66519f7579249",
    },
];

#[test]
fn q123_batch_identity_and_mana_values_match_the_pinned_bulk() {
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
            expected.face_id,
            "{}: face id",
            expected.id
        );
        assert_eq!(
            card.mana_cost,
            ManaCost::parse(expected.cost).expect("printed cost"),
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
        assert_eq!(card.power, expected.power, "{}: printed power", expected.id);
        assert_eq!(
            card.toughness, expected.toughness,
            "{}: printed toughness",
            expected.id
        );
    }
}

#[test]
fn q123_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(
            row[2], expected.face_id,
            "{}: fingerprint face id",
            expected.id
        );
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

#[test]
fn q123_pump_keyword_cards_map_their_printed_pump_keywords_and_target() {
    let daring = face("daring_leap");
    assert!(matches!(
        daring.spell_effect.as_slice(),
        [
            SpellEffectKind::PumpTarget {
                power: 1,
                toughness: 1,
                subject: EffectSubject::Chosen(_),
                ..
            },
            SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Chosen(_),
                keywords,
            },
        ] if keywords == &[Keyword::Flying, Keyword::FirstStrike]
    ));
    assert_eq!(
        daring.targeting.as_ref().expect("one target group").groups[0].effect_indices,
        [0, 1],
        "the pump and both keyword grants share the single creature target"
    );

    let surge = face("sangrite_surge");
    assert!(matches!(
        surge.spell_effect.as_slice(),
        [
            SpellEffectKind::PumpTarget {
                power: 3,
                toughness: 3,
                subject: EffectSubject::Chosen(_),
                ..
            },
            SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Chosen(_),
                keywords,
            },
        ] if keywords == &[Keyword::DoubleStrike]
    ));

    let fury = face("uncaged_fury");
    assert!(matches!(
        fury.spell_effect.as_slice(),
        [
            SpellEffectKind::PumpTarget {
                power: 1,
                toughness: 1,
                subject: EffectSubject::Chosen(_),
                ..
            },
            SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Chosen(_),
                keywords,
            },
        ] if keywords == &[Keyword::DoubleStrike]
    ));

    let breakthrough = face("sudden_breakthrough");
    assert!(matches!(
        breakthrough.spell_effect.as_slice(),
        [
            SpellEffectKind::PumpTarget {
                power: 2,
                toughness: 0,
                subject: EffectSubject::Chosen(_),
                ..
            },
            SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Chosen(_),
                keywords,
            },
            SpellEffectKind::CreateTokens {
                token,
                count: Amount::Fixed(1),
                ..
            },
        ] if keywords == &[Keyword::FirstStrike] && token == "treasure"
    ));
    assert_eq!(
        breakthrough
            .targeting
            .as_ref()
            .expect("one target group")
            .groups[0]
            .effect_indices,
        [0, 1],
        "the Treasure rider is untargeted"
    );

    for id in [
        "daring_leap",
        "sangrite_surge",
        "uncaged_fury",
        "sudden_breakthrough",
    ] {
        let group = &face(id)
            .targeting
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: one target group"))
            .groups[0];
        assert_eq!(
            (group.min, group.max),
            (1, 1),
            "{id}: exactly one mandatory creature target"
        );
    }
}

#[test]
fn q123_modal_cards_map_their_printed_modes_and_payloads() {
    let refusal = face("artistic_refusal");
    assert_eq!(refusal.keywords, [Keyword::Convoke]);
    let modal = refusal.modal_spell.as_ref().expect("modal spell");
    assert_eq!((modal.min_modes, modal.max_modes), (1, 2));
    assert_eq!(modal.modes.len(), 2);
    assert_eq!(
        modal.modes[0].presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert!(matches!(
        modal.modes[0].effects.as_slice(),
        [SpellEffectKind::CounterTargetSpell { .. }]
    ));
    assert_eq!(
        modal.modes[1].presentation,
        AbilityPresentation::OracleLines(vec![4])
    );
    assert!(matches!(
        modal.modes[1].effects.as_slice(),
        [
            SpellEffectKind::Draw {
                count: Amount::Fixed(2),
                ..
            },
            SpellEffectKind::Discard {
                quantity: tricerules_cards::primitives::DiscardQuantity::Exact(1),
                ..
            },
        ]
    ));

    let run = face("run_ashore");
    let modal = run.modal_spell.as_ref().expect("modal spell");
    assert_eq!((modal.min_modes, modal.max_modes), (1, 2));
    assert_eq!(modal.modes.len(), 2);
    assert_eq!(
        modal.modes[0].presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        modal.modes[1].presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    let placement = format!("{:?}", modal.modes[0].program);
    assert!(
        placement.contains("PutInOwnersLibrary"),
        "the first mode uses the typed library-placement program"
    );
    assert!(
        placement.contains("OwnerChoiceTopOrBottom"),
        "the owner chooses the top or bottom"
    );
    let bounce = format!("{:?}", modal.modes[1].program);
    assert!(
        bounce.contains("ReturnToOwnersHand"),
        "the second mode uses the shipped bounce action"
    );

    let sails = face("shredded_sails");
    let modal = sails.modal_spell.as_ref().expect("modal spell");
    assert_eq!((modal.min_modes, modal.max_modes), (1, 1));
    assert_eq!(modal.modes.len(), 2);
    assert_eq!(
        modal.modes[0].presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        modal.modes[1].presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert!(matches!(
        modal.modes[0].effects.as_slice(),
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        }] if filter.permanent_types == [PermanentTypeFilter::Artifact]
    ));
    assert!(matches!(
        modal.modes[1].effects.as_slice(),
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(4),
            target,
        }] if target.kind == TargetKind::Creature
            && target.required_keywords == [Keyword::Flying]
    ));
    let [cycling] = sails.activated_abilities.as_slice() else {
        panic!("Shredded Sails: exactly one cycling ability");
    };
    assert_eq!(
        cycling.presentation,
        AbilityPresentation::OracleLines(vec![4])
    );
    assert_eq!(
        cycling.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{2}").unwrap()),
            AbilityCost::DiscardSelf,
        ]
    );
    assert!(matches!(
        cycling.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    ));

    // Every targeted mode takes exactly one mandatory target. Artistic Refusal's draw/discard
    // mode is untargeted and is intentionally absent from this list.
    for (id, mode_indices) in [
        ("artistic_refusal", vec![0usize]),
        ("run_ashore", vec![0, 1]),
        ("shredded_sails", vec![0, 1]),
    ] {
        let modal = face(id).modal_spell.as_ref().expect("modal spell");
        for mode_index in mode_indices {
            let group = &modal.modes[mode_index]
                .targeting
                .as_ref()
                .unwrap_or_else(|| panic!("{id}: mode {mode_index} target group"))
                .groups[0];
            assert_eq!(
                (group.min, group.max),
                (1, 1),
                "{id}: mode {mode_index} takes exactly one mandatory target"
            );
        }
    }
}

#[test]
fn q123_doubling_cards_map_their_printed_replacement() {
    for id in ["anointed_procession", "parallel_lives"] {
        let card = face(id);
        let [static_ability] = card.static_abilities.as_slice() else {
            panic!("{id}: exactly one static replacement");
        };
        assert_eq!(
            static_ability.presentation,
            AbilityPresentation::OracleLines(vec![1])
        );
        assert_eq!(
            static_ability.definition,
            StaticAbilityDef::DoubleTokensCreatedUnderYourControl,
            "{id}: the printed token doubler"
        );
    }

    let boon = face("boon_reflection");
    let [static_ability] = boon.static_abilities.as_slice() else {
        panic!("Boon Reflection: exactly one static replacement");
    };
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        static_ability.definition,
        StaticAbilityDef::DoubleControllerLifeGain,
        "the printed life-gain doubler"
    );

    let spock = face("mr._spock,_science_officer");
    assert_eq!(spock.supertypes, ["Legendary"]);
    assert_eq!(spock.types, ["Creature", "Vulcan", "Human", "Scientist"]);
    assert_eq!((spock.power, spock.toughness), (Some(2), Some(4)));
    let [static_ability] = spock.static_abilities.as_slice() else {
        panic!("Mr. Spock: exactly one static replacement");
    };
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        static_ability.definition,
        StaticAbilityDef::DoubleControllerDraws {
            condition: DrawReplacementCondition::Always
        }
    ));
}
