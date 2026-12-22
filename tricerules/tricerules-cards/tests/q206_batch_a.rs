//! Registry conformance for the queue-v206 three-family batch.
//!
//! * `q206-01-staff-magus-cycle`: five Staff artifacts with a color-spell cast trigger and a
//!   controlled basic-land-type entry trigger, both gaining 1 life.
//! * `q206-02-talisman-cycle`: five Talisman artifacts with an any-player color-spell cast
//!   trigger that offers an optional {3} payment to untap a target permanent.
//! * `q206-03-land-count-auras`: three Enchant creature Auras whose attached P/T modifier scales
//!   with the Aura controller's controlled lands of one basic land type.
//!
//! Expected values are printed source data from the pinned bulk or printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    Amount, CastTriggerPlayer, Cohort, CohortAggregate, CountExpression, EffectSubject,
    InstructionKind, PermanentTypeFilter, PlayerRecipient, RelativePlayerSet, ResolutionCost,
    SpellEffectKind, StaticAbilityDef, TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, CardDefinition, CardFace, Color, Layout, ManaCost};

fn fingerprint_rows(id: &str) -> Vec<Vec<&'static str>> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    fingerprints
        .lines()
        .filter(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .map(|line| line.split('\t').collect())
        .collect()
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
    supertypes: &'static [&'static str],
    types: &'static [&'static str],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "staff_of_the_mind_magus",
        face_id: "staff_of_the_mind_magus",
        name: "Staff of the Mind Magus",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact"],
        fingerprint: "7ac2986fa5b37e9f9be52c862fc2a4716dac72b88783edeb8aef7d603e580bfb",
    },
    NormalIdentity {
        id: "staff_of_the_wild_magus",
        face_id: "staff_of_the_wild_magus",
        name: "Staff of the Wild Magus",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact"],
        fingerprint: "5775fd7928b1e934a5fd3ad2985d41fcf1131931f47b7497bda13ce59f12a0a0",
    },
    NormalIdentity {
        id: "staff_of_the_sun_magus",
        face_id: "staff_of_the_sun_magus",
        name: "Staff of the Sun Magus",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact"],
        fingerprint: "845fd367483bbc9133123aeb811a9722a2567df1bc63af571e3faae7d43ffecb",
    },
    NormalIdentity {
        id: "staff_of_the_death_magus",
        face_id: "staff_of_the_death_magus",
        name: "Staff of the Death Magus",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact"],
        fingerprint: "ce82dd6f34ee16cb47d803a3368edfd568790077f5690d5049e80f8f84b6c99a",
    },
    NormalIdentity {
        id: "staff_of_the_flame_magus",
        face_id: "staff_of_the_flame_magus",
        name: "Staff of the Flame Magus",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact"],
        fingerprint: "e8e97a7456eb8616afc37e06dedb0935d2225f17cb95c496b2ad16b7ac1abde5",
    },
    NormalIdentity {
        id: "malachite_talisman",
        face_id: "malachite_talisman",
        name: "Malachite Talisman",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact"],
        fingerprint: "f9cce19780bd2a7a8ca89f5e62e8187139b6c7142fc06e1ed20b0cc35ff74d5b",
    },
    NormalIdentity {
        id: "hematite_talisman",
        face_id: "hematite_talisman",
        name: "Hematite Talisman",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact"],
        fingerprint: "fbf382242ac358da3f0afeb7e3cc62ea03a4fb3f8578a4d5de93bd010cd7d6a0",
    },
    NormalIdentity {
        id: "lapis_lazuli_talisman",
        face_id: "lapis_lazuli_talisman",
        name: "Lapis Lazuli Talisman",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact"],
        fingerprint: "9941f086cd70c13137d8f6790e644db0290e245be8f463703e8832c14a284227",
    },
    NormalIdentity {
        id: "onyx_talisman",
        face_id: "onyx_talisman",
        name: "Onyx Talisman",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact"],
        fingerprint: "9aae0e61de6fa2b7020dd72344678e75df912f12ba97c51b494d7daabb840c89",
    },
    NormalIdentity {
        id: "nacre_talisman",
        face_id: "nacre_talisman",
        name: "Nacre Talisman",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact"],
        fingerprint: "10a1fae4b7cc5bc68c99edf86988d3863cdb904c1d24e8418864a896b87ff040",
    },
    NormalIdentity {
        id: "blanchwood_armor",
        face_id: "blanchwood_armor",
        name: "Blanchwood Armor",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        fingerprint: "df1be1edd3c318fcbeabfee64f043767a74db0512923bfc8d547607f5cf0c709",
    },
    NormalIdentity {
        id: "granite_grip",
        face_id: "granite_grip",
        name: "Granite Grip",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        fingerprint: "73a5127a1622869a39e3302cd53b384e45960cb3c349b76825e30701b7973580",
    },
    NormalIdentity {
        id: "quag_sickness",
        face_id: "quag_sickness",
        name: "Quag Sickness",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        fingerprint: "77358a3abab5cc51f29131bd1dc7c702994b8cdd9161bf56803aa281c1c1020c",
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
    assert_eq!(
        f.supertypes.iter().map(String::as_str).collect::<Vec<_>>(),
        case.supertypes,
        "{}: supertypes",
        case.id
    );
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: types",
        case.id
    );
    assert_eq!(f.power, None, "{}: no power", case.id);
    assert_eq!(f.toughness, None, "{}: no toughness", case.id);
    assert!(f.keywords.is_empty(), "{}: no keywords", case.id);
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: registry resolves printed name",
        case.id
    );
}

#[test]
fn q206_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q206_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let rows = fingerprint_rows(case.id);
        assert_eq!(rows.len(), 1, "{}: one fingerprint row", case.id);
        let row = &rows[0];
        assert_eq!(row.len(), 5, "{}: fingerprint row shape", case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(
            row[4], case.fingerprint,
            "{}: pinned Oracle fingerprint",
            case.id
        );
    }
}

fn assert_gain_one(ability: &tricerules_cards::TriggeredAbilityDef, label: &str) {
    assert_eq!(ability.effect.len(), 1, "{label}: one effect");
    match &ability.effect[0] {
        SpellEffectKind::GainLife { amount, who } => {
            assert_eq!(*amount, Amount::Fixed(1), "{label}: gains 1 life");
            assert_eq!(
                *who,
                PlayerRecipient::Controller,
                "{label}: controller gains"
            );
        }
        other => panic!("{label}: expected GainLife, got {other:?}"),
    }
    assert!(!ability.may, "{label}: mandatory trigger");
    assert!(ability.program.is_none(), "{label}: flat effect trigger");
    assert!(ability.targeting.is_none(), "{label}: untargeted trigger");
    assert!(!ability.triggers_only_once, "{label}: triggers every event");
    assert!(
        ability.intervening_if.is_none(),
        "{label}: no intervening if"
    );
}

#[test]
fn q206_staff_magus_cards_match_printed_shapes() {
    let cases = [
        ("staff_of_the_mind_magus", Color::Blue, "Island"),
        ("staff_of_the_wild_magus", Color::Green, "Forest"),
        ("staff_of_the_sun_magus", Color::White, "Plains"),
        ("staff_of_the_death_magus", Color::Black, "Swamp"),
        ("staff_of_the_flame_magus", Color::Red, "Mountain"),
    ];
    for (id, color, land_type) in cases {
        let f = face(id);
        assert_eq!(f.triggered_abilities.len(), 2, "{id}: two printed triggers");
        assert!(
            f.activated_abilities.is_empty(),
            "{id}: no activated abilities"
        );
        assert!(f.static_abilities.is_empty(), "{id}: no static abilities");
        assert!(f.spell_effect.is_empty(), "{id}: no spell effect");

        let color_trigger = &f.triggered_abilities[0];
        assert_eq!(color_trigger.ability_id.as_str(), "triggered_01", "{id}");
        match &color_trigger.trigger {
            TriggerCondition::WheneverPlayerCastsSpell {
                caster,
                filter,
                ordinal,
                ..
            } => {
                assert_eq!(*caster, CastTriggerPlayer::Controller, "{id}: you cast");
                assert_eq!(filter.is_color, Some(color), "{id}: printed spell color");
                assert_eq!(filter.card_type, None, "{id}: any card type");
                assert_eq!(*ordinal, None, "{id}: no ordinal");
                assert!(filter.any_of.is_none() && filter.required_subtypes.is_empty());
                assert_eq!(filter.min_mana_value, None);
                assert_eq!(filter.max_mana_value, None);
            }
            other => panic!("{id}: expected cast trigger, got {other:?}"),
        }
        assert_gain_one(color_trigger, &format!("{id} cast"));

        let land_trigger = &f.triggered_abilities[1];
        assert_eq!(land_trigger.ability_id.as_str(), "triggered_02", "{id}");
        match &land_trigger.trigger {
            TriggerCondition::WheneverPermanentEntersBattlefield {
                controller,
                filter,
                creature_filter,
            } => {
                assert_eq!(
                    *controller,
                    CastTriggerPlayer::Controller,
                    "{id}: you control"
                );
                assert_eq!(
                    filter.permanent_type,
                    Some(PermanentTypeFilter::Land),
                    "{id}"
                );
                assert_eq!(
                    filter.required_subtypes,
                    vec![land_type.to_string()],
                    "{id}: printed basic land type"
                );
                assert!(!filter.exclude_source, "{id}: source may not be a land");
                assert!(filter.any_of.is_none() && filter.any_subtypes.is_empty());
                assert!(creature_filter.is_none(), "{id}: no creature filter");
            }
            other => panic!("{id}: expected entry trigger, got {other:?}"),
        }
        assert_gain_one(land_trigger, &format!("{id} land"));
    }
}

#[test]
fn q206_talisman_cards_match_printed_shapes() {
    let cases = [
        ("malachite_talisman", Color::Green),
        ("hematite_talisman", Color::Red),
        ("lapis_lazuli_talisman", Color::Blue),
        ("onyx_talisman", Color::Black),
        ("nacre_talisman", Color::White),
    ];
    for (id, color) in cases {
        let f = face(id);
        assert_eq!(f.triggered_abilities.len(), 1, "{id}: one trigger");
        assert!(
            f.activated_abilities.is_empty(),
            "{id}: no activated abilities"
        );
        assert!(f.static_abilities.is_empty(), "{id}: no static abilities");
        assert!(f.spell_effect.is_empty(), "{id}: no spell effect");

        let ability = &f.triggered_abilities[0];
        assert_eq!(ability.ability_id.as_str(), "triggered_01", "{id}");
        assert!(ability.effect.is_empty(), "{id}: Program owns resolution");
        assert!(!ability.may, "{id}: trigger itself is mandatory");
        let Some(targeting) = ability.targeting.as_ref() else {
            panic!("{id}: target permanent group must be authored");
        };
        assert_eq!(targeting.groups.len(), 1, "{id}: one target group");
        let group = &targeting.groups[0];
        assert_eq!((group.min, group.max), (1, 1), "{id}: one required target");
        assert_eq!(group.prompt, "Choose target permanent", "{id}");
        assert!(
            group.effect_indices.is_empty(),
            "{id}: Program alias target group"
        );
        assert!(group.distinct_from.is_empty());

        match &ability.trigger {
            TriggerCondition::WheneverPlayerCastsSpell {
                caster,
                filter,
                ordinal,
                ..
            } => {
                assert_eq!(
                    *caster,
                    CastTriggerPlayer::AnyPlayer,
                    "{id}: any player casts"
                );
                assert_eq!(filter.is_color, Some(color), "{id}: printed spell color");
                assert_eq!(filter.card_type, None, "{id}: any card type");
                assert_eq!(*ordinal, None, "{id}: no ordinal");
                assert!(filter.any_of.is_none() && filter.required_subtypes.is_empty());
            }
            other => panic!("{id}: expected cast trigger, got {other:?}"),
        }

        let program = ability.program.as_ref().expect("Talisman Program");
        assert_eq!(program.target_aliases.len(), 1, "{id}: one target alias");
        let alias = &program.target_aliases[0];
        assert_eq!(alias.name, "target_permanent", "{id}");
        assert_eq!(alias.group_index, 0, "{id}");
        assert_eq!(alias.filter.kind, TargetKind::AnyPermanent, "{id}");
        assert_eq!(
            alias.filter.controller,
            tricerules_cards::primitives::TargetController::Any
        );
        assert!(program.target_bindings.is_empty());
        assert_eq!(program.body.steps.len(), 1, "{id}: one Choose step");
        let step = &program.body.steps[0];
        assert_eq!(step.id, "pay_or_pass", "{id}");
        match &step.kind {
            InstructionKind::Choose {
                chooser,
                optional,
                branches,
                otherwise,
                ..
            } => {
                assert_eq!(
                    *chooser,
                    PlayerRecipient::Controller,
                    "{id}: controller chooses"
                );
                assert!(*optional, "{id}: payment is optional");
                assert!(otherwise.steps.is_empty(), "{id}: decline does nothing");
                assert_eq!(branches.len(), 1, "{id}: one payment branch");
                let branch = &branches[0];
                assert_eq!(branch.branch_id.as_str(), "pay_three", "{id}");
                assert_eq!(
                    branch.cost,
                    ResolutionCost::Mana(cost("{3}")),
                    "{id}: exact {{3}} payment"
                );
                assert_eq!(branch.body.steps.len(), 1, "{id}: one untap instruction");
                match &branch.body.steps[0].kind {
                    InstructionKind::Perform(op) => match op.as_ref() {
                        SpellEffectKind::Untap {
                            subject: EffectSubject::TargetAlias(name),
                        } => assert_eq!(name, "target_permanent", "{id}: untap the alias target"),
                        other => panic!("{id}: expected target-alias Untap, got {other:?}"),
                    },
                    other => panic!("{id}: expected Perform Untap, got {other:?}"),
                }
            }
            other => panic!("{id}: expected Choose step, got {other:?}"),
        }
    }
}

#[test]
fn q206_land_count_auras_match_printed_shapes() {
    let cases = [
        ("blanchwood_armor", "Forest", 1, 1),
        ("granite_grip", "Mountain", 1, 0),
        ("quag_sickness", "Swamp", -1, -1),
    ];
    for (id, land_type, power_per_match, toughness_per_match) in cases {
        let f = face(id);
        assert_eq!(f.spell_effect.len(), 1, "{id}: AuraAttach spell effect");
        match &f.spell_effect[0] {
            SpellEffectKind::AuraAttach { target } => {
                assert_eq!(target.kind, TargetKind::Creature, "{id}: Enchant creature");
                assert_eq!(
                    target.controller,
                    tricerules_cards::primitives::TargetController::Any,
                    "{id}"
                );
            }
            other => panic!("{id}: expected AuraAttach, got {other:?}"),
        }
        assert!(f.triggered_abilities.is_empty(), "{id}: no triggers");
        assert!(f.activated_abilities.is_empty(), "{id}: no activations");
        assert_eq!(f.static_abilities.len(), 1, "{id}: one static ability");
        let static_ability = &f.static_abilities[0];
        assert_eq!(static_ability.ability_id.as_str(), "static_01", "{id}");
        assert!(static_ability.condition.is_none(), "{id}");
        match &static_ability.definition {
            StaticAbilityDef::AttachedModifier {
                condition,
                delta_power,
                delta_toughness,
                count,
                power_per_match: actual_power,
                toughness_per_match: actual_toughness,
                keywords,
                protections,
                triggered_abilities,
                activated_abilities,
                restriction,
                ..
            } => {
                assert!(condition.is_none(), "{id}");
                assert_eq!((*delta_power, *delta_toughness), (0, 0), "{id}");
                assert_eq!(*actual_power, power_per_match, "{id}");
                assert_eq!(*actual_toughness, toughness_per_match, "{id}");
                assert!(keywords.is_empty(), "{id}");
                assert!(protections.is_empty(), "{id}");
                assert!(triggered_abilities.is_empty(), "{id}");
                assert!(activated_abilities.is_empty(), "{id}");
                assert!(restriction.is_empty(), "{id}");
                match count.as_ref().expect("count expression") {
                    CountExpression::Cohort {
                        cohort: Cohort::Battlefield(filter),
                        aggregate: CohortAggregate::Count,
                    } => {
                        assert_eq!(filter.controllers, RelativePlayerSet::Controller, "{id}");
                        assert!(!filter.exclude_source, "{id}");
                        assert!(filter.any_of.is_none(), "{id}");
                        assert_eq!(filter.matching.kind, TargetKind::AnyPermanent, "{id}");
                        assert_eq!(
                            filter.matching.required_subtypes,
                            vec![land_type.to_string()],
                            "{id}: printed land subtype"
                        );
                        assert!(filter.matching.permanent_types.is_empty(), "{id}");
                        assert_eq!(
                            filter.matching.controller,
                            tricerules_cards::primitives::TargetController::Any
                        );
                    }
                    other => panic!("{id}: expected Battlefield count, got {other:?}"),
                }
            }
            other => panic!("{id}: expected AttachedModifier, got {other:?}"),
        }
    }
}
