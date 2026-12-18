#![allow(unused_imports)]
//! Registry conformance for the queue-v191 three-family batch:
//!
//! * `q191-01-spell-effect-compositions`: Common Bond, Gone Missing, Hearts on Fire,
//!   Rain of Thorns, Reverberate.
//! * `q191-02-keyword-compositions`: Dig Site Inventory, Expunge, Radstorm, Timeless Dragon.
//! * `q191-03-permanent-ability-compositions`: Kor Firewalker, Maro, Skyclave Pick-Axe,
//!   Sonic Screwdriver.
//!
//! Every name, cost, type line, color, mana value, body and fingerprint below is printed data
//! from the pinned Scryfall bulk or printed Oracle text, never a value read back from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, CardTypeFilter, CastTriggerPlayer,
    CombatRestrictionScope, CompiledInstructionKind, ConditionPlayerSet, CountExpression,
    CounterKind, EffectSubject, InstructionKind, LibraryPlacement, ManaAmount, ObjectFilter,
    PermanentEventFilter, PermanentTypeFilter, ProtectionQuality, RelativePlayerSet,
    ResolutionCost, SpellCastFilter, SpellEffectKind, SpellKeyword, TargetKind,
    TargetObjectExclusion, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, CharacteristicDefiningAbility, Color,
    Keyword, Layout, ManaCost, ProgramOwnerId,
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
    spell_keywords: &'static [SpellKeyword],
    protections: &'static [ProtectionQuality],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "common_bond",
        face_id: "common_bond",
        name: "Common Bond",
        cost: "{1}{G}{W}",
        mana_value: 3,
        colors: &[Color::Green, Color::White],
        color_identity: &[Color::White, Color::Green],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        spell_keywords: &[],
        protections: &[],
        fingerprint: "537b69d9565deb4897a02f7a7bf363835a3c730c722edb4d4ba272d01cf515bb",
    },
    NormalIdentity {
        id: "gone_missing",
        face_id: "gone_missing",
        name: "Gone Missing",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        spell_keywords: &[],
        protections: &[],
        fingerprint: "3cbaf8f4fca7e5d955ff89e82dc0a3df295cbfe8a6fc9a198c5c45c4910ff813",
    },
    NormalIdentity {
        id: "hearts_on_fire",
        face_id: "hearts_on_fire",
        name: "Hearts on Fire",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        spell_keywords: &[],
        protections: &[],
        fingerprint: "36ef8053fc87c6296fcf7c063d10c40396b796e8aef5f003cd2db51631bc0c68",
    },
    NormalIdentity {
        id: "rain_of_thorns",
        face_id: "rain_of_thorns",
        name: "Rain of Thorns",
        cost: "{4}{G}{G}",
        mana_value: 6,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        spell_keywords: &[],
        protections: &[],
        fingerprint: "6cb83c35db8f67eedf64b53442f3fd8086ddbe266352217f27f672e81347fcbd",
    },
    NormalIdentity {
        id: "reverberate",
        face_id: "reverberate",
        name: "Reverberate",
        cost: "{R}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        spell_keywords: &[],
        protections: &[],
        fingerprint: "ca9a1d032a97c6511cab7dbf3a570b0b50f5035fe29d817d4c871ef7a4d04bf5",
    },
    NormalIdentity {
        id: "dig_site_inventory",
        face_id: "dig_site_inventory",
        name: "Dig Site Inventory",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        spell_keywords: &[],
        protections: &[],
        fingerprint: "b29852667c5dc6864020a38514d2f050bbd727c87e9bd6fe7ea68c1564e2603a",
    },
    NormalIdentity {
        id: "expunge",
        face_id: "expunge",
        name: "Expunge",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        spell_keywords: &[],
        protections: &[],
        fingerprint: "ac9a94de4a974fb98e86f1401660f22f746a5a3c6eacfb0114fdb3efb0ff72d0",
    },
    NormalIdentity {
        id: "radstorm",
        face_id: "radstorm",
        name: "Radstorm",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        spell_keywords: &[SpellKeyword::Storm],
        protections: &[],
        fingerprint: "c53a3a4a9c0c49a4d2a3aba7b49ed55a24d301f9e81322bdf04b6cac8a595c4c",
    },
    NormalIdentity {
        id: "timeless_dragon",
        face_id: "timeless_dragon",
        name: "Timeless Dragon",
        cost: "{3}{W}{W}",
        mana_value: 5,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Dragon"],
        power: Some(5),
        toughness: Some(5),
        keywords: &[Keyword::Flying],
        spell_keywords: &[],
        protections: &[],
        fingerprint: "1151d238c493e4b5e04dfc9a3f150821361b79909da22c3cbf28d31cf6007ed4",
    },
    NormalIdentity {
        id: "kor_firewalker",
        face_id: "kor_firewalker",
        name: "Kor Firewalker",
        cost: "{W}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Kor", "Soldier"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        spell_keywords: &[],
        protections: &[ProtectionQuality::Color(Color::Red)],
        fingerprint: "a8fdfbcc4bf07323788cf99e7f601a95ebc1abc6cfb8f100f31c6ef58a261cc8",
    },
    NormalIdentity {
        id: "maro",
        face_id: "maro",
        name: "Maro",
        cost: "{2}{G}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Elemental"],
        power: None,
        toughness: None,
        keywords: &[],
        spell_keywords: &[],
        protections: &[],
        fingerprint: "10ecc91c54ac821bdeeb728817e3cda06b3988930e8d0ef66bf51945031fe738",
    },
    NormalIdentity {
        id: "skyclave_pick-axe",
        face_id: "skyclave_pick_axe",
        name: "Skyclave Pick-Axe",
        cost: "{G}",
        mana_value: 1,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Artifact", "Equipment"],
        power: None,
        toughness: None,
        keywords: &[],
        spell_keywords: &[],
        protections: &[],
        fingerprint: "1c5c24af05b964955ef19cec49b03dabaa6618b455add4e11e74ee96a616265e",
    },
    NormalIdentity {
        id: "sonic_screwdriver",
        face_id: "sonic_screwdriver",
        name: "Sonic Screwdriver",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        power: None,
        toughness: None,
        keywords: &[],
        spell_keywords: &[],
        protections: &[],
        fingerprint: "2e3496132f97f16ddcd4bc9e1af08cd2e588c73c0a399a72dfce5f45e5d6c541",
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
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: types",
        case.id
    );
    assert_eq!(f.power, case.power, "{}: power", case.id);
    assert_eq!(f.toughness, case.toughness, "{}: toughness", case.id);
    assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
    assert_eq!(
        f.spell_keywords, case.spell_keywords,
        "{}: spell keywords",
        case.id
    );
    assert_eq!(
        f.protections, case.protections,
        "{}: printed protections",
        case.id
    );
    assert!(
        registry::global().id_for_name(case.name) == Some(case.id),
        "{}: name resolution",
        case.id
    );
}

#[test]
fn q191_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q191_spell_effect_shapes() {
    // Common Bond: two independent printed target groups, one PutCounters each.
    let bond = face("common_bond");
    assert!(bond.spell_program.is_none() && bond.modal_spell.is_none());
    assert_eq!(bond.spell_effect.len(), 2);
    for (index, effect) in bond.spell_effect.iter().enumerate() {
        assert!(
            matches!(
                effect,
                SpellEffectKind::PutCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                    subject: EffectSubject::Chosen(filter),
                } if filter.kind == TargetKind::Creature
            ),
            "common_bond: instruction {index} puts one +1/+1 counter on a chosen creature"
        );
    }
    let groups = &bond.targeting.as_ref().expect("bond targeting").groups;
    let [first, second] = groups.as_slice() else {
        panic!("common_bond: two printed target groups");
    };
    assert_eq!(
        (first.min, first.max, first.effect_indices.as_slice()),
        (1, 1, &[0][..])
    );
    assert_eq!(
        (second.min, second.max, second.effect_indices.as_slice()),
        (1, 1, &[1][..])
    );

    // Hearts on Fire: one or two target creatures, +2/+1.
    let hearts = face("hearts_on_fire");
    assert!(hearts.spell_program.is_none() && hearts.modal_spell.is_none());
    assert!(matches!(
        hearts.spell_effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 1,
            scale: None,
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature
    ));
    let group = &hearts.targeting.as_ref().expect("hearts targeting").groups[0];
    assert_eq!((group.min, group.max), (1, 2));
    assert_eq!(group.effect_indices, [0]);

    // Gone Missing: typed Program of PutInOwnersLibrary(Top) followed by Investigate, with
    // the Program target bound to the sole permanent target group.
    let missing = face("gone_missing");
    assert!(missing.spell_effect.is_empty() && missing.modal_spell.is_none());
    let program = registry::global()
        .compiled_program_for_owner(&ProgramOwnerId::face(
            "gone_missing",
            missing.face_id.clone(),
        ))
        .expect("gone_missing: typed Program");
    assert_eq!(program.target_bindings.len(), 1);
    assert!(
        matches!(
            program.body.steps.as_slice(),
            [first, second]
                if matches!(
                    &first.kind,
                    CompiledInstructionKind::Perform(effect)
                        if matches!(
                            effect.as_ref(),
                            SpellEffectKind::PutInOwnersLibrary {
                                subject: EffectSubject::Chosen(filter),
                                placement: LibraryPlacement::Top,
                            } if filter.kind == TargetKind::AnyPermanent
                        )
                ) && matches!(
                    &second.kind,
                    CompiledInstructionKind::Perform(effect)
                        if matches!(
                            effect.as_ref(),
                            SpellEffectKind::Investigate {
                                count: Amount::Fixed(1),
                                ..
                            }
                        )
                )
        ),
        "gone_missing: PutInOwnersLibrary(placement: Top) then Investigate"
    );
    let group = &missing
        .targeting
        .as_ref()
        .expect("missing targeting")
        .groups[0];
    assert_eq!((group.min, group.max), (1, 1));
    assert!(group.effect_indices.is_empty());

    // Rain of Thorns: choose one to three distinct destroy modes, each with its own target group.
    let thorns = face("rain_of_thorns");
    assert!(thorns.spell_effect.is_empty() && thorns.spell_program.is_none());
    let modal = thorns.modal_spell.as_ref().expect("rain modal");
    assert_eq!((modal.min_modes, modal.max_modes), (1, 3));
    assert_eq!(modal.modes.len(), 3);
    let expected = [
        ("destroy_artifact", PermanentTypeFilter::Artifact, 2),
        ("destroy_enchantment", PermanentTypeFilter::Enchantment, 3),
        ("destroy_land", PermanentTypeFilter::Land, 4),
    ];
    for (mode, (id, permanent_type, line)) in modal.modes.iter().zip(expected) {
        assert_eq!(mode.mode_id.as_str(), id);
        assert_eq!(
            mode.presentation,
            AbilityPresentation::OracleLines(vec![line])
        );
        assert!(
            matches!(
                mode.effects.as_slice(),
                [SpellEffectKind::Destroy {
                    subject: EffectSubject::Chosen(filter),
                }] if filter.kind == TargetKind::AnyPermanent
                    && filter.permanent_types == [permanent_type]
            ),
            "rain_of_thorns {id}: printed destroy filter"
        );
        let group = &mode.targeting.as_ref().expect("mode targeting").groups[0];
        assert_eq!((group.min, group.max), (1, 1));
        assert_eq!(group.effect_indices, [0]);
    }

    // Reverberate: copies one targeted instant or sorcery spell.
    let reverb = face("reverberate");
    assert!(reverb.spell_program.is_none() && reverb.modal_spell.is_none());
    assert!(matches!(
        reverb.spell_effect.as_slice(),
        [SpellEffectKind::CopyTargetSpell { count: 1, spell_filter }]
            if spell_filter.card_type == Some(CardTypeFilter::InstantOrSorcery)
                && spell_filter.is_color.is_none()
                && spell_filter.min_mana_value.is_none()
                && spell_filter.max_mana_value.is_none()
    ));
}

#[test]
fn q191_keyword_composition_shapes() {
    // Dig Site Inventory: exact Homestead Courage shape with the printed flashback cost.
    let dig = face("dig_site_inventory");
    assert_eq!(dig.flashback_cost, Some(cost("{W}")));
    assert!(dig.triggered_abilities.is_empty() && dig.activated_abilities.is_empty());
    assert!(matches!(
        dig.spell_effect.as_slice(),
        [
            SpellEffectKind::PutCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
                subject: EffectSubject::Chosen(counter_filter),
            },
            SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Chosen(keyword_filter),
                keywords,
            }
        ] if counter_filter.kind == TargetKind::Creature
            && keyword_filter.kind == TargetKind::Creature
            && keywords == &vec![Keyword::Vigilance]
    ));
    let group = &dig.targeting.as_ref().expect("dig targeting").groups[0];
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(group.effect_indices, [0, 1]);

    // Expunge: printed Terror filter plus Stinging Shot's Cycling {2} hand ability.
    let expunge = face("expunge");
    assert!(matches!(
        expunge.spell_effect.as_slice(),
        [SpellEffectKind::DestroyPreventingRegeneration {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature
            && filter.excluded_permanent_types == [PermanentTypeFilter::Artifact]
            && filter.not_color == Some(Color::Black)
    ));
    let group = &expunge
        .targeting
        .as_ref()
        .expect("expunge targeting")
        .groups[0];
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(group.effect_indices, [0]);
    let [cycling] = expunge.activated_abilities.as_slice() else {
        panic!("expunge: one cycling ability");
    };
    assert_eq!(cycling.ability_id.as_str(), "activated_01");
    assert_eq!(
        cycling.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(cycling.source_zone, AbilitySourceZone::Hand);
    assert_eq!(
        cycling.costs,
        [AbilityCost::Mana(cost("{2}")), AbilityCost::DiscardSelf]
    );
    assert!(matches!(
        cycling.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    ));
    assert!(cycling.targeting.is_none() && cycling.program.is_none());

    // Radstorm: Storm spell keyword plus Proliferate, with no targets.
    let radstorm = face("radstorm");
    assert_eq!(radstorm.spell_keywords, [SpellKeyword::Storm]);
    assert!(matches!(
        radstorm.spell_effect.as_slice(),
        [SpellEffectKind::Proliferate]
    ));
    assert!(radstorm.targeting.is_none() && radstorm.spell_program.is_none());

    // Timeless Dragon: Flying, hand-zone Plainscycling, sorcery-speed graveyard Eternalize.
    let dragon = face("timeless_dragon");
    assert_eq!(dragon.keywords, [Keyword::Flying]);
    let [plainscycling, eternalize] = dragon.activated_abilities.as_slice() else {
        panic!("timeless_dragon: two printed activated abilities");
    };
    assert_eq!(plainscycling.ability_id.as_str(), "activated_01");
    assert_eq!(
        plainscycling.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(plainscycling.source_zone, AbilitySourceZone::Hand);
    assert_eq!(
        plainscycling.costs,
        [AbilityCost::Mana(cost("{2}")), AbilityCost::DiscardSelf]
    );
    assert!(matches!(
        plainscycling.effect.as_slice(),
        [SpellEffectKind::SearchLibrary { filter: Some(filter), .. }]
            if filter.required_subtypes == ["Plains"]
    ));
    assert!(plainscycling.targeting.is_none());
    assert_eq!(eternalize.ability_id.as_str(), "activated_02");
    assert_eq!(
        eternalize.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(eternalize.source_zone, AbilitySourceZone::Graveyard);
    assert_eq!(
        eternalize.costs,
        [AbilityCost::Mana(cost("{2}{W}{W}")), AbilityCost::ExileSelf]
    );
    assert_eq!(eternalize.timing, ActivationTiming::SorcerySpeed);
    assert!(matches!(
        eternalize.effect.as_slice(),
        [SpellEffectKind::CreateTokens { token, count, .. }]
            if token == "timeless_dragon_b_4_4_zombie_eternalized"
                && *count == Amount::Fixed(1)
    ));
}

#[test]
fn q191_timeless_dragon_token_carries_exact_modified_copy_values() {
    let token_id = "timeless_dragon_b_4_4_zombie_eternalized";
    assert!(registry::global().is_token(token_id));
    let token = definition(token_id);
    assert_eq!(token.name, "Timeless Dragon");
    assert_eq!(token.face_count(), 1);
    let f = token.primary_face();
    assert_eq!(f.mana_cost.to_string(), "", "token has no mana cost");
    assert_eq!(f.mana_cost.mana_value(), 0, "token mana value 0");
    assert_eq!(f.colors(), [Color::Black], "token is black");
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        ["Creature", "Dragon", "Zombie"]
    );
    assert_eq!(f.power, Some(4));
    assert_eq!(f.toughness, Some(4));
    assert_eq!(f.keywords, [Keyword::Flying]);
    let [plainscycling, eternalize] = f.activated_abilities.as_slice() else {
        panic!("token retains both printed activated abilities");
    };
    assert_eq!(plainscycling.source_zone, AbilitySourceZone::Hand);
    assert_eq!(plainscycling.presentation, AbilityPresentation::Fallback);
    assert_eq!(eternalize.source_zone, AbilitySourceZone::Graveyard);
    assert_eq!(eternalize.presentation, AbilityPresentation::Fallback);
    assert_eq!(
        eternalize.costs,
        [AbilityCost::Mana(cost("{2}{W}{W}")), AbilityCost::ExileSelf]
    );
    assert_eq!(eternalize.timing, ActivationTiming::SorcerySpeed);
    assert!(matches!(
        eternalize.effect.as_slice(),
        [SpellEffectKind::CreateTokens { token, count, .. }]
            if token == token_id && *count == Amount::Fixed(1)
    ));
}

#[test]
fn q191_permanent_ability_shapes() {
    // Kor Firewalker: protection from red plus Dragon's Claw's optional any-player red cast trigger.
    let walker = face("kor_firewalker");
    assert_eq!(walker.protections, [ProtectionQuality::Color(Color::Red)]);
    assert!(
        walker.spell_effect.is_empty()
            && walker.spell_program.is_none()
            && walker.modal_spell.is_none()
            && walker.activated_abilities.is_empty()
            && walker.static_abilities.is_empty()
            && walker.characteristic_defining_abilities.is_empty()
    );
    let [trigger] = walker.triggered_abilities.as_slice() else {
        panic!("kor_firewalker: one trigger");
    };
    assert_eq!(trigger.ability_id.as_str(), "triggered_01");
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        trigger.trigger,
        TriggerCondition::WheneverPlayerCastsSpell {
            caster: CastTriggerPlayer::AnyPlayer,
            filter: SpellCastFilter {
                is_color: Some(Color::Red),
                ..
            },
            ..
        }
    ));
    let program = trigger.program.as_ref().expect("kor program");
    let [step] = program.body.steps.as_slice() else {
        panic!("kor_firewalker: one Choose step");
    };
    let InstructionKind::Choose {
        optional: true,
        branches,
        otherwise,
        ..
    } = &step.kind
    else {
        panic!("kor_firewalker: optional free Choose");
    };
    assert!(otherwise.steps.is_empty());
    let [branch] = branches.as_slice() else {
        panic!("kor_firewalker: one branch");
    };
    assert_eq!(branch.cost, ResolutionCost::None);
    assert!(matches!(
        branch.body.steps.as_slice(),
        [step] if matches!(
            &step.kind,
            InstructionKind::Perform(effect)
                if matches!(
                    effect.as_ref(),
                    SpellEffectKind::GainLife {
                        amount: Amount::Fixed(1),
                        ..
                    }
                )
        )
    ));

    // Maro: hand-sized characteristic-defining P/T in every zone.
    let maro = face("maro");
    assert!(maro.spell_effect.is_empty() && maro.activated_abilities.is_empty());
    let [cda] = maro.characteristic_defining_abilities.as_slice() else {
        panic!("maro: one CDA");
    };
    assert_eq!(cda.ability_id.as_str(), "characteristic_01");
    assert_eq!(cda.presentation, AbilityPresentation::OracleLines(vec![1]));
    assert_eq!(
        cda.definition,
        CharacteristicDefiningAbility::CountScaledPowerToughness {
            count: CountExpression::CardsInHand {
                players: ConditionPlayerSet::Relative(RelativePlayerSet::Controller),
            },
            power_per_match: 1,
            toughness_per_match: 1,
        }
    );

    // Skyclave Pick-Axe: entry attach, landfall attached-creature pump, printed equip cost.
    let axe = face("skyclave_pick-axe");
    assert!(axe.spell_effect.is_empty());
    let [equip] = axe.activated_abilities.as_slice() else {
        panic!("skyclave_pick_axe: one equip ability");
    };
    assert_eq!(equip.ability_id.as_str(), "activated_01");
    assert_eq!(
        equip.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(equip.costs, [AbilityCost::Mana(cost("{2}{G}"))]);
    assert!(matches!(
        equip.effect.as_slice(),
        [SpellEffectKind::Equip { .. }]
    ));
    let [entry, landfall] = axe.triggered_abilities.as_slice() else {
        panic!("skyclave_pick_axe: two triggered abilities");
    };
    assert_eq!(entry.ability_id.as_str(), "triggered_01");
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(entry.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        entry.effect.as_slice(),
        [SpellEffectKind::AttachSource { target }]
            if target.kind == TargetKind::Creature
    ));
    let entry_group = &entry.targeting.as_ref().expect("entry targeting").groups[0];
    assert_eq!((entry_group.min, entry_group.max), (1, 1));
    assert_eq!(entry_group.effect_indices, [0]);
    assert_eq!(landfall.ability_id.as_str(), "triggered_02");
    assert_eq!(
        landfall.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        landfall.trigger,
        TriggerCondition::WheneverPermanentEntersBattlefield {
            controller: CastTriggerPlayer::Controller,
            filter: PermanentEventFilter {
                permanent_type: Some(PermanentTypeFilter::Land),
                ..
            },
            ..
        }
    ));
    assert!(matches!(
        landfall.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 2,
            scale: None,
            subject: EffectSubject::AttachedObject,
        }]
    ));
    assert!(landfall.targeting.is_none());

    // Sonic Screwdriver: four independent artifact activations with exact printed costs.
    let screwdriver = face("sonic_screwdriver");
    assert!(screwdriver.spell_effect.is_empty());
    let [mana, untap, scry, evade] = screwdriver.activated_abilities.as_slice() else {
        panic!("sonic_screwdriver: four activated abilities");
    };
    assert_eq!(mana.ability_id.as_str(), "activated_01");
    assert_eq!(mana.presentation, AbilityPresentation::OracleLines(vec![1]));
    assert_eq!(mana.costs, [AbilityCost::Tap]);
    assert!(matches!(
        mana.effect.as_slice(),
        [SpellEffectKind::ProduceMana { options, .. }]
            if options == &vec![
                ManaAmount { w: 1, u: 0, b: 0, r: 0, g: 0, c: 0 },
                ManaAmount { w: 0, u: 1, b: 0, r: 0, g: 0, c: 0 },
                ManaAmount { w: 0, u: 0, b: 1, r: 0, g: 0, c: 0 },
                ManaAmount { w: 0, u: 0, b: 0, r: 1, g: 0, c: 0 },
                ManaAmount { w: 0, u: 0, b: 0, r: 0, g: 1, c: 0 },
            ]
    ));
    assert_eq!(untap.ability_id.as_str(), "activated_02");
    assert_eq!(
        untap.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        untap.costs,
        [AbilityCost::Mana(cost("{1}")), AbilityCost::Tap]
    );
    assert!(matches!(
        untap.effect.as_slice(),
        [SpellEffectKind::Untap {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::AnyPermanent
            && filter.permanent_types == [PermanentTypeFilter::Artifact]
            && filter.excluded_objects == [TargetObjectExclusion::Source]
    ));
    let untap_group = &untap.targeting.as_ref().expect("untap targeting").groups[0];
    assert_eq!((untap_group.min, untap_group.max), (1, 1));
    assert_eq!(untap_group.effect_indices, [0]);
    assert_eq!(scry.ability_id.as_str(), "activated_03");
    assert_eq!(scry.presentation, AbilityPresentation::OracleLines(vec![3]));
    assert_eq!(
        scry.costs,
        [AbilityCost::Mana(cost("{2}")), AbilityCost::Tap]
    );
    assert!(matches!(
        scry.effect.as_slice(),
        [SpellEffectKind::Scry {
            count: Amount::Fixed(1),
        }]
    ));
    assert_eq!(evade.ability_id.as_str(), "activated_04");
    assert_eq!(
        evade.presentation,
        AbilityPresentation::OracleLines(vec![4])
    );
    assert_eq!(
        evade.costs,
        [AbilityCost::Mana(cost("{3}")), AbilityCost::Tap]
    );
    assert!(matches!(
        evade.effect.as_slice(),
        [SpellEffectKind::ApplyCombatRestriction {
            scope: CombatRestrictionScope::Chosen(filter),
            restriction,
        }] if filter.kind == TargetKind::Creature && restriction.cant_be_blocked
    ));
    let evade_group = &evade.targeting.as_ref().expect("evade targeting").groups[0];
    assert_eq!((evade_group.min, evade_group.max), (1, 1));
    assert_eq!(evade_group.effect_indices, [0]);
}

#[test]
fn q191_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
