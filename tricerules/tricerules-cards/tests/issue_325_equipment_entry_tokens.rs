//! Issue #325: Job select (CR 702.182a), living weapon (CR 702.92a) and For Mirrodin!
//! (CR 702.163a) Equipment. Each is authored as the shared two-step entry Program: create the
//! keyword's token, then attach this Equipment to the created cohort.

use crate::common;
use common::FaceExpectation;
use tricerules_cards::primitives::{
    ActivationLimit, Amount, EffectSubject, InstructionKind, PlayerRecipient, SpellEffectKind,
    StaticAbilityDef,
};
use tricerules_cards::{AbilityCost, AbilityPresentation, CardFace, Keyword, TriggerCondition};

const HERO: &str = "hero_c_1_1";
const GERM: &str = "phyrexian_germ_b_0_0";
const REBEL: &str = "rebel_r_2_2";

struct Card {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    token: &'static str,
    /// The Oracle line of the Equip ability and its printed cost.
    equip: (u16, EquipCost),
}

#[derive(Clone, Copy)]
enum EquipCost {
    Mana(&'static str),
    Life(u32),
}

fn cards() -> Vec<Card> {
    use EquipCost::{Life, Mana};
    let card = |id, name, mana_cost, token, equip| Card {
        id,
        name,
        mana_cost,
        token,
        equip,
    };
    vec![
        card("monks_fist", "Monk's Fist", "{2}", HERO, (3, Mana("{2}"))),
        card(
            "warriors_sword",
            "Warrior's Sword",
            "{3}{R}",
            HERO,
            (3, Mana("{5}")),
        ),
        card("bards_bow", "Bard's Bow", "{2}{G}", HERO, (3, Mana("{6}"))),
        card(
            "samurais_katana",
            "Samurai's Katana",
            "{2}{R}",
            HERO,
            (3, Mana("{5}")),
        ),
        card(
            "paladins_arms",
            "Paladin's Arms",
            "{2}{W}",
            HERO,
            (3, Mana("{4}")),
        ),
        card(
            "dragoons_lance",
            "Dragoon's Lance",
            "{1}{W}",
            HERO,
            (4, Mana("{4}")),
        ),
        card(
            "machinists_arsenal",
            "Machinist's Arsenal",
            "{4}{W}",
            HERO,
            (3, Mana("{4}")),
        ),
        card(
            "thiefs_knife",
            "Thief's Knife",
            "{2}{U}",
            HERO,
            (3, Mana("{4}")),
        ),
        card(
            "white_mages_staff",
            "White Mage's Staff",
            "{1}{W}",
            HERO,
            (3, Mana("{3}")),
        ),
        card(
            "black_mages_rod",
            "Black Mage's Rod",
            "{1}{B}",
            HERO,
            (3, Mana("{3}")),
        ),
        card(
            "red_mages_rapier",
            "Red Mage's Rapier",
            "{1}{R}",
            HERO,
            (3, Mana("{3}")),
        ),
        card(
            "sages_nouliths",
            "Sage's Nouliths",
            "{1}{U}",
            HERO,
            (3, Mana("{3}")),
        ),
        card(
            "dark_knights_greatsword",
            "Dark Knight's Greatsword",
            "{2}{B}",
            HERO,
            (3, Life(3)),
        ),
        card(
            "astrologians_planisphere",
            "Astrologian's Planisphere",
            "{1}{U}",
            HERO,
            (3, Mana("{2}")),
        ),
        card("flayer_husk", "Flayer Husk", "{1}", GERM, (3, Mana("{2}"))),
        card(
            "sickleslicer",
            "Sickleslicer",
            "{3}",
            GERM,
            (3, Mana("{4}")),
        ),
        card("skinwing", "Skinwing", "{4}", GERM, (3, Mana("{6}"))),
        card("batterbone", "Batterbone", "{2}", GERM, (3, Mana("{5}"))),
        card(
            "mandibular_kite",
            "Mandibular Kite",
            "{W}",
            GERM,
            (3, Mana("{3}{W}")),
        ),
        card(
            "necropouncer",
            "Necropouncer",
            "{6}",
            GERM,
            (3, Mana("{2}")),
        ),
        card(
            "strandwalker",
            "Strandwalker",
            "{5}",
            GERM,
            (3, Mana("{4}")),
        ),
        card(
            "colossal_dreadmask",
            "Colossal Dreadmask",
            "{4}{G}{G}",
            GERM,
            (3, Mana("{3}{G}{G}")),
        ),
        card("drossclaw", "Drossclaw", "{1}{B}", GERM, (4, Mana("{2}"))),
        card(
            "mirran_bardiche",
            "Mirran Bardiche",
            "{4}{W}",
            REBEL,
            (3, Mana("{3}{W}")),
        ),
        card(
            "sylvok_battle-chair",
            "Sylvok Battle-Chair",
            "{4}{G}{G}",
            REBEL,
            (3, Mana("{5}{G}{G}")),
        ),
        card(
            "goldwardens_helm",
            "Goldwarden's Helm",
            "{2}{W}",
            REBEL,
            (3, Mana("{1}{W}")),
        ),
        card(
            "dragonwing_glider",
            "Dragonwing Glider",
            "{3}{R}{R}",
            REBEL,
            (3, Mana("{3}{R}{R}")),
        ),
        card(
            "vulshok_splitter",
            "Vulshok Splitter",
            "{3}{R}",
            REBEL,
            (3, Mana("{2}{R}")),
        ),
        card(
            "barbed_batterfist",
            "Barbed Batterfist",
            "{1}{R}",
            REBEL,
            (3, Mana("{1}")),
        ),
        card(
            "hexgold_halberd",
            "Hexgold Halberd",
            "{1}{R}",
            REBEL,
            (3, Mana("{2}{R}")),
        ),
    ]
}

fn face(card: &Card) -> &'static CardFace {
    FaceExpectation {
        id: card.id,
        name: card.name,
        face_id: &card.id.replace('-', "_"),
        mana_cost: card.mana_cost,
        types: &["Artifact", "Equipment"],
        keywords: &[],
        power_toughness: None,
    }
    .check()
}

/// The printed keyword trigger: "When this Equipment enters, create a [token], then attach this
/// Equipment to it."
fn assert_entry_token_program(card: &Card, face: &CardFace) {
    let id = card.id;
    let entry = &face.triggered_abilities[0];
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![1]),
        "{id}"
    );
    assert_eq!(
        entry.trigger,
        TriggerCondition::WhenSelfEntersBattlefield,
        "{id}"
    );
    assert!(
        entry.effect.is_empty() && entry.targeting.is_none() && !entry.may,
        "{id}"
    );
    let program = entry.program.as_ref().expect("entry Program");
    let [create, attach] = program.body.steps.as_slice() else {
        panic!("{id}: create then attach");
    };
    let InstructionKind::Perform(create_effect) = &create.kind else {
        panic!("{id}: create performs an effect");
    };
    assert!(
        matches!(create_effect.as_ref(), SpellEffectKind::CreateTokens {
            token,
            count: Amount::Fixed(1),
            who: PlayerRecipient::Controller,
            tapped: false,
            sacrifice_timing: None,
            power_toughness: None,
        } if token == card.token),
        "{id}: creates one {}: {create_effect:?}",
        card.token
    );
    assert_eq!(create.bind, ["created_tokens"], "{id}");
    assert_eq!(attach.input.as_deref(), Some("created_tokens"), "{id}");
    let InstructionKind::Perform(attach_effect) = &attach.kind else {
        panic!("{id}: attach performs an effect");
    };
    assert_eq!(
        attach_effect.as_ref(),
        &SpellEffectKind::AttachEquipment {
            equipment: EffectSubject::Source,
            creature: EffectSubject::PreviousEffectObjects,
        },
        "{id}"
    );
}

fn assert_equip(card: &Card, face: &CardFace) {
    let id = card.id;
    let [equip] = face.activated_abilities.as_slice() else {
        panic!("{id}: one Equip ability");
    };
    let (line, cost) = card.equip;
    assert_eq!(
        equip.presentation,
        AbilityPresentation::OracleLines(vec![line]),
        "{id}"
    );
    match cost {
        EquipCost::Mana(mana) => {
            assert!(
                matches!(equip.costs.as_slice(), [AbilityCost::Mana(cost)] if cost.to_string() == mana),
                "{id}: Equip {mana}: {:?}",
                equip.costs
            );
            assert_eq!(equip.activation_limit, None, "{id}");
        }
        EquipCost::Life(life) => {
            assert!(
                matches!(equip.costs.as_slice(), [AbilityCost::PayLife { amount }] if *amount == life),
                "{id}: Equip—Pay {life} life: {:?}",
                equip.costs
            );
            assert_eq!(
                equip.activation_limit,
                Some(ActivationLimit::PerTurn { max_activations: 1 }),
                "{id}: activate only once each turn"
            );
        }
    }
    assert!(
        matches!(equip.effect.as_slice(), [SpellEffectKind::Equip { .. }]),
        "{id}"
    );
}

/// The first static ability's attached modifier: type addition, P/T and keywords.
fn modifier(face: &CardFace, index: usize) -> &StaticAbilityDef {
    &face.static_abilities[index].definition
}

#[test]
fn issue_325_cards_map_their_printed_entry_token_modifiers_and_equip() {
    for card in cards() {
        let face = face(&card);
        assert_entry_token_program(&card, face);
        assert_equip(&card, face);
        assert!(
            face.static_abilities.iter().all(|ability| matches!(
                ability.definition,
                StaticAbilityDef::AttachedModifier { .. }
            )),
            "{}: every static ability modifies the equipped creature",
            card.id
        );
    }

    // Spot-check the per-card modifier values that the scenarios exercise indirectly.
    let lance = face(&cards()[5]);
    let StaticAbilityDef::AttachedModifier {
        condition,
        keywords,
        ..
    } = modifier(lance, 1)
    else {
        unreachable!()
    };
    assert!(
        condition.is_some(),
        "Dragoon's Lance: only during your turn"
    );
    assert_eq!(keywords, &[Keyword::Flying]);

    let arms = face(&cards()[4]);
    let StaticAbilityDef::AttachedModifier {
        triggered_abilities,
        add_types,
        ..
    } = modifier(arms, 0)
    else {
        unreachable!()
    };
    assert_eq!(add_types.creature_types, ["Knight"]);
    let [ward] = triggered_abilities.as_slice() else {
        panic!("Paladin's Arms grants exactly ward");
    };
    let program = ward.program.as_ref().expect("ward Program");
    let [step] = program.body.steps.as_slice() else {
        panic!("one ward step");
    };
    let InstructionKind::Perform(effect) = &step.kind else {
        panic!("ward performs an effect");
    };
    assert!(matches!(
        effect.as_ref(),
        SpellEffectKind::CounterTriggeringStackObjectUnlessPays { .. }
    ));
}

#[test]
fn issue_325_entry_tokens_are_registered() {
    let registry = tricerules_cards::registry::global();
    for token in [HERO, GERM, REBEL] {
        assert!(registry.is_token(token), "{token}");
    }
}

#[test]
fn issue_325_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for card in cards() {
        let id = card.id;
        let face_id = id.replace('-', "_");
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[..4], [id, card.name, &face_id, card.name], "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
        assert!(
            fields[4].chars().all(|ch| ch.is_ascii_hexdigit()),
            "fingerprint digest for {id}"
        );
    }
}
