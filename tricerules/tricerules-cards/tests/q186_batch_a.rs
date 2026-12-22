#![allow(unused_imports)]
//! Registry conformance for the queue-v186 three-family batch:
//!
//! * `q186-01-etb-modal-extensions`: Cleanup Crew, Dominion Assault Force,
//!   Rogue Artificial Intelligence, Saurian Symbiote.
//! * `q186-02-destroy-and-draw`: Annihilate, Mirrodin Avenged, You Are Already Dead.
//! * `q186-03-modal-removal`: Return to Nature, Start from Scratch, Tyrant's Scorn,
//!   Repel the Vile, Cast into the Fire.
//!
//! Every name, cost, type line, color, mana value and fingerprint below is printed data from the
//! pinned Scryfall bulk or the printed Oracle text, never a value read back from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, Amount, CardTypeFilter, CounterKind, DamageDivision,
    EffectSubject, GraveyardDestination, GraveyardOwner, Keyword, LibraryPartitionKind,
    PermanentTypeFilter, PlayerRecipient, PowerComparison, SpellEffectKind, TargetController,
    TargetKind, TriggerCondition, ZoneCardFilter,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Layout, ManaCost, ModalDef,
    ModeDef,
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
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    triggered: usize,
    activated: usize,
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "cleanup_crew",
        face_id: "cleanup_crew",
        name: "Cleanup Crew",
        cost: "{4}{G}{G}",
        mana_value: 6,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Human", "Citizen"],
        power: Some(6),
        toughness: Some(6),
        keywords: &[],
        triggered: 1,
        activated: 0,
        fingerprint: "f6041def61ba3a14f1ecb2f6aa28556bed924266d614c9194bc76399b668017e",
    },
    NormalIdentity {
        id: "dominion_assault_force",
        face_id: "dominion_assault_force",
        name: "Dominion Assault Force",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Jem'Hadar", "Warrior"],
        power: Some(4),
        toughness: Some(4),
        keywords: &[Keyword::Vigilance],
        triggered: 1,
        activated: 0,
        fingerprint: "817fab5617261bed7870fec570eac9554adcf5135caf4cb31a159168e9e81a30",
    },
    NormalIdentity {
        id: "rogue_artificial_intelligence",
        face_id: "rogue_artificial_intelligence",
        name: "Rogue Artificial Intelligence",
        cost: "{4}{B}{B}",
        mana_value: 6,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Artifact", "Creature", "Construct"],
        power: Some(6),
        toughness: Some(5),
        keywords: &[],
        triggered: 1,
        activated: 1,
        fingerprint: "8c9c3962f7cce6d3a33879a611ef904ff11b048466a94d840d5e5552e83fe94a",
    },
    NormalIdentity {
        id: "saurian_symbiote",
        face_id: "saurian_symbiote",
        name: "Saurian Symbiote",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Fungus", "Dinosaur"],
        power: Some(2),
        toughness: Some(3),
        keywords: &[Keyword::Reach],
        triggered: 1,
        activated: 0,
        fingerprint: "e8b1099a8a937c2ac095de357f6603f5f50689073148be4d3a4490e9e378151f",
    },
    NormalIdentity {
        id: "annihilate",
        face_id: "annihilate",
        name: "Annihilate",
        cost: "{3}{B}{B}",
        mana_value: 5,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        triggered: 0,
        activated: 0,
        fingerprint: "355559c4c35960be438a2b19a4c995abb0b6f8057106f6733688048c05afcede",
    },
    NormalIdentity {
        id: "mirrodin_avenged",
        face_id: "mirrodin_avenged",
        name: "Mirrodin Avenged",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        triggered: 0,
        activated: 0,
        fingerprint: "d70d4f3bd42bd9261ca84c63d8b9131f6ec433b51c9f4d6baa1bd85f74bfc976",
    },
    NormalIdentity {
        id: "you_are_already_dead",
        face_id: "you_are_already_dead",
        name: "You Are Already Dead",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        triggered: 0,
        activated: 0,
        fingerprint: "d70d4f3bd42bd9261ca84c63d8b9131f6ec433b51c9f4d6baa1bd85f74bfc976",
    },
    NormalIdentity {
        id: "return_to_nature",
        face_id: "return_to_nature",
        name: "Return to Nature",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        triggered: 0,
        activated: 0,
        fingerprint: "dc7082cb4613c4c61dcdf9aa1ecda03f529e7ec0553765368e5b238a586a5ccd",
    },
    NormalIdentity {
        id: "start_from_scratch",
        face_id: "start_from_scratch",
        name: "Start from Scratch",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Sorcery", "Lesson"],
        power: None,
        toughness: None,
        keywords: &[],
        triggered: 0,
        activated: 0,
        fingerprint: "d42af85de087c3827cc2b281dce124a672cd67152f94f0f77dbe14f5278cefad",
    },
    NormalIdentity {
        id: "tyrants_scorn",
        face_id: "tyrants_scorn",
        name: "Tyrant's Scorn",
        cost: "{U}{B}",
        mana_value: 2,
        colors: &[Color::Blue, Color::Black],
        color_identity: &[Color::Blue, Color::Black],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        triggered: 0,
        activated: 0,
        fingerprint: "4f5c092b9acbe47c15483354514e5688efa93d5871f8b8118bcac335c0dc9fe8",
    },
    NormalIdentity {
        id: "repel_the_vile",
        face_id: "repel_the_vile",
        name: "Repel the Vile",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        triggered: 0,
        activated: 0,
        fingerprint: "4e89fbcbce99e84a381d9687baae93e7c0ae15bdb4cc37cc0d5f1de262785190",
    },
    NormalIdentity {
        id: "cast_into_the_fire",
        face_id: "cast_into_the_fire",
        name: "Cast into the Fire",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        triggered: 0,
        activated: 0,
        fingerprint: "44a15fc40b0bfb307dc869df99f989bed987cc178fb69191d4046ec059a0de52",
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
    assert_eq!(f.mana_cost, cost(case.cost), "{}: printed cost", case.id);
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
    assert!(f.supertypes.is_empty(), "{}: no supertypes", case.id);
    assert_eq!(f.types, case.types, "{}: types", case.id);
    assert_eq!(f.power, case.power, "{}: power", case.id);
    assert_eq!(f.toughness, case.toughness, "{}: toughness", case.id);
    assert_eq!(f.keywords, case.keywords, "{}: keywords", case.id);
    assert_eq!(
        f.triggered_abilities.len(),
        case.triggered,
        "{}: triggered ability count",
        case.id
    );
    assert_eq!(
        f.activated_abilities.len(),
        case.activated,
        "{}: activated ability count",
        case.id
    );
    assert!(
        f.spell_keywords.is_empty(),
        "{}: no spell keywords",
        case.id
    );
    assert!(
        f.static_abilities.is_empty(),
        "{}: no static abilities",
        case.id
    );
    assert!(
        f.characteristic_defining_abilities.is_empty(),
        "{}: no CDA",
        case.id
    );
    assert!(f.spell_program.is_none(), "{}: no spell program", case.id);
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: name resolution",
        case.id
    );
}

#[test]
fn q186_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

fn one_target_group<'a>(
    mode: &'a ModeDef,
    id: &str,
    min: u32,
    max: u32,
) -> &'a tricerules_cards::primitives::TargetGroupDef {
    let targeting = mode
        .targeting
        .as_ref()
        .unwrap_or_else(|| panic!("{id}: mode owns one targeting definition"));
    let [group] = targeting.groups.as_slice() else {
        panic!("{id}: one target group");
    };
    assert_eq!((group.min, group.max), (min, max), "{id}: target count");
    assert_eq!(group.effect_indices, [0], "{id}: binds effect 0");
    group
}

fn trigger_modal(
    id: &str,
    ability_lines: Vec<u16>,
    mode_ids: &[&str],
    mode_lines: &[u16],
) -> (ModalDef, Vec<ModeDef>) {
    let f = face(id);
    assert!(f.spell_effect.is_empty(), "{id}: no spell effect");
    assert!(f.modal_spell.is_none(), "{id}: no modal spell");
    let [ability] = f.triggered_abilities.as_slice() else {
        panic!("{id}: one triggered ability");
    };
    assert_eq!(ability.ability_id.as_str(), "triggered_01", "{id}");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(ability_lines),
        "{id}: trigger presentation"
    );
    assert_eq!(
        ability.trigger,
        TriggerCondition::WhenSelfEntersBattlefield,
        "{id}"
    );
    assert!(!ability.may, "{id}");
    assert!(
        ability.effect.is_empty(),
        "{id}: modal replaces flat effects"
    );
    assert!(ability.program.is_none(), "{id}: no ability program");
    assert!(ability.targeting.is_none(), "{id}: modes own targets");
    let modal = ability.modal.as_ref().expect("printed choose one");
    assert_eq!((modal.min_modes, modal.max_modes), (1, 1), "{id}");
    assert_eq!(modal.modes.len(), mode_ids.len(), "{id}: printed bullets");
    for (index, mode) in modal.modes.iter().enumerate() {
        assert_eq!(mode.mode_id.as_str(), mode_ids[index], "{id}: mode id");
        assert_eq!(
            mode.presentation,
            AbilityPresentation::OracleLines(vec![mode_lines[index]]),
            "{id}: mode {index} presentation"
        );
        assert!(mode.program.is_none(), "{id}: legacy mode body");
        assert!(mode.linked_cast_cost.is_none(), "{id}");
    }
    (modal.clone(), modal.modes.clone())
}

#[test]
fn q186_etb_modal_extensions_match_printed_shapes() {
    let f = face("cleanup_crew");
    assert!(f.keywords.is_empty(), "cleanup_crew: no keyword");
    assert!(
        f.activated_abilities.is_empty(),
        "cleanup_crew: no activation"
    );
    let (_, modes) = trigger_modal(
        "cleanup_crew",
        vec![1, 2, 3, 4, 5],
        &[
            "destroy_artifact",
            "destroy_enchantment",
            "exile_graveyard_card",
            "gain_life",
        ],
        &[2, 3, 4, 5],
    );
    assert!(
        matches!(
            modes[0].effects.as_slice(),
            [SpellEffectKind::Destroy {
                subject: EffectSubject::Chosen(filter),
            }] if filter.kind == TargetKind::AnyPermanent
                && filter.permanent_types == [PermanentTypeFilter::Artifact]
        ),
        "cleanup_crew: destroy target artifact"
    );
    one_target_group(&modes[0], "cleanup_crew mode 0", 1, 1);
    assert!(
        matches!(
            modes[1].effects.as_slice(),
            [SpellEffectKind::Destroy {
                subject: EffectSubject::Chosen(filter),
            }] if filter.kind == TargetKind::AnyPermanent
                && filter.permanent_types == [PermanentTypeFilter::Enchantment]
        ),
        "cleanup_crew: destroy target enchantment"
    );
    one_target_group(&modes[1], "cleanup_crew mode 1", 1, 1);
    let [SpellEffectKind::MoveGraveyardCards {
        filter,
        destination: GraveyardDestination::Exile,
        ..
    }] = modes[2].effects.as_slice()
    else {
        panic!("cleanup_crew: exile target card from a graveyard");
    };
    assert_eq!(filter.owner, GraveyardOwner::AnyPlayer);
    assert!(filter.card.is_none());
    one_target_group(&modes[2], "cleanup_crew mode 2", 1, 1);
    assert!(
        matches!(
            modes[3].effects.as_slice(),
            [SpellEffectKind::GainLife {
                amount: Amount::Fixed(4),
                who: PlayerRecipient::Controller,
            }]
        ),
        "cleanup_crew: gain 4 life"
    );
    assert!(modes[3].targeting.is_none());

    let f = face("dominion_assault_force");
    assert_eq!(f.keywords, vec![Keyword::Vigilance]);
    assert!(f.activated_abilities.is_empty());
    let (_, modes) = trigger_modal(
        "dominion_assault_force",
        vec![2, 3, 4],
        &["exile_graveyard_card", "surveil_1"],
        &[3, 4],
    );
    let [SpellEffectKind::MoveGraveyardCards {
        filter,
        destination: GraveyardDestination::Exile,
        ..
    }] = modes[0].effects.as_slice()
    else {
        panic!("dominion_assault_force: exile target graveyard card");
    };
    assert_eq!(filter.owner, GraveyardOwner::AnyPlayer);
    assert!(filter.card.is_none());
    one_target_group(&modes[0], "dominion_assault_force mode 0", 1, 1);
    assert!(
        matches!(
            modes[1].effects.as_slice(),
            [SpellEffectKind::LibraryPartition {
                count: 1,
                top_min: 0,
                top_max: None,
                kind: LibraryPartitionKind::Surveil,
            }]
        ),
        "dominion_assault_force: surveil 1"
    );
    assert!(modes[1].targeting.is_none());

    let f = face("rogue_artificial_intelligence");
    assert!(f.keywords.is_empty());
    let (_, modes) = trigger_modal(
        "rogue_artificial_intelligence",
        vec![1, 2, 3],
        &["gain_life", "surveil_2"],
        &[2, 3],
    );
    assert!(
        matches!(
            modes[0].effects.as_slice(),
            [SpellEffectKind::GainLife {
                amount: Amount::Fixed(3),
                who: PlayerRecipient::Controller,
            }]
        ),
        "rogue_artificial_intelligence: gain 3 life"
    );
    assert!(modes[0].targeting.is_none());
    assert!(
        matches!(
            modes[1].effects.as_slice(),
            [SpellEffectKind::LibraryPartition {
                count: 2,
                top_min: 0,
                top_max: None,
                kind: LibraryPartitionKind::Surveil,
            }]
        ),
        "rogue_artificial_intelligence: surveil 2"
    );
    assert!(modes[1].targeting.is_none());
    let [activation] = f.activated_abilities.as_slice() else {
        panic!("rogue_artificial_intelligence: one basic-landcycling ability");
    };
    assert_eq!(activation.ability_id.as_str(), "activated_01");
    assert_eq!(
        activation.presentation,
        AbilityPresentation::OracleLines(vec![4])
    );
    assert_eq!(activation.source_zone, AbilitySourceZone::Hand);
    assert!(matches!(
        activation.costs.as_slice(),
        [AbilityCost::Mana(mana), AbilityCost::DiscardSelf] if mana.to_string() == "{2}"
    ));
    assert!(activation.targeting.is_none());
    let [SpellEffectKind::SearchLibrary {
        filter: Some(filter),
        reveal: true,
        ..
    }] = activation.effect.as_slice()
    else {
        panic!("rogue_artificial_intelligence: basic landcycling search");
    };
    assert_eq!(filter.card_type, Some(CardTypeFilter::BasicLand));

    let f = face("saurian_symbiote");
    assert_eq!(f.keywords, vec![Keyword::Reach]);
    assert!(f.activated_abilities.is_empty());
    let (_, modes) = trigger_modal(
        "saurian_symbiote",
        vec![2, 3, 4],
        &["counter", "saproling"],
        &[3, 4],
    );
    assert!(
        matches!(
            modes[0].effects.as_slice(),
            [SpellEffectKind::PutCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
                subject: EffectSubject::Source,
            }]
        ),
        "saurian_symbiote: self +1/+1 counter"
    );
    assert!(modes[0].targeting.is_none());
    assert!(
        matches!(
            modes[1].effects.as_slice(),
            [SpellEffectKind::CreateTokens {
                token,
                count: Amount::Fixed(1),
                who: PlayerRecipient::Controller,
                tapped: false,
                sacrifice_timing: None, power_toughness: None }] if token == "saproling_g_1_1"
        ),
        "saurian_symbiote: create one Saproling token"
    );
    assert!(modes[1].targeting.is_none());
}

#[test]
fn q186_destroy_and_draw_match_printed_shapes() {
    // Annihilate: destroy target nonblack creature without regeneration, then draw one.
    let f = face("annihilate");
    assert!(f.modal_spell.is_none());
    assert!(f.triggered_abilities.is_empty());
    assert!(f.activated_abilities.is_empty());
    let [first, second] = f.spell_effect.as_slice() else {
        panic!("annihilate: two spell effects");
    };
    let SpellEffectKind::DestroyPreventingRegeneration {
        subject: EffectSubject::Chosen(filter),
    } = first
    else {
        panic!("annihilate: first effect prevents regeneration");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(filter.controller, TargetController::Any);
    assert_eq!(filter.not_color, Some(Color::Black));
    assert!(filter.was_dealt_damage_this_turn.is_none());
    assert!(matches!(
        second,
        SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            who: PlayerRecipient::Controller,
        }
    ));
    let targeting = f.targeting.as_ref().expect("annihilate targeting");
    let [group] = targeting.groups.as_slice() else {
        panic!("annihilate: one target group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(group.effect_indices, [0]);

    for id in ["mirrodin_avenged", "you_are_already_dead"] {
        let f = face(id);
        assert!(f.modal_spell.is_none(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        let [first, second] = f.spell_effect.as_slice() else {
            panic!("{id}: two spell effects");
        };
        let SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        } = first
        else {
            panic!("{id}: first effect destroys");
        };
        assert_eq!(filter.kind, TargetKind::Creature, "{id}");
        assert_eq!(filter.controller, TargetController::Any, "{id}");
        assert_eq!(filter.was_dealt_damage_this_turn, Some(true), "{id}");
        assert!(filter.not_color.is_none(), "{id}");
        assert!(matches!(
            second,
            SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                who: PlayerRecipient::Controller,
            }
        ));
        let targeting = f.targeting.as_ref().expect("targeting");
        let [group] = targeting.groups.as_slice() else {
            panic!("{id}: one target group");
        };
        assert_eq!((group.min, group.max), (1, 1), "{id}");
        assert_eq!(group.effect_indices, [0], "{id}");
    }
}

fn modal_spell(id: &str, mode_ids: &[&str], mode_lines: &[u16]) -> Vec<ModeDef> {
    let f = face(id);
    assert!(f.spell_effect.is_empty(), "{id}: no flat spell effect");
    assert!(f.triggered_abilities.is_empty(), "{id}: no trigger");
    assert!(f.activated_abilities.is_empty(), "{id}: no activation");
    assert!(f.spell_program.is_none(), "{id}: no spell program");
    let modal = f.modal_spell.as_ref().expect("printed choose one");
    assert_eq!((modal.min_modes, modal.max_modes), (1, 1), "{id}");
    assert_eq!(modal.modes.len(), mode_ids.len(), "{id}: printed bullets");
    for (index, mode) in modal.modes.iter().enumerate() {
        assert_eq!(mode.mode_id.as_str(), mode_ids[index], "{id}: mode id");
        assert_eq!(
            mode.presentation,
            AbilityPresentation::OracleLines(vec![mode_lines[index]]),
            "{id}: mode {index} presentation"
        );
        assert!(mode.program.is_none(), "{id}: legacy mode body");
        assert!(mode.linked_cast_cost.is_none(), "{id}");
    }
    modal.modes.clone()
}

#[test]
fn q186_modal_removal_match_printed_shapes() {
    // Return to Nature: destroy artifact / destroy enchantment / exile graveyard card.
    let modes = modal_spell(
        "return_to_nature",
        &[
            "destroy_artifact",
            "destroy_enchantment",
            "exile_graveyard_card",
        ],
        &[2, 3, 4],
    );
    assert!(
        matches!(
            modes[0].effects.as_slice(),
            [SpellEffectKind::Destroy {
                subject: EffectSubject::Chosen(filter),
            }] if filter.kind == TargetKind::AnyPermanent
                && filter.permanent_types == [PermanentTypeFilter::Artifact]
        ),
        "return_to_nature: destroy target artifact"
    );
    one_target_group(&modes[0], "return_to_nature mode 0", 1, 1);
    assert!(
        matches!(
            modes[1].effects.as_slice(),
            [SpellEffectKind::Destroy {
                subject: EffectSubject::Chosen(filter),
            }] if filter.kind == TargetKind::AnyPermanent
                && filter.permanent_types == [PermanentTypeFilter::Enchantment]
        ),
        "return_to_nature: destroy target enchantment"
    );
    one_target_group(&modes[1], "return_to_nature mode 1", 1, 1);
    let [SpellEffectKind::MoveGraveyardCards {
        filter,
        destination: GraveyardDestination::Exile,
        ..
    }] = modes[2].effects.as_slice()
    else {
        panic!("return_to_nature: exile target graveyard card");
    };
    assert_eq!(filter.owner, GraveyardOwner::AnyPlayer);
    assert!(filter.card.is_none());
    one_target_group(&modes[2], "return_to_nature mode 2", 1, 1);

    // Start from Scratch: 1 damage to any target, or destroy target artifact.
    let modes = modal_spell(
        "start_from_scratch",
        &["damage_any_target", "destroy_artifact"],
        &[2, 3],
    );
    assert!(
        matches!(
            modes[0].effects.as_slice(),
            [SpellEffectKind::DamageTarget {
                amount: Amount::Fixed(1),
                target,
            }] if target.kind == TargetKind::AnyTarget
        ),
        "start_from_scratch: 1 damage to any target"
    );
    one_target_group(&modes[0], "start_from_scratch mode 0", 1, 1);
    assert!(
        matches!(
            modes[1].effects.as_slice(),
            [SpellEffectKind::Destroy {
                subject: EffectSubject::Chosen(filter),
            }] if filter.kind == TargetKind::AnyPermanent
                && filter.permanent_types == [PermanentTypeFilter::Artifact]
        ),
        "start_from_scratch: destroy target artifact"
    );
    one_target_group(&modes[1], "start_from_scratch mode 1", 1, 1);

    // Tyrant's Scorn: destroy creature with mana value <= 3, or return target creature to hand.
    let modes = modal_spell(
        "tyrants_scorn",
        &["destroy_creature_mv3", "return_creature"],
        &[2, 3],
    );
    assert!(
        matches!(
            modes[0].effects.as_slice(),
            [SpellEffectKind::Destroy {
                subject: EffectSubject::Chosen(filter),
            }] if filter.kind == TargetKind::Creature
                && filter.max_mana_value == Some(3)
        ),
        "tyrants_scorn: destroy target creature with mana value 3 or less"
    );
    one_target_group(&modes[0], "tyrants_scorn mode 0", 1, 1);
    assert!(
        matches!(
            modes[1].effects.as_slice(),
            [SpellEffectKind::ReturnToOwnersHand {
                subject: EffectSubject::Chosen(filter),
            }] if filter.kind == TargetKind::Creature
        ),
        "tyrants_scorn: return target creature to owner's hand"
    );
    one_target_group(&modes[1], "tyrants_scorn mode 1", 1, 1);

    // Repel the Vile: exile creature with power 4 or greater, or exile target enchantment.
    let modes = modal_spell(
        "repel_the_vile",
        &["exile_creature", "exile_enchantment"],
        &[2, 3],
    );
    assert!(
        matches!(
            modes[0].effects.as_slice(),
            [SpellEffectKind::Exile {
                subject: EffectSubject::Chosen(filter),
                ..
            }] if filter.kind == TargetKind::Creature
                && filter.power == Some(PowerComparison::AtLeast(4))
        ),
        "repel_the_vile: exile target creature with power 4 or greater"
    );
    one_target_group(&modes[0], "repel_the_vile mode 0", 1, 1);
    assert!(
        matches!(
            modes[1].effects.as_slice(),
            [SpellEffectKind::Exile {
                subject: EffectSubject::Chosen(filter),
                ..
            }] if filter.kind == TargetKind::AnyPermanent
                && filter.permanent_types == [PermanentTypeFilter::Enchantment]
        ),
        "repel_the_vile: exile target enchantment"
    );
    one_target_group(&modes[1], "repel_the_vile mode 1", 1, 1);

    // Cast into the Fire: 1 damage to each of up to two target creatures, or exile target artifact.
    let modes = modal_spell(
        "cast_into_the_fire",
        &["damage_two_creatures", "exile_artifact"],
        &[2, 3],
    );
    assert!(
        matches!(
            modes[0].effects.as_slice(),
            [SpellEffectKind::DamageTargets {
                amount: Amount::Fixed(1),
                target,
                division: DamageDivision::PerTarget,
                extra_mana_per_target: 0,
            }] if target.kind == TargetKind::Creature
        ),
        "cast_into_the_fire: 1 damage to each of up to two target creatures"
    );
    one_target_group(&modes[0], "cast_into_the_fire mode 0", 0, 2);
    assert!(
        matches!(
            modes[1].effects.as_slice(),
            [SpellEffectKind::Exile {
                subject: EffectSubject::Chosen(filter),
                ..
            }] if filter.kind == TargetKind::AnyPermanent
                && filter.permanent_types == [PermanentTypeFilter::Artifact]
        ),
        "cast_into_the_fire: exile target artifact"
    );
    one_target_group(&modes[1], "cast_into_the_fire mode 1", 1, 1);
}

#[test]
fn q186_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
