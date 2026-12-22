//! Registry conformance for the queue-v199 three-family batch:
//!
//! * `q199-01-additional-cost-or-pay`: Bayou Groff, Lightning Axe, Morkrut Behemoth,
//!   Lash of the Balrog, Silence the Echo.
//! * `q199-02-typecycling-riders`: Lórien Revealed, Ice Flan, Oliphaunt,
//!   Stockman, Mad Fly-entist; Troll of Khazad-dûm.
//! * `q199-03-regenerate-auras`: Jolrael's Favor, The Brute, Blessing of Leeches,
//!   Dark Privilege, Keldon Mantle.
//!
//! Every name, cost, type line, color, mana value, body, effect and fingerprint below is
//! printed data from the pinned Scryfall bulk or printed Oracle text, never a value read back
//! from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, Amount, CastCostOptionDef, CastTriggerPlayer,
    CombatRestriction, CounterKind, DiscardQuantity, EffectSubject, InstructionKind, LifeAmount,
    ManaCostChoiceKind, ObjectCastCostKind, ObjectFilter, PermanentTypeFilter, PlayerRecipient,
    SearchDestination, SpellEffectKind, StaticAbilityDef, TargetController, TargetKind,
    TargetObjectExclusion, TriggerCondition, ZoneCardFilter,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, ChoiceId, ChoicePresentation, Color,
    Keyword, Layout, ManaCost,
};

fn fingerprint_rows(id: &str) -> Vec<Vec<&'static str>> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let rows: Vec<Vec<&'static str>> = fingerprints
        .lines()
        .filter(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .map(|line| line.split('\t').collect())
        .collect();
    assert!(!rows.is_empty(), "{id}: missing fingerprint rows");
    for row in &rows {
        assert_eq!(row.len(), 5, "{id}: fingerprint row shape");
    }
    rows
}

fn fingerprint_row(id: &str) -> Vec<&'static str> {
    let mut rows = fingerprint_rows(id);
    assert_eq!(rows.len(), 1, "{id}: single-face fingerprint row");
    rows.pop().expect("one row")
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
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "bayou_groff",
        face_id: "bayou_groff",
        name: "Bayou Groff",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Plant", "Dog"],
        power: Some(5),
        toughness: Some(4),
        keywords: &[],
        fingerprint: "9479fa08134fbd66c33cd1e96e92ce2cd6f37c5be09926ab05f89ebd959e7499",
    },
    NormalIdentity {
        id: "lightning_axe",
        face_id: "lightning_axe",
        name: "Lightning Axe",
        cost: "{R}",
        mana_value: 1,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "1a99ac9f97311d3fb62f16551def7903a3167646e6aa2c14374f3511b6bb1570",
    },
    NormalIdentity {
        id: "morkrut_behemoth",
        face_id: "morkrut_behemoth",
        name: "Morkrut Behemoth",
        cost: "{4}{B}",
        mana_value: 5,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Zombie", "Giant"],
        power: Some(7),
        toughness: Some(6),
        keywords: &[Keyword::Menace],
        fingerprint: "644c6413051680862ba60409ae66efa182c3c25db6d09cab20968b385bd759f6",
    },
    NormalIdentity {
        id: "lash_of_the_balrog",
        face_id: "lash_of_the_balrog",
        name: "Lash of the Balrog",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "76eda5e28dacf77965c3764664189a13ffbe3109180b11b677f0bb82467a08e6",
    },
    NormalIdentity {
        id: "silence_the_echo",
        face_id: "silence_the_echo",
        name: "Silence the Echo",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "86628dcb9463c01639f9e13bc3870a668da420b99000803666cab257b7015007",
    },
    NormalIdentity {
        id: "lorien_revealed",
        face_id: "lorien_revealed",
        name: "Lórien Revealed",
        cost: "{3}{U}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "f3c3d98f77f131ed0f856e63746b0b519ec4dee572a6775419d2b4fe38c9eb72",
    },
    NormalIdentity {
        id: "ice_flan",
        face_id: "ice_flan",
        name: "Ice Flan",
        cost: "{4}{U}{U}",
        mana_value: 6,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Elemental", "Ooze"],
        power: Some(5),
        toughness: Some(4),
        keywords: &[],
        fingerprint: "c0c63c1e48107d0969e27ee94b90191f4daf38dddedee0814fdc884636022c6f",
    },
    NormalIdentity {
        id: "oliphaunt",
        face_id: "oliphaunt",
        name: "Oliphaunt",
        cost: "{5}{R}",
        mana_value: 6,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Elephant"],
        power: Some(6),
        toughness: Some(4),
        keywords: &[Keyword::Trample],
        fingerprint: "f4e789b13547170aa2aee0e071e1d92ec711f11953c53166261f470befe33c43",
    },
    NormalIdentity {
        id: "stockman,_mad_fly-entist",
        face_id: "stockman_mad_fly_entist",
        name: "Stockman, Mad Fly-entist",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &["Legendary"],
        types: &["Creature", "Insect", "Mutant", "Scientist"],
        power: Some(3),
        toughness: Some(4),
        keywords: &[Keyword::Flying],
        fingerprint: "5011b20e29022fd64c74d0ae87e67f56bf222492c27fb59262f6c283f1ef8f4e",
    },
    NormalIdentity {
        id: "troll_of_khazad-dum",
        face_id: "troll_of_khazad_dum",
        name: "Troll of Khazad-dûm",
        cost: "{5}{B}",
        mana_value: 6,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Troll"],
        power: Some(6),
        toughness: Some(5),
        keywords: &[],
        fingerprint: "e514d66a54eef504db3ce0ad705463a9fc40515ac9257f2702cfa855dea505a0",
    },
    NormalIdentity {
        id: "jolraels_favor",
        face_id: "jolraels_favor",
        name: "Jolrael's Favor",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[Keyword::Flash],
        fingerprint: "6f26680615b7efa358111f8e450e5d66bba2c863925245341d31a2596820ff50",
    },
    NormalIdentity {
        id: "the_brute",
        face_id: "the_brute",
        name: "The Brute",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "01870c74682d47d0b62e8fa46e7419b29ff1a5d7562d64401ab0c6901db88575",
    },
    NormalIdentity {
        id: "blessing_of_leeches",
        face_id: "blessing_of_leeches",
        name: "Blessing of Leeches",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[Keyword::Flash],
        fingerprint: "c082cd3cea1aa35e0f79182863f776c9223097a7ace8f3c8520e4eef00b3dbf7",
    },
    NormalIdentity {
        id: "dark_privilege",
        face_id: "dark_privilege",
        name: "Dark Privilege",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "8e12b846247305dfc55366b78ca38dbde8ac34461b82c3497d5d26069effb32c",
    },
    NormalIdentity {
        id: "keldon_mantle",
        face_id: "keldon_mantle",
        name: "Keldon Mantle",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Black, Color::Red, Color::Green],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "c1d6694f3393ceb3ea41dc0bc535420860a23ec65b7970a3aaf21e687a6b5d0b",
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
    assert!(f.spell_program.is_none(), "{}: no spell program", case.id);
    assert!(f.custom_effect.is_none(), "{}: no custom effect", case.id);
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: name resolution",
        case.id
    );
}

fn creature() -> ObjectFilter {
    ObjectFilter {
        kind: TargetKind::Creature,
        controller: TargetController::You,
        ..ObjectFilter::default()
    }
}

fn planeswalker() -> ObjectFilter {
    ObjectFilter {
        kind: TargetKind::AnyPermanent,
        controller: TargetController::You,
        permanent_types: vec![PermanentTypeFilter::Planeswalker],
        ..ObjectFilter::default()
    }
}

fn sacrifice(option_id: &str, filter: ObjectFilter) -> CastCostOptionDef {
    CastCostOptionDef::SacrificePermanent {
        option_id: ChoiceId::new(option_id).unwrap(),
        presentation: ChoicePresentation::OracleLines(vec![1]),
        kind: ObjectCastCostKind::AdditionalPayment,
        filter: Box::new(filter),
    }
}

fn mana(option_id: &str, mana_cost: &str) -> CastCostOptionDef {
    CastCostOptionDef::Mana {
        option_id: ChoiceId::new(option_id).unwrap(),
        presentation: ChoicePresentation::OracleLines(vec![1]),
        kind: ManaCostChoiceKind::AdditionalPayment,
        cost: cost(mana_cost),
    }
}

fn discard_card() -> CastCostOptionDef {
    CastCostOptionDef::DiscardCard {
        option_id: ChoiceId::new("discard_card").unwrap(),
        presentation: ChoicePresentation::OracleLines(vec![1]),
    }
}

fn assert_additional_group(face: &CardFace) {
    let [group] = face.cast_cost_groups.as_slice() else {
        panic!("expected one additional-cost group");
    };
    assert_eq!(group.group_id.as_str(), "additional_cost");
    assert_eq!(
        group.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!((group.min, group.max), (1, 1));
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

fn assert_search_cycling(face: &CardFace, line: u16, mana_text: &str, subtype: &str) {
    let [cycling] = face.activated_abilities.as_slice() else {
        panic!("{}: one activated ability", face.face_id);
    };
    assert_eq!(cycling.ability_id.as_str(), "activated_01");
    assert_eq!(
        cycling.presentation,
        AbilityPresentation::OracleLines(vec![line])
    );
    assert_eq!(cycling.source_zone, AbilitySourceZone::Hand);
    assert_eq!(
        cycling.costs,
        [AbilityCost::Mana(cost(mana_text)), AbilityCost::DiscardSelf]
    );
    assert!(
        matches!(
            cycling.effect.as_slice(),
            [SpellEffectKind::SearchLibrary {
                who: PlayerRecipient::Controller,
                optional: false,
                count: 1,
                filter: Some(filter),
                destination: SearchDestination::Hand,
                shuffle: true,
                reveal: true,
                ..
            }] if filter == &ZoneCardFilter {
                required_subtypes: vec![subtype.to_string()],
                ..ZoneCardFilter::default()
            }
        ),
        "{}: exact {subtype}cycling search, got {:?}",
        face.face_id,
        cycling.effect
    );
    assert!(cycling.targeting.is_none());
    assert!(cycling.program.is_none());
    assert!(cycling.modal.is_none());
}

#[test]
fn q199_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q199_cards_fingerprint_match_pinned_oracle_text() {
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
fn q199_additional_cost_or_pay_shapes() {
    // Bayou Groff: sacrifice a creature or pay {3}; 5/4 Plant Dog with no other clause.
    let groff = face("bayou_groff");
    assert_additional_group(groff);
    assert_eq!(
        groff.cast_cost_groups[0].options,
        [
            sacrifice("sacrifice_creature", creature()),
            mana("pay_three_generic", "{3}"),
        ]
    );
    assert!(groff.spell_effect.is_empty());
    assert!(groff.targeting.is_none());
    assert!(groff.triggered_abilities.is_empty());
    assert!(groff.static_abilities.is_empty());
    assert!(groff.activated_abilities.is_empty());

    // Lightning Axe: discard a card or pay {5}; 5 damage to target creature.
    let axe = face("lightning_axe");
    assert_additional_group(axe);
    assert_eq!(
        axe.cast_cost_groups[0].options,
        [discard_card(), mana("pay_five_generic", "{5}"),]
    );
    assert_eq!(
        axe.spell_effect,
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(5),
            target: ObjectFilter {
                kind: TargetKind::Creature,
                ..ObjectFilter::default()
            },
        }]
    );
    assert_single_target_group(axe.targeting.as_ref(), 1, 1, &[0], "lightning_axe");

    // Morkrut Behemoth: sacrifice a creature or pay {1}{B}; 7/6 Menace.
    let behemoth = face("morkrut_behemoth");
    assert_additional_group(behemoth);
    assert_eq!(
        behemoth.cast_cost_groups[0].options,
        [
            sacrifice("sacrifice_creature", creature()),
            mana("pay_one_black", "{1}{B}"),
        ]
    );
    assert_eq!(behemoth.keywords, [Keyword::Menace]);
    assert!(behemoth.spell_effect.is_empty());
    assert!(behemoth.targeting.is_none());

    // Lash of the Balrog: sacrifice a creature or pay {4}; destroy target creature.
    let lash = face("lash_of_the_balrog");
    assert_additional_group(lash);
    assert_eq!(
        lash.cast_cost_groups[0].options,
        [
            sacrifice("sacrifice_creature", creature()),
            mana("pay_four_generic", "{4}"),
        ]
    );
    assert!(matches!(
        lash.spell_effect.as_slice(),
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        }] if filter.as_ref() == &ObjectFilter {
            kind: TargetKind::Creature,
            ..ObjectFilter::default()
        }
    ));
    assert_single_target_group(lash.targeting.as_ref(), 1, 1, &[0], "lash_of_the_balrog");

    // Silence the Echo: sacrifice a creature or planeswalker or pay {3}; destroy target creature
    // or planeswalker.
    let echo = face("silence_the_echo");
    assert_additional_group(echo);
    let echo_filter = ObjectFilter {
        any_of: Some(vec![creature(), planeswalker()]),
        ..ObjectFilter::default()
    };
    assert_eq!(
        echo.cast_cost_groups[0].options,
        [
            sacrifice("sacrifice_creature_or_planeswalker", echo_filter),
            mana("pay_three_generic", "{3}"),
        ]
    );
    let destroy_filter = ObjectFilter {
        kind: TargetKind::AnyPermanent,
        permanent_types: vec![
            PermanentTypeFilter::Creature,
            PermanentTypeFilter::Planeswalker,
        ],
        ..ObjectFilter::default()
    };
    assert_eq!(
        echo.spell_effect,
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(Box::new(destroy_filter)),
        }]
    );
    assert_single_target_group(echo.targeting.as_ref(), 1, 1, &[0], "silence_the_echo");
}

#[test]
fn q199_typecycling_rider_shapes() {
    // Lórien Revealed: draw three cards + Islandcycling {1}.
    let lorien = face("lorien_revealed");
    assert_eq!(
        lorien.spell_effect,
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(3),
        }]
    );
    assert!(lorien.targeting.is_none());
    assert!(lorien.triggered_abilities.is_empty());
    assert!(lorien.static_abilities.is_empty());
    assert_search_cycling(lorien, 2, "{1}", "Island");

    // Ice Flan: entry tap plus stun on an opponent artifact or creature + Islandcycling {2}.
    let flan = face("ice_flan");
    let [flan_trigger] = flan.triggered_abilities.as_slice() else {
        panic!("ice_flan: one entry trigger");
    };
    assert_eq!(
        flan_trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        flan_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    let flan_filter = ObjectFilter {
        kind: TargetKind::AnyPermanent,
        controller: TargetController::Opponent,
        permanent_types: vec![PermanentTypeFilter::Artifact, PermanentTypeFilter::Creature],
        ..ObjectFilter::default()
    };
    assert_eq!(
        flan_trigger.effect,
        [
            SpellEffectKind::Tap {
                subject: EffectSubject::Chosen(Box::new(flan_filter.clone())),
            },
            SpellEffectKind::PutCounters {
                counter: CounterKind::Stun,
                count: Amount::Fixed(1),
                subject: EffectSubject::Chosen(Box::new(flan_filter)),
            },
        ]
    );
    assert_single_target_group(
        flan_trigger.targeting.as_ref(),
        1,
        1,
        &[0, 1],
        "ice_flan trigger",
    );
    assert!(flan.spell_effect.is_empty());
    assert_search_cycling(flan, 2, "{2}", "Island");

    // Oliphaunt: Trample + attack trigger granting another controlled creature +2/+0 and
    // Trample until end of turn + Mountaincycling {1}.
    let oliphaunt = face("oliphaunt");
    assert_eq!(oliphaunt.keywords, [Keyword::Trample]);
    let [oliphaunt_trigger] = oliphaunt.triggered_abilities.as_slice() else {
        panic!("oliphaunt: one attack trigger");
    };
    assert_eq!(
        oliphaunt_trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        oliphaunt_trigger.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false
        }
    );
    let other_controlled = ObjectFilter {
        kind: TargetKind::Creature,
        controller: TargetController::You,
        excluded_objects: vec![TargetObjectExclusion::Source],
        ..ObjectFilter::default()
    };
    assert!(matches!(
        oliphaunt_trigger.effect.as_slice(),
        [
            SpellEffectKind::PumpTarget {
                power: 2,
                toughness: 0,
                scale: None,
                subject: EffectSubject::Chosen(pump_filter),
            },
            SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Chosen(keyword_filter),
                keywords,
            },
        ] if pump_filter.as_ref() == &other_controlled
            && keyword_filter.as_ref() == &other_controlled
            && keywords.as_slice() == [Keyword::Trample]
    ));
    assert_single_target_group(
        oliphaunt_trigger.targeting.as_ref(),
        1,
        1,
        &[0, 1],
        "oliphaunt trigger",
    );
    assert_search_cycling(oliphaunt, 3, "{1}", "Mountain");

    // Stockman, Mad Fly-entist: Flying + ordered entry draw-then-discard program +
    // Islandcycling {2}.
    let stockman = face("stockman,_mad_fly-entist");
    assert_eq!(stockman.keywords, [Keyword::Flying]);
    let [stockman_trigger] = stockman.triggered_abilities.as_slice() else {
        panic!("stockman: one entry trigger");
    };
    assert_eq!(
        stockman_trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        stockman_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(stockman_trigger.effect.is_empty());
    let program = stockman_trigger
        .program
        .as_ref()
        .expect("stockman: ordered entry loot program");
    let [draw, discard] = program.body.steps.as_slice() else {
        panic!("stockman: two program steps");
    };
    assert_eq!(draw.id.as_str(), "draw_cards");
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
    assert_eq!(discard.id.as_str(), "discard_cards");
    assert!(matches!(
        &discard.kind,
        InstructionKind::Perform(effect)
            if matches!(
                effect.as_ref(),
                SpellEffectKind::Discard {
                    who: PlayerRecipient::Controller,
                    quantity: DiscardQuantity::Exact(1),
                }
            )
    ));
    assert_search_cycling(stockman, 3, "{2}", "Island");

    // Troll of Khazad-dûm: cannot be blocked except by three or more creatures +
    // Swampcycling {1}.
    let troll = face("troll_of_khazad-dum");
    let [troll_static] = troll.static_abilities.as_slice() else {
        panic!("troll: one combat restriction static");
    };
    assert_eq!(
        troll_static.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        &troll_static.definition,
        StaticAbilityDef::SelfCombatRestriction { restriction, condition: None }
            if restriction == &CombatRestriction {
                minimum_blockers: Some(3),
                ..CombatRestriction::default()
            }
    ));
    assert!(troll.spell_effect.is_empty());
    assert!(troll.triggered_abilities.is_empty());
    assert_search_cycling(troll, 2, "{1}", "Swamp");
}

fn assert_aura_attach(face: &CardFace) {
    assert_eq!(
        face.spell_effect,
        [SpellEffectKind::AuraAttach {
            target: ObjectFilter::default_creature(),
        }]
    );
    assert!(face.targeting.is_none());
    assert!(face.spell_program.is_none());
}

fn assert_attached_regenerate(
    ability: &tricerules_cards::ActivatedAbilityDef,
    line: u16,
    mana: &str,
) {
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![line])
    );
    assert_eq!(ability.source_zone, AbilitySourceZone::Battlefield);
    assert_eq!(ability.costs, [AbilityCost::Mana(cost(mana))]);
    assert_eq!(
        ability.effect,
        [SpellEffectKind::Regenerate {
            subject: EffectSubject::AttachedObject,
        }]
    );
    assert!(ability.targeting.is_none());
    assert!(ability.program.is_none());
}

#[test]
fn q199_regenerate_aura_shapes() {
    // Jolrael's Favor: Flash + Enchant creature + {1}{G} regeneration.
    let favor = face("jolraels_favor");
    assert_eq!(favor.keywords, [Keyword::Flash]);
    assert_aura_attach(favor);
    assert!(favor.static_abilities.is_empty());
    assert!(favor.triggered_abilities.is_empty());
    let [favor_ability] = favor.activated_abilities.as_slice() else {
        panic!("jolraels_favor: one activation");
    };
    assert_attached_regenerate(favor_ability, 3, "{1}{G}");

    // The Brute: Enchant creature + +1/+0 modifier + {R}{R}{R} regeneration.
    let brute = face("the_brute");
    assert!(brute.keywords.is_empty());
    assert_aura_attach(brute);
    let [brute_static] = brute.static_abilities.as_slice() else {
        panic!("the_brute: one static modifier");
    };
    assert_eq!(
        brute_static.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        &brute_static.definition,
        StaticAbilityDef::AttachedModifier {
            delta_power: 1,
            delta_toughness: 0,
            keywords,
            activated_abilities,
            triggered_abilities,
            ..
        } if keywords.is_empty()
            && activated_abilities.is_empty()
            && triggered_abilities.is_empty()
    ));
    let [brute_ability] = brute.activated_abilities.as_slice() else {
        panic!("the_brute: one activation");
    };
    assert_attached_regenerate(brute_ability, 3, "{R}{R}{R}");

    // Blessing of Leeches: Flash + Enchant creature + controller upkeep lose 1 life +
    // {0} regeneration.
    let leeches = face("blessing_of_leeches");
    assert_eq!(leeches.keywords, [Keyword::Flash]);
    assert_aura_attach(leeches);
    assert!(leeches.static_abilities.is_empty());
    let [upkeep] = leeches.triggered_abilities.as_slice() else {
        panic!("blessing_of_leeches: one upkeep trigger");
    };
    assert_eq!(
        upkeep.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        upkeep.trigger,
        TriggerCondition::AtBeginningOfUpkeep {
            player: CastTriggerPlayer::Controller,
        }
    );
    assert_eq!(
        upkeep.effect,
        [SpellEffectKind::LoseLife {
            amount: LifeAmount::Fixed(1),
            who: PlayerRecipient::Controller,
        }]
    );
    assert!(upkeep.targeting.is_none());
    let [leeches_ability] = leeches.activated_abilities.as_slice() else {
        panic!("blessing_of_leeches: one activation");
    };
    assert_attached_regenerate(leeches_ability, 4, "{0}");

    // Dark Privilege: Enchant creature + +1/+1 modifier + sacrifice a creature: regeneration.
    let privilege = face("dark_privilege");
    assert!(privilege.keywords.is_empty());
    assert_aura_attach(privilege);
    let [privilege_static] = privilege.static_abilities.as_slice() else {
        panic!("dark_privilege: one static modifier");
    };
    assert_eq!(
        privilege_static.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        &privilege_static.definition,
        StaticAbilityDef::AttachedModifier {
            delta_power: 1,
            delta_toughness: 1,
            keywords,
            activated_abilities,
            triggered_abilities,
            ..
        } if keywords.is_empty()
            && activated_abilities.is_empty()
            && triggered_abilities.is_empty()
    ));
    let [privilege_ability] = privilege.activated_abilities.as_slice() else {
        panic!("dark_privilege: one activation");
    };
    assert_eq!(privilege_ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        privilege_ability.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert!(matches!(
        privilege_ability.costs.as_slice(),
        [AbilityCost::SacrificePermanent { filter, count }]
            if filter == &creature() && *count == 1
    ));
    assert_eq!(
        privilege_ability.effect,
        [SpellEffectKind::Regenerate {
            subject: EffectSubject::AttachedObject,
        }]
    );

    // Keldon Mantle: Enchant creature + {B} regeneration + {R} +1/+0 until end of turn +
    // {G} Trample until end of turn; color identity BGR from the activation symbols.
    let mantle = face("keldon_mantle");
    assert!(mantle.keywords.is_empty());
    assert_aura_attach(mantle);
    assert!(mantle.static_abilities.is_empty());
    assert!(mantle.triggered_abilities.is_empty());
    let [regen, pump, trample] = mantle.activated_abilities.as_slice() else {
        panic!("keldon_mantle: three activated abilities");
    };
    assert_attached_regenerate(regen, 2, "{B}");
    assert_eq!(pump.ability_id.as_str(), "activated_02");
    assert_eq!(pump.presentation, AbilityPresentation::OracleLines(vec![3]));
    assert_eq!(pump.costs, [AbilityCost::Mana(cost("{R}"))]);
    assert_eq!(
        pump.effect,
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 0,
            scale: None,
            subject: EffectSubject::AttachedObject,
        }]
    );
    assert_eq!(trample.ability_id.as_str(), "activated_03");
    assert_eq!(
        trample.presentation,
        AbilityPresentation::OracleLines(vec![4])
    );
    assert_eq!(trample.costs, [AbilityCost::Mana(cost("{G}"))]);
    assert_eq!(
        trample.effect,
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::AttachedObject,
            keywords: vec![Keyword::Trample],
        }]
    );
    assert_eq!(
        definition("keldon_mantle").color_identity().as_slice(),
        &[Color::Black, Color::Red, Color::Green]
    );
}
