#![allow(unused_imports)]
//! Registry conformance for the queue-v197 three-family batch:
//!
//! * `q197-01-artifact-utility`: Bat'leth, Type-2 Phaser, Thrór's Map, Copper Tablet,
//!   Contagion Clasp.
//! * `q197-02-return-to-hand-creatures`: Fleeting Image, Sliptide Serpent,
//!   Noggle Bridgebreaker, Stonecloaker.
//! * `q197-03-activated-creature-abilities`: Thornscape Apprentice, Marshal of Zhalfir,
//!   Poison Dart Frog, Carnivorous Moss-Beast, Uktabi Faerie.
//!
//! Every name, cost, type line, color, mana value, body and fingerprint below is printed data
//! from the pinned Scryfall bulk or printed Oracle text, never a value read back from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, CardTypeFilter, CastTriggerPlayer,
    CounterKind, CreatureScopeController, EffectSubject, GraveyardDestination, GraveyardOwner,
    InstructionKind, Keyword, ObjectFilter, PermanentTypeFilter, PlayerRecipient,
    SearchDestination, SpellEffectKind, StaticAbilityDef, TargetController, TargetKind,
    TargetObjectExclusion, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Layout, ManaCost,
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
        id: "batleth",
        face_id: "batleth",
        name: "Bat'leth",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Artifact", "Equipment"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "21a1ea2d427a0f49f1da5e13185a54d37c030a19010f679269ed919234c2ee22",
    },
    NormalIdentity {
        id: "type-2_phaser",
        face_id: "type_2_phaser",
        name: "Type-2 Phaser",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[],
        types: &["Artifact", "Equipment"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "deef873079fe38e6c7cfd639a91dc10f0ed6b933ce5f4c65eb506eed74dba74d",
    },
    NormalIdentity {
        id: "thrors_map",
        face_id: "thrors_map",
        name: "Thrór's Map",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        supertypes: &["Legendary"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "7365574eff8a8089937f66007262036344c2a266484a5cab6c643d3f25d0048b",
    },
    NormalIdentity {
        id: "copper_tablet",
        face_id: "copper_tablet",
        name: "Copper Tablet",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "3d5ff67a219c942e5f6ed893880ecd3e7d31e2cf393359c4e9fa3a78ba48f663",
    },
    NormalIdentity {
        id: "contagion_clasp",
        face_id: "contagion_clasp",
        name: "Contagion Clasp",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "bc6ad4a0c8909cde99e22ec416813f1c8d5fd32b0188b2836dfffa922430caa0",
    },
    NormalIdentity {
        id: "fleeting_image",
        face_id: "fleeting_image",
        name: "Fleeting Image",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Creature", "Illusion"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        keywords: &[Keyword::Flying],
        fingerprint: "52f44f8af9d98e92a895072889e1cd3d79a177fad8034271a4e42d59c1b0d05b",
    },
    NormalIdentity {
        id: "sliptide_serpent",
        face_id: "sliptide_serpent",
        name: "Sliptide Serpent",
        cost: "{4}{U}{U}",
        mana_value: 6,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Creature", "Serpent"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(4),
        keywords: &[],
        fingerprint: "a3206ed1019add3ba239833899e083a9da30960f9ca34b9fbdeb2bc0b0c662ec",
    },
    NormalIdentity {
        id: "noggle_bridgebreaker",
        face_id: "noggle_bridgebreaker",
        name: "Noggle Bridgebreaker",
        cost: "{2}{U/R}{U/R}",
        mana_value: 4,
        colors: &[Color::Blue, Color::Red],
        color_identity: &[Color::Blue, Color::Red],
        types: &["Creature", "Noggle", "Rogue"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "8e9db067f53128139c1fbb8b84f6fef8c1dfad4ba6415cb3b8931fff6790024f",
    },
    NormalIdentity {
        id: "stonecloaker",
        face_id: "stonecloaker",
        name: "Stonecloaker",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Gargoyle"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(2),
        keywords: &[Keyword::Flash, Keyword::Flying],
        fingerprint: "cb6f1748a834319b0e7b0f32f42ea00c87668afc32786f3f723b30b29e4450b1",
    },
    NormalIdentity {
        id: "thornscape_apprentice",
        face_id: "thornscape_apprentice",
        name: "Thornscape Apprentice",
        cost: "{G}",
        mana_value: 1,
        colors: &[Color::Green],
        color_identity: &[Color::White, Color::Red, Color::Green],
        types: &["Creature", "Human", "Wizard"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "1893c0445a93af628fba91e66654c2af2c97dc0262804826801014a32ef74fd7",
    },
    NormalIdentity {
        id: "marshal_of_zhalfir",
        face_id: "marshal_of_zhalfir",
        name: "Marshal of Zhalfir",
        cost: "{W}{U}",
        mana_value: 2,
        colors: &[Color::White, Color::Blue],
        color_identity: &[Color::White, Color::Blue],
        types: &["Creature", "Human", "Knight"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "93abf9e24694ec9e02f47220012f0de7a6df7b1f0a4a71558550c5650dd02172",
    },
    NormalIdentity {
        id: "poison_dart_frog",
        face_id: "poison_dart_frog",
        name: "Poison Dart Frog",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Frog"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        keywords: &[Keyword::Reach],
        fingerprint: "ed0b063962f9272b065bc2bb8d19daf1658f6f2ee8e7c95eb70532e7c92883a4",
    },
    NormalIdentity {
        id: "carnivorous_moss-beast",
        face_id: "carnivorous_moss_beast",
        name: "Carnivorous Moss-Beast",
        cost: "{4}{G}{G}",
        mana_value: 6,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Plant", "Elemental", "Beast"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(5),
        keywords: &[],
        fingerprint: "d8fc6f755f976129e39e754df34071dfb9832783b8437a867d23f71c277ebb03",
    },
    NormalIdentity {
        id: "uktabi_faerie",
        face_id: "uktabi_faerie",
        name: "Uktabi Faerie",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Faerie"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        keywords: &[Keyword::Flying],
        fingerprint: "a65f9aeca747a889fb1e1533bd79f692e9911a2d5e119f32c91817897bb439aa",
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
        card.color_identity().as_slice(),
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
        f.spell_effect.is_empty(),
        "{}: no flat spell effect",
        case.id
    );
    assert!(f.spell_program.is_none(), "{}: no spell program", case.id);
    assert!(f.custom_effect.is_none(), "{}: no custom effect", case.id);
    assert!(
        registry::global().id_for_name(case.name) == Some(case.id),
        "{}: name resolution",
        case.id
    );
}

fn assert_mana_cost_with(actual: &AbilityCost, expected: &str, id: &str) {
    match actual {
        AbilityCost::Mana(mana) => assert_eq!(mana.to_string(), expected, "{id}"),
        other => panic!("{id}: expected mana cost, got {other:?}"),
    }
}

fn assert_single_target_group(
    targeting: Option<&tricerules_cards::primitives::TargetingDef>,
    min: u32,
    max: u32,
    effect_indices: &[u32],
    id: &str,
) {
    let targeting = targeting.unwrap_or_else(|| panic!("{id}: missing targeting"));
    assert_eq!(targeting.groups.len(), 1, "{id}: one target group");
    let group = &targeting.groups[0];
    assert_eq!(
        (group.min, group.max),
        (min, max),
        "{id}: target cardinality"
    );
    assert_eq!(group.effect_indices, effect_indices, "{id}: effect indices");
}

fn produce_options(effect: &SpellEffectKind) -> Vec<(u32, u32, u32, u32, u32, u32)> {
    let SpellEffectKind::ProduceMana { options, .. } = effect else {
        panic!("expected ProduceMana, got {effect:?}");
    };
    options
        .iter()
        .map(|o| (o.w, o.u, o.b, o.r, o.g, o.c))
        .collect()
}

#[test]
fn q197_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q197_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}

#[test]
fn q197_artifact_utility_shapes() {
    // Bat'leth: entry -2/-2 to opponent creature, attached +2/+0, equip {2}.
    let batleth = face("batleth");
    assert!(batleth.keywords.is_empty() && batleth.spell_effect.is_empty());
    let [trigger] = batleth.triggered_abilities.as_slice() else {
        panic!("batleth: one entry trigger");
    };
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: -2,
            toughness: -2,
            subject: EffectSubject::Chosen(filter),
            ..
        }] if filter.kind == TargetKind::Creature
            && filter.controller == TargetController::Opponent
    ));
    assert_single_target_group(trigger.targeting.as_ref(), 1, 1, &[0], "batleth trigger");
    let [static_ability] = batleth.static_abilities.as_slice() else {
        panic!("batleth: attached modifier");
    };
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        &static_ability.definition,
        StaticAbilityDef::AttachedModifier {
            delta_power: 2,
            delta_toughness: 0,
            ..
        }
    ));
    let [equip] = batleth.activated_abilities.as_slice() else {
        panic!("batleth: one equip ability");
    };
    assert_eq!(
        equip.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(equip.costs.len(), 1);
    assert_mana_cost_with(&equip.costs[0], "{2}", "batleth");
    assert!(matches!(
        equip.effect.as_slice(),
        [SpellEffectKind::Equip { target }]
            if target.kind == TargetKind::Creature
                && target.controller == TargetController::You
    ));
    assert!(equip.targeting.is_none() && equip.program.is_none());

    // Type-2 Phaser: entry taps and stuns an opponent creature, attached +3/+0, equip {3}.
    let phaser = face("type-2_phaser");
    let [trigger] = phaser.triggered_abilities.as_slice() else {
        panic!("type-2_phaser: one entry trigger");
    };
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        trigger.effect.as_slice(),
        [
            SpellEffectKind::Tap { subject: EffectSubject::Chosen(first) },
            SpellEffectKind::PutCounters {
                counter: CounterKind::Stun,
                count: Amount::Fixed(1),
                subject: EffectSubject::Chosen(second),
            },
        ] if first.kind == TargetKind::Creature
            && first.controller == TargetController::Opponent
            && second.kind == TargetKind::Creature
            && second.controller == TargetController::Opponent
            && first == second
    ));
    assert_single_target_group(trigger.targeting.as_ref(), 1, 1, &[0, 1], "phaser trigger");
    let [static_ability] = phaser.static_abilities.as_slice() else {
        panic!("type-2_phaser: attached modifier");
    };
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        &static_ability.definition,
        StaticAbilityDef::AttachedModifier {
            delta_power: 3,
            delta_toughness: 0,
            ..
        }
    ));
    let [equip] = phaser.activated_abilities.as_slice() else {
        panic!("type-2_phaser: one equip ability");
    };
    assert_eq!(
        equip.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(equip.costs.len(), 1);
    assert_mana_cost_with(&equip.costs[0], "{3}", "type-2_phaser");
    assert!(matches!(
        equip.effect.as_slice(),
        [SpellEffectKind::Equip { target }]
            if target.kind == TargetKind::Creature
                && target.controller == TargetController::You
    ));

    // Thrór's Map: Legendary artifact, ETB basic-land hand search, loot program.
    let map = face("thrors_map");
    assert_eq!(map.supertypes, ["Legendary"]);
    let [trigger] = map.triggered_abilities.as_slice() else {
        panic!("thrors_map: one entry trigger");
    };
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    let [SpellEffectKind::SearchLibrary {
        who,
        optional,
        count,
        filter,
        destination,
        shuffle,
        reveal,
        ..
    }] = trigger.effect.as_slice()
    else {
        panic!("thrors_map: basic-land search");
    };
    assert_eq!(*who, PlayerRecipient::Controller);
    assert!(!optional);
    assert_eq!(*count, 1);
    let filter = filter.as_ref().expect("basic-land filter");
    assert_eq!(filter.card_type, Some(CardTypeFilter::BasicLand));
    assert_eq!(*destination, SearchDestination::Hand);
    assert!(*shuffle && *reveal);
    let [loot] = map.activated_abilities.as_slice() else {
        panic!("thrors_map: loot ability");
    };
    assert_eq!(loot.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(loot.costs.len(), 2);
    assert_mana_cost_with(&loot.costs[0], "{2}", "thrors_map");
    assert_eq!(loot.costs[1], AbilityCost::Tap);
    assert!(loot.effect.is_empty());
    let program = loot
        .program
        .as_ref()
        .expect("thrors_map: draw/discard program");
    let [draw, discard] = program.body.steps.as_slice() else {
        panic!("thrors_map: two program steps");
    };
    assert!(matches!(
        &draw.kind,
        InstructionKind::Perform(effect)
            if matches!(
                effect.as_ref(),
                SpellEffectKind::Draw {
                    who: PlayerRecipient::Controller,
                    count: Amount::Fixed(1),
                }
            )
    ));
    assert!(matches!(
        &discard.kind,
        InstructionKind::Perform(effect)
            if matches!(
                effect.as_ref(),
                SpellEffectKind::Discard {
                    who: PlayerRecipient::Controller,
                    quantity: tricerules_cards::primitives::DiscardQuantity::Exact(1),
                }
            )
    ));

    // Copper Tablet: each player's upkeep, damage that player.
    let tablet = face("copper_tablet");
    let [trigger] = tablet.triggered_abilities.as_slice() else {
        panic!("copper_tablet: one upkeep trigger");
    };
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        trigger.trigger,
        TriggerCondition::AtBeginningOfUpkeep {
            player: CastTriggerPlayer::AnyPlayer,
        }
    );
    assert_eq!(
        trigger.effect.as_slice(),
        [SpellEffectKind::DamagePlayer {
            amount: Amount::Fixed(1),
            who: PlayerRecipient::AffectedPlayer,
        }]
    );
    assert!(tablet.activated_abilities.is_empty() && tablet.static_abilities.is_empty());

    // Contagion Clasp: entry -1/-1 counter and {4}, {T} Proliferate program.
    let clasp = face("contagion_clasp");
    let [trigger] = clasp.triggered_abilities.as_slice() else {
        panic!("contagion_clasp: one entry trigger");
    };
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature
    ));
    assert_single_target_group(trigger.targeting.as_ref(), 1, 1, &[0], "clasp trigger");
    let [activate] = clasp.activated_abilities.as_slice() else {
        panic!("contagion_clasp: one proliferate ability");
    };
    assert_eq!(
        activate.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(activate.costs.len(), 2);
    assert_mana_cost_with(&activate.costs[0], "{4}", "contagion_clasp");
    assert_eq!(activate.costs[1], AbilityCost::Tap);
    assert!(activate.effect.is_empty() && activate.targeting.is_none());
    let program = activate
        .program
        .as_ref()
        .expect("contagion_clasp: proliferate program");
    let [proliferate] = program.body.steps.as_slice() else {
        panic!("contagion_clasp: one program step");
    };
    assert!(matches!(
        &proliferate.kind,
        InstructionKind::Perform(effect) if matches!(effect.as_ref(), SpellEffectKind::Proliferate)
    ));
}

#[test]
fn q197_return_to_hand_shapes() {
    for (id, expected_ability_cost, presentation_line) in [
        ("fleeting_image", "{1}{U}", 2),
        ("sliptide_serpent", "{3}{U}", 1),
    ] {
        let f = face(id);
        let [bounce] = f.activated_abilities.as_slice() else {
            panic!("{id}: one self-bounce ability");
        };
        assert_eq!(
            bounce.presentation,
            AbilityPresentation::OracleLines(vec![presentation_line])
        );
        assert_eq!(bounce.source_zone, AbilitySourceZone::Battlefield);
        assert_eq!(bounce.timing, ActivationTiming::Normal);
        assert_eq!(bounce.costs.len(), 1);
        assert_mana_cost_with(&bounce.costs[0], expected_ability_cost, id);
        assert_eq!(
            bounce.effect.as_slice(),
            [SpellEffectKind::ReturnToOwnersHand {
                subject: EffectSubject::Source,
            }]
        );
        assert!(bounce.targeting.is_none() && bounce.program.is_none());
        assert!(f.triggered_abilities.is_empty() && f.static_abilities.is_empty());
    }
    assert_eq!(face("fleeting_image").keywords, [Keyword::Flying]);
    assert!(face("sliptide_serpent").keywords.is_empty());

    // Noggle Bridgebreaker: hybrid cost and non-targeted choose-and-return land trigger.
    let noggle = face("noggle_bridgebreaker");
    let [trigger] = noggle.triggered_abilities.as_slice() else {
        panic!("noggle_bridgebreaker: one entry trigger");
    };
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(trigger.effect.is_empty() && trigger.targeting.is_none());
    let program = trigger.program.as_ref().expect("noggle: return program");
    let [choose, return_land] = program.body.steps.as_slice() else {
        panic!("noggle: two program steps");
    };
    assert!(matches!(
        &choose.kind,
        InstructionKind::Perform(effect)
            if matches!(
                effect.as_ref(),
                SpellEffectKind::ChoosePermanents { filter, min: 1, max: 1, .. }
                    if filter.kind == TargetKind::AnyPermanent
                        && filter.permanent_types == [PermanentTypeFilter::Land]
                        && filter.controller == TargetController::You
            )
    ));
    assert!(matches!(
        &return_land.kind,
        InstructionKind::Perform(effect)
            if matches!(
                effect.as_ref(),
                SpellEffectKind::ReturnToOwnersHand {
                    subject: EffectSubject::PreviousEffectObject,
                }
            )
    ));

    // Stonecloaker: Flash/Flying, non-targeted return creature, targeted graveyard exile.
    let cloaker = face("stonecloaker");
    assert_eq!(cloaker.keywords, [Keyword::Flash, Keyword::Flying]);
    let [return_trigger, exile_trigger] = cloaker.triggered_abilities.as_slice() else {
        panic!("stonecloaker: two entry triggers");
    };
    assert_eq!(
        return_trigger.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        return_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(return_trigger.effect.is_empty() && return_trigger.targeting.is_none());
    let program = return_trigger
        .program
        .as_ref()
        .expect("stonecloaker: return program");
    let [choose, return_creature] = program.body.steps.as_slice() else {
        panic!("stonecloaker: two program steps");
    };
    assert!(matches!(
        &choose.kind,
        InstructionKind::Perform(effect)
            if matches!(
                effect.as_ref(),
                SpellEffectKind::ChoosePermanents { filter, min: 1, max: 1, .. }
                    if filter.kind == TargetKind::Creature
                        && filter.controller == TargetController::You
            )
    ));
    assert!(matches!(
        &return_creature.kind,
        InstructionKind::Perform(effect)
            if matches!(
                effect.as_ref(),
                SpellEffectKind::ReturnToOwnersHand {
                    subject: EffectSubject::PreviousEffectObject,
                }
            )
    ));
    assert_eq!(
        exile_trigger.presentation,
        AbilityPresentation::OracleLines(vec![4])
    );
    assert_eq!(
        exile_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(matches!(
        exile_trigger.effect.as_slice(),
        [SpellEffectKind::MoveGraveyardCards {
            filter,
            destination: GraveyardDestination::Exile,
            ..
        }] if filter.owner == GraveyardOwner::AnyPlayer
    ));
    assert_single_target_group(
        exile_trigger.targeting.as_ref(),
        1,
        1,
        &[0],
        "stonecloaker exile",
    );
    assert!(exile_trigger.program.is_none());
}

#[test]
fn q197_activated_creature_shapes() {
    // Thornscape Apprentice: two colored {T} abilities.
    let thorn = face("thornscape_apprentice");
    assert!(thorn.keywords.is_empty());
    let [first_strike, tap] = thorn.activated_abilities.as_slice() else {
        panic!("thornscape_apprentice: two activated abilities");
    };
    assert_eq!(
        first_strike.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(first_strike.costs.len(), 2);
    assert_mana_cost_with(&first_strike.costs[0], "{R}", "thornscape_apprentice");
    assert_eq!(first_strike.costs[1], AbilityCost::Tap);
    assert!(matches!(
        first_strike.effect.as_slice(),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Chosen(filter),
            keywords,
        }] if filter.kind == TargetKind::Creature && keywords.as_slice() == [Keyword::FirstStrike]
    ));
    assert_single_target_group(
        first_strike.targeting.as_ref(),
        1,
        1,
        &[0],
        "thornscape first strike",
    );
    assert_eq!(tap.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(tap.costs.len(), 2);
    assert_mana_cost_with(&tap.costs[0], "{W}", "thornscape_apprentice");
    assert_eq!(tap.costs[1], AbilityCost::Tap);
    assert!(matches!(
        tap.effect.as_slice(),
        [SpellEffectKind::Tap {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature
    ));
    assert_single_target_group(tap.targeting.as_ref(), 1, 1, &[0], "thornscape tap");
    assert!(first_strike.program.is_none() && tap.program.is_none());

    // Marshal of Zhalfir: other-Knight anthem and tap another target creature.
    let marshal = face("marshal_of_zhalfir");
    assert!(marshal.keywords.is_empty());
    let [static_ability] = marshal.static_abilities.as_slice() else {
        panic!("marshal_of_zhalfir: anthem");
    };
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        &static_ability.definition,
        StaticAbilityDef::AnthemPt {
            filter,
            condition: None,
            delta_power: 1,
            delta_toughness: 1,
        } if filter.controller == Some(CreatureScopeController::YouControl)
            && filter.exclude_self
            && filter.matching.required_subtypes == ["Knight"]
    ));
    let [tap] = marshal.activated_abilities.as_slice() else {
        panic!("marshal_of_zhalfir: one tap ability");
    };
    assert_eq!(tap.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(tap.costs.len(), 2);
    assert_mana_cost_with(&tap.costs[0], "{W}{U}", "marshal_of_zhalfir");
    assert_eq!(tap.costs[1], AbilityCost::Tap);
    assert!(matches!(
        tap.effect.as_slice(),
        [SpellEffectKind::Tap {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature
            && filter.excluded_objects == [TargetObjectExclusion::Source]
    ));
    assert_single_target_group(tap.targeting.as_ref(), 1, 1, &[0], "marshal tap");

    // Poison Dart Frog: Reach, five-color mana ability, {2} deathtouch grant.
    let frog = face("poison_dart_frog");
    assert_eq!(frog.keywords, [Keyword::Reach]);
    let [mana, deathtouch] = frog.activated_abilities.as_slice() else {
        panic!("poison_dart_frog: two activated abilities");
    };
    assert_eq!(mana.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(mana.costs, [AbilityCost::Tap]);
    assert_eq!(
        produce_options(&mana.effect[0]),
        vec![
            (1, 0, 0, 0, 0, 0),
            (0, 1, 0, 0, 0, 0),
            (0, 0, 1, 0, 0, 0),
            (0, 0, 0, 1, 0, 0),
            (0, 0, 0, 0, 1, 0),
        ]
    );
    assert_eq!(
        frog.color_identity(),
        [Color::Green],
        "any-color mana output does not add color identity"
    );
    assert_eq!(
        deathtouch.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(deathtouch.costs.len(), 1);
    assert_mana_cost_with(&deathtouch.costs[0], "{2}", "poison_dart_frog");
    assert!(matches!(
        deathtouch.effect.as_slice(),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords,
        }] if keywords.as_slice() == [Keyword::Deathtouch]
    ));
    assert!(mana.targeting.is_none() && deathtouch.targeting.is_none());
    assert!(mana.program.is_none() && deathtouch.program.is_none());

    // Carnivorous Moss-Beast: {5}{G}{G} +1/+1 counter on itself.
    let beast = face("carnivorous_moss-beast");
    assert!(beast.keywords.is_empty() && beast.triggered_abilities.is_empty());
    let [counter] = beast.activated_abilities.as_slice() else {
        panic!("carnivorous_moss-beast: one activated ability");
    };
    assert_eq!(
        counter.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(counter.costs.len(), 1);
    assert_mana_cost_with(&counter.costs[0], "{5}{G}{G}", "carnivorous_moss-beast");
    assert_eq!(
        counter.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }]
    );
    assert!(counter.targeting.is_none() && counter.program.is_none());

    // Uktabi Faerie: Flying, {3}{G}, sacrifice self: destroy target artifact.
    let faerie = face("uktabi_faerie");
    assert_eq!(faerie.keywords, [Keyword::Flying]);
    let [destroy] = faerie.activated_abilities.as_slice() else {
        panic!("uktabi_faerie: one activated ability");
    };
    assert_eq!(
        destroy.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(destroy.costs.len(), 2);
    assert_mana_cost_with(&destroy.costs[0], "{3}{G}", "uktabi_faerie");
    assert_eq!(destroy.costs[1], AbilityCost::SacrificeSelf);
    assert!(matches!(
        destroy.effect.as_slice(),
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::AnyPermanent
            && filter.permanent_types == [PermanentTypeFilter::Artifact]
    ));
    assert_single_target_group(destroy.targeting.as_ref(), 1, 1, &[0], "uktabi faerie");
    assert!(destroy.program.is_none());
}
