#![allow(unused_imports)]
//! Registry conformance for the queue-v195 three-family batch:
//!
//! * `q195-01-targeted-utility-lands`: Rogue's Passage, Smoldering Spires, Sunscorched Desert.
//! * `q195-02-mana-utility-artifacts`: Commander's Sphere, Murmuring Volume, Snapping Voidcraw,
//!   Savvy Profiteer.
//! * `q195-03-sacrifice-activated-utility`: Cephalid Scout, Dawntreader Elk, Dedicated Martyr,
//!   Font of Fortunes, Gibbering Barricade.
//!
//! Every name, cost, type line, color, mana value, body and fingerprint below is printed data
//! from the pinned Scryfall bulk or printed Oracle text, never a value read back from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, CardTypeFilter,
    CombatRestrictionScope, EffectSubject, EntersTappedAffected, Keyword, ObjectFilter,
    PermanentTypeFilter, PlayerRecipient, SearchDestination, SpellEffectKind, StaticAbilityDef,
    TargetController, TargetKind, TargetOwner, TriggerCondition, ZoneCardFilter,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, CharacteristicDefiningAbility, Color,
    Layout, ManaCost,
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
        id: "rogues_passage",
        face_id: "rogues_passage",
        name: "Rogue's Passage",
        cost: "",
        mana_value: 0,
        colors: &[],
        color_identity: &[],
        types: &["Land"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "676c36326c266ddbf34fe189f965f8a33e2f8fdfa1b52cae5f5d4285d946ac9d",
    },
    NormalIdentity {
        id: "smoldering_spires",
        face_id: "smoldering_spires",
        name: "Smoldering Spires",
        cost: "",
        mana_value: 0,
        colors: &[],
        color_identity: &[Color::Red],
        types: &["Land"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "4caf8068c9737a2224b235186ef6267b3fbd634872cdd73ae144b25af090c239",
    },
    NormalIdentity {
        id: "sunscorched_desert",
        face_id: "sunscorched_desert",
        name: "Sunscorched Desert",
        cost: "",
        mana_value: 0,
        colors: &[],
        color_identity: &[],
        types: &["Land", "Desert"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "b640080df58b5da73ee9ff57788782936951d37ac9c6581c94d858d5600d2b7d",
    },
    NormalIdentity {
        id: "commanders_sphere",
        face_id: "commanders_sphere",
        name: "Commander's Sphere",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "ab4d68163ac1876e79356dcf6b450da86ce42df4de2bcf00c4046b9a0f804948",
    },
    NormalIdentity {
        id: "murmuring_volume",
        face_id: "murmuring_volume",
        name: "Murmuring Volume",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        types: &["Artifact", "Book"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "cb2e49bbc981ef007543944cdf121ba72a71dc631a07e78a4c5e36093418fd69",
    },
    NormalIdentity {
        id: "snapping_voidcraw",
        face_id: "snapping_voidcraw",
        name: "Snapping Voidcraw",
        cost: "{1}{G}{U}",
        mana_value: 3,
        colors: &[],
        color_identity: &[Color::Blue, Color::Green],
        types: &["Creature", "Eldrazi", "Turtle"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "bc145391339acacef6b32ddecc673fdd33e9ae87dad03b898c9d84f22838c703",
    },
    NormalIdentity {
        id: "savvy_profiteer",
        face_id: "savvy_profiteer",
        name: "Savvy Profiteer",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Creature", "Ferengi", "Rogue"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "cc0453fd88d331300d2d7feb0e0cbee2a28937ee8fd7c726a94d059f763e9d0f",
    },
    NormalIdentity {
        id: "cephalid_scout",
        face_id: "cephalid_scout",
        name: "Cephalid Scout",
        cost: "{1}{U}",
        mana_value: 2,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Creature", "Octopus", "Wizard", "Scout"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        keywords: &[Keyword::Flying],
        fingerprint: "7e3db01d3687e9aa786d1103b3a7daa9d4e0cbd9c95857f47db8fb5f36323aed",
    },
    NormalIdentity {
        id: "dawntreader_elk",
        face_id: "dawntreader_elk",
        name: "Dawntreader Elk",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Elk"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "5e65e15210ad2db2539b39a09dd05f0ab8408e529f3ba4703e35a1bdbfeff391",
    },
    NormalIdentity {
        id: "dedicated_martyr",
        face_id: "dedicated_martyr",
        name: "Dedicated Martyr",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Human", "Cleric"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "ba6e2ab840e2452e6ecd557746b69484d33be82e8bd75262aa36bbe74957c606",
    },
    NormalIdentity {
        id: "font_of_fortunes",
        face_id: "font_of_fortunes",
        name: "Font of Fortunes",
        cost: "{1}{U}",
        mana_value: 2,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Enchantment"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "b40b0faf32e78fee0e952f5c0b4a39a19652a71cfcd70ac758fc37d5dd64c2f2",
    },
    NormalIdentity {
        id: "gibbering_barricade",
        face_id: "gibbering_barricade",
        name: "Gibbering Barricade",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Nightmare", "Wall"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(4),
        keywords: &[Keyword::Defender],
        fingerprint: "80ca64953e3e16ef727ea3d54c7b1f61c9c593c1f32c08e924c61b8792dbe6f8",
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
        f.protections.is_empty(),
        "{}: no protection qualities",
        case.id
    );
    assert!(
        f.spell_keywords.is_empty(),
        "{}: no spell keywords",
        case.id
    );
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

fn produce_options(effect: &SpellEffectKind) -> Vec<(u32, u32, u32, u32, u32, u32)> {
    let SpellEffectKind::ProduceMana { options, .. } = effect else {
        panic!("expected ProduceMana, got {effect:?}");
    };
    options
        .iter()
        .map(|o| (o.w, o.u, o.b, o.r, o.g, o.c))
        .collect()
}

fn assert_single_target_group(
    targeting: Option<&tricerules_cards::primitives::TargetingDef>,
    min: u32,
    max: u32,
    effect_indices: &[u32],
) {
    let targeting = targeting.expect("targeting definition");
    assert_eq!(targeting.groups.len(), 1);
    let group = &targeting.groups[0];
    assert_eq!((group.min, group.max), (min, max));
    assert_eq!(group.effect_indices, effect_indices);
}

#[test]
fn q195_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q195_land_shapes() {
    // Rogue's Passage: {T}: Add {C} and {4}, {T}: target creature can't be blocked.
    let passage = face("rogues_passage");
    assert!(passage.mana_cost.is_empty());
    assert!(passage.keywords.is_empty());
    assert!(passage.triggered_abilities.is_empty());
    let [mana, unblockable] = passage.activated_abilities.as_slice() else {
        panic!("rogues_passage: two activated abilities");
    };
    assert_eq!(mana.presentation, AbilityPresentation::OracleLines(vec![1]));
    assert_eq!(mana.costs, [AbilityCost::Tap]);
    assert_eq!(produce_options(&mana.effect[0]), vec![(0, 0, 0, 0, 0, 1)]);
    assert!(mana.targeting.is_none() && mana.program.is_none());
    assert_eq!(
        unblockable.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(unblockable.costs.len(), 2);
    assert_mana_cost_with(&unblockable.costs[0], "{4}", "rogues_passage");
    assert_eq!(unblockable.costs[1], AbilityCost::Tap);
    let [SpellEffectKind::ApplyCombatRestriction { scope, restriction }] =
        unblockable.effect.as_slice()
    else {
        panic!("rogues_passage: combat restriction effect");
    };
    let CombatRestrictionScope::Chosen(target) = scope else {
        panic!("rogues_passage: chosen creature restriction");
    };
    assert_eq!(target.kind, TargetKind::Creature);
    assert_eq!(target.controller, TargetController::Any);
    assert_eq!(target.owner, TargetOwner::Any);
    assert_eq!(
        (restriction.cant_be_blocked, restriction.cant_block),
        (true, false)
    );
    assert_single_target_group(unblockable.targeting.as_ref(), 1, 1, &[0]);

    // Smoldering Spires: enters tapped, ETB target creature can't block, {T}: Add {R}.
    let spires = face("smoldering_spires");
    assert!(spires.mana_cost.is_empty());
    let [entry] = spires.static_abilities.as_slice() else {
        panic!("smoldering_spires: one static ability");
    };
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        entry.definition,
        StaticAbilityDef::EntersTapped {
            affected: EntersTappedAffected::Self_,
            condition: None,
            unless_cost: None,
        }
    );
    let [trigger] = spires.triggered_abilities.as_slice() else {
        panic!("smoldering_spires: one triggered ability");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let [SpellEffectKind::ApplyCombatRestriction { scope, restriction }] =
        trigger.effect.as_slice()
    else {
        panic!("smoldering_spires: combat restriction");
    };
    let CombatRestrictionScope::Chosen(target) = scope else {
        panic!("smoldering_spires: chosen creature");
    };
    assert_eq!(target.kind, TargetKind::Creature);
    assert_eq!(target.controller, TargetController::Any);
    assert_eq!(target.owner, TargetOwner::Any);
    assert_eq!(
        (restriction.cant_block, restriction.cant_be_blocked),
        (true, false)
    );
    assert_single_target_group(trigger.targeting.as_ref(), 1, 1, &[0]);
    let [red] = spires.activated_abilities.as_slice() else {
        panic!("smoldering_spires: one activated ability");
    };
    assert_eq!(red.presentation, AbilityPresentation::OracleLines(vec![3]));
    assert_eq!(red.costs, [AbilityCost::Tap]);
    assert_eq!(produce_options(&red.effect[0]), vec![(0, 0, 0, 1, 0, 0)]);

    // Sunscorched Desert: ETB 1 damage to target player or planeswalker, {T}: Add {C}.
    let desert = face("sunscorched_desert");
    assert!(desert.mana_cost.is_empty());
    assert_eq!(
        desert.types.iter().map(String::as_str).collect::<Vec<_>>(),
        ["Land", "Desert"]
    );
    let [trigger] = desert.triggered_abilities.as_slice() else {
        panic!("sunscorched_desert: one triggered ability");
    };
    assert!(desert.static_abilities.is_empty());
    assert!(desert.characteristic_defining_abilities.is_empty());
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    let [SpellEffectKind::DamageTarget { amount, target }] = trigger.effect.as_slice() else {
        panic!("sunscorched_desert: damage effect");
    };
    assert_eq!(*amount, Amount::Fixed(1));
    let branches = target
        .any_of
        .as_ref()
        .expect("player-or-planeswalker branch");
    assert_eq!(branches.len(), 2);
    assert_eq!(branches[0].kind, TargetKind::AnyPlayer);
    assert_eq!(branches[0].controller, TargetController::Any);
    assert_eq!(branches[0].owner, TargetOwner::Any);
    assert_eq!(branches[1].kind, TargetKind::AnyPermanent);
    assert_eq!(branches[1].controller, TargetController::Any);
    assert_eq!(branches[1].owner, TargetOwner::Any);
    assert_eq!(
        branches[1].permanent_types,
        vec![PermanentTypeFilter::Planeswalker]
    );
    assert_single_target_group(trigger.targeting.as_ref(), 1, 1, &[0]);
    let [colorless] = desert.activated_abilities.as_slice() else {
        panic!("sunscorched_desert: one activated ability");
    };
    assert_eq!(
        colorless.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(colorless.costs, [AbilityCost::Tap]);
    assert_eq!(
        produce_options(&colorless.effect[0]),
        vec![(0, 0, 0, 0, 0, 1)]
    );
}

#[test]
fn q195_artifact_shapes() {
    // Commander's Sphere: commander-identity mana and sacrifice-self draw.
    let sphere = face("commanders_sphere");
    assert_eq!(
        sphere.types.iter().map(String::as_str).collect::<Vec<_>>(),
        ["Artifact"]
    );
    let [mana, draw] = sphere.activated_abilities.as_slice() else {
        panic!("commanders_sphere: two activated abilities");
    };
    assert_eq!(mana.presentation, AbilityPresentation::OracleLines(vec![1]));
    assert_eq!(mana.costs, [AbilityCost::Tap]);
    let [SpellEffectKind::ProduceMana {
        options,
        commander_color_identity,
        ..
    }] = mana.effect.as_slice()
    else {
        panic!("commanders_sphere: commander-identity ProduceMana");
    };
    assert!(options.is_empty());
    assert!(*commander_color_identity);
    assert_eq!(draw.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(draw.costs, [AbilityCost::SacrificeSelf]);
    let [SpellEffectKind::Draw { who, count }] = draw.effect.as_slice() else {
        panic!("commanders_sphere: draw one");
    };
    assert_eq!(*who, PlayerRecipient::Controller);
    assert_eq!(*count, Amount::Fixed(1));

    // Murmuring Volume: five-color tap mana and {2}, {T}, discard draw.
    let volume = face("murmuring_volume");
    assert_eq!(
        volume.types.iter().map(String::as_str).collect::<Vec<_>>(),
        ["Artifact", "Book"]
    );
    let [mana, loot] = volume.activated_abilities.as_slice() else {
        panic!("murmuring_volume: two activated abilities");
    };
    assert_eq!(mana.presentation, AbilityPresentation::OracleLines(vec![1]));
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
    assert_eq!(loot.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(loot.costs.len(), 3);
    assert_mana_cost_with(&loot.costs[0], "{2}", "murmuring_volume");
    assert_eq!(loot.costs[1], AbilityCost::Tap);
    assert_eq!(loot.costs[2], AbilityCost::Discard);
    assert!(matches!(
        loot.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    ));

    // Snapping Voidcraw: Devoid CDA, {T}: Add {C}{C}, {3}{C}, {T}: draw.
    let craw = face("snapping_voidcraw");
    let [devoid] = craw.characteristic_defining_abilities.as_slice() else {
        panic!("snapping_voidcraw: one Devoid CDA");
    };
    assert_eq!(
        devoid.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(devoid.definition, CharacteristicDefiningAbility::Devoid);
    let [mana, draw] = craw.activated_abilities.as_slice() else {
        panic!("snapping_voidcraw: two activated abilities");
    };
    assert_eq!(mana.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(mana.costs, [AbilityCost::Tap]);
    assert_eq!(produce_options(&mana.effect[0]), vec![(0, 0, 0, 0, 0, 2)]);
    assert_eq!(draw.presentation, AbilityPresentation::OracleLines(vec![3]));
    assert_eq!(draw.costs.len(), 2);
    assert_mana_cost_with(&draw.costs[0], "{3}{C}", "snapping_voidcraw");
    assert_eq!(draw.costs[1], AbilityCost::Tap);
    assert!(matches!(
        draw.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    ));

    // Savvy Profiteer: {T}: Add {R} and {3}, {T}: create a Treasure token.
    let profiteer = face("savvy_profiteer");
    let [mana, treasure] = profiteer.activated_abilities.as_slice() else {
        panic!("savvy_profiteer: two activated abilities");
    };
    assert_eq!(mana.presentation, AbilityPresentation::OracleLines(vec![1]));
    assert_eq!(mana.costs, [AbilityCost::Tap]);
    assert_eq!(produce_options(&mana.effect[0]), vec![(0, 0, 0, 1, 0, 0)]);
    assert_eq!(
        treasure.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(treasure.costs.len(), 2);
    assert_mana_cost_with(&treasure.costs[0], "{3}", "savvy_profiteer");
    assert_eq!(treasure.costs[1], AbilityCost::Tap);
    let [SpellEffectKind::CreateTokens {
        token,
        count,
        who,
        tapped,
        sacrifice_timing,
        power_toughness: None,
    }] = treasure.effect.as_slice()
    else {
        panic!("savvy_profiteer: Treasure token");
    };
    assert_eq!(token, "treasure");
    assert_eq!(*count, Amount::Fixed(1));
    assert_eq!(*who, PlayerRecipient::Controller);
    assert!(!tapped && sacrifice_timing.is_none());
}

#[test]
fn q195_sacrifice_shapes() {
    // Cephalid Scout: Flying, {2}{U}, sacrifice a land: draw a card.
    let scout = face("cephalid_scout");
    assert_eq!(scout.keywords, [Keyword::Flying]);
    let [draw] = scout.activated_abilities.as_slice() else {
        panic!("cephalid_scout: one activated ability");
    };
    assert_eq!(draw.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(draw.costs.len(), 2);
    assert_mana_cost_with(&draw.costs[0], "{2}{U}", "cephalid_scout");
    let AbilityCost::SacrificePermanent { filter, count } = &draw.costs[1] else {
        panic!("cephalid_scout: sacrifice land cost");
    };
    assert_eq!(*count, 1);
    assert_eq!(
        filter.controller,
        tricerules_cards::primitives::TargetController::You
    );
    assert_eq!(filter.permanent_types, vec![PermanentTypeFilter::Land]);
    assert!(matches!(
        draw.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    ));
    assert!(draw.targeting.is_none() && draw.program.is_none());

    // Dawntreader Elk: {G}, sacrifice self: search a basic land onto the battlefield tapped.
    let elk = face("dawntreader_elk");
    let [search] = elk.activated_abilities.as_slice() else {
        panic!("dawntreader_elk: one activated ability");
    };
    assert_eq!(
        search.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(search.costs.len(), 2);
    assert_mana_cost_with(&search.costs[0], "{G}", "dawntreader_elk");
    assert_eq!(search.costs[1], AbilityCost::SacrificeSelf);
    let [SpellEffectKind::SearchLibrary {
        who,
        optional,
        count,
        filter,
        destination,
        shuffle,
        reveal,
        ..
    }] = search.effect.as_slice()
    else {
        panic!("dawntreader_elk: search library");
    };
    assert_eq!(*who, PlayerRecipient::Controller);
    assert!(!optional);
    assert_eq!(*count, 1);
    assert!(*shuffle && !reveal);
    let filter = filter.as_ref().expect("basic-land filter");
    assert_eq!(filter.card_type, Some(CardTypeFilter::BasicLand));
    assert_eq!(
        *destination,
        SearchDestination::Battlefield { tapped: true }
    );
    assert!(search.targeting.is_none() && search.program.is_none());

    // Dedicated Martyr: {W}, sacrifice self: gain 3 life.
    let martyr = face("dedicated_martyr");
    let [life] = martyr.activated_abilities.as_slice() else {
        panic!("dedicated_martyr: one activated ability");
    };
    assert_eq!(life.presentation, AbilityPresentation::OracleLines(vec![1]));
    assert_eq!(life.costs.len(), 2);
    assert_mana_cost_with(&life.costs[0], "{W}", "dedicated_martyr");
    assert_eq!(life.costs[1], AbilityCost::SacrificeSelf);
    assert_eq!(
        life.effect.as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Fixed(3),
            who: PlayerRecipient::Controller,
        }]
    );
    assert!(life.targeting.is_none() && life.program.is_none());

    // Font of Fortunes: {1}{U}, sacrifice self: draw two cards.
    let font = face("font_of_fortunes");
    let [draw_two] = font.activated_abilities.as_slice() else {
        panic!("font_of_fortunes: one activated ability");
    };
    assert_eq!(
        draw_two.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(draw_two.costs.len(), 2);
    assert_mana_cost_with(&draw_two.costs[0], "{1}{U}", "font_of_fortunes");
    assert_eq!(draw_two.costs[1], AbilityCost::SacrificeSelf);
    assert!(matches!(
        draw_two.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(2),
        }]
    ));
    assert!(draw_two.targeting.is_none() && draw_two.program.is_none());

    // Gibbering Barricade: Defender, {2}{B}, sacrifice a creature: gain 1 life and draw a card.
    let barricade = face("gibbering_barricade");
    assert_eq!(barricade.keywords, [Keyword::Defender]);
    let [drain] = barricade.activated_abilities.as_slice() else {
        panic!("gibbering_barricade: one activated ability");
    };
    assert_eq!(
        drain.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(drain.costs.len(), 2);
    assert_mana_cost_with(&drain.costs[0], "{2}{B}", "gibbering_barricade");
    let AbilityCost::SacrificePermanent { filter, count } = &drain.costs[1] else {
        panic!("gibbering_barricade: sacrifice creature cost");
    };
    assert_eq!(*count, 1);
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(
        filter.controller,
        tricerules_cards::primitives::TargetController::You
    );
    assert!(filter.excluded_objects.is_empty());
    assert_eq!(
        drain.effect.as_slice(),
        [
            SpellEffectKind::GainLife {
                amount: Amount::Fixed(1),
                who: PlayerRecipient::Controller,
            },
            SpellEffectKind::Draw {
                who: PlayerRecipient::Controller,
                count: Amount::Fixed(1),
            }
        ]
    );
    assert!(drain.targeting.is_none() && drain.program.is_none());
}

#[test]
fn q195_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
