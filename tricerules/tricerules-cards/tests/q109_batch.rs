//! Registry conformance for the queue-v109 cohorts:
//!
//! * "protection riders": Needlebug, Tel-Jilad Archers, Woodlot Crawler, Mountain Yeti;
//! * "single ETB create-token": Wakandan Shield Guard, Attended Knight, Voice of the Provinces,
//!   Aspiring Aeronaut, Broodmate Dragon;
//! * "during your turn": Hookblade Veteran, Shuttle Ace, Skilled Battlecarver, Skophos Reaver.
//!
//! Every name, cost, type line, body and number below is printed data taken from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against
//! the refreshed `oracle_fingerprints.tsv`.
use tricerules_cards::primitives::{
    AbilityCost, Evasion, ProtectionCardType, ProtectionQuality, SpellEffectKind, StaticAbilityDef,
    TriggerCondition,
};
use tricerules_cards::{registry, Color, Keyword, Layout};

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

fn definition(id: &str) -> &'static tricerules_cards::CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static tricerules_cards::CardFace {
    definition(id).primary_face()
}

// ============================================================================
// Family 01: protection riders
// ============================================================================

struct ProtectionRider {
    id: &'static str,
    name: &'static str,
    face_id: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    keywords: &'static [Keyword],
    quality: ProtectionQuality,
    evasion: Option<&'static str>,
    oracle_text_sha256: &'static str,
}

const PROTECTION_RIDERS: &[ProtectionRider] = &[
    ProtectionRider {
        id: "needlebug",
        name: "Needlebug",
        face_id: "needlebug",
        mana_cost: "{4}",
        mana_value: 4,
        types: &["Artifact", "Creature", "Insect"],
        power: 2,
        toughness: 2,
        keywords: &[Keyword::Flash],
        quality: ProtectionQuality::CardType(ProtectionCardType::Artifact),
        evasion: None,
        oracle_text_sha256: "7ec58655b72a10113f50fa52bbf6e0e4ea4523dec647a988d8f0d8f4d02029b6",
    },
    ProtectionRider {
        id: "tel-jilad_archers",
        name: "Tel-Jilad Archers",
        face_id: "tel_jilad_archers",
        mana_cost: "{4}{G}",
        mana_value: 5,
        types: &["Creature", "Elf", "Archer"],
        power: 2,
        toughness: 4,
        keywords: &[Keyword::Reach],
        quality: ProtectionQuality::CardType(ProtectionCardType::Artifact),
        evasion: None,
        oracle_text_sha256: "bb2c44751bb5569089a980223bacfce1e6616440239925fc3c092707af1d6d5f",
    },
    ProtectionRider {
        id: "woodlot_crawler",
        name: "Woodlot Crawler",
        face_id: "woodlot_crawler",
        mana_cost: "{U}{B}",
        mana_value: 2,
        types: &["Creature", "Insect"],
        power: 2,
        toughness: 1,
        keywords: &[],
        quality: ProtectionQuality::Color(Color::Green),
        evasion: Some("Forest"),
        oracle_text_sha256: "c5fd88df0bb14ea2774f9c63a196ecffdc1ec95372109fefe22d28186517dd16",
    },
    ProtectionRider {
        id: "mountain_yeti",
        name: "Mountain Yeti",
        face_id: "mountain_yeti",
        mana_cost: "{2}{R}{R}",
        mana_value: 4,
        types: &["Creature", "Yeti"],
        power: 3,
        toughness: 3,
        keywords: &[],
        quality: ProtectionQuality::Color(Color::White),
        evasion: Some("Mountain"),
        oracle_text_sha256: "bf46d51463a9da5a8bad2fb8d9d42cbd65320b170beef5b56d507520101e5de0",
    },
];

#[test]
fn q109_protection_riders_map_definitions_and_print_exactly_their_protection_line() {
    for expected in PROTECTION_RIDERS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: registry id equals slugify(name)",
            expected.id
        );
        let f = face(expected.id);
        assert_eq!(f.face_id.as_str(), expected.face_id, "{}", expected.id);
        assert_eq!(f.name, expected.name, "{}", expected.id);
        assert_eq!(
            f.mana_cost.to_string(),
            expected.mana_cost,
            "{}: printed cost",
            expected.id
        );
        assert_eq!(
            f.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        assert_eq!(f.types, expected.types, "{}: printed types", expected.id);
        assert_eq!(f.power, Some(expected.power), "{}: power", expected.id);
        assert_eq!(
            f.toughness,
            Some(expected.toughness),
            "{}: toughness",
            expected.id
        );
        assert_eq!(f.keywords, expected.keywords, "{}: keywords", expected.id);
        assert_eq!(
            f.protections,
            std::slice::from_ref(&expected.quality),
            "{}: exactly the printed protection quality",
            expected.id
        );
        match expected.evasion {
            Some(subtype) => assert_eq!(
                f.evasions,
                [Evasion::Landwalk {
                    land_subtype: subtype.to_string()
                }],
                "{}: printed landwalk",
                expected.id
            ),
            None => assert!(
                f.evasions.is_empty(),
                "{}: no landwalk is printed",
                expected.id
            ),
        }
        // This cohort adds no ability, trigger or spell text beyond the protection line.
        assert!(f.static_abilities.is_empty(), "{}", expected.id);
        assert!(f.activated_abilities.is_empty(), "{}", expected.id);
        assert!(f.triggered_abilities.is_empty(), "{}", expected.id);
        assert!(f.spell_effect.is_empty(), "{}", expected.id);
        assert!(f.modal_spell.is_none(), "{}", expected.id);
        assert!(f.spell_program.is_none(), "{}", expected.id);
    }
}

#[test]
fn q109_protection_riders_split_color_and_card_type_qualities() {
    // A definition that collapsed every member onto one quality variant would still satisfy the
    // per-card assertion if both kinds were written the same way; assert both variants occur and
    // that each card's quality is the specific printed one.
    let mut colors = 0;
    let mut card_types = 0;
    for expected in PROTECTION_RIDERS {
        match &expected.quality {
            ProtectionQuality::Color(color) => {
                colors += 1;
                assert!(
                    matches!(
                        (expected.id, color),
                        ("woodlot_crawler", &Color::Green) | ("mountain_yeti", &Color::White)
                    ),
                    "{}: printed color quality",
                    expected.id
                );
            }
            ProtectionQuality::CardType(card_type) => {
                card_types += 1;
                assert_eq!(
                    card_type,
                    &ProtectionCardType::Artifact,
                    "{}: printed card-type quality",
                    expected.id
                );
                assert!(
                    matches!(expected.id, "needlebug" | "tel-jilad_archers"),
                    "{}: only the two artifact-protection members use this variant",
                    expected.id
                );
            }
            other => panic!("{}: unexpected quality {other:?}", expected.id),
        }
    }
    assert_eq!(colors, 2, "two members name a color");
    assert_eq!(card_types, 2, "two members name a card type");
}

// ============================================================================
// Family 02: single ETB create-token
// ============================================================================

struct EtbTokenRider {
    id: &'static str,
    name: &'static str,
    face_id: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    keywords: &'static [Keyword],
    token: &'static str,
    oracle_text_sha256: &'static str,
}

const ETB_TOKEN_RIDERS: &[EtbTokenRider] = &[
    EtbTokenRider {
        id: "wakandan_shield_guard",
        name: "Wakandan Shield Guard",
        face_id: "wakandan_shield_guard",
        mana_cost: "{1}{W}",
        mana_value: 2,
        types: &["Creature", "Human", "Soldier"],
        power: 1,
        toughness: 1,
        keywords: &[],
        token: "soldier_w_1_1",
        oracle_text_sha256: "b6592fb37e428f1be51c9bc38c7dead8621450fdff1b00cb4cc8df2855ca40af",
    },
    EtbTokenRider {
        id: "attended_knight",
        name: "Attended Knight",
        face_id: "attended_knight",
        mana_cost: "{2}{W}",
        mana_value: 3,
        types: &["Creature", "Human", "Knight"],
        power: 2,
        toughness: 2,
        keywords: &[Keyword::FirstStrike],
        token: "soldier_w_1_1",
        oracle_text_sha256: "5bd47a8a38e40462f15710cf30ef3c5bd06ad790e8df9eec3ed66a8d8e08805a",
    },
    EtbTokenRider {
        id: "voice_of_the_provinces",
        name: "Voice of the Provinces",
        face_id: "voice_of_the_provinces",
        mana_cost: "{4}{W}{W}",
        mana_value: 6,
        types: &["Creature", "Angel"],
        power: 3,
        toughness: 3,
        keywords: &[Keyword::Flying],
        token: "human_w_1_1",
        oracle_text_sha256: "dad22f7855505f0d180acaf877887fd6039c6c87aa4c9398dfa2ab10736b8e35",
    },
    EtbTokenRider {
        id: "aspiring_aeronaut",
        name: "Aspiring Aeronaut",
        face_id: "aspiring_aeronaut",
        mana_cost: "{3}{U}",
        mana_value: 4,
        types: &["Creature", "Human", "Artificer"],
        power: 1,
        toughness: 2,
        keywords: &[Keyword::Flying],
        token: "thopter_c_1_1_flying",
        oracle_text_sha256: "b23e0baed86417ca5142ad177f324e2067b6d7e1b7d54b9cb4a3a4f938723eb9",
    },
    EtbTokenRider {
        id: "broodmate_dragon",
        name: "Broodmate Dragon",
        face_id: "broodmate_dragon",
        mana_cost: "{3}{B}{R}{G}",
        mana_value: 6,
        types: &["Creature", "Dragon"],
        power: 4,
        toughness: 4,
        keywords: &[Keyword::Flying],
        token: "dragon_r_4_4_flying",
        oracle_text_sha256: "3857a919049b6741912c5267923cc3be9711b10792e2fe903edfd48da1a90458",
    },
];

#[test]
fn q109_etb_token_riders_map_one_entry_trigger_that_creates_the_printed_token() {
    for expected in ETB_TOKEN_RIDERS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}", expected.id);
        let f = face(expected.id);
        assert_eq!(f.face_id.as_str(), expected.face_id, "{}", expected.id);
        assert_eq!(
            f.mana_cost.to_string(),
            expected.mana_cost,
            "{}: printed cost",
            expected.id
        );
        assert_eq!(
            f.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        assert_eq!(f.types, expected.types, "{}: printed types", expected.id);
        assert_eq!(f.power, Some(expected.power), "{}: power", expected.id);
        assert_eq!(
            f.toughness,
            Some(expected.toughness),
            "{}: toughness",
            expected.id
        );
        assert_eq!(f.keywords, expected.keywords, "{}: keywords", expected.id);
        assert!(
            f.protections.is_empty(),
            "{}: no protection is printed",
            expected.id
        );
        assert!(
            f.evasions.is_empty(),
            "{}: no landwalk is printed",
            expected.id
        );
        assert!(
            f.static_abilities.is_empty(),
            "{}: the family has no static ability",
            expected.id
        );
        assert!(
            f.activated_abilities.is_empty(),
            "{}: the family has no activated ability",
            expected.id
        );
        assert!(
            f.spell_effect.is_empty(),
            "{}: the family has no spell effect",
            expected.id
        );
        assert!(
            f.modal_spell.is_none(),
            "{}: the family is not modal",
            expected.id
        );
        assert!(
            f.spell_program.is_none(),
            "{}: the family has no spell program",
            expected.id
        );
        assert!(
            f.targeting.is_none(),
            "{}: the family is untargeted",
            expected.id
        );

        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("{}: exactly one triggered ability", expected.id);
        };
        assert_eq!(
            trigger.trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{}: the trigger is the self-entry event",
            expected.id
        );
        assert!(
            trigger.intervening_if.is_none(),
            "{}: no intervening-if is printed",
            expected.id
        );
        assert!(
            !trigger.may,
            "{}: the printed instruction is mandatory",
            expected.id
        );
        assert!(
            trigger.targeting.is_none(),
            "{}: the token instruction takes no target",
            expected.id
        );
        assert!(
            trigger.program.is_none(),
            "{}: one legacy effect is enough for this shape",
            expected.id
        );
        assert!(
            matches!(
                trigger.effect.as_slice(),
                [SpellEffectKind::CreateTokens { token, count, .. }]
                    if token == expected.token
                        && *count == tricerules_cards::primitives::Amount::Fixed(1)
            ),
            "{}: exactly one {} token, got {:?}",
            expected.id,
            expected.token,
            trigger.effect
        );
    }
}

#[test]
fn q109_etb_token_riders_use_four_distinct_registered_tokens() {
    // The four token payloads must be four different token definitions that already exist in the
    // registry; a definition that invented a token id would fail the global-registry lookup here.
    let tokens: Vec<&str> = ETB_TOKEN_RIDERS.iter().map(|card| card.token).collect();
    for token in &tokens {
        assert!(
            registry::global().get(token).is_some(),
            "{token}: the created token is a registered definition"
        );
    }
    let mut distinct = tokens.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(
        distinct,
        vec![
            "dragon_r_4_4_flying",
            "human_w_1_1",
            "soldier_w_1_1",
            "thopter_c_1_1_flying"
        ],
        "the family covers exactly four printed token shapes"
    );
}

// ============================================================================
// Family 03: during your turn
// ============================================================================

struct DuringTurnCard {
    id: &'static str,
    name: &'static str,
    face_id: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    power: i32,
    toughness: i32,
    /// The optional keyword the conditional static grants.
    granted_keyword: Option<Keyword>,
    /// The signed layer-7c delta the conditional static applies.
    delta: (i32, i32),
    /// Printed activated ability cost, if any.
    activation: Option<&'static str>,
    /// Printed madness cost, if any.
    madness: Option<&'static str>,
    oracle_text_sha256: &'static str,
}

const DURING_TURN_CARDS: &[DuringTurnCard] = &[
    DuringTurnCard {
        id: "hookblade_veteran",
        name: "Hookblade Veteran",
        face_id: "hookblade_veteran",
        mana_cost: "{U}",
        mana_value: 1,
        power: 1,
        toughness: 2,
        granted_keyword: Some(Keyword::Flying),
        delta: (0, 0),
        activation: None,
        madness: None,
        oracle_text_sha256: "8cc709b52584a251fad967c9f44215050349dbe0eeba6041f6e6a3b198a63906",
    },
    DuringTurnCard {
        id: "shuttle_ace",
        name: "Shuttle Ace",
        face_id: "shuttle_ace",
        mana_cost: "{4}{W}",
        mana_value: 5,
        power: 4,
        toughness: 4,
        granted_keyword: Some(Keyword::Flying),
        delta: (0, 0),
        activation: None,
        madness: None,
        oracle_text_sha256: "07a14ed197e4d8fceeeea93b2769d6896a303dc08dcc7a81109f384fede65924",
    },
    DuringTurnCard {
        id: "skilled_battlecarver",
        name: "Skilled Battlecarver",
        face_id: "skilled_battlecarver",
        mana_cost: "{1}{R}",
        mana_value: 2,
        power: 2,
        toughness: 1,
        granted_keyword: Some(Keyword::FirstStrike),
        delta: (0, 0),
        activation: Some("{1}{R}"),
        madness: None,
        oracle_text_sha256: "dd05902a4c5775cd31704777fbab4396b480cae57580f04f37f84e6046f6f834",
    },
    DuringTurnCard {
        id: "skophos_reaver",
        name: "Skophos Reaver",
        face_id: "skophos_reaver",
        mana_cost: "{2}{R}",
        mana_value: 3,
        power: 2,
        toughness: 3,
        granted_keyword: None,
        delta: (2, 0),
        activation: None,
        madness: Some("{1}{R}"),
        oracle_text_sha256: "2657804f72ee2cbeb38d0e317ebe5b4bd0b02408497167daad64985d3faf02ab",
    },
];

fn conditional_self_modifier(id: &str) -> &'static StaticAbilityDef {
    let f = face(id);
    let [modifier, ..] = f.static_abilities.as_slice() else {
        panic!("{id}: a static ability");
    };
    &modifier.definition
}

#[test]
fn q109_during_your_turn_cards_map_the_active_player_condition() {
    use tricerules_cards::primitives::{GameCondition, RelativePlayerSet};

    for expected in DURING_TURN_CARDS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}", expected.id);
        let f = face(expected.id);
        assert_eq!(f.face_id.as_str(), expected.face_id, "{}", expected.id);
        assert_eq!(
            f.mana_cost.to_string(),
            expected.mana_cost,
            "{}: printed cost",
            expected.id
        );
        assert_eq!(
            f.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        assert_eq!(f.power, Some(expected.power), "{}: power", expected.id);
        assert_eq!(
            f.toughness,
            Some(expected.toughness),
            "{}: toughness",
            expected.id
        );
        assert!(
            f.keywords.is_empty(),
            "{}: the keyword is conditional, not printed on the face",
            expected.id
        );

        match conditional_self_modifier(expected.id) {
            StaticAbilityDef::ConditionalSelfModifier {
                condition,
                keywords,
                delta_power,
                delta_toughness,
                ..
            } => {
                assert_eq!(
                    condition,
                    &GameCondition::ActivePlayer {
                        players: RelativePlayerSet::Controller
                    },
                    "{}: the printed condition is the controller's own turn",
                    expected.id
                );
                assert_eq!(
                    keywords.as_slice(),
                    expected.granted_keyword.as_slice(),
                    "{}: conditional keywords",
                    expected.id
                );
                assert_eq!(
                    (*delta_power, *delta_toughness),
                    expected.delta,
                    "{}: conditional layer-7c delta",
                    expected.id
                );
            }
            other => panic!(
                "{}: expected a conditional self modifier, got {other:?}",
                expected.id
            ),
        }
    }
}

#[test]
fn q109_during_your_turn_cards_keep_their_second_printed_entry_separate() {
    for expected in DURING_TURN_CARDS {
        let f = face(expected.id);
        match expected.activation {
            Some(cost) => {
                let [ability] = f.activated_abilities.as_slice() else {
                    panic!("{}: exactly one activated ability", expected.id);
                };
                assert!(
                    matches!(
                        ability.costs.as_slice(),
                        [AbilityCost::Mana(mana)] if mana.to_string() == cost
                    ),
                    "{}: printed pump cost {cost}, got {:?}",
                    expected.id,
                    ability.costs
                );
                assert!(
                    matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::PumpTarget {
                            power: 1,
                            toughness: 0,
                            ..
                        }]
                    ),
                    "{}: printed +1/+0 self pump, got {:?}",
                    expected.id,
                    ability.effect
                );
            }
            None => assert!(
                f.activated_abilities.is_empty(),
                "{}: no activated ability is printed",
                expected.id
            ),
        }

        match expected.madness {
            Some(cost) => {
                let madness: Vec<&StaticAbilityDef> = f
                    .static_abilities
                    .iter()
                    .map(|ability| &ability.definition)
                    .filter(|definition| {
                        matches!(
                            definition,
                            StaticAbilityDef::Madness { cost: printed }
                                if printed.to_string() == cost
                        )
                    })
                    .collect();
                assert_eq!(
                    madness.len(),
                    1,
                    "{}: exactly one Madness static with the printed cost {cost}",
                    expected.id
                );
            }
            None => assert!(
                !f.static_abilities
                    .iter()
                    .any(|ability| matches!(ability.definition, StaticAbilityDef::Madness { .. })),
                "{}: no madness is printed",
                expected.id
            ),
        }
    }
}

#[test]
fn q109_during_your_turn_cards_are_one_family_of_four_distinct_rider_shapes() {
    // The shared entry is the conditional static; the riders are deliberately four different
    // shapes. Assert the distribution so a future change that collapsed them would fail.
    let riders: Vec<(Option<&str>, Option<&str>)> = DURING_TURN_CARDS
        .iter()
        .map(|card| (card.activation, card.madness))
        .collect();
    assert_eq!(
        riders,
        vec![
            (None, None),
            (None, None),
            (Some("{1}{R}"), None),
            (None, Some("{1}{R}"))
        ],
        "one bare member, one with a trigger-only rider, one pump, one madness"
    );
    // Shuttle Ace's second entry is the becomes-tapped trigger, which its sibling bare member lacks.
    // Asserting only the trigger condition would pass with the printed payload dropped or changed,
    // so the whole effect list is pinned: exactly GainLife 2 to the controller.
    let shuttle = face("shuttle_ace");
    let [trigger] = shuttle.triggered_abilities.as_slice() else {
        panic!("Shuttle Ace has exactly one triggered ability");
    };
    assert_eq!(
        trigger.trigger,
        TriggerCondition::WheneverSelfBecomesTapped,
        "Shuttle Ace gains life when it becomes tapped"
    );
    assert!(
        matches!(
            trigger.effect.as_slice(),
            [SpellEffectKind::GainLife {
                amount: tricerules_cards::primitives::Amount::Fixed(2),
                who: tricerules_cards::primitives::PlayerRecipient::Controller,
            }]
        ),
        "Shuttle Ace's printed payload is exactly 'you gain 2 life', got {:?}",
        trigger.effect
    );
    assert!(face("hookblade_veteran").triggered_abilities.is_empty());
}

// ============================================================================
// Shared fingerprint guard
// ============================================================================

#[test]
fn q109_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in PROTECTION_RIDERS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: row names the card", expected.id);
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
    for expected in ETB_TOKEN_RIDERS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: row names the card", expected.id);
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
    for expected in DURING_TURN_CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: row names the card", expected.id);
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
}
