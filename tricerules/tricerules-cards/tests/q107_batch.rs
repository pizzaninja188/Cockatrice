//! Registry conformance for the queue-v107 cohorts:
//!
//! * "cascade spells": Forceful Denial, Natural Reclamation, Deny Reality, Captured Sunlight;
//! * "convoke payloads": Aerial Boost, Crowd's Favor, Ephemeral Shields, Scatter the Seeds,
//!   Unmake the Graves;
//! * "wither keywords": Boggart Ram-Gang, Juvenile Gloomwidow, Oona's Gatewarden,
//!   Rustrazor Butcher.
//!
//! Every name, cost, type line, body and number below is printed data taken from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against
//! the refreshed `oracle_fingerprints.tsv`.
use tricerules_cards::primitives::{Keyword, SpellEffectKind, SpellKeyword};
use tricerules_cards::{registry, Layout};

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

// ============================================================================
// Family 01: cascade spells
// ============================================================================

struct CascadeCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    card_type: &'static str,
    payload: CascadePayload,
    oracle_text_sha256: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CascadePayload {
    CounterTargetSpell,
    DestroyArtifactOrEnchantment,
    ReturnPermanentToHand,
    GainFourLife,
}

const CASCADE_CARDS: &[CascadeCard] = &[
    CascadeCard {
        id: "forceful_denial",
        name: "Forceful Denial",
        mana_cost: "{3}{U}{U}",
        mana_value: 5,
        card_type: "Instant",
        payload: CascadePayload::CounterTargetSpell,
        oracle_text_sha256: "338bb1a8b662113b616c9e2413daa2c292aa925f5f2697ce04544d6617faa69d",
    },
    CascadeCard {
        id: "natural_reclamation",
        name: "Natural Reclamation",
        mana_cost: "{4}{G}",
        mana_value: 5,
        card_type: "Instant",
        payload: CascadePayload::DestroyArtifactOrEnchantment,
        oracle_text_sha256: "008a3af301ab084ef7d8f4690d064f64465a0952e2106523f14d29f575664d0d",
    },
    CascadeCard {
        id: "deny_reality",
        name: "Deny Reality",
        mana_cost: "{3}{U}{B}",
        mana_value: 5,
        card_type: "Sorcery",
        payload: CascadePayload::ReturnPermanentToHand,
        oracle_text_sha256: "f4087563bfccfb7229ba00f2d426b2c3fd520842b6c4a67542a6b3d8344477d8",
    },
    CascadeCard {
        id: "captured_sunlight",
        name: "Captured Sunlight",
        mana_cost: "{2}{G}{W}",
        mana_value: 4,
        card_type: "Sorcery",
        payload: CascadePayload::GainFourLife,
        oracle_text_sha256: "286b64f75416ed59f239160b0dee422a436e052857831e9e270addc88389b62d",
    },
];

#[test]
fn q107_cascade_cards_map_definitions_and_share_cascade() {
    for expected in CASCADE_CARDS {
        let definition = registry::global()
            .get(expected.id)
            .unwrap_or_else(|| panic!("missing {}", expected.id));
        assert_eq!(definition.layout, Layout::Normal, "{}", expected.id);
        assert_eq!(definition.name, expected.name, "{}", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}",
            expected.id
        );
        let face = definition.primary_face();
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{}: printed mana cost",
            expected.id
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        assert_eq!(
            face.types,
            [expected.card_type],
            "{}: printed type line",
            expected.id
        );

        // The shared typed entry: cascade is a *spell* keyword on this face. A card that put it in
        // `keywords` would fail to parse, which is the representation trap this family pins.
        assert!(
            face.spell_keywords.contains(&SpellKeyword::Cascade),
            "{}: the printed Cascade spell keyword is on the face, got {:?}",
            expected.id,
            face.spell_keywords
        );
        assert!(
            !face.keywords.contains(&Keyword::Convoke),
            "{}: cascade is not a battlefield keyword",
            expected.id
        );

        // The family parameter: exactly one payload entry, in the printed shape.
        match expected.payload {
            CascadePayload::CounterTargetSpell => {
                let [SpellEffectKind::CounterTargetSpell { .. }] = face.spell_effect.as_slice()
                else {
                    panic!(
                        "{}: one CounterTargetSpell payload, got {:?}",
                        expected.id, face.spell_effect
                    );
                };
            }
            CascadePayload::DestroyArtifactOrEnchantment => {
                let [SpellEffectKind::Destroy { subject }] = face.spell_effect.as_slice() else {
                    panic!(
                        "{}: one Destroy payload, got {:?}",
                        expected.id, face.spell_effect
                    );
                };
                let tricerules_cards::primitives::EffectSubject::Chosen(filter) = subject else {
                    panic!("{}: the printed target is chosen", expected.id);
                };
                let branches = filter.any_of.as_ref().unwrap_or_else(|| {
                    panic!("{}: the printed filter is a disjunction", expected.id)
                });
                assert_eq!(
                    branches.len(),
                    2,
                    "{}: exactly two filter branches",
                    expected.id
                );
                let has_artifact = branches.iter().any(|leaf| {
                    leaf.permanent_types
                        == [tricerules_cards::primitives::PermanentTypeFilter::Artifact]
                });
                let has_enchantment = branches.iter().any(|leaf| {
                    leaf.permanent_types
                        == [tricerules_cards::primitives::PermanentTypeFilter::Enchantment]
                });
                assert!(has_artifact, "{}: one branch is an artifact", expected.id);
                assert!(
                    has_enchantment,
                    "{}: one branch is an enchantment",
                    expected.id
                );
            }
            CascadePayload::ReturnPermanentToHand => {
                let [SpellEffectKind::ReturnToOwnersHand { subject }] =
                    face.spell_effect.as_slice()
                else {
                    panic!(
                        "{}: one ReturnToOwnersHand payload, got {:?}",
                        expected.id, face.spell_effect
                    );
                };
                let tricerules_cards::primitives::EffectSubject::Chosen(filter) = subject else {
                    panic!("{}: the printed target is chosen", expected.id);
                };
                assert_eq!(
                    filter.kind,
                    tricerules_cards::primitives::TargetKind::AnyPermanent,
                    "{}: the printed target is any permanent",
                    expected.id
                );
            }
            CascadePayload::GainFourLife => {
                let [SpellEffectKind::GainLife { amount, .. }] = face.spell_effect.as_slice()
                else {
                    panic!(
                        "{}: one GainLife payload, got {:?}",
                        expected.id, face.spell_effect
                    );
                };
                assert_eq!(
                    amount,
                    &tricerules_cards::primitives::Amount::Fixed(4),
                    "{}: the printed life gain is four",
                    expected.id
                );
            }
        }

        assert!(
            face.modal_spell.is_none(),
            "{}: a cascade spell in this cohort is not modal",
            expected.id
        );
    }

    let mut payloads: Vec<CascadePayload> = CASCADE_CARDS.iter().map(|card| card.payload).collect();
    payloads.sort_by_key(|payload| format!("{payload:?}"));
    payloads.dedup();
    assert_eq!(
        payloads.len(),
        CASCADE_CARDS.len(),
        "every member carries a distinct printed payload"
    );
}

// ============================================================================
// Family 02: convoke payloads
// ============================================================================

struct ConvokeCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    card_type: &'static str,
    payload: ConvokePayload,
    oracle_text_sha256: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ConvokePayload {
    PumpTwoFlying,
    PumpOneFirstStrike,
    Indestructible,
    ThreeSaprolings,
    TwoCreatureCardsToHand,
}

const CONVOKE_CARDS: &[ConvokeCard] = &[
    ConvokeCard {
        id: "aerial_boost",
        name: "Aerial Boost",
        mana_cost: "{1}{W}",
        mana_value: 2,
        card_type: "Instant",
        payload: ConvokePayload::PumpTwoFlying,
        oracle_text_sha256: "9c395f71f05d88d27f425f4d42d31f52dd98ff9684599a6fb9ab1ab6128d890e",
    },
    ConvokeCard {
        id: "crowds_favor",
        name: "Crowd's Favor",
        mana_cost: "{R}",
        mana_value: 1,
        card_type: "Instant",
        payload: ConvokePayload::PumpOneFirstStrike,
        oracle_text_sha256: "c16810d5205d3807cc853c42fb449b4540f3a1c57be10f962ba6f998d0d1979a",
    },
    ConvokeCard {
        id: "ephemeral_shields",
        name: "Ephemeral Shields",
        mana_cost: "{1}{W}",
        mana_value: 2,
        card_type: "Instant",
        payload: ConvokePayload::Indestructible,
        oracle_text_sha256: "84be51e88d17122fcf3a7a0b3c31418873a0c04e26e7fe9a816bd93dc460dd1b",
    },
    ConvokeCard {
        id: "scatter_the_seeds",
        name: "Scatter the Seeds",
        mana_cost: "{3}{G}{G}",
        mana_value: 5,
        card_type: "Instant",
        payload: ConvokePayload::ThreeSaprolings,
        oracle_text_sha256: "00ebfb48d43001823188f0f05dc5f1eea742f0ddea5745cc7c44207c6ce66c34",
    },
    ConvokeCard {
        id: "unmake_the_graves",
        name: "Unmake the Graves",
        mana_cost: "{4}{B}",
        mana_value: 5,
        card_type: "Instant",
        payload: ConvokePayload::TwoCreatureCardsToHand,
        oracle_text_sha256: "8a09f70769842f60632c74517c6e84796128f87627dc6e568a40d220e6333d74",
    },
];

#[test]
fn q107_convoke_cards_map_definitions_and_share_convoke() {
    for expected in CONVOKE_CARDS {
        let definition = registry::global()
            .get(expected.id)
            .unwrap_or_else(|| panic!("missing {}", expected.id));
        assert_eq!(definition.layout, Layout::Normal, "{}", expected.id);
        assert_eq!(definition.name, expected.name, "{}", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}",
            expected.id
        );
        let face = definition.primary_face();
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{}: printed mana cost",
            expected.id
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        assert_eq!(
            face.types,
            [expected.card_type],
            "{}: printed type line",
            expected.id
        );

        // The shared typed entry: the printed Convoke battlefield keyword on the face.
        assert_eq!(
            face.keywords,
            vec![Keyword::Convoke],
            "{}: the face keyword list is exactly the printed Convoke",
            expected.id
        );

        match expected.payload {
            ConvokePayload::PumpTwoFlying => {
                let [SpellEffectKind::PumpTarget {
                    power, toughness, ..
                }, SpellEffectKind::GrantKeywords { keywords, .. }] = face.spell_effect.as_slice()
                else {
                    panic!(
                        "{}: pump then keyword grant, got {:?}",
                        expected.id, face.spell_effect
                    );
                };
                assert_eq!(power, &2, "{}: the printed +2 power", expected.id);
                assert_eq!(toughness, &2, "{}: the printed +2 toughness", expected.id);
                assert_eq!(
                    keywords,
                    &vec![Keyword::Flying],
                    "{}: the printed flying grant",
                    expected.id
                );
            }
            ConvokePayload::PumpOneFirstStrike => {
                let [SpellEffectKind::PumpTarget {
                    power, toughness, ..
                }, SpellEffectKind::GrantKeywords { keywords, .. }] = face.spell_effect.as_slice()
                else {
                    panic!(
                        "{}: pump then keyword grant, got {:?}",
                        expected.id, face.spell_effect
                    );
                };
                assert_eq!(power, &1, "{}: the printed +1 power", expected.id);
                assert_eq!(toughness, &0, "{}: the printed +0 toughness", expected.id);
                assert_eq!(
                    keywords,
                    &vec![Keyword::FirstStrike],
                    "{}: the printed first strike grant",
                    expected.id
                );
            }
            ConvokePayload::Indestructible => {
                let [SpellEffectKind::GrantKeywords { keywords, .. }] =
                    face.spell_effect.as_slice()
                else {
                    panic!(
                        "{}: one keyword grant, got {:?}",
                        expected.id, face.spell_effect
                    );
                };
                assert_eq!(
                    keywords,
                    &vec![Keyword::Indestructible],
                    "{}: the printed indestructible grant",
                    expected.id
                );
            }
            ConvokePayload::ThreeSaprolings => {
                let [SpellEffectKind::CreateTokens { token, count, .. }] =
                    face.spell_effect.as_slice()
                else {
                    panic!(
                        "{}: one token creation, got {:?}",
                        expected.id, face.spell_effect
                    );
                };
                assert_eq!(
                    token.as_str(),
                    "saproling_g_1_1",
                    "{}: the printed 1/1 green Saproling token",
                    expected.id
                );
                assert_eq!(
                    count,
                    &tricerules_cards::primitives::Amount::Fixed(3),
                    "{}: the printed three tokens",
                    expected.id
                );
            }
            ConvokePayload::TwoCreatureCardsToHand => {
                let [SpellEffectKind::MoveGraveyardCards { destination, .. }] =
                    face.spell_effect.as_slice()
                else {
                    panic!(
                        "{}: one graveyard move, got {:?}",
                        expected.id, face.spell_effect
                    );
                };
                assert!(
                    matches!(
                        destination,
                        tricerules_cards::primitives::GraveyardDestination::Hand
                    ),
                    "{}: the printed destination is hand, got {destination:?}",
                    expected.id
                );
                let groups = face
                    .targeting
                    .as_ref()
                    .map(|targeting| &targeting.groups)
                    .unwrap_or_else(|| panic!("{}: the spell targets", expected.id));
                assert_eq!(groups.len(), 1, "{}: one target group", expected.id);
                assert_eq!(groups[0].min, 0, "{}: 'up to two' admits zero", expected.id);
                assert_eq!(groups[0].max, 2, "{}: 'up to two' caps at two", expected.id);
            }
        }

        assert!(
            face.modal_spell.is_none(),
            "{}: a single-payload convoke spell is not modal",
            expected.id
        );
    }

    let mut payloads: Vec<ConvokePayload> = CONVOKE_CARDS.iter().map(|card| card.payload).collect();
    payloads.sort_by_key(|payload| format!("{payload:?}"));
    payloads.dedup();
    assert_eq!(
        payloads.len(),
        CONVOKE_CARDS.len(),
        "every member carries a distinct printed payload"
    );
}

// ============================================================================
// Family 03: wither keywords
// ============================================================================

struct WitherCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: u32,
    toughness: u32,
    /// The printed keyword set, in printed order.
    keywords: &'static [Keyword],
    oracle_text_sha256: &'static str,
}

const WITHER_CARDS: &[WitherCard] = &[
    WitherCard {
        id: "boggart_ram-gang",
        name: "Boggart Ram-Gang",
        mana_cost: "{R/G}{R/G}{R/G}",
        mana_value: 3,
        types: &["Creature", "Goblin", "Warrior"],
        power: 3,
        toughness: 3,
        keywords: &[Keyword::Haste, Keyword::Wither],
        oracle_text_sha256: "c1ebb9e6efdca2591bc457804dd23e4114bb7c674d321bf858535898312b0d26",
    },
    WitherCard {
        id: "juvenile_gloomwidow",
        name: "Juvenile Gloomwidow",
        mana_cost: "{G}{G}",
        mana_value: 2,
        types: &["Creature", "Spider"],
        power: 1,
        toughness: 3,
        keywords: &[Keyword::Reach, Keyword::Wither],
        oracle_text_sha256: "c0b29058016e7fb72e08914383dbdf8b91a376d8de37bbe23d44fda188577300",
    },
    WitherCard {
        id: "oonas_gatewarden",
        name: "Oona's Gatewarden",
        mana_cost: "{U/B}",
        // A hybrid symbol is one mana symbol, so the printed mana value is 1.
        mana_value: 1,
        types: &["Creature", "Faerie", "Soldier"],
        power: 2,
        toughness: 1,
        keywords: &[Keyword::Defender, Keyword::Flying, Keyword::Wither],
        oracle_text_sha256: "0f8e7b26a96e2fd82ec643109c9a58059bc76215157b38fd4864bab282da7326",
    },
    WitherCard {
        id: "rustrazor_butcher",
        name: "Rustrazor Butcher",
        mana_cost: "{1}{R}",
        mana_value: 2,
        types: &["Creature", "Goblin", "Warrior"],
        power: 1,
        toughness: 2,
        keywords: &[Keyword::FirstStrike, Keyword::Wither],
        oracle_text_sha256: "0537c3df9d823ff0e7271f17aaf2c0f34739323ec3d75bf6bb0f4a2eb98ad5c7",
    },
];

#[test]
fn q107_wither_cards_map_definitions_and_carry_only_printed_keywords() {
    for expected in WITHER_CARDS {
        let definition = registry::global()
            .get(expected.id)
            .unwrap_or_else(|| panic!("missing {}", expected.id));
        assert_eq!(definition.layout, Layout::Normal, "{}", expected.id);
        assert_eq!(definition.name, expected.name, "{}", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}",
            expected.id
        );
        let face = definition.primary_face();
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{}: printed mana cost",
            expected.id
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        assert_eq!(
            face.types.iter().map(String::as_str).collect::<Vec<_>>(),
            expected.types,
            "{}: printed type line split into supertypes, types and subtypes",
            expected.id
        );
        assert_eq!(
            face.power,
            Some(i32::try_from(expected.power).expect("fits")),
            "{}: printed power",
            expected.id
        );
        assert_eq!(
            face.toughness,
            Some(i32::try_from(expected.toughness).expect("fits")),
            "{}: printed toughness",
            expected.id
        );

        // The whole printed rules text is the keyword list, so the face keyword set must equal the
        // printed set exactly: no extra keyword, none missing.
        let mut actual = face.keywords.clone();
        let mut want = expected.keywords.to_vec();
        actual.sort();
        want.sort();
        assert_eq!(
            actual, want,
            "{}: the face keyword set is exactly the printed set",
            expected.id
        );

        // The shared entry and the family invariant.
        assert!(
            face.keywords.contains(&Keyword::Wither),
            "{}: the shared printed entry is Wither, got {:?}",
            expected.id,
            face.keywords
        );

        // A pure keyword card carries no ability of any kind.
        assert!(
            face.triggered_abilities.is_empty()
                && face.activated_abilities.is_empty()
                && face.static_abilities.is_empty()
                && face.spell_effect.is_empty(),
            "{}: a keyword-only card has no other rules text",
            expected.id
        );
    }

    // The printed keyword sets are genuinely different: the family groups on the Wither subset,
    // not on an identical keyword list (that axis is closed, see queue-v107 selection).
    let mut sets: Vec<Vec<Keyword>> = WITHER_CARDS
        .iter()
        .map(|card| {
            let mut keywords = card.keywords.to_vec();
            keywords.sort();
            keywords
        })
        .collect();
    sets.sort_by_key(|keywords| format!("{keywords:?}"));
    sets.dedup();
    assert_eq!(
        sets.len(),
        WITHER_CARDS.len(),
        "every member prints a different keyword set, so Wither is the only shared entry"
    );
}

// ============================================================================
// Presentation and fingerprints (all three families)
// ============================================================================

#[test]
fn q107_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CASCADE_CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(
            row[1], expected.name,
            "{}: fingerprint row names the printed card",
            expected.id
        );
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
    for expected in CONVOKE_CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(
            row[1], expected.name,
            "{}: fingerprint row names the printed card",
            expected.id
        );
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
    for expected in WITHER_CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(
            row[1], expected.name,
            "{}: fingerprint row names the printed card",
            expected.id
        );
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
}
