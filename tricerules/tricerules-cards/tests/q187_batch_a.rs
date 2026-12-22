#![allow(unused_imports)]
//! Registry conformance for the queue-v187 three-family batch:
//!
//! * `q187-01-counter-card-selection-modal`: Soul Read, Supreme Will, Confounding Riddle.
//! * `q187-02-five-charms`: Crosis's Charm, Darigaaz's Charm, Esper Charm, Izzet Charm,
//!   Sultai Charm.
//! * `q187-03-rebound-spells`: Fantastic Elasticity, Into the Time Vortex,
//!   It's Clobberin' Time!.
//!
//! Every name, cost, type line, color, mana value and fingerprint below is printed data from the
//! pinned Scryfall bulk or the printed Oracle text, never a value read back from the definition
//! under test.
use tricerules_cards::primitives::{
    Amount, CardTypeFilter, DamageDivision, DiscardQuantity, EffectSubject, GraveyardDestination,
    GraveyardOwner, HandCardAction, Keyword, LibraryBottomOrder, PermanentTypeFilter,
    PlayerRecipient, SpellEffectKind, SpellKeyword, StackSpellFilter, TargetController, TargetKind,
    ZoneCardFilter,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Layout, ManaCost, ModalDef,
    ModeDef, SpellKeyword as ReexportedSpellKeyword,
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
    spell_keywords: &'static [SpellKeyword],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "soul_read",
        face_id: "soul_read",
        name: "Soul Read",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Instant"],
        spell_keywords: &[],
        fingerprint: "19edc1c5566ef5efdd0840fe139632d8388dd2d4b474326482cfe6b5ab099adc",
    },
    NormalIdentity {
        id: "supreme_will",
        face_id: "supreme_will",
        name: "Supreme Will",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Instant"],
        spell_keywords: &[],
        fingerprint: "cd27f3c6e2c36ee91d6754f9770ffc214e664ad1b907fdebeeba597a7001c4df",
    },
    NormalIdentity {
        id: "confounding_riddle",
        face_id: "confounding_riddle",
        name: "Confounding Riddle",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Instant"],
        spell_keywords: &[],
        fingerprint: "935f314be8e9e965069c39dff7915e9a27788ef27245c78128483f2b90ea8024",
    },
    NormalIdentity {
        id: "crosiss_charm",
        face_id: "crosiss_charm",
        name: "Crosis's Charm",
        cost: "{U}{B}{R}",
        mana_value: 3,
        colors: &[Color::Blue, Color::Black, Color::Red],
        color_identity: &[Color::Blue, Color::Black, Color::Red],
        types: &["Instant"],
        spell_keywords: &[],
        fingerprint: "7e6cd3be5052c637ac770d52966bbf5b5bb17421c1e9db75c1540dc91867f86d",
    },
    NormalIdentity {
        id: "darigaazs_charm",
        face_id: "darigaazs_charm",
        name: "Darigaaz's Charm",
        cost: "{B}{R}{G}",
        mana_value: 3,
        colors: &[Color::Black, Color::Red, Color::Green],
        color_identity: &[Color::Black, Color::Red, Color::Green],
        types: &["Instant"],
        spell_keywords: &[],
        fingerprint: "4bc29471710ea90de879f56c993ca6350535cfd439b406dd4791ac85d1919761",
    },
    NormalIdentity {
        id: "esper_charm",
        face_id: "esper_charm",
        name: "Esper Charm",
        cost: "{W}{U}{B}",
        mana_value: 3,
        colors: &[Color::White, Color::Blue, Color::Black],
        color_identity: &[Color::White, Color::Blue, Color::Black],
        types: &["Instant"],
        spell_keywords: &[],
        fingerprint: "56c32b6c0080ff3a4cdbcfc37e81fe3de70cd6f68d76e4354c511b5193b5580b",
    },
    NormalIdentity {
        id: "izzet_charm",
        face_id: "izzet_charm",
        name: "Izzet Charm",
        cost: "{U}{R}",
        mana_value: 2,
        colors: &[Color::Blue, Color::Red],
        color_identity: &[Color::Blue, Color::Red],
        types: &["Instant"],
        spell_keywords: &[],
        fingerprint: "ee16d4591d7c349e7d5b6dac89def0ef5910b5fea1ebf52ccae7698116e7cc31",
    },
    NormalIdentity {
        id: "sultai_charm",
        face_id: "sultai_charm",
        name: "Sultai Charm",
        cost: "{B}{G}{U}",
        mana_value: 3,
        colors: &[Color::Black, Color::Green, Color::Blue],
        color_identity: &[Color::Blue, Color::Black, Color::Green],
        types: &["Instant"],
        spell_keywords: &[],
        fingerprint: "87ab5c0435ffba13ade36ca4c9a5ff6e38c7432353d7be24eb3758045a1ea148",
    },
    NormalIdentity {
        id: "fantastic_elasticity",
        face_id: "fantastic_elasticity",
        name: "Fantastic Elasticity",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Sorcery"],
        spell_keywords: &[SpellKeyword::Rebound],
        fingerprint: "1429d07319703c9b2ecfcd48ff87b8781a4276b8969b67cdf65b5e708fa1154c",
    },
    NormalIdentity {
        id: "into_the_time_vortex",
        face_id: "into_the_time_vortex",
        name: "Into the Time Vortex",
        cost: "{4}{R}",
        mana_value: 5,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Sorcery"],
        spell_keywords: &[SpellKeyword::Cascade, SpellKeyword::Rebound],
        fingerprint: "5be715d06f797384aa7607a2ecd35a59f622b7615646255096ae0b2e8c49cc54",
    },
    NormalIdentity {
        id: "its_clobberin_time!",
        face_id: "its_clobberin_time",
        name: "It's Clobberin' Time!",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Sorcery"],
        spell_keywords: &[SpellKeyword::Rebound],
        fingerprint: "c9339cab732b24002316486724de4f3e52f168bddc526323e99b0fe943c3d301",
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
    assert!(f.supertypes.is_empty(), "{}: no supertypes", case.id);
    assert_eq!(f.types, case.types, "{}: types", case.id);
    assert_eq!(f.power, None, "{}: no power", case.id);
    assert_eq!(f.toughness, None, "{}: no toughness", case.id);
    assert_eq!(
        f.keywords,
        Vec::<Keyword>::new(),
        "{}: no keywords",
        case.id
    );
    assert_eq!(
        f.spell_keywords, case.spell_keywords,
        "{}: printed spell keywords",
        case.id
    );
    assert_eq!(f.triggered_abilities.len(), 0, "{}: no triggers", case.id);
    assert_eq!(
        f.activated_abilities.len(),
        0,
        "{}: no activations",
        case.id
    );
    assert!(f.static_abilities.is_empty(), "{}: no statics", case.id);
    assert!(
        f.characteristic_defining_abilities.is_empty(),
        "{}: no CDA",
        case.id
    );
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: name resolution",
        case.id
    );
}

#[test]
fn q187_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

fn modal_spell(id: &str, mode_ids: &[&str], mode_lines: &[u16]) -> Vec<ModeDef> {
    let f = face(id);
    assert!(f.spell_effect.is_empty(), "{id}: no flat spell effect");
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

fn counter_effect(effects: &[SpellEffectKind]) -> (&StackSpellFilter, u32) {
    let [SpellEffectKind::CounterTargetSpell {
        spell_filter,
        unless_controller_pays: Some(Amount::Fixed(payment)),
        ..
    }] = effects
    else {
        panic!("expected a single soft-counter effect, got {effects:?}");
    };
    (spell_filter, *payment)
}

#[test]
fn q187_counter_modal_shapes() {
    let modes = modal_spell("soul_read", &["counter_spell", "draw_two"], &[2, 3]);
    let (filter, payment) = counter_effect(&modes[0].effects);
    assert_eq!(*filter, StackSpellFilter::default());
    assert_eq!(payment, 4);
    one_target_group(&modes[0], "soul_read mode 0", 1, 1);
    assert!(matches!(
        modes[1].effects.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(2),
            who: PlayerRecipient::Controller,
        }]
    ));
    assert!(modes[1].targeting.is_none());

    let modes = modal_spell(
        "supreme_will",
        &["counter_spell", "look_top_four_bottom"],
        &[2, 3],
    );
    let (filter, payment) = counter_effect(&modes[0].effects);
    assert_eq!(*filter, StackSpellFilter::default());
    assert_eq!(payment, 3);
    one_target_group(&modes[0], "supreme_will mode 0", 1, 1);
    assert!(matches!(
        modes[1].effects.as_slice(),
        [SpellEffectKind::LookChooseToHand {
            count: 4,
            filter: None,
            min: 1,
            max: 1,
            reveal: false,
            bottom_order: LibraryBottomOrder::Chosen,
        }]
    ));
    assert!(modes[1].targeting.is_none());

    let modes = modal_spell(
        "confounding_riddle",
        &["look_top_four_graveyard", "counter_spell"],
        &[2, 3],
    );
    assert!(matches!(
        modes[0].effects.as_slice(),
        [SpellEffectKind::LookChooseOneToHandRestToGraveyard { count: 4 }]
    ));
    assert!(modes[0].targeting.is_none());
    let (filter, payment) = counter_effect(&modes[1].effects);
    assert_eq!(*filter, StackSpellFilter::default());
    assert_eq!(payment, 4);
    one_target_group(&modes[1], "confounding_riddle mode 1", 1, 1);
}

#[test]
fn q187_five_charms_shapes() {
    // Crosis's Charm: bounce any permanent / destroy nonblack creature without regeneration /
    // destroy artifact.
    let modes = modal_spell(
        "crosiss_charm",
        &[
            "bounce_permanent",
            "destroy_nonblack_creature",
            "destroy_artifact",
        ],
        &[2, 3, 4],
    );
    assert!(matches!(
        modes[0].effects.as_slice(),
        [SpellEffectKind::ReturnToOwnersHand {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::AnyPermanent
    ));
    one_target_group(&modes[0], "crosiss_charm mode 0", 1, 1);
    assert!(matches!(
        modes[1].effects.as_slice(),
        [SpellEffectKind::DestroyPreventingRegeneration {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature && filter.not_color == Some(Color::Black)
    ));
    one_target_group(&modes[1], "crosiss_charm mode 1", 1, 1);
    assert!(matches!(
        modes[2].effects.as_slice(),
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::AnyPermanent
            && filter.permanent_types == [PermanentTypeFilter::Artifact]
    ));
    one_target_group(&modes[2], "crosiss_charm mode 2", 1, 1);

    // Darigaaz's Charm: return own graveyard creature card / 3 damage any target / +3/+3.
    let modes = modal_spell(
        "darigaazs_charm",
        &["return_creature_card", "damage_any_target", "pump_creature"],
        &[2, 3, 4],
    );
    assert!(matches!(
        &modes[0].effects[0],
        SpellEffectKind::MoveGraveyardCards {
            filter,
            destination: GraveyardDestination::Hand,
            ..
        } if filter.owner == GraveyardOwner::Controller
            && filter.card.as_ref().and_then(|card| card.card_type) == Some(CardTypeFilter::Creature)
    ));
    one_target_group(&modes[0], "darigaazs_charm mode 0", 1, 1);
    assert!(matches!(
        modes[1].effects.as_slice(),
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(3),
            target,
        }] if target.kind == TargetKind::AnyTarget
    ));
    one_target_group(&modes[1], "darigaazs_charm mode 1", 1, 1);
    assert!(matches!(
        modes[2].effects.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 3,
            toughness: 3,
            subject: EffectSubject::Chosen(filter),
            ..
        }] if filter.kind == TargetKind::Creature
    ));
    one_target_group(&modes[2], "darigaazs_charm mode 2", 1, 1);

    // Esper Charm: destroy enchantment / draw two / target player discards two.
    let modes = modal_spell(
        "esper_charm",
        &[
            "destroy_enchantment",
            "draw_two",
            "discard_two_target_player",
        ],
        &[2, 3, 4],
    );
    assert!(matches!(
        modes[0].effects.as_slice(),
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::AnyPermanent
            && filter.permanent_types == [PermanentTypeFilter::Enchantment]
    ));
    one_target_group(&modes[0], "esper_charm mode 0", 1, 1);
    assert!(matches!(
        modes[1].effects.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(2),
            who: PlayerRecipient::Controller,
        }]
    ));
    assert!(modes[1].targeting.is_none());
    assert!(matches!(
        modes[2].effects.as_slice(),
        [SpellEffectKind::ChooseHandCards {
            action: HandCardAction::Discard,
            count: 2,
            target,
            ..
        }] if target.kind == TargetKind::AnyPlayer
    ));
    one_target_group(&modes[2], "esper_charm mode 2", 1, 1);

    // Izzet Charm: soft counter noncreature spell / 2 damage to creature / draw 2 discard 2.
    let modes = modal_spell(
        "izzet_charm",
        &[
            "counter_noncreature",
            "damage_creature",
            "draw_two_discard_two",
        ],
        &[2, 3, 4],
    );
    let (filter, payment) = counter_effect(&modes[0].effects);
    assert_eq!(filter.card_type, Some(CardTypeFilter::Noncreature));
    assert_eq!(payment, 2);
    one_target_group(&modes[0], "izzet_charm mode 0", 1, 1);
    assert!(matches!(
        modes[1].effects.as_slice(),
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(2),
            target,
        }] if target.kind == TargetKind::Creature
    ));
    one_target_group(&modes[1], "izzet_charm mode 1", 1, 1);
    assert!(matches!(
        modes[2].effects.as_slice(),
        [
            SpellEffectKind::Draw {
                count: Amount::Fixed(2),
                who: PlayerRecipient::Controller,
            },
            SpellEffectKind::Discard {
                who: PlayerRecipient::Controller,
                quantity: DiscardQuantity::Exact(2),
            },
        ]
    ));
    assert!(modes[2].targeting.is_none());

    // Sultai Charm: destroy monocolored creature / destroy artifact or enchantment /
    // draw 2 discard 1.
    let modes = modal_spell(
        "sultai_charm",
        &[
            "destroy_monocolored_creature",
            "destroy_artifact_or_enchantment",
            "draw_two_discard_one",
        ],
        &[2, 3, 4],
    );
    assert!(matches!(
        modes[0].effects.as_slice(),
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature
            && filter.min_colors == Some(1)
            && filter.max_colors == Some(1)
    ));
    one_target_group(&modes[0], "sultai_charm mode 0", 1, 1);
    assert!(matches!(
        modes[1].effects.as_slice(),
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::AnyPermanent
            && filter.permanent_types == [PermanentTypeFilter::Artifact, PermanentTypeFilter::Enchantment]
    ));
    one_target_group(&modes[1], "sultai_charm mode 1", 1, 1);
    assert!(matches!(
        modes[2].effects.as_slice(),
        [
            SpellEffectKind::Draw {
                count: Amount::Fixed(2),
                who: PlayerRecipient::Controller,
            },
            SpellEffectKind::Discard {
                who: PlayerRecipient::Controller,
                quantity: DiscardQuantity::Exact(1),
            },
        ]
    ));
    assert!(modes[2].targeting.is_none());
}

#[test]
fn q187_rebound_spells_shapes() {
    let modes = modal_spell(
        "fantastic_elasticity",
        &["bounce_nonland_permanent", "return_instant_sorcery"],
        &[2, 3],
    );
    assert_eq!(
        face("fantastic_elasticity").spell_keywords,
        vec![SpellKeyword::Rebound]
    );
    assert!(matches!(
        modes[0].effects.as_slice(),
        [SpellEffectKind::ReturnToOwnersHand {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::AnyPermanent
            && filter.excluded_permanent_types == [PermanentTypeFilter::Land]
    ));
    one_target_group(&modes[0], "fantastic_elasticity mode 0", 1, 1);
    assert!(matches!(
        modes[1].effects.as_slice(),
        [SpellEffectKind::MoveGraveyardCards {
            filter,
            destination: GraveyardDestination::Hand,
            ..
        }] if filter.owner == GraveyardOwner::Controller
            && filter.card.as_ref().and_then(|card| card.card_type)
                == Some(CardTypeFilter::InstantOrSorcery)
    ));
    one_target_group(&modes[1], "fantastic_elasticity mode 1", 1, 1);

    let modes = modal_spell(
        "its_clobberin_time!",
        &["power_damage_creature", "destroy_artifact_or_enchantment"],
        &[2, 3],
    );
    assert_eq!(
        face("its_clobberin_time!").spell_keywords,
        vec![SpellKeyword::Rebound]
    );
    assert!(matches!(
        modes[0].effects.as_slice(),
        [SpellEffectKind::CreatureDealsDamageEqualToPower { source, target }]
            if source.kind == TargetKind::Creature
                && source.controller == TargetController::You
                && target.kind == TargetKind::Creature
                && target.controller == TargetController::Opponent
    ));
    let targeting = modes[0].targeting.as_ref().expect("two target groups");
    assert_eq!(targeting.groups.len(), 2);
    for group in &targeting.groups {
        assert_eq!((group.min, group.max), (1, 1));
        assert_eq!(group.effect_indices, [0]);
    }
    assert_eq!(targeting.groups[1].distinct_from, [0]);
    assert!(matches!(
        modes[1].effects.as_slice(),
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::AnyPermanent
            && filter.permanent_types == [PermanentTypeFilter::Artifact, PermanentTypeFilter::Enchantment]
    ));
    one_target_group(&modes[1], "its_clobberin_time! mode 1", 1, 1);

    let f = face("into_the_time_vortex");
    assert_eq!(
        f.spell_keywords,
        vec![SpellKeyword::Cascade, SpellKeyword::Rebound]
    );
    assert!(f.spell_effect.is_empty());
    assert!(f.modal_spell.is_none());
    assert!(f.spell_program.is_none());
    assert!(f.targeting.is_none());
}

#[test]
fn q187_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
