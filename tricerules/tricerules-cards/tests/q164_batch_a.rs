//! Registry conformance for the queue-v164 cohorts.
//!
//! * `q164-01-amass-zombie-spells`: Toll of the Invasion, Crush Dissent, Callous Dismissal,
//!   Relentless Advance.
//! * `q164-02-aura-regeneration-cycle`: Thrull Retainer, Stamina, Carapace.
//! * `q164-03-mercenary-search`: Rathi Fiend, Cateran Slaver, Cateran Overlord, Rathi Assassin,
//!   Bog Glider.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, ArmySubtype, CardTypeFilter,
    EffectSubject, Evasion, HandCardAction, HandCardChooser, HandChoiceVisibility, LifeAmount,
    ObjectFilter, PermanentTypeFilter, PlayerRecipient, SearchDestination, SpellEffectKind,
    StackSpellFilter, StaticAbilityDef, TargetController, TargetKind, TriggerCondition,
    ZoneCardFilter,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Keyword, Layout, ManaCost,
};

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
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "toll_of_the_invasion",
        face_id: "toll_of_the_invasion",
        name: "Toll of the Invasion",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "12a1e13bf2f6c0787589b328d281b45ac30356f67d091ba15826fdf1c22cf909",
    },
    NormalIdentity {
        id: "crush_dissent",
        face_id: "crush_dissent",
        name: "Crush Dissent",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "d0a2277a9154e94d99d10b1c34f854f7eb1030a01928412743a1e743958f9c0d",
    },
    NormalIdentity {
        id: "callous_dismissal",
        face_id: "callous_dismissal",
        name: "Callous Dismissal",
        cost: "{1}{U}",
        mana_value: 2,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "c44e11008102a378fcaa6205e40785fda66ef8b3f8818029a9ce4403a475eb18",
    },
    NormalIdentity {
        id: "relentless_advance",
        face_id: "relentless_advance",
        name: "Relentless Advance",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "85384204df2955a5f549e3cd9e3c2f2a9348de76723b61c84ae9ffeef4a2e77f",
    },
    NormalIdentity {
        id: "thrull_retainer",
        face_id: "thrull_retainer",
        name: "Thrull Retainer",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "6ca521f6df9300f7e55a6e8210b34c8dadc3e6ca96e6e2dbf81637f8f214b048",
    },
    NormalIdentity {
        id: "stamina",
        face_id: "stamina",
        name: "Stamina",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "fc96540c880e6adad9078747b57113a21dddd86a439fc3971baa8353b0adcb0f",
    },
    NormalIdentity {
        id: "carapace",
        face_id: "carapace",
        name: "Carapace",
        cost: "{G}",
        mana_value: 1,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        fingerprint: "bc0bf416b9b73c975c19f18078333b6c02c277fb2b30feb8c50ec24ae51a70e6",
    },
    NormalIdentity {
        id: "rathi_fiend",
        face_id: "rathi_fiend",
        name: "Rathi Fiend",
        cost: "{3}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Phyrexian", "Horror", "Mercenary"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "c44470ea73e768ada4470e2e199eeadaa70ef927baace856d2a40a4c07242b41",
    },
    NormalIdentity {
        id: "cateran_slaver",
        face_id: "cateran_slaver",
        name: "Cateran Slaver",
        cost: "{4}{B}{B}",
        mana_value: 6,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Horror", "Mercenary"],
        power: Some(5),
        toughness: Some(5),
        fingerprint: "e65e3d56ce0712ccfbb3d0ca0b8ba16521ceb1bb1c6c87d670c7137c0f2408fe",
    },
    NormalIdentity {
        id: "cateran_overlord",
        face_id: "cateran_overlord",
        name: "Cateran Overlord",
        cost: "{4}{B}{B}{B}",
        mana_value: 7,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Horror", "Mercenary"],
        power: Some(7),
        toughness: Some(5),
        fingerprint: "da7699a3ee9026301c1a216cdb6c2cfe1a6886d377d6faf614e9fb2176420292",
    },
    NormalIdentity {
        id: "rathi_assassin",
        face_id: "rathi_assassin",
        name: "Rathi Assassin",
        cost: "{2}{B}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Phyrexian", "Zombie", "Mercenary", "Assassin"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "5a62a14f8707a9f4a2b086bfc9374f17148e61371dea293d7389895b376fd50f",
    },
    NormalIdentity {
        id: "bog_glider",
        face_id: "bog_glider",
        name: "Bog Glider",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Human", "Mercenary"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "9cee34ce7a5775f584e5d5abe3cf1fa213de226a53846fd7ef35f249d96d661a",
    },
];

fn assert_identity(case: &NormalIdentity) {
    let card = definition(case.id);
    assert_eq!(card.name, case.name, "{}: name", case.id);
    assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
    assert_eq!(card.face_count(), 1, "{}: single face", case.id);
    assert_eq!(
        card.color_identity().as_slice(),
        case.color_identity,
        "{}: color identity",
        case.id
    );
    let f = face(case.id);
    assert_eq!(f.face_id.as_str(), case.face_id, "{}: face id", case.id);
    assert_eq!(f.name, case.name, "{}: face name", case.id);
    assert_eq!(
        f.mana_cost,
        ManaCost::parse(case.cost).expect("printed mana cost"),
        "{}: mana cost",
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
    assert_eq!(f.power, case.power, "{}: power", case.id);
    assert_eq!(f.toughness, case.toughness, "{}: toughness", case.id);
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: registry resolves printed name to canonical id",
        case.id
    );
}

fn assert_single_target_group(f: &CardFace, max: u32, effect_index: u32, id: &str) {
    let targeting = f.targeting.as_ref().unwrap_or_else(|| {
        panic!("{id}: desired explicit targeting");
    });
    assert_eq!(targeting.groups.len(), 1, "{id}: one target group");
    assert_eq!(targeting.groups[0].min, 1, "{id}: minimum target");
    assert_eq!(targeting.groups[0].max, max, "{id}: maximum target");
    assert_eq!(
        targeting.groups[0].effect_indices,
        [effect_index],
        "{id}: target effect index"
    );
}

fn assert_mercenary_search(
    ability: &tricerules_cards::primitives::ActivatedAbilityDef,
    activation_line: u16,
    cost: &str,
    max_mana_value: u32,
    id: &str,
) {
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![activation_line])
    );
    assert_eq!(
        ability.costs,
        [
            AbilityCost::Mana(ManaCost::parse(cost).expect("printed activation mana")),
            AbilityCost::Tap,
        ],
        "{id}: printed activation cost"
    );
    assert_eq!(ability.source_zone, AbilitySourceZone::Battlefield, "{id}");
    assert_eq!(ability.timing, ActivationTiming::Normal, "{id}");
    assert!(ability.targeting.is_none(), "{id}");
    assert!(ability.program.is_none(), "{id}");
    assert!(ability.modal.is_none(), "{id}");
    let [SpellEffectKind::SearchLibrary {
        who,
        optional,
        count,
        count_by_cast_cost,
        filter: Some(filter),
        selection_constraint,
        slots,
        zones,
        destination,
        conditional_destination,
        shuffle,
        reveal,
        selection_bounds,
    }] = ability.effect.as_slice()
    else {
        panic!("{id}: one SearchLibrary effect: {:?}", ability.effect);
    };
    assert_eq!(*who, PlayerRecipient::Controller, "{id}");
    assert!(!*optional, "{id}");
    assert_eq!(*count, 1, "{id}");
    assert!(count_by_cast_cost.is_none(), "{id}");
    assert_eq!(
        *filter,
        ZoneCardFilter {
            card_type: Some(CardTypeFilter::NonlandPermanent),
            max_mana_value: Some(max_mana_value),
            required_subtypes: vec!["Mercenary".into()],
            ..ZoneCardFilter::default()
        },
        "{id}: printed Mercenary permanent cap {max_mana_value}"
    );
    assert!(selection_constraint.is_none(), "{id}");
    assert!(slots.is_empty(), "{id}");
    assert_eq!(*zones, Default::default(), "{id}");
    assert_eq!(
        *destination,
        SearchDestination::Battlefield { tapped: false },
        "{id}"
    );
    assert!(conditional_destination.is_none(), "{id}");
    assert!(*shuffle, "{id}");
    assert!(!*reveal, "{id}");
    assert!(selection_bounds.is_none(), "{id}");
}

#[test]
fn q164_amass_zombie_spells_match_printed_shape() {
    for case in &NORMALS[0..4] {
        assert_identity(case);
    }
    for id in [
        "toll_of_the_invasion",
        "crush_dissent",
        "callous_dismissal",
        "relentless_advance",
    ] {
        let f = face(id);
        assert!(f.keywords.is_empty(), "{id}");
        assert!(f.evasions.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.spell_program.is_none(), "{id}");
    }

    let toll = face("toll_of_the_invasion");
    let [SpellEffectKind::ChooseHandCards {
        action,
        count,
        target,
        chooser,
        card_filter,
        optional,
        visibility,
    }, SpellEffectKind::Amass {
        subtype,
        count: amass_count,
    }] = toll.spell_effect.as_slice()
    else {
        panic!("Toll of the Invasion: controller-chosen discard then Amass");
    };
    assert_eq!(*action, HandCardAction::Discard);
    assert_eq!(*count, 1);
    assert_eq!(
        *target,
        ObjectFilter {
            kind: TargetKind::OpponentPlayer,
            ..ObjectFilter::default()
        }
    );
    assert_eq!(*chooser, HandCardChooser::Controller);
    assert_eq!(*card_filter, Some(CardTypeFilter::Nonland));
    assert!(!*optional);
    assert_eq!(*visibility, HandChoiceVisibility::PublicReveal);
    assert_eq!(*subtype, ArmySubtype::Zombie);
    assert_eq!(*amass_count, Amount::Fixed(1));
    assert_single_target_group(toll, 1, 0, "toll_of_the_invasion");

    let crush = face("crush_dissent");
    let [SpellEffectKind::CounterTargetSpell {
        spell_filter,
        unless_controller_pays,
        unless_controller_pays_by_cast_cost,
        destination: tricerules_cards::primitives::SpellCardDestination::Graveyard,
    }, SpellEffectKind::Amass { subtype, count }] = crush.spell_effect.as_slice()
    else {
        panic!("Crush Dissent: optional soft counter then Amass");
    };
    assert_eq!(*spell_filter, StackSpellFilter::default());
    assert_eq!(*unless_controller_pays, Some(Amount::Fixed(2)));
    assert!(unless_controller_pays_by_cast_cost.is_none());
    assert_eq!(*subtype, ArmySubtype::Zombie);
    assert_eq!(*count, Amount::Fixed(2));
    assert_single_target_group(crush, 1, 0, "crush_dissent");

    let callous = face("callous_dismissal");
    let [SpellEffectKind::ReturnToOwnersHand { subject }, SpellEffectKind::Amass { subtype, count }] =
        callous.spell_effect.as_slice()
    else {
        panic!("Callous Dismissal: bounce nonland permanent then Amass");
    };
    let EffectSubject::Chosen(filter) = subject else {
        panic!("Callous Dismissal: the bounced permanent is the target");
    };
    assert_eq!(
        **filter,
        ObjectFilter {
            kind: TargetKind::AnyPermanent,
            excluded_permanent_types: vec![PermanentTypeFilter::Land],
            ..ObjectFilter::default()
        }
    );
    assert_eq!(*subtype, ArmySubtype::Zombie);
    assert_eq!(*count, Amount::Fixed(1));
    assert_single_target_group(callous, 1, 0, "callous_dismissal");

    let relentless = face("relentless_advance");
    assert_eq!(
        relentless.spell_effect.as_slice(),
        [SpellEffectKind::Amass {
            subtype: ArmySubtype::Zombie,
            count: Amount::Fixed(3),
        }]
    );
    assert!(relentless.targeting.is_none());
}

#[test]
fn q164_aura_regeneration_cycle_match_printed_shape() {
    for case in &NORMALS[4..7] {
        assert_identity(case);
    }
    let cases = [
        ("thrull_retainer", (1i32, 1i32), Vec::new()),
        ("stamina", (0, 0), vec![Keyword::Vigilance]),
        ("carapace", (0, 2), Vec::new()),
    ];
    for (id, (delta_power, delta_toughness), keywords) in cases {
        let f = face(id);
        assert!(f.keywords.is_empty(), "{id}");
        assert!(f.evasions.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(
            f.activated_abilities.len() == 1,
            "{id}: one activated ability"
        );
        assert!(f.spell_program.is_none(), "{id}");
        let [SpellEffectKind::AuraAttach { target }] = f.spell_effect.as_slice() else {
            panic!("{id}: one AuraAttach effect");
        };
        assert_eq!(
            *target,
            ObjectFilter::default_creature(),
            "{id}: Enchant creature"
        );

        let [static_ability] = f.static_abilities.as_slice() else {
            panic!("{id}: one static ability");
        };
        assert_eq!(static_ability.ability_id.as_str(), "static_01", "{id}");
        assert_eq!(
            static_ability.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{id}: printed modifier line"
        );
        let StaticAbilityDef::AttachedModifier {
            delta_power: power,
            delta_toughness: toughness,
            keywords: attached_keywords,
            activated_abilities: granted_activated,
            triggered_abilities: granted_triggered,
            ..
        } = &static_ability.definition
        else {
            panic!("{id}: attached modifier");
        };
        assert_eq!((*power, *toughness), (delta_power, delta_toughness), "{id}");
        assert_eq!(*attached_keywords, keywords, "{id}");
        assert!(granted_activated.is_empty(), "{id}");
        assert!(granted_triggered.is_empty(), "{id}");

        let ability = &f.activated_abilities[0];
        assert_eq!(ability.ability_id.as_str(), "activated_01", "{id}");
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![3]),
            "{id}: printed Aura sacrifice line"
        );
        assert_eq!(ability.source_zone, AbilitySourceZone::Battlefield, "{id}");
        assert_eq!(ability.costs, [AbilityCost::SacrificeSelf], "{id}");
        assert_eq!(
            ability.effect,
            [SpellEffectKind::Regenerate {
                subject: EffectSubject::AttachedObject,
            }],
            "{id}: Regenerate enchanted creature"
        );
        assert_eq!(ability.timing, ActivationTiming::Normal, "{id}");
        assert!(ability.targeting.is_none(), "{id}");
        assert!(ability.program.is_none(), "{id}");
        assert!(ability.modal.is_none(), "{id}");
    }
}

#[test]
fn q164_mercenary_search_cards_match_printed_shape() {
    for case in &NORMALS[7..12] {
        assert_identity(case);
    }
    for id in [
        "rathi_fiend",
        "cateran_slaver",
        "cateran_overlord",
        "rathi_assassin",
        "bog_glider",
    ] {
        let f = face(id);
        assert!(f.spell_effect.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.spell_program.is_none(), "{id}");
        assert!(f
            .activated_abilities
            .iter()
            .all(|ability| ability.targeting.is_none() || id == "rathi_assassin"));
    }

    let fiend = face("rathi_fiend");
    assert!(fiend.keywords.is_empty());
    assert!(fiend.evasions.is_empty());
    let [triggered] = fiend.triggered_abilities.as_slice() else {
        panic!("Rathi Fiend: one ETB trigger");
    };
    assert_eq!(
        triggered.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert_eq!(
        triggered.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        triggered.effect.as_slice(),
        [SpellEffectKind::LoseLife {
            amount: LifeAmount::Fixed(3),
            who: PlayerRecipient::EachPlayer,
        }]
    );
    assert!(triggered.targeting.is_none());
    assert!(triggered.program.is_none());
    let [fiend_search] = fiend.activated_abilities.as_slice() else {
        panic!("Rathi Fiend: one resolved search ability");
    };
    assert_eq!(fiend_search.ability_id.as_str(), "activated_01");
    assert_mercenary_search(fiend_search, 2, "{3}", 3, "rathi_fiend");

    let slaver = face("cateran_slaver");
    assert!(slaver.keywords.is_empty());
    assert_eq!(
        slaver.evasions,
        [Evasion::Landwalk {
            land_subtype: "Swamp".into()
        }]
    );
    assert!(slaver.triggered_abilities.is_empty());
    let [slaver_search] = slaver.activated_abilities.as_slice() else {
        panic!("Cateran Slaver: one search ability");
    };
    assert_eq!(slaver_search.ability_id.as_str(), "activated_01");
    assert_mercenary_search(slaver_search, 2, "{5}", 5, "cateran_slaver");

    let overlord = face("cateran_overlord");
    assert!(overlord.keywords.is_empty());
    assert!(overlord.evasions.is_empty());
    assert!(overlord.triggered_abilities.is_empty());
    let [overlord_regen, overlord_search] = overlord.activated_abilities.as_slice() else {
        panic!("Cateran Overlord: sacrifice-regenerate and search abilities");
    };
    assert_eq!(overlord_regen.ability_id.as_str(), "activated_01");
    assert_eq!(
        overlord_regen.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    let [AbilityCost::SacrificePermanent { filter, count }] = overlord_regen.costs.as_slice()
    else {
        panic!("Cateran Overlord: sacrifice a creature cost");
    };
    assert_eq!(*count, 1);
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(filter.controller, TargetController::You);
    assert!(
        filter.excluded_objects.is_empty(),
        "the source itself is a legal sacrifice"
    );
    assert!(overlord_regen.targeting.is_none());
    assert_eq!(
        overlord_regen.effect,
        [SpellEffectKind::Regenerate {
            subject: EffectSubject::Source,
        }]
    );
    assert_eq!(overlord_search.ability_id.as_str(), "activated_02");
    assert_mercenary_search(overlord_search, 2, "{6}", 6, "cateran_overlord");

    let assassin = face("rathi_assassin");
    assert!(assassin.keywords.is_empty());
    assert!(assassin.evasions.is_empty());
    assert!(assassin.triggered_abilities.is_empty());
    let [assassin_destroy, assassin_search] = assassin.activated_abilities.as_slice() else {
        panic!("Rathi Assassin: destroy and search abilities");
    };
    assert_eq!(assassin_destroy.ability_id.as_str(), "activated_01");
    assert_eq!(
        assassin_destroy.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        assassin_destroy.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{1}{B}{B}").expect("destroy ability mana")),
            AbilityCost::Tap,
        ]
    );
    let [SpellEffectKind::Destroy { subject }] = assassin_destroy.effect.as_slice() else {
        panic!("Rathi Assassin: destroy target creature");
    };
    let EffectSubject::Chosen(filter) = subject else {
        panic!("Rathi Assassin: the destroyed creature is the target");
    };
    assert_eq!(
        **filter,
        ObjectFilter {
            kind: TargetKind::Creature,
            tapped: Some(true),
            not_color: Some(Color::Black),
            ..ObjectFilter::default()
        }
    );
    let target_group = assassin_destroy
        .targeting
        .as_ref()
        .expect("Rathi Assassin: explicit destroy target group");
    assert_eq!(target_group.groups.len(), 1);
    assert_eq!(
        (target_group.groups[0].min, target_group.groups[0].max),
        (1, 1)
    );
    assert_eq!(target_group.groups[0].effect_indices, [0]);
    assert_eq!(assassin_search.ability_id.as_str(), "activated_02");
    assert_mercenary_search(assassin_search, 2, "{3}", 3, "rathi_assassin");

    let glider = face("bog_glider");
    assert_eq!(glider.keywords, [Keyword::Flying]);
    assert!(glider.evasions.is_empty());
    assert!(glider.triggered_abilities.is_empty());
    let [glider_search] = glider.activated_abilities.as_slice() else {
        panic!("Bog Glider: one search ability");
    };
    assert_eq!(glider_search.ability_id.as_str(), "activated_01");
    assert_eq!(
        glider_search.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let [AbilityCost::Tap, AbilityCost::SacrificePermanent { filter, count }] =
        glider_search.costs.as_slice()
    else {
        panic!("Bog Glider: {{T}}, Sacrifice a land cost");
    };
    assert_eq!(*count, 1);
    assert_eq!(
        *filter,
        ObjectFilter {
            kind: TargetKind::AnyPermanent,
            controller: TargetController::You,
            permanent_types: vec![PermanentTypeFilter::Land],
            ..ObjectFilter::default()
        }
    );
    let [SpellEffectKind::SearchLibrary {
        filter: Some(filter),
        destination: SearchDestination::Battlefield { tapped: false },
        who: PlayerRecipient::Controller,
        optional: false,
        count: 1,
        shuffle: true,
        reveal: false,
        ..
    }] = glider_search.effect.as_slice()
    else {
        panic!("Bog Glider: Mercenary battlefield search");
    };
    assert_eq!(
        *filter,
        ZoneCardFilter {
            card_type: Some(CardTypeFilter::NonlandPermanent),
            max_mana_value: Some(2),
            required_subtypes: vec!["Mercenary".into()],
            ..ZoneCardFilter::default()
        }
    );
    assert!(glider_search.targeting.is_none());
}

#[test]
fn q164_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let rows = fingerprint_rows(case.id);
        assert_eq!(rows.len(), 1, "{}: one fingerprint row", case.id);
        let row = &rows[0];
        assert_eq!(row.len(), 5, "{}: fingerprint row shape", case.id);
        assert_eq!(row[1], case.name, "{}: fingerprint name", case.id);
        assert_eq!(row[2], case.face_id, "{}: fingerprint face id", case.id);
        assert_eq!(row[3], case.name, "{}: fingerprint face name", case.id);
        assert_eq!(
            row[4], case.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            case.id
        );
    }
}
