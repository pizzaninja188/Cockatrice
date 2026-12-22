#![allow(unused_imports)]
//! Registry conformance for the queue-v188 three-family batch:
//!
//! * `q188-01-modal-charm-utility`: Ivory Charm, Evolution Charm, Thirsting Roots, Read the Tides.
//! * `q188-02-creature-compositions`: Ceti Eel, Elgaud Inquisitor, Alloy Animist, Nim Shambler,
//!   Tenacious Tosk.
//! * `q188-03-single-static-entries`: Ghostly Prison, Crucible of Worlds, Ramunap Excavator.
//!
//! Every name, cost, type line, color, mana value and fingerprint below is printed data from the
//! pinned Scryfall bulk or the printed Oracle text, never a value read back from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, AttackTaxDefender, BasePowerToughnessValue, CardTypeFilter, Cohort,
    CohortAggregate, CountExpression, CreatureScopeFilter, EffectSubject, GraveyardDestination,
    GraveyardOwner, Keyword, PermanentTypeFilter, PlayerRecipient, RelativePlayerSet,
    SearchDestination, SpellEffectKind, StaticAbilityDef, TargetController, TargetKind,
    TypeLineAddition, ZoneCardFilter,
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
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "ivory_charm",
        face_id: "ivory_charm",
        name: "Ivory Charm",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "679d7a3fcfaf2948d33364155338e0462981434c6c8d87dd3ff12360c405073e",
    },
    NormalIdentity {
        id: "evolution_charm",
        face_id: "evolution_charm",
        name: "Evolution Charm",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "31307d4ef00069afcdf5b0ead62b15d5ea3a41ba75483dc227f84d9649e51d7a",
    },
    NormalIdentity {
        id: "thirsting_roots",
        face_id: "thirsting_roots",
        name: "Thirsting Roots",
        cost: "{G}",
        mana_value: 1,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "fa3a50beabd525859b503774dbed59ba66ab99936dabb472905460de59f7f4bb",
    },
    NormalIdentity {
        id: "read_the_tides",
        face_id: "read_the_tides",
        name: "Read the Tides",
        cost: "{5}{U}",
        mana_value: 6,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "4a9674f6a2c0b519bf800c1b86dae84b22fa769de766640397f9803b21975ac6",
    },
    NormalIdentity {
        id: "ceti_eel",
        face_id: "ceti_eel",
        name: "Ceti Eel",
        cost: "{3}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Worm"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "ea0280a9f856b95300baf72f84c3568a8f7badc813501a33148e58d15d5b4f55",
    },
    NormalIdentity {
        id: "elgaud_inquisitor",
        face_id: "elgaud_inquisitor",
        name: "Elgaud Inquisitor",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Human", "Cleric"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Lifelink],
        fingerprint: "5006c7df046bcfbc3637348ef2697444fa19515954cb911b342e23d38ffaccaf",
    },
    NormalIdentity {
        id: "alloy_animist",
        face_id: "alloy_animist",
        name: "Alloy Animist",
        cost: "{G}",
        mana_value: 1,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Human", "Druid"],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "725ba82f6ea7abc85d677f6a145c374c2c0cc37040691b1c1550de21139d1c2f",
    },
    NormalIdentity {
        id: "nim_shambler",
        face_id: "nim_shambler",
        name: "Nim Shambler",
        cost: "{2}{B}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Zombie"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "3428649f5f8272ae738c2a061355d8c67ac6f48ab16704c24df6f45dd3501fcb",
    },
    NormalIdentity {
        id: "tenacious_tosk",
        face_id: "tenacious_tosk",
        name: "Tenacious Tosk",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Tosk", "Rogue"],
        power: Some(4),
        toughness: Some(4),
        keywords: &[],
        fingerprint: "ffbffd63ac1a5d5c06ce9bc19d982fc8c73661069c35a4c4f1dfbb5736ed06b0",
    },
    NormalIdentity {
        id: "ghostly_prison",
        face_id: "ghostly_prison",
        name: "Ghostly Prison",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "4855567076dcb70b4d3b338ebfa85f9ac886ecd34157798dde0bb776eb73343d",
    },
    NormalIdentity {
        id: "crucible_of_worlds",
        face_id: "crucible_of_worlds",
        name: "Crucible of Worlds",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "1b0f605613678baf4d5b39c840009061823b7db0cf8620695622eeda8c8c0e25",
    },
    NormalIdentity {
        id: "ramunap_excavator",
        face_id: "ramunap_excavator",
        name: "Ramunap Excavator",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Snake", "Cleric"],
        power: Some(2),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "1b0f605613678baf4d5b39c840009061823b7db0cf8620695622eeda8c8c0e25",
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
    assert_eq!(f.power, case.power, "{}: power", case.id);
    assert_eq!(f.toughness, case.toughness, "{}: toughness", case.id);
    assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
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

#[test]
fn q188_batch_identity_matches_the_pinned_bulk() {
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

fn basic_land_search(effects: &[SpellEffectKind]) -> &ZoneCardFilter {
    let [SpellEffectKind::SearchLibrary {
        who,
        optional,
        count,
        filter: Some(filter),
        slots,
        destination,
        selection_constraint,
        shuffle,
        reveal,
        ..
    }] = effects
    else {
        panic!("expected a revealed private basic-land search, got {effects:?}");
    };
    assert_eq!(*who, PlayerRecipient::Controller);
    assert!(!*optional, "search is mandatory");
    assert_eq!(*count, 1, "search chooses exactly one card");
    assert_eq!(filter.card_type, Some(CardTypeFilter::BasicLand));
    assert!(slots.is_empty());
    assert_eq!(*destination, SearchDestination::Hand);
    assert!(selection_constraint.is_none());
    assert!(*shuffle, "the searched library is shuffled");
    assert!(*reveal, "the found card is revealed");
    filter
}

#[test]
fn q188_modal_charm_shapes() {
    // Ivory Charm: all creatures -2/-0 / tap target creature / prevent next 1 damage to any target.
    let modes = modal_spell(
        "ivory_charm",
        &["shrink_all_creatures", "tap_creature", "prevent_damage"],
        &[2, 3, 4],
    );
    assert!(matches!(
        modes[0].effects.as_slice(),
        [SpellEffectKind::PumpAll {
            filter,
            power: -2,
            toughness: 0,
            scale: None,
        }] if *filter == CreatureScopeFilter::default()
    ));
    assert!(modes[0].targeting.is_none());
    assert!(matches!(
        modes[1].effects.as_slice(),
        [SpellEffectKind::Tap {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature
    ));
    one_target_group(&modes[1], "ivory_charm mode 1", 1, 1);
    assert!(matches!(
        modes[2].effects.as_slice(),
        [SpellEffectKind::PreventNextDamage { amount: 1, target }]
            if target.kind == TargetKind::AnyTarget
    ));
    one_target_group(&modes[2], "ivory_charm mode 2", 1, 1);

    // Evolution Charm: basic search / own graveyard creature return / flying grant.
    let modes = modal_spell(
        "evolution_charm",
        &["search_basic_land", "return_creature_card", "grant_flying"],
        &[2, 3, 4],
    );
    basic_land_search(&modes[0].effects);
    assert!(modes[0].targeting.is_none());
    assert!(matches!(
        &modes[1].effects[0],
        SpellEffectKind::MoveGraveyardCards {
            filter,
            destination: GraveyardDestination::Hand,
            ..
        } if filter.owner == GraveyardOwner::Controller
            && filter.card.as_ref().and_then(|card| card.card_type)
                == Some(CardTypeFilter::Creature)
    ));
    one_target_group(&modes[1], "evolution_charm mode 1", 1, 1);
    assert!(matches!(
        modes[2].effects.as_slice(),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Chosen(filter),
            keywords,
        }] if filter.kind == TargetKind::Creature && keywords == &vec![Keyword::Flying]
    ));
    one_target_group(&modes[2], "evolution_charm mode 2", 1, 1);

    // Thirsting Roots: basic search / proliferate.
    let modes = modal_spell(
        "thirsting_roots",
        &["search_basic_land", "proliferate"],
        &[2, 3],
    );
    basic_land_search(&modes[0].effects);
    assert!(modes[0].targeting.is_none());
    assert!(matches!(
        modes[1].effects.as_slice(),
        [SpellEffectKind::Proliferate]
    ));
    assert!(modes[1].targeting.is_none());

    // Read the Tides: draw three / return up to two target creatures.
    let modes = modal_spell(
        "read_the_tides",
        &["draw_three", "return_up_to_two"],
        &[2, 3],
    );
    assert!(matches!(
        modes[0].effects.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(3),
            who: PlayerRecipient::Controller,
        }]
    ));
    assert!(modes[0].targeting.is_none());
    assert!(matches!(
        modes[1].effects.as_slice(),
        [SpellEffectKind::ReturnToOwnersHand {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature
    ));
    one_target_group(&modes[1], "read_the_tides mode 1", 0, 2);
}

#[test]
fn q188_creature_composition_shapes() {
    // Ceti Eel: mill two then count own-graveyard artifact/creature cards for +1/+1 counters.
    let eel = face("ceti_eel");
    assert_eq!(eel.triggered_abilities.len(), 1);
    let trigger = &eel.triggered_abilities[0];
    assert_eq!(trigger.ability_id.as_str(), "triggered_01");
    assert!(matches!(
        trigger.trigger,
        tricerules_cards::primitives::TriggerCondition::WhenSelfEntersBattlefield
    ));
    assert!(matches!(
        trigger.effect.as_slice(),
        [
            SpellEffectKind::Mill {
                count: Amount::Fixed(2),
                who: PlayerRecipient::Controller,
            },
            SpellEffectKind::PutCounters {
                counter: tricerules_cards::primitives::CounterKind::PlusOnePlusOne,
                count: Amount::Count(CountExpression::Cohort {
                    cohort: Cohort::Graveyard { owners, filter: Some(filter) },
                    aggregate: CohortAggregate::Count,
                }),
                subject: EffectSubject::Source,
            },
        ] if *owners == RelativePlayerSet::Controller && {
            let branches = filter.any_of.as_ref().expect("artifact or creature any_of");
            branches.len() == 2
                && branches[0].card_type == Some(CardTypeFilter::Artifact)
                && branches[1].card_type == Some(CardTypeFilter::Creature)
                && branches.iter().all(|branch| branch.excluded_subtypes.is_empty()
                    && branch.required_subtypes.is_empty()
                    && branch.min_mana_value.is_none()
                    && branch.max_mana_value.is_none())
        }
    ));

    // Elgaud Inquisitor: lifelink keyword and dies trigger creating one flying Spirit.
    let elgaud = face("elgaud_inquisitor");
    assert_eq!(elgaud.keywords, vec![Keyword::Lifelink]);
    assert_eq!(elgaud.triggered_abilities.len(), 1);
    let trigger = &elgaud.triggered_abilities[0];
    assert!(matches!(
        trigger.trigger,
        tricerules_cards::primitives::TriggerCondition::WhenSelfDies
    ));
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::CreateTokens {
            token,
            count: Amount::Fixed(1),
            who: PlayerRecipient::Controller,
            tapped: false,
            sacrifice_timing: None, power_toughness: None }] if token == "spirit_w_1_1_flying"
    ));

    // Alloy Animist: {2}{G} animates a controlled noncreature artifact into a 4/4 artifact creature.
    let animist = face("alloy_animist");
    assert_eq!(animist.activated_abilities.len(), 1);
    let ability = &animist.activated_abilities[0];
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.costs,
        [AbilityCost::Mana(cost("{2}{G}"))],
        "alloy_animist cost"
    );
    assert!(matches!(
        ability.effect.as_slice(),
        [
            SpellEffectKind::SetBasePowerToughness {
                target,
                power: BasePowerToughnessValue::Fixed(4),
                toughness: BasePowerToughnessValue::Fixed(4),
            },
            SpellEffectKind::AddTypes {
                subject: EffectSubject::Chosen(subject),
                addition: TypeLineAddition {
                    card_types,
                    creature_types,
                    land_types,
                },
            },
        ] if target.kind == TargetKind::AnyPermanent
            && target.controller == TargetController::You
            && target.permanent_types == [PermanentTypeFilter::Artifact]
            && target.excluded_permanent_types == [PermanentTypeFilter::Creature]
            && subject.as_ref() == target
            && card_types == &vec![PermanentTypeFilter::Artifact, PermanentTypeFilter::Creature]
            && creature_types.is_empty()
            && land_types.is_empty()
    ));
    let targeting = ability
        .targeting
        .as_ref()
        .expect("animation has one target group");
    let [group] = targeting.groups.as_slice() else {
        panic!("alloy_animist: one target group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(group.effect_indices, [0, 1]);
    assert_eq!(
        group.prompt.as_str(),
        "Choose target noncreature artifact you control"
    );

    // Nim Shambler: artifact-count +1/+0 static and sacrifice-a-creature regenerate-self.
    let nim = face("nim_shambler");
    assert_eq!(nim.static_abilities.len(), 1);
    assert!(matches!(
        &nim.static_abilities[0].definition,
        StaticAbilityDef::CountScaledSelfPt {
            count: CountExpression::Cohort {
                cohort: Cohort::Battlefield(filter),
                aggregate: CohortAggregate::Count,
            },
            power_per_match: 1,
            toughness_per_match: 0,
        } if filter.controllers == RelativePlayerSet::Controller
            && filter.matching.kind == TargetKind::AnyPermanent
            && filter.matching.permanent_types == [PermanentTypeFilter::Artifact]
            && !filter.exclude_source
            && filter.any_of.is_none()
    ));
    assert_eq!(nim.activated_abilities.len(), 1);
    let ability = &nim.activated_abilities[0];
    assert_eq!(
        ability.costs,
        [AbilityCost::SacrificePermanent {
            filter: tricerules_cards::primitives::ObjectFilter {
                kind: TargetKind::Creature,
                controller: TargetController::You,
                ..Default::default()
            },
            count: 1,
        }]
    );
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::Regenerate {
            subject: EffectSubject::Source,
        }]
    ));

    // Tenacious Tosk: max one blocker restriction and combat-damage-to-player +1/+1 counter.
    let tosk = face("tenacious_tosk");
    assert_eq!(tosk.static_abilities.len(), 1);
    assert!(matches!(
        &tosk.static_abilities[0].definition,
        StaticAbilityDef::SelfCombatRestriction {
            restriction,
            condition: None,
        } if restriction.maximum_blockers == Some(1)
            && !restriction.cant_attack
            && !restriction.cant_block
            && !restriction.cant_be_blocked
            && restriction.minimum_blockers.is_none()
    ));
    assert_eq!(tosk.triggered_abilities.len(), 1);
    let trigger = &tosk.triggered_abilities[0];
    assert!(matches!(
        trigger.trigger,
        tricerules_cards::primitives::TriggerCondition::WheneverSelfDealsCombatDamageToPlayer
    ));
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: tricerules_cards::primitives::CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }]
    ));
}

#[test]
fn q188_single_static_shapes() {
    let prison = face("ghostly_prison");
    assert_eq!(prison.static_abilities.len(), 1);
    assert!(matches!(
        prison.static_abilities[0].definition,
        StaticAbilityDef::AttackTax {
            generic_per_attacker: 2,
            defender: AttackTaxDefender::ControllerPlayer,
        }
    ));
    assert!(prison.activated_abilities.is_empty());
    assert!(prison.triggered_abilities.is_empty());

    let crucible = face("crucible_of_worlds");
    assert_eq!(crucible.static_abilities.len(), 1);
    assert!(matches!(
        crucible.static_abilities[0].definition,
        StaticAbilityDef::PlayLandsFromOwnGraveyard
    ));
    assert!(crucible.activated_abilities.is_empty());
    assert!(crucible.triggered_abilities.is_empty());

    let excavator = face("ramunap_excavator");
    assert_eq!(excavator.static_abilities.len(), 1);
    assert!(matches!(
        excavator.static_abilities[0].definition,
        StaticAbilityDef::PlayLandsFromOwnGraveyard
    ));
    assert_eq!((excavator.power, excavator.toughness), (Some(2), Some(3)));
    assert!(excavator.activated_abilities.is_empty());
    assert!(excavator.triggered_abilities.is_empty());
}

#[test]
fn q188_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
