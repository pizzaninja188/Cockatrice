#![allow(unused_imports)]
//! Registry conformance for the queue-v192 three-family batch:
//!
//! * `q192-01-damage-activated-permanents`: Aladdin's Ring, Rod of Ruin, Stinging Barrier,
//!   Lightning-Core Excavator.
//! * `q192-02-snow-activated-creatures`: Boreal Griffin, Frostpeak Yeti, Grim Draugr,
//!   Hailstorm Valkyrie, Pilfering Hawk.
//! * `q192-03-etb-exile-until-leaves`: Stasis Snare, Thopter Arrest, Vault Guardsman.
//!
//! Every name, cost, type line, color, mana value, body and fingerprint below is printed data
//! from the pinned Scryfall bulk or printed Oracle text, never a value read back from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, CombatRestrictionScope,
    CompiledInstructionKind, DiscardQuantity, EffectSubject, InstructionKind, PermanentTypeFilter,
    SpellEffectKind, TargetController, TargetKind, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityDefinitionId, AbilityPresentation, CardDefinition, CardFace, Color, Keyword,
    Layout, ManaCost, ProgramOwnerId,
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

struct NormalIdentity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    colors: &'static [Color],
    color_identity: &'static [Color],
    types: &'static [&'static str],
    supertypes: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "aladdins_ring",
        face_id: "aladdins_ring",
        name: "Aladdin's Ring",
        cost: "{8}",
        mana_value: 8,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "2e25593ef2f97a5b5608615f9c811bb14f8437cf7f4ec7e64259ca305eff7348",
    },
    NormalIdentity {
        id: "rod_of_ruin",
        face_id: "rod_of_ruin",
        name: "Rod of Ruin",
        cost: "{4}",
        mana_value: 4,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "f5ddf04be04680400984d045eb75c29acc7ddc89cebcae4630a18bfc46aa3af1",
    },
    NormalIdentity {
        id: "stinging_barrier",
        face_id: "stinging_barrier",
        name: "Stinging Barrier",
        cost: "{2}{U}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Creature", "Wall"],
        supertypes: &[],
        power: Some(0),
        toughness: Some(4),
        keywords: &[Keyword::Defender],
        fingerprint: "7702dc4d77b3692e5a28ee9b180fcdf15e2625f5ed9f23ac5009dacd2a8b0460",
    },
    NormalIdentity {
        id: "lightning-core_excavator",
        face_id: "lightning_core_excavator",
        name: "Lightning-Core Excavator",
        cost: "{1}",
        mana_value: 1,
        colors: &[],
        color_identity: &[],
        types: &["Artifact", "Creature", "Golem"],
        supertypes: &[],
        power: Some(0),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "f1957c0eca4b2312637f7fbc4019b291dd8fb6b578b1e78cbfee14396c456f3e",
    },
    NormalIdentity {
        id: "boreal_griffin",
        face_id: "boreal_griffin",
        name: "Boreal Griffin",
        cost: "{3}{W}{W}",
        mana_value: 5,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Griffin"],
        supertypes: &["Snow"],
        power: Some(3),
        toughness: Some(2),
        keywords: &[Keyword::Flying],
        fingerprint: "98ebc6f7b3fe741d9b563a990177781585b737136b099b87df94f3e3b83c4da7",
    },
    NormalIdentity {
        id: "frostpeak_yeti",
        face_id: "frostpeak_yeti",
        name: "Frostpeak Yeti",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Creature", "Yeti"],
        supertypes: &["Snow"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "bb5590046271158e336d39fdc09acd5efebddd97641b5f4cb21e6d638db224ee",
    },
    NormalIdentity {
        id: "grim_draugr",
        face_id: "grim_draugr",
        name: "Grim Draugr",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Zombie", "Berserker"],
        supertypes: &["Snow"],
        power: Some(3),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "c5bb7ee936428d784edb91dc2c08991db856ea7148d5224ee91786ff2efa895f",
    },
    NormalIdentity {
        id: "hailstorm_valkyrie",
        face_id: "hailstorm_valkyrie",
        name: "Hailstorm Valkyrie",
        cost: "{3}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Angel", "Wizard"],
        supertypes: &["Snow"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Flying, Keyword::Trample],
        fingerprint: "010350c7c98c937f826142b98bc28d5729d7cd24038fd716c8149c673c1e4c6f",
    },
    NormalIdentity {
        id: "pilfering_hawk",
        face_id: "pilfering_hawk",
        name: "Pilfering Hawk",
        cost: "{1}{U}",
        mana_value: 2,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Creature", "Bird"],
        supertypes: &["Snow"],
        power: Some(1),
        toughness: Some(2),
        keywords: &[Keyword::Flying],
        fingerprint: "323c1ec28e52936e6d2ec8a27a4529cf6d1c4ee62d2283c0f8280d0aa9b824ef",
    },
    NormalIdentity {
        id: "stasis_snare",
        face_id: "stasis_snare",
        name: "Stasis Snare",
        cost: "{1}{W}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Enchantment"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[Keyword::Flash],
        fingerprint: "1356d22bf2864bd839ae9d821dad546e983c1fcc029aebb9a10363ac3ad20dbf",
    },
    NormalIdentity {
        id: "thopter_arrest",
        face_id: "thopter_arrest",
        name: "Thopter Arrest",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Enchantment"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "be8d261eb303ea7b7114f310475e65ba8c173f1c2013b723ef8deda754294461",
    },
    NormalIdentity {
        id: "vault_guardsman",
        face_id: "vault_guardsman",
        name: "Vault Guardsman",
        cost: "{5}{W}",
        mana_value: 6,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Artifact", "Creature", "Human", "Advisor"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(4),
        keywords: &[Keyword::Convoke],
        fingerprint: "281d32bd9478fe9f04af334b3d9155f71fe0922012ded281fcbec83764b695f9",
    },
];

fn assert_identity(case: &NormalIdentity) {
    let card = definition(case.id);
    assert_eq!(card.name, case.name, "{}: name", case.id);
    assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
    assert_eq!(card.face_count(), 1, "{}: single face", case.id);
    let f = face(case.id);
    assert_eq!(f.face_id.as_str(), case.face_id, "{}: face id", case.id);
    assert_eq!(f.name, case.name, "{}: face name", case.id);
    assert_eq!(
        f.mana_cost,
        cost(case.cost),
        "{}: printed mana cost",
        case.id
    );
    assert_eq!(
        f.mana_cost.mana_value(),
        case.mana_value,
        "{}: mana value",
        case.id
    );
    assert_eq!(f.colors(), case.colors, "{}: colors", case.id);
    assert_eq!(
        card.color_identity(),
        case.color_identity,
        "{}: color identity",
        case.id
    );
    assert_eq!(f.supertypes, case.supertypes, "{}: supertypes", case.id);
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: types",
        case.id
    );
    assert_eq!(f.power, case.power, "{}: power", case.id);
    assert_eq!(f.toughness, case.toughness, "{}: toughness", case.id);
    assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
    assert!(
        f.spell_keywords.is_empty() && f.protections.is_empty(),
        "{}: no spell keywords or protections",
        case.id
    );
    assert!(
        registry::global().id_for_name(case.name) == Some(case.id),
        "{}: name resolution",
        case.id
    );
}

#[test]
fn q192_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q192_damage_activation_shapes() {
    for (id, mana, amount, line, defender, sacrifice) in [
        ("aladdins_ring", "{8}", 4, 1, false, false),
        ("rod_of_ruin", "{3}", 1, 1, false, false),
        ("stinging_barrier", "{U}", 1, 2, true, false),
        ("lightning-core_excavator", "{5}", 3, 1, false, true),
    ] {
        let f = face(id);
        assert!(f.spell_effect.is_empty() && f.spell_program.is_none() && f.modal_spell.is_none());
        assert_eq!(
            f.keywords == [Keyword::Defender],
            defender,
            "{id}: Defender"
        );
        let [ability] = f.activated_abilities.as_slice() else {
            panic!("{id}: one activated ability");
        };
        assert_eq!(ability.ability_id.as_str(), "activated_01");
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![line]),
            "{id}: Oracle line"
        );
        let mut costs = vec![AbilityCost::Mana(cost(mana)), AbilityCost::Tap];
        if sacrifice {
            costs.push(AbilityCost::SacrificeSelf);
        }
        assert_eq!(ability.costs, costs, "{id}: printed costs");
        assert_eq!(ability.timing, ActivationTiming::Normal, "{id}");
        assert!(ability.program.is_none(), "{id}");
        let [SpellEffectKind::DamageTarget {
            amount: actual,
            target,
        }] = ability.effect.as_slice()
        else {
            panic!("{id}: DamageTarget, got {:?}", ability.effect);
        };
        assert_eq!(*actual, Amount::Fixed(amount), "{id}: printed damage");
        assert_eq!(target.kind, TargetKind::AnyTarget, "{id}: any target");
        let targeting = ability.targeting.as_ref().expect("any-target group");
        assert_eq!(targeting.groups.len(), 1, "{id}");
        let group = &targeting.groups[0];
        assert_eq!((group.min, group.max), (1, 1), "{id}");
        assert_eq!(group.effect_indices, [0], "{id}");
        assert_eq!(group.prompt, "Choose any target", "{id}");
    }
}

#[test]
fn q192_snow_activation_shapes() {
    for id in [
        "boreal_griffin",
        "frostpeak_yeti",
        "grim_draugr",
        "hailstorm_valkyrie",
        "pilfering_hawk",
    ] {
        let f = face(id);
        assert_eq!(f.supertypes, ["Snow"], "{id}: Snow supertype");
    }

    // Boreal Griffin: Flying, {S} first strike until end of turn.
    let boreal = face("boreal_griffin");
    assert_eq!(boreal.keywords, [Keyword::Flying]);
    let [ability] = boreal.activated_abilities.as_slice() else {
        panic!("boreal_griffin: one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{S}"))]);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords,
        }] if keywords == &vec![Keyword::FirstStrike]
    ));
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Frostpeak Yeti: {1}{S}, source-only can't be blocked this turn.
    let yeti = face("frostpeak_yeti");
    assert!(yeti.keywords.is_empty());
    let [ability] = yeti.activated_abilities.as_slice() else {
        panic!("frostpeak_yeti: one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{1}{S}"))]);
    let [SpellEffectKind::ApplyCombatRestriction { scope, restriction }] =
        ability.effect.as_slice()
    else {
        panic!("frostpeak_yeti: ApplyCombatRestriction");
    };
    assert_eq!(*scope, CombatRestrictionScope::Source);
    assert!(restriction.cant_be_blocked);
    assert!(!restriction.cant_attack && !restriction.cant_block);
    assert!(restriction.cant_be_blocked_by.is_empty());
    assert!(restriction.cant_block_creatures_matching.is_empty());
    assert_eq!(restriction.minimum_blockers, None);
    assert_eq!(restriction.maximum_blockers, None);
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Grim Draugr: {1}{S}, +1/+0 then menace until end of turn on the source.
    let draugr = face("grim_draugr");
    assert!(draugr.keywords.is_empty());
    let [ability] = draugr.activated_abilities.as_slice() else {
        panic!("grim_draugr: one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{1}{S}"))]);
    assert!(matches!(
        ability.effect.as_slice(),
        [
            SpellEffectKind::PumpTarget {
                power: 1,
                toughness: 0,
                scale: None,
                subject: EffectSubject::Source,
            },
            SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Source,
                keywords,
            }
        ] if keywords == &vec![Keyword::Menace]
    ));
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Hailstorm Valkyrie: Flying, trample and {S}{S} +2/+2 until end of turn.
    let valkyrie = face("hailstorm_valkyrie");
    assert_eq!(valkyrie.keywords, [Keyword::Flying, Keyword::Trample]);
    let [ability] = valkyrie.activated_abilities.as_slice() else {
        panic!("hailstorm_valkyrie: one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{S}{S}"))]);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 2,
            scale: None,
            subject: EffectSubject::Source,
        }]
    ));
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Pilfering Hawk: Flying and {S}, {T} Draw then Discard Program.
    let hawk = face("pilfering_hawk");
    assert_eq!(hawk.keywords, [Keyword::Flying]);
    let [ability] = hawk.activated_abilities.as_slice() else {
        panic!("pilfering_hawk: one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.costs,
        [AbilityCost::Mana(cost("{S}")), AbilityCost::Tap]
    );
    assert!(ability.effect.is_empty() && ability.targeting.is_none());
    assert!(ability.program.is_some());
    let owner = ProgramOwnerId::ability(AbilityDefinitionId {
        card_id: "pilfering_hawk".to_owned(),
        face_id: hawk.face_id.clone(),
        ability_path: vec![ability.ability_id.clone()],
    });
    let program = registry::global()
        .compiled_program_for_owner(&owner)
        .expect("pilfering_hawk: compiled Draw then Discard Program");
    assert_eq!(program.required_inputs.len(), 0);
    assert_eq!(program.target_bindings.len(), 0);
    assert!(matches!(
        program.body.steps.as_slice(),
        [draw_step, discard_step]
            if matches!(
                &draw_step.kind,
                CompiledInstructionKind::Perform(effect)
                    if matches!(
                        effect.as_ref(),
                        SpellEffectKind::Draw {
                            who: tricerules_cards::primitives::PlayerRecipient::Controller,
                            count: Amount::Fixed(1),
                        }
                    )
            ) && matches!(
                &discard_step.kind,
                CompiledInstructionKind::Perform(effect)
                    if matches!(
                        effect.as_ref(),
                        SpellEffectKind::Discard {
                            who: tricerules_cards::primitives::PlayerRecipient::Controller,
                            quantity: DiscardQuantity::Exact(1),
                        }
                    )
            )
    ));
}

#[test]
fn q192_exile_until_source_leaves_shapes() {
    for (id, line, flash, convoke, artifact, creature, prompt, creature_only, body) in [
        (
            "stasis_snare",
            2,
            true,
            false,
            false,
            false,
            "Choose target creature an opponent controls",
            true,
            None,
        ),
        (
            "thopter_arrest",
            1,
            false,
            false,
            false,
            false,
            "Choose target artifact or creature an opponent controls",
            false,
            None,
        ),
        (
            "vault_guardsman",
            2,
            false,
            true,
            true,
            true,
            "Choose target artifact or creature an opponent controls",
            false,
            Some((3, 4)),
        ),
    ] {
        let f = face(id);
        assert_eq!(f.keywords.contains(&Keyword::Flash), flash, "{id}: Flash");
        assert_eq!(
            f.keywords.contains(&Keyword::Convoke),
            convoke,
            "{id}: Convoke"
        );
        assert_eq!(
            f.keywords.len(),
            usize::from(flash) + usize::from(convoke),
            "{id}"
        );
        assert!(f.activated_abilities.is_empty() && f.spell_effect.is_empty());
        assert!(f.static_abilities.is_empty() && f.characteristic_defining_abilities.is_empty());
        assert!(
            f.types.contains(&"Artifact".to_string()) == artifact,
            "{id}"
        );
        assert!(
            f.types.contains(&"Creature".to_string()) == creature,
            "{id}"
        );
        assert_eq!(f.power, body.map(|b| b.0), "{id}");
        assert_eq!(f.toughness, body.map(|b| b.1), "{id}");
        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("{id}: one triggered ability");
        };
        assert_eq!(trigger.ability_id.as_str(), "triggered_01");
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![line])
        );
        assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
        assert!(!trigger.may && trigger.intervening_if.is_none());
        assert!(trigger.program.is_none() && trigger.modal.is_none());
        let [SpellEffectKind::ExileUntilSourceLeaves { target }] = trigger.effect.as_slice() else {
            panic!("{id}: ExileUntilSourceLeaves");
        };
        assert_eq!(target.controller, TargetController::Opponent, "{id}");
        if creature_only {
            assert_eq!(target.kind, TargetKind::Creature, "{id}");
            assert!(target.permanent_types.is_empty(), "{id}");
        } else {
            assert_eq!(target.kind, TargetKind::AnyPermanent, "{id}");
            assert_eq!(
                target.permanent_types,
                [PermanentTypeFilter::Artifact, PermanentTypeFilter::Creature],
                "{id}"
            );
        }
        let targeting = trigger.targeting.as_ref().expect("trigger target group");
        assert_eq!(targeting.groups.len(), 1);
        let group = &targeting.groups[0];
        assert_eq!((group.min, group.max), (1, 1), "{id}");
        assert_eq!(group.effect_indices, [0], "{id}");
        assert_eq!(group.prompt, prompt, "{id}");
    }
}

#[test]
fn q192_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
