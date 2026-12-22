#![allow(unused_imports)]
//! Registry conformance for the queue-v189 three-family batch:
//!
//! * `q189-01-upkeep-pay-or-sacrifice`: Junún Efreet, Whipstitched Zombie, Wild Leotau.
//! * `q189-02-devoid-colorless-activated`: Blinding Drone, Havoc Sower, Maw of Kozilek,
//!   Prophet of Distortion, Slaughter Drone.
//! * `q189-03-artifact-scry-activation`: Crystal Ball, Darksteel Pendant, Seer's Lantern.
//!
//! Every name, cost, type line, color, mana value and fingerprint below is printed data from the
//! pinned Scryfall bulk or the printed Oracle text, never a value read back from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CastTriggerPlayer, EffectSubject, InstructionKind, ManaAmount,
    PlayerRecipient, ResolutionCost, SpellEffectKind, TargetKind, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, CharacteristicDefiningAbility, Color,
    Keyword, Layout, ManaCost,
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
        id: "junun_efreet",
        face_id: "junun_efreet",
        name: "Junún Efreet",
        cost: "{1}{B}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Efreet"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[Keyword::Flying],
        fingerprint: "a62369404608be32e8f609234b15f31ea8c5846c0bf18253115a99312607ded6",
    },
    NormalIdentity {
        id: "whipstitched_zombie",
        face_id: "whipstitched_zombie",
        name: "Whipstitched Zombie",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Zombie"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "d0ed4f91c36503b80febfcd37fc8ae093ecc203a0c8662f64a856ffdb4c9d3d4",
    },
    NormalIdentity {
        id: "wild_leotau",
        face_id: "wild_leotau",
        name: "Wild Leotau",
        cost: "{2}{G}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Cat"],
        power: Some(5),
        toughness: Some(4),
        keywords: &[],
        fingerprint: "071607d5c54ef2d745372c8bfb80b76b79a246b18bc79f3eb1bab07377f91ca9",
    },
    NormalIdentity {
        id: "blinding_drone",
        face_id: "blinding_drone",
        name: "Blinding Drone",
        cost: "{1}{U}",
        mana_value: 2,
        colors: &[],
        color_identity: &[Color::Blue],
        types: &["Creature", "Eldrazi", "Drone"],
        power: Some(1),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "c9419b7a9f5b0d8467e4c1ee0c8ee2b9c9cbb0a4c0d1f402fd1f70ab23c980c2",
    },
    NormalIdentity {
        id: "havoc_sower",
        face_id: "havoc_sower",
        name: "Havoc Sower",
        cost: "{3}{B}",
        mana_value: 4,
        colors: &[],
        color_identity: &[Color::Black],
        types: &["Creature", "Eldrazi", "Drone"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "5160f4951e931a661756c7e2acb53d31d6fe537349d43f7e03c954839030c0ec",
    },
    NormalIdentity {
        id: "maw_of_kozilek",
        face_id: "maw_of_kozilek",
        name: "Maw of Kozilek",
        cost: "{3}{R}",
        mana_value: 4,
        colors: &[],
        color_identity: &[Color::Red],
        types: &["Creature", "Eldrazi", "Drone"],
        power: Some(2),
        toughness: Some(5),
        keywords: &[],
        fingerprint: "ae9e122238701628516309997254fa2af7782d52bba7f6bc55cb1ba1102c3da1",
    },
    NormalIdentity {
        id: "prophet_of_distortion",
        face_id: "prophet_of_distortion",
        name: "Prophet of Distortion",
        cost: "{U}",
        mana_value: 1,
        colors: &[],
        color_identity: &[Color::Blue],
        types: &["Creature", "Eldrazi", "Drone"],
        power: Some(1),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "bd776480fd5e7e6ec00ac98f293a3772d18fbd724cd972e2602e8faea6d8e6ed",
    },
    NormalIdentity {
        id: "slaughter_drone",
        face_id: "slaughter_drone",
        name: "Slaughter Drone",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[],
        color_identity: &[Color::Black],
        types: &["Creature", "Eldrazi", "Drone"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "57d1a861efe330614ee3e455e6d5792d14066d526fcbf2cb6f326c3ee844708d",
    },
    NormalIdentity {
        id: "crystal_ball",
        face_id: "crystal_ball",
        name: "Crystal Ball",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "f8b04337b0df03454ee5f5c1be8d9f707335e744e149ef079853661450609f66",
    },
    NormalIdentity {
        id: "darksteel_pendant",
        face_id: "darksteel_pendant",
        name: "Darksteel Pendant",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        power: None,
        toughness: None,
        keywords: &[Keyword::Indestructible],
        fingerprint: "65dd5b11f3dbd90792aa877a48847f3d91e4858ad186de20027055447e52c7c0",
    },
    NormalIdentity {
        id: "seers_lantern",
        face_id: "seers_lantern",
        name: "Seer's Lantern",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "02c3004cd113f1f778b0a8f2235a87cdf4ccc981185f148f5e4ade342d55957a",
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
fn q189_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q189_upkeep_shapes() {
    struct UpkeepShape {
        id: &'static str,
        line: u16,
        cost: &'static str,
        branch_id: &'static str,
        flying: bool,
    }
    let cases = [
        UpkeepShape {
            id: "junun_efreet",
            line: 2,
            cost: "{B}{B}",
            branch_id: "pay_bb",
            flying: true,
        },
        UpkeepShape {
            id: "whipstitched_zombie",
            line: 1,
            cost: "{B}",
            branch_id: "pay_b",
            flying: false,
        },
        UpkeepShape {
            id: "wild_leotau",
            line: 1,
            cost: "{G}",
            branch_id: "pay_g",
            flying: false,
        },
    ];
    for case in cases {
        let f = face(case.id);
        if case.flying {
            assert_eq!(f.keywords, [Keyword::Flying], "{}: printed Flying", case.id);
        } else {
            assert!(f.keywords.is_empty(), "{}: no printed keyword", case.id);
        }
        assert!(
            f.activated_abilities.is_empty()
                && f.static_abilities.is_empty()
                && f.characteristic_defining_abilities.is_empty(),
            "{}: only the upkeep trigger",
            case.id
        );
        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("{}: exactly one triggered ability", case.id);
        };
        assert_eq!(trigger.ability_id.as_str(), "triggered_01", "{}", case.id);
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![case.line]),
            "{}: Oracle line mapping",
            case.id
        );
        assert!(
            matches!(
                trigger.trigger,
                TriggerCondition::AtBeginningOfUpkeep {
                    player: CastTriggerPlayer::Controller
                }
            ),
            "{}: controller's upkeep trigger",
            case.id
        );
        assert!(
            trigger.effect.is_empty() && trigger.targeting.is_none(),
            "{}: typed Program body only",
            case.id
        );
        let program = trigger.program.as_ref().expect("authored upkeep Program");
        assert!(program.body.yields.is_empty(), "{}", case.id);
        let [step] = program.body.steps.as_slice() else {
            panic!("{}: one pay-or-sacrifice Choose", case.id);
        };
        assert_eq!(step.id, "pay_or_sacrifice", "{}", case.id);
        let InstructionKind::Choose {
            choice,
            chooser,
            optional,
            branches,
            otherwise,
        } = &step.kind
        else {
            panic!("{}: expected the typed Choose instruction", case.id);
        };
        assert_eq!(choice.as_str(), "pay_or_sacrifice", "{}", case.id);
        assert_eq!(*chooser, PlayerRecipient::Controller, "{}", case.id);
        assert!(*optional, "{}: the payment is optional", case.id);
        let [branch] = branches.as_slice() else {
            panic!("{}: exactly one printed payment branch", case.id);
        };
        assert_eq!(branch.branch_id.as_str(), case.branch_id, "{}", case.id);
        assert_eq!(
            branch.cost,
            ResolutionCost::Mana(cost(case.cost)),
            "{}: printed cost",
            case.id
        );
        assert!(
            branch.body.steps.is_empty() && branch.body.yields.is_empty(),
            "{}: paying has no further effect",
            case.id
        );
        let [sacrifice] = otherwise.steps.as_slice() else {
            panic!("{}: one otherwise instruction", case.id);
        };
        assert_eq!(sacrifice.id, "sacrifice_source", "{}", case.id);
        let InstructionKind::Perform(effect) = &sacrifice.kind else {
            panic!("{}: otherwise performs the sacrifice", case.id);
        };
        assert!(
            matches!(
                effect.as_ref(),
                SpellEffectKind::Sacrifice {
                    subject: EffectSubject::Source
                }
            ),
            "{}: sacrifices the source",
            case.id
        );
        assert!(otherwise.yields.is_empty(), "{}", case.id);
    }
}

#[test]
fn q189_devoid_shapes() {
    let drone = face("blinding_drone");
    assert_eq!(
        drone.characteristic_defining_abilities,
        [CharacteristicDefiningAbility::Devoid]
    );
    assert!(
        drone.colors().is_empty(),
        "devoid is colorless in every zone"
    );
    assert_eq!(definition("blinding_drone").color_identity(), [Color::Blue]);
    assert_eq!(drone.activated_abilities.len(), 1);
    let ability = &drone.activated_abilities[0];
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.costs,
        [AbilityCost::Mana(cost("{C}")), AbilityCost::Tap]
    );
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::Tap {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature
    ));
    let targeting = ability
        .targeting
        .as_ref()
        .expect("Blinding Drone targets one creature");
    let [group] = targeting.groups.as_slice() else {
        panic!("blinding_drone: one target group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(group.effect_indices, [0]);
    assert_eq!(group.prompt.as_str(), "Choose target creature");
    assert!(drone.keywords.is_empty());

    let sower = face("havoc_sower");
    assert_eq!(
        sower.characteristic_defining_abilities,
        [CharacteristicDefiningAbility::Devoid]
    );
    assert!(sower.colors().is_empty());
    assert_eq!(definition("havoc_sower").color_identity(), [Color::Black]);
    assert_eq!(sower.activated_abilities.len(), 1);
    let ability = &sower.activated_abilities[0];
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{1}{C}"))]);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 1,
            scale: None,
            subject: EffectSubject::Source,
        }]
    ));
    assert!(ability.targeting.is_none());

    let maw = face("maw_of_kozilek");
    assert_eq!(
        maw.characteristic_defining_abilities,
        [CharacteristicDefiningAbility::Devoid]
    );
    assert!(maw.colors().is_empty());
    assert_eq!(definition("maw_of_kozilek").color_identity(), [Color::Red]);
    assert_eq!(maw.activated_abilities.len(), 1);
    let ability = &maw.activated_abilities[0];
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{C}"))]);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: -2,
            scale: None,
            subject: EffectSubject::Source,
        }]
    ));
    assert!(ability.targeting.is_none());

    let prophet = face("prophet_of_distortion");
    assert_eq!(
        prophet.characteristic_defining_abilities,
        [CharacteristicDefiningAbility::Devoid]
    );
    assert!(prophet.colors().is_empty());
    assert_eq!(
        definition("prophet_of_distortion").color_identity(),
        [Color::Blue]
    );
    assert_eq!(prophet.activated_abilities.len(), 1);
    let ability = &prophet.activated_abilities[0];
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{3}{C}"))]);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    ));
    assert!(ability.targeting.is_none());

    let slaughter = face("slaughter_drone");
    assert_eq!(
        slaughter.characteristic_defining_abilities,
        [CharacteristicDefiningAbility::Devoid]
    );
    assert!(slaughter.colors().is_empty());
    assert_eq!(
        definition("slaughter_drone").color_identity(),
        [Color::Black]
    );
    assert_eq!(slaughter.activated_abilities.len(), 1);
    let ability = &slaughter.activated_abilities[0];
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{C}"))]);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords,
        }] if keywords == &vec![Keyword::Deathtouch]
    ));
    assert!(ability.targeting.is_none());

    for id in [
        "blinding_drone",
        "havoc_sower",
        "maw_of_kozilek",
        "prophet_of_distortion",
        "slaughter_drone",
    ] {
        let f = face(id);
        assert_eq!(
            f.characteristic_defining_abilities,
            [CharacteristicDefiningAbility::Devoid],
            "{id}: one Devoid CDA"
        );
        assert!(f.keywords.is_empty(), "{id}: no printed keyword");
        assert!(
            f.triggered_abilities.is_empty() && f.static_abilities.is_empty(),
            "{id}: only the Devoid CDA plus one activated ability"
        );
    }
}

#[test]
fn q189_scry_artifact_shapes() {
    let ball = face("crystal_ball");
    assert!(ball.keywords.is_empty());
    assert!(
        ball.triggered_abilities.is_empty()
            && ball.static_abilities.is_empty()
            && ball.characteristic_defining_abilities.is_empty()
    );
    assert_eq!(ball.activated_abilities.len(), 1);
    let ability = &ball.activated_abilities[0];
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        ability.costs,
        [AbilityCost::Mana(cost("{1}")), AbilityCost::Tap]
    );
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::Scry {
            count: Amount::Fixed(2),
        }]
    ));
    assert!(ability.targeting.is_none());

    let pendant = face("darksteel_pendant");
    assert_eq!(pendant.keywords, [Keyword::Indestructible]);
    assert!(
        pendant.triggered_abilities.is_empty()
            && pendant.static_abilities.is_empty()
            && pendant.characteristic_defining_abilities.is_empty()
    );
    assert_eq!(pendant.activated_abilities.len(), 1);
    let ability = &pendant.activated_abilities[0];
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.costs,
        [AbilityCost::Mana(cost("{1}")), AbilityCost::Tap]
    );
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::Scry {
            count: Amount::Fixed(1),
        }]
    ));
    assert!(ability.targeting.is_none());

    let lantern = face("seers_lantern");
    assert!(lantern.keywords.is_empty());
    assert!(
        lantern.triggered_abilities.is_empty()
            && lantern.static_abilities.is_empty()
            && lantern.characteristic_defining_abilities.is_empty()
    );
    assert_eq!(lantern.activated_abilities.len(), 2);
    let mana = &lantern.activated_abilities[0];
    assert_eq!(mana.ability_id.as_str(), "activated_01");
    assert_eq!(mana.presentation, AbilityPresentation::OracleLines(vec![1]));
    assert_eq!(mana.costs, [AbilityCost::Tap]);
    assert!(matches!(
        mana.effect.as_slice(),
        [SpellEffectKind::ProduceMana { options, .. }]
            if options
                == &vec![ManaAmount {
                    w: 0,
                    u: 0,
                    b: 0,
                    r: 0,
                    g: 0,
                    c: 1,
                }]
    ));
    assert!(mana.targeting.is_none());
    let scry = &lantern.activated_abilities[1];
    assert_eq!(scry.ability_id.as_str(), "activated_02");
    assert_eq!(scry.presentation, AbilityPresentation::OracleLines(vec![2]));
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
    assert!(scry.targeting.is_none());
}

#[test]
fn q189_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
