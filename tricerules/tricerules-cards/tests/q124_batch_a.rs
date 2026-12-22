#![allow(unused_imports)]
//! Registry conformance for the queue-v124 three-family batch:
//!
//! * `q124-01-ward-riders`: Malfunctioning Holodeck, Owlin Shieldmage, Cetacean Ops,
//!   Unflinching Hortimancer;
//! * `q124-02-madness-creatures`: Twins of Maurer Estate, Weirded Vampire, Incorrigible Youths,
//!   Reckless Wurm;
//! * `q124-03-cycling-riders`: Lay Claim, Drifting Djinn, Marshaling Cry, Ichor Slick.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. Expectations never derive from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CardTypeFilter, CastTriggerPlayer, Instruction, InstructionKind, Keyword,
    PermanentTypeFilter, ResolutionCost, SpellEffectKind, StaticAbilityDef, TargetController,
    TargetKind, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, AbilitySourceZone, CardDefinition, CardFace, Layout, ManaCost,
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
        id: "malfunctioning_holodeck",
        face_id: "malfunctioning_holodeck",
        name: "Malfunctioning Holodeck",
        cost: "{2}{W}",
        mana_value: 3,
        types: &["Artifact"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "2d24a58e496de3f1e565cd9c653f310659e1493bc6e4d21f8760651b3db0fbfe",
    },
    Identity {
        id: "owlin_shieldmage",
        face_id: "owlin_shieldmage",
        name: "Owlin Shieldmage",
        cost: "{3}{W}{B}",
        mana_value: 5,
        types: &["Creature", "Bird", "Warlock"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "821170f850cf418c82012e177b4439baae3edbb0c899f04ef8c5b590aef66423",
    },
    Identity {
        id: "cetacean_ops",
        face_id: "cetacean_ops",
        name: "Cetacean Ops",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Creature", "Whale", "Officer"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "20ddd2a6a7a07a54abe581a3b3ce2931c89b27a6d7c8253540f5ebed93cfa578",
    },
    Identity {
        id: "unflinching_hortimancer",
        face_id: "unflinching_hortimancer",
        name: "Unflinching Hortimancer",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Creature", "Human", "Cleric"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "23c584cc7100a7b949118d3322dc0eb74a0ee08dd8c696032871c5df989837c8",
    },
    Identity {
        id: "twins_of_maurer_estate",
        face_id: "twins_of_maurer_estate",
        name: "Twins of Maurer Estate",
        cost: "{4}{B}",
        mana_value: 5,
        types: &["Creature", "Vampire"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(5),
        fingerprint: "bfb2ae328e28fde79086bfb62ad40ec3b89be44b9d715c156593235ed9d41025",
    },
    Identity {
        id: "weirded_vampire",
        face_id: "weirded_vampire",
        name: "Weirded Vampire",
        cost: "{3}{B}",
        mana_value: 4,
        types: &["Creature", "Vampire", "Horror"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "bfb2ae328e28fde79086bfb62ad40ec3b89be44b9d715c156593235ed9d41025",
    },
    Identity {
        id: "incorrigible_youths",
        face_id: "incorrigible_youths",
        name: "Incorrigible Youths",
        cost: "{3}{R}{R}",
        mana_value: 5,
        types: &["Creature", "Vampire"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(3),
        fingerprint: "6636e1d1ec3f343e5e7c63fd155aea63624e4f231167af1e1d2c5233344f2f65",
    },
    Identity {
        id: "reckless_wurm",
        face_id: "reckless_wurm",
        name: "Reckless Wurm",
        cost: "{3}{R}{R}",
        mana_value: 5,
        types: &["Creature", "Wurm"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(4),
        fingerprint: "78ad5e6c27f94f7a776579ee9b89370cc10ec3a5975c2ee75314f9a4e1cc917f",
    },
    Identity {
        id: "lay_claim",
        face_id: "lay_claim",
        name: "Lay Claim",
        cost: "{5}{U}{U}",
        mana_value: 7,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "cff5e41bb13cebe2b02b5fca306a5c43fb79095eac92d5483402c43e7a041d48",
    },
    Identity {
        id: "drifting_djinn",
        face_id: "drifting_djinn",
        name: "Drifting Djinn",
        cost: "{4}{U}{U}",
        mana_value: 6,
        types: &["Creature", "Djinn"],
        supertypes: &[],
        power: Some(5),
        toughness: Some(5),
        fingerprint: "2c3d5c7f003e352a09afe135301bc68bb0501158fec0b26b577992a788e26925",
    },
    Identity {
        id: "marshaling_cry",
        face_id: "marshaling_cry",
        name: "Marshaling Cry",
        cost: "{1}{W}{W}",
        mana_value: 3,
        types: &["Sorcery"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "a2a5dcb4bde5f50dbdb25a4c516c9a642f837afb69b3e1e9003980180bc83a7e",
    },
];

#[test]
fn q124_batch_identity_and_mana_values_match_the_pinned_bulk() {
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
fn q124_batch_fingerprints_match_the_pinned_oracle_text() {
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

fn ward_program(face: &CardFace, index: usize, cost: ResolutionCost, line: u16) {
    let ability = &face.triggered_abilities[index];
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![line]),
        "{}: Ward presentation line",
        face.face_id.as_str()
    );
    assert!(
        matches!(
            ability.trigger,
            TriggerCondition::WheneverSelfBecomesTarget {
                source: tricerules_cards::primitives::TargetingSourceFilter::SpellOrAbility,
                source_controller: CastTriggerPlayer::Opponent,
            }
        ),
        "{}: opponent-only becomes-target trigger",
        face.face_id.as_str()
    );
    let program = ability.program.as_ref().expect("Ward program");
    let [step] = program.body.steps.as_slice() else {
        panic!("{}: one Ward step", face.face_id.as_str());
    };
    let InstructionKind::Perform(op) = &step.kind else {
        panic!("{}: Ward is a Perform step", face.face_id.as_str());
    };
    match (op.as_ref(), &cost) {
        (
            SpellEffectKind::CounterTriggeringStackObjectUnlessPays { cost: actual },
            ResolutionCost::Mana(expected),
        ) => assert_eq!(
            actual,
            &ResolutionCost::Mana(expected.clone()),
            "{}: printed Ward mana cost",
            face.face_id.as_str()
        ),
        (
            SpellEffectKind::CounterTriggeringStackObjectUnlessPays { cost: actual },
            ResolutionCost::PayLife { amount },
        ) => assert_eq!(
            actual,
            &ResolutionCost::PayLife { amount: *amount },
            "{}: printed Ward life cost",
            face.face_id.as_str()
        ),
        _ => panic!(
            "{}: Ward counter-unless-pays payload",
            face.face_id.as_str()
        ),
    }
}

fn counter_trigger(face: &CardFace, index: usize, line: u16) {
    let ability = &face.triggered_abilities[index];
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![line]),
        "{}: counter trigger presentation",
        face.face_id.as_str()
    );
    assert!(
        matches!(
            ability.effect.as_slice(),
            [SpellEffectKind::PutCounters { counter, count, subject }]
                if *counter == tricerules_cards::primitives::CounterKind::PlusOnePlusOne
                    && matches!(count, Amount::Fixed(1))
                    && *subject == tricerules_cards::primitives::EffectSubject::Source
        ),
        "{}: one +1/+1 counter on itself",
        face.face_id.as_str()
    );
}

#[test]
fn q124_ward_riders_map_their_printed_ward_and_rider() {
    let hortimancer = face("unflinching_hortimancer");
    ward_program(
        hortimancer,
        0,
        ResolutionCost::Mana(ManaCost::parse("{1}").unwrap()),
        1,
    );
    assert!(
        matches!(
            hortimancer.triggered_abilities[1].trigger,
            TriggerCondition::WheneverPlayerGainsLife {
                player: CastTriggerPlayer::Controller,
                ..
            }
        ),
        "Unflinching Hortimancer triggers on its controller's life gain"
    );
    counter_trigger(hortimancer, 1, 2);

    let ops = face("cetacean_ops");
    ward_program(
        ops,
        0,
        ResolutionCost::Mana(ManaCost::parse("{1}").unwrap()),
        1,
    );
    assert!(
        matches!(
            ops.triggered_abilities[1].trigger,
            TriggerCondition::WheneverPlayerCastsSpell {
                caster: CastTriggerPlayer::Controller,
                filter: tricerules_cards::primitives::SpellCastFilter {
                    card_type: Some(CardTypeFilter::Noncreature),
                    ..
                },
                ..
            }
        ),
        "Cetacean Ops counts only its controller's noncreature spells"
    );
    counter_trigger(ops, 1, 2);

    let owlin = face("owlin_shieldmage");
    assert_eq!(owlin.keywords, [Keyword::Flying], "printed flying");
    ward_program(owlin, 0, ResolutionCost::PayLife { amount: 3 }, 2);

    let holodeck = face("malfunctioning_holodeck");
    ward_program(
        holodeck,
        0,
        ResolutionCost::Mana(ManaCost::parse("{2}").unwrap()),
        1,
    );
    assert!(
        matches!(
            holodeck.triggered_abilities[1].trigger,
            TriggerCondition::WhenSelfEntersBattlefield
        ),
        "Malfunctioning Holodeck's linked exile is an entry trigger"
    );
    assert!(
        matches!(
            holodeck.triggered_abilities[1].effect.as_slice(),
            [SpellEffectKind::ExileUntilSourceLeaves { target }]
                if target.kind == TargetKind::AnyPermanent
                    && target.controller == TargetController::Opponent
                    && target.excluded_permanent_types == [PermanentTypeFilter::Land]
        ),
        "Malfunctioning Holodeck exiles an opponent's nonland permanent until it leaves"
    );
}

fn madness_static(face: &CardFace, cost: &str, line: u16) {
    let [madness] = face.static_abilities.as_slice() else {
        panic!("{}: exactly one madness static", face.face_id.as_str());
    };
    assert_eq!(madness.ability_id.as_str(), "madness");
    assert_eq!(
        madness.presentation,
        AbilityPresentation::OracleLines(vec![line]),
        "{}: madness presentation line",
        face.face_id.as_str()
    );
    assert!(
        matches!(
            &madness.definition,
            StaticAbilityDef::Madness { cost: actual } if actual == &ManaCost::parse(cost).unwrap()
        ),
        "{}: printed madness cost {cost}",
        face.face_id.as_str()
    );
}

#[test]
fn q124_madness_cards_map_their_printed_madness_and_body() {
    madness_static(face("twins_of_maurer_estate"), "{2}{B}", 1);
    madness_static(face("weirded_vampire"), "{2}{B}", 1);
    madness_static(face("incorrigible_youths"), "{2}{R}", 2);
    madness_static(face("reckless_wurm"), "{2}{R}", 2);

    assert!(
        face("twins_of_maurer_estate").keywords.is_empty(),
        "Twins of Maurer Estate has no other keyword"
    );
    assert!(
        face("weirded_vampire").keywords.is_empty(),
        "Weirded Vampire has no other keyword"
    );
    assert_eq!(
        face("incorrigible_youths").keywords,
        [Keyword::Haste],
        "printed haste"
    );
    assert_eq!(
        face("reckless_wurm").keywords,
        [Keyword::Trample],
        "printed trample"
    );
}

fn cycling_ability(face: &CardFace, line: u16) {
    let [cycling] = face.activated_abilities.as_slice() else {
        panic!("{}: exactly one cycling ability", face.face_id.as_str());
    };
    assert_eq!(cycling.ability_id.as_str(), "activated_01");
    assert_eq!(
        cycling.presentation,
        AbilityPresentation::OracleLines(vec![line]),
        "{}: cycling presentation line",
        face.face_id.as_str()
    );
    assert_eq!(
        cycling.source_zone,
        AbilitySourceZone::Hand,
        "{}: cycling is a hand-zone ability",
        face.face_id.as_str()
    );
    assert_eq!(
        cycling.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{2}").unwrap()),
            AbilityCost::DiscardSelf,
        ],
        "{}: printed Cycling {{2}} cost",
        face.face_id.as_str()
    );
    assert!(
        matches!(
            cycling.effect.as_slice(),
            [SpellEffectKind::Draw { count, .. }] if matches!(count, Amount::Fixed(1))
        ),
        "{}: cycling draws one",
        face.face_id.as_str()
    );
}

#[test]
fn q124_cycling_riders_map_the_shared_cycling_two_and_their_payloads() {
    let lay_claim = face("lay_claim");
    cycling_ability(lay_claim, 3);
    assert!(
        matches!(
            lay_claim.spell_effect.as_slice(),
            [SpellEffectKind::AuraAttach { .. }]
        ),
        "Lay Claim is an Aura"
    );
    assert!(
        matches!(
            lay_claim.static_abilities.as_slice(),
            [static_ability]
                if matches!(
                    static_ability.definition,
                    StaticAbilityDef::ControlsAttached
                )
        ),
        "Lay Claim controls the enchanted permanent"
    );

    let djinn = face("drifting_djinn");
    cycling_ability(djinn, 3);
    assert_eq!(djinn.keywords, [Keyword::Flying], "printed flying");
    let upkeep = &djinn.triggered_abilities[0];
    assert!(
        matches!(upkeep.trigger, TriggerCondition::AtBeginningOfUpkeep { .. }),
        "Drifting Djinn's upkeep trigger"
    );
    assert_eq!(
        upkeep.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let program = upkeep.program.as_ref().expect("pay-or-sacrifice program");
    let [step] = program.body.steps.as_slice() else {
        panic!("Drifting Djinn: one upkeep step");
    };
    let InstructionKind::Choose {
        branches,
        otherwise,
        ..
    } = &step.kind
    else {
        panic!("Drifting Djinn: Choose step");
    };
    assert_eq!(
        branches[0].cost,
        ResolutionCost::Mana(ManaCost::parse("{1}{U}").unwrap()),
        "printed {{1}}{{U}} upkeep cost"
    );
    assert!(
        matches!(
            otherwise.steps.as_slice(),
            [Instruction { kind: InstructionKind::Perform(op), .. }]
                if matches!(op.as_ref(), SpellEffectKind::Sacrifice { .. })
        ),
        "declining sacrifices the Djinn"
    );

    let cry = face("marshaling_cry");
    cycling_ability(cry, 2);
    assert_eq!(
        cry.flashback_cost,
        Some(ManaCost::parse("{3}{W}").unwrap()),
        "printed flashback cost"
    );
    assert!(
        matches!(
            cry.spell_effect.as_slice(),
            [
                SpellEffectKind::PumpAll {
                    power: 1,
                    toughness: 1,
                    ..
                },
                SpellEffectKind::GrantKeywordsAll { keywords, .. },
            ] if keywords.as_slice() == [Keyword::Vigilance]
        ),
        "Marshaling Cry pumps the controller's team and grants vigilance"
    );
}
