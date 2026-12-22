#![allow(unused_imports)]
//! Registry conformance for the queue-v127 three-family batch:
//!
//! * `q127-01-aura-remainder`: Hypervolt Grasp, Mire Blight, Mortal Wound, Encrust;
//! * `q127-02-regenerate-riders`: Child of Gaea, Darkling Stalker, Jungle Troll,
//!   Patchwork Gnomes, Slith Bloodletter, Tunneler Wurm;
//! * `q127-03-surveil-cohort`: Sinister Starfish, Sultai Ascendancy, Think Tank.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CastTriggerPlayer, EffectSubject, Instruction, InstructionKind, Keyword,
    LibraryPartitionKind, ManaAmount, PermanentTypeFilter, ResolutionCost, SpellEffectKind,
    StaticAbilityDef, TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, CardDefinition, CardFace, Layout, ManaCost};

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
        id: "hypervolt_grasp",
        face_id: "hypervolt_grasp",
        name: "Hypervolt Grasp",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "1f73a01e1f41051ecae18c662c5f8f1381e19a3c3105f64c794ab1b7e99d43c4",
    },
    Identity {
        id: "mire_blight",
        face_id: "mire_blight",
        name: "Mire Blight",
        cost: "{B}",
        mana_value: 1,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "555a0cac078d8aace2cabbcfda58a7c533198b86a96d8673537cae79a07775d2",
    },
    Identity {
        id: "mortal_wound",
        face_id: "mortal_wound",
        name: "Mortal Wound",
        cost: "{G}",
        mana_value: 1,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "555a0cac078d8aace2cabbcfda58a7c533198b86a96d8673537cae79a07775d2",
    },
    Identity {
        id: "encrust",
        face_id: "encrust",
        name: "Encrust",
        cost: "{1}{U}{U}",
        mana_value: 3,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "4e3d7bc85696ee91e72fe7d60d79075a60a51e2387a6fc3f21812dae620b6a71",
    },
    Identity {
        id: "child_of_gaea",
        face_id: "child_of_gaea",
        name: "Child of Gaea",
        cost: "{3}{G}{G}{G}",
        mana_value: 6,
        types: &["Creature", "Elemental"],
        supertypes: &[],
        power: Some(7),
        toughness: Some(7),
        fingerprint: "2952db10227ae01c4ba61091868147219076ae951218996ae177f1ee264cc2eb",
    },
    Identity {
        id: "darkling_stalker",
        face_id: "darkling_stalker",
        name: "Darkling Stalker",
        cost: "{3}{B}",
        mana_value: 4,
        types: &["Creature", "Shade", "Spirit"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "31588b8d873f0d5666c101220956a69517a18d0b1e0634acf98d4052aff00eac",
    },
    Identity {
        id: "jungle_troll",
        face_id: "jungle_troll",
        name: "Jungle Troll",
        cost: "{1}{R}{G}",
        mana_value: 3,
        types: &["Creature", "Troll"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "4dca7cc05700c47c2d9df1cc593f22b56392470e3fffda5f54af06de7db246d2",
    },
    Identity {
        id: "patchwork_gnomes",
        face_id: "patchwork_gnomes",
        name: "Patchwork Gnomes",
        cost: "{3}",
        mana_value: 3,
        types: &["Artifact", "Creature", "Gnome"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "835a90d98fbe92c5b0e334037d4ae8f912183d231955b57525c27ec6facda710",
    },
    Identity {
        id: "slith_bloodletter",
        face_id: "slith_bloodletter",
        name: "Slith Bloodletter",
        cost: "{B}{B}",
        mana_value: 2,
        types: &["Creature", "Slith"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "8552622872381f98d76064e06d74927f587da16dee2b05d2b4d89f4fb8f0f80f",
    },
    Identity {
        id: "tunneler_wurm",
        face_id: "tunneler_wurm",
        name: "Tunneler Wurm",
        cost: "{6}{G}{G}",
        mana_value: 8,
        types: &["Creature", "Wurm"],
        supertypes: &[],
        power: Some(6),
        toughness: Some(6),
        fingerprint: "87cb84294bb3da4f2bcaf03b75d013a82c15abc2ad7807fa82d62d88fdcfef61",
    },
    Identity {
        id: "sinister_starfish",
        face_id: "sinister_starfish",
        name: "Sinister Starfish",
        cost: "{1}{B}",
        mana_value: 2,
        types: &["Creature", "Starfish"],
        supertypes: &[],
        power: Some(0),
        toughness: Some(3),
        fingerprint: "0de9a49f129d872596092bd7aaba5d65d0965cbcdafe00842c7ee3499349bf07",
    },
    Identity {
        id: "sultai_ascendancy",
        face_id: "sultai_ascendancy",
        name: "Sultai Ascendancy",
        cost: "{B}{G}{U}",
        mana_value: 3,
        types: &["Enchantment"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "0ced4082a5314e23849b4fed80c2b8b20d81c1193a6f384585dfcb8bb4cf8724",
    },
    Identity {
        id: "think_tank",
        face_id: "think_tank",
        name: "Think Tank",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Enchantment"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "acc9278a417f562866d26e225829908dbc1f488ff80ee44cf8495a66e68731ce",
    },
];

#[test]
fn q127_batch_identity_and_mana_values_match_the_pinned_bulk() {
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
        assert_eq!(card.power, expected.power, "{}: printed power", expected.id);
        assert_eq!(
            card.toughness, expected.toughness,
            "{}: printed toughness",
            expected.id
        );
    }
}

#[test]
fn q127_batch_fingerprints_match_the_pinned_oracle_text() {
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
fn q127_aura_remainder_matches_the_printed_shape() {
    let grasp = face("hypervolt_grasp");
    assert!(matches!(
        grasp.spell_effect.as_slice(),
        [SpellEffectKind::AuraAttach { .. }]
    ));
    let StaticAbilityDef::AttachedModifier {
        activated_abilities,
        ..
    } = &grasp.static_abilities[0].definition
    else {
        panic!("hypervolt_grasp: attached granted ability");
    };
    assert_eq!(activated_abilities.len(), 1);
    assert_eq!(activated_abilities[0].costs, [AbilityCost::Tap]);
    let [SpellEffectKind::DamageTarget {
        amount: Amount::Fixed(1),
        target,
    }] = activated_abilities[0].effect.as_slice()
    else {
        panic!("hypervolt_grasp: one damage effect");
    };
    assert_eq!(target.kind, TargetKind::AnyTarget);
    assert_eq!(
        grasp.activated_abilities[0].costs,
        [AbilityCost::Mana(cost("{1}{U}"))]
    );
    assert!(matches!(
        grasp.activated_abilities[0].effect.as_slice(),
        [SpellEffectKind::ReturnToOwnersHand {
            subject: EffectSubject::Source
        }]
    ));

    for (id, expected_cost) in [("mire_blight", "{B}"), ("mortal_wound", "{G}")] {
        let card = face(id);
        assert!(matches!(
            card.spell_effect.as_slice(),
            [SpellEffectKind::AuraAttach { .. }]
        ));
        assert_eq!(card.mana_cost, cost(expected_cost));
        assert_eq!(card.triggered_abilities.len(), 1);
        assert_eq!(
            card.triggered_abilities[0].trigger,
            TriggerCondition::WheneverAttachedObjectIsDealtDamage
        );
        assert!(matches!(
            card.triggered_abilities[0].effect.as_slice(),
            [SpellEffectKind::Destroy {
                subject: EffectSubject::TriggerObject
            }]
        ));
        assert!(card.static_abilities.is_empty());
    }

    let encrust = face("encrust");
    let [SpellEffectKind::AuraAttach { target }] = encrust.spell_effect.as_slice() else {
        panic!("encrust: one AuraAttach");
    };
    let branches = target.any_of.as_ref().expect("artifact-or-creature target");
    assert_eq!(branches.len(), 2);
    assert_eq!(branches[0].kind, TargetKind::AnyPermanent);
    assert_eq!(
        branches[0].permanent_types,
        vec![PermanentTypeFilter::Artifact]
    );
    assert_eq!(branches[1].kind, TargetKind::Creature);
    assert_eq!(encrust.static_abilities.len(), 2);
    let StaticAbilityDef::AttachedModifier {
        doesnt_untap_during_untap_step,
        ..
    } = &encrust.static_abilities[0].definition
    else {
        panic!("encrust: untap lock");
    };
    assert!(doesnt_untap_during_untap_step);
    assert!(matches!(
        encrust.static_abilities[1].definition,
        StaticAbilityDef::ProhibitActivatedAbilitiesOfAttachedPermanent
    ));
}

fn regenerate(face: &CardFace, index: usize, expected: &str) {
    assert_eq!(
        face.activated_abilities[index].costs,
        [AbilityCost::Mana(cost(expected))],
        "{}: printed regeneration cost",
        face.face_id
    );
    assert_eq!(
        face.activated_abilities[index].effect.as_slice(),
        [SpellEffectKind::Regenerate {
            subject: EffectSubject::Source
        }]
    );
}

#[test]
fn q127_regenerate_riders_match_the_printed_shape() {
    let child = face("child_of_gaea");
    assert_eq!(child.keywords, [Keyword::Trample]);
    assert_eq!(child.triggered_abilities.len(), 1);
    assert!(matches!(
        child.triggered_abilities[0].trigger,
        TriggerCondition::AtBeginningOfUpkeep {
            player: CastTriggerPlayer::Controller
        }
    ));
    let program = child.triggered_abilities[0]
        .program
        .as_ref()
        .expect("pay-or-sacrifice program");
    let [step] = program.body.steps.as_slice() else {
        panic!("child_of_gaea: one upkeep step");
    };
    let InstructionKind::Choose {
        branches,
        otherwise,
        ..
    } = &step.kind
    else {
        panic!("child_of_gaea: Choose step");
    };
    assert_eq!(
        branches[0].cost,
        ResolutionCost::Mana(cost("{G}{G}")),
        "printed {{G}}{{G}} upkeep cost"
    );
    assert!(
        matches!(
            otherwise.steps.as_slice(),
            [Instruction { kind: InstructionKind::Perform(op), .. }]
                if matches!(op.as_ref(), SpellEffectKind::Sacrifice { .. })
        ),
        "declining sacrifices Child of Gaea"
    );
    regenerate(child, 0, "{1}{G}");

    let stalker = face("darkling_stalker");
    assert_eq!(stalker.activated_abilities.len(), 2);
    regenerate(stalker, 0, "{B}");
    assert_eq!(
        stalker.activated_abilities[1].costs,
        [AbilityCost::Mana(cost("{B}"))]
    );
    assert!(matches!(
        stalker.activated_abilities[1].effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 1,
            subject: EffectSubject::Source,
            ..
        }]
    ));

    let troll = face("jungle_troll");
    assert_eq!(troll.activated_abilities.len(), 2);
    regenerate(troll, 0, "{R}");
    regenerate(troll, 1, "{G}");

    for id in ["patchwork_gnomes", "tunneler_wurm"] {
        let card = face(id);
        assert_eq!(card.activated_abilities.len(), 1);
        assert_eq!(card.activated_abilities[0].costs, [AbilityCost::Discard]);
        assert_eq!(
            card.activated_abilities[0].effect.as_slice(),
            [SpellEffectKind::Regenerate {
                subject: EffectSubject::Source
            }],
            "{id}: discard-cost regeneration"
        );
    }

    let slith = face("slith_bloodletter");
    assert_eq!(slith.triggered_abilities.len(), 1);
    assert_eq!(
        slith.triggered_abilities[0].trigger,
        TriggerCondition::WheneverSelfDealsCombatDamageToPlayer
    );
    assert!(matches!(
        slith.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::PutCounters {
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
            ..
        }]
    ));
    regenerate(slith, 0, "{1}{B}");
}

#[test]
fn q127_surveil_cohort_matches_the_printed_shape() {
    let starfish = face("sinister_starfish");
    assert_eq!(starfish.activated_abilities.len(), 1);
    assert_eq!(starfish.activated_abilities[0].costs, [AbilityCost::Tap]);
    assert!(matches!(
        starfish.activated_abilities[0].effect.as_slice(),
        [SpellEffectKind::LibraryPartition {
            count: 1,
            top_min: 0,
            top_max: None,
            kind: LibraryPartitionKind::Surveil,
        }]
    ));
    assert!(starfish.triggered_abilities.is_empty());

    for (id, expected_count) in [("sultai_ascendancy", 2), ("think_tank", 1)] {
        let card = face(id);
        assert_eq!(card.triggered_abilities.len(), 1);
        assert!(matches!(
            card.triggered_abilities[0].trigger,
            TriggerCondition::AtBeginningOfUpkeep {
                player: CastTriggerPlayer::Controller
            }
        ));
        assert!(matches!(
            card.triggered_abilities[0].effect.as_slice(),
            [SpellEffectKind::LibraryPartition {
                count,
                top_min: 0,
                top_max: None,
                kind: LibraryPartitionKind::Surveil,
            }] if *count == expected_count
        ));
        assert!(card.activated_abilities.is_empty());
    }
}
