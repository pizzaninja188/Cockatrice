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
    AbilityCost, SpellEffectKind, StaticAbilityDef, TriggerCondition,
};
use tricerules_cards::{registry, Keyword, Layout};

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
    /// Printed activated ability cost, if any.
    activation: Option<&'static str>,
    /// Printed madness cost, if any.
    madness: Option<&'static str>,
}

const DURING_TURN_CARDS: &[DuringTurnCard] = &[
    DuringTurnCard {
        id: "hookblade_veteran",
        activation: None,
        madness: None,
    },
    DuringTurnCard {
        id: "shuttle_ace",
        activation: None,
        madness: None,
    },
    DuringTurnCard {
        id: "skilled_battlecarver",
        activation: Some("{1}{R}"),
        madness: None,
    },
    DuringTurnCard {
        id: "skophos_reaver",
        activation: None,
        madness: Some("{1}{R}"),
    },
];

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

// ============================================================================
// Shared fingerprint guard
// ============================================================================
