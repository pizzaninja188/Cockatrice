#![allow(unused_imports)]
//! Registry conformance for the queue-v111 keyword-rider cohorts:
//!
//! * "lifelink riders": Baleful Ammit, Beloved Princess, Rhox Faithmender;
//! * "deathtouch riders": Moopsy, Toxic Scorpion, Venomous Hierophant;
//! * "reach riders": Gloomwidow, Haradrim Spearmaster, Silicate Surveyor.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall bulk.
//! Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the refreshed
//! `oracle_fingerprints.tsv`.
//!
//! The shared typed entry is one printed keyword. Each member adds exactly one independent typed
//! entry, asserted here so a definition that dropped either half fails.
use tricerules_cards::primitives::{
    AbilityCost, CombatRestriction, EffectSubject, SpellEffectKind, StaticAbilityDef,
    TriggerCondition,
};
use tricerules_cards::{registry, Keyword, Layout};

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

struct KeywordRider {
    id: &'static str,
    name: &'static str,
    face_id: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    keyword: Keyword,
    rider: Rider,
    oracle_text_sha256: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rider {
    /// `When this creature enters, put a -1/-1 counter on target creature you control.`
    EntryMinusCounter,
    /// `This creature can't be blocked by creatures with power 3 or greater.`
    PowerEvasion,
    /// `If you would gain life, you gain twice that much life instead.`
    DoubleLifeGain,
    /// `{2}: This creature gains reach until end of turn.`
    SelfReachActivation,
    /// `When this creature enters, another target creature you control gains deathtouch until end of turn.`
    GrantDeathtouchOnEntry,
    /// `When this creature enters, mill three cards.`
    EntryMillThree,
    /// `This creature can block only creatures with flying.`
    FlyingOnlyBlocker,
    /// `At the beginning of combat on your turn, another target creature you control gets +1/+0 until end of turn.`
    BeginningOfCombatPump,
    /// `When this creature enters, exile the top card of your library. Until the end of your next turn, you may play that card.`
    EntryExilePlayPermission,
}

const LIFELINK_RIDERS: &[KeywordRider] = &[
    KeywordRider {
        id: "baleful_ammit",
        name: "Baleful Ammit",
        face_id: "baleful_ammit",
        mana_cost: "{2}{B}",
        mana_value: 3,
        types: &["Creature", "Crocodile", "Demon"],
        power: 4,
        toughness: 3,
        keyword: Keyword::Lifelink,
        rider: Rider::EntryMinusCounter,
        oracle_text_sha256: "abf3ddb43aa761008eefe571b6b4ee99d277b59cc39c2fdecc2502652f9c6eb5",
    },
    KeywordRider {
        id: "beloved_princess",
        name: "Beloved Princess",
        face_id: "beloved_princess",
        mana_cost: "{W}",
        mana_value: 1,
        types: &["Creature", "Human", "Noble"],
        power: 1,
        toughness: 1,
        keyword: Keyword::Lifelink,
        rider: Rider::PowerEvasion,
        oracle_text_sha256: "fbea4f4d300200991421253819a14020b7a41b6750c0b080465f8bbcdf74a54e",
    },
    KeywordRider {
        id: "rhox_faithmender",
        name: "Rhox Faithmender",
        face_id: "rhox_faithmender",
        mana_cost: "{3}{W}",
        mana_value: 4,
        types: &["Creature", "Rhino", "Monk"],
        power: 1,
        toughness: 5,
        keyword: Keyword::Lifelink,
        rider: Rider::DoubleLifeGain,
        oracle_text_sha256: "440992ecf0e141203e35c9666b28039bf33f54870d8a25ae3ad59f59e3ec8b90",
    },
];

const DEATHTTOUCH_RIDERS: &[KeywordRider] = &[
    KeywordRider {
        id: "moopsy",
        name: "Moopsy",
        face_id: "moopsy",
        mana_cost: "{G}",
        mana_value: 1,
        types: &["Creature", "Beast"],
        power: 1,
        toughness: 1,
        keyword: Keyword::Deathtouch,
        rider: Rider::SelfReachActivation,
        oracle_text_sha256: "6eb25edbdb53e4e2d893f6694facc1614e9c2a554832f6ea41b76d14d3e6f2b7",
    },
    KeywordRider {
        id: "toxic_scorpion",
        name: "Toxic Scorpion",
        face_id: "toxic_scorpion",
        mana_cost: "{1}{G}",
        mana_value: 2,
        types: &["Creature", "Scorpion"],
        power: 1,
        toughness: 1,
        keyword: Keyword::Deathtouch,
        rider: Rider::GrantDeathtouchOnEntry,
        oracle_text_sha256: "197ddb689325004f84e38d86133ac31ad23cb007ceaf9011c7ea71b32b6dc7de",
    },
    KeywordRider {
        id: "venomous_hierophant",
        name: "Venomous Hierophant",
        face_id: "venomous_hierophant",
        mana_cost: "{3}{B}",
        mana_value: 4,
        types: &["Creature", "Gorgon", "Cleric"],
        power: 3,
        toughness: 3,
        keyword: Keyword::Deathtouch,
        rider: Rider::EntryMillThree,
        oracle_text_sha256: "823800d842082e2023b0a7cdcd2bf3a9456dda2650d14a8fa73eb7c3f1a8009b",
    },
];

const REACH_RIDERS: &[KeywordRider] = &[
    KeywordRider {
        id: "gloomwidow",
        name: "Gloomwidow",
        face_id: "gloomwidow",
        mana_cost: "{2}{G}",
        mana_value: 3,
        types: &["Creature", "Spider"],
        power: 3,
        toughness: 3,
        keyword: Keyword::Reach,
        rider: Rider::FlyingOnlyBlocker,
        oracle_text_sha256: "2bfc21925f4ab6f261fd1b7e6ddd896572068babf8a5f6ab14369c0f15629f6a",
    },
    KeywordRider {
        id: "haradrim_spearmaster",
        name: "Haradrim Spearmaster",
        face_id: "haradrim_spearmaster",
        mana_cost: "{2}{R}",
        mana_value: 3,
        types: &["Creature", "Human", "Warrior"],
        power: 2,
        toughness: 3,
        keyword: Keyword::Reach,
        rider: Rider::BeginningOfCombatPump,
        oracle_text_sha256: "aef7b5727f196a6da42c53fadda1bef400a267a3d0d52007fd34d64525de2fc3",
    },
    KeywordRider {
        id: "silicate_surveyor",
        name: "Silicate Surveyor",
        face_id: "silicate_surveyor",
        mana_cost: "{4}{R}",
        mana_value: 5,
        types: &["Creature", "Tholian", "Scout"],
        power: 4,
        toughness: 4,
        keyword: Keyword::Reach,
        rider: Rider::EntryExilePlayPermission,
        oracle_text_sha256: "90cad14c1349ca46264ab2d01c35214540fb11723f92849c088e47017262264e",
    },
];

fn check_identity(expected: &KeywordRider) {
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
    assert_eq!(
        f.keywords,
        [expected.keyword],
        "{}: the printed keyword, exactly",
        expected.id
    );
    assert!(
        f.spell_effect.is_empty(),
        "{}: the family is creatures, not spells",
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
}

#[test]
fn q111_keyword_riders_map_definitions_and_one_independent_rider() {
    for expected in LIFELINK_RIDERS
        .iter()
        .chain(DEATHTTOUCH_RIDERS)
        .chain(REACH_RIDERS)
    {
        check_identity(expected);
        let f = face(expected.id);
        let published_riders = f.static_abilities.len() + f.activated_abilities.len();
        match expected.rider {
            Rider::EntryMinusCounter
            | Rider::GrantDeathtouchOnEntry
            | Rider::EntryMillThree
            | Rider::BeginningOfCombatPump
            | Rider::EntryExilePlayPermission => {
                assert_eq!(
                    f.triggered_abilities.len(),
                    1,
                    "{}: exactly one trigger rider",
                    expected.id
                );
                assert_eq!(
                    published_riders, 0,
                    "{}: the rider is a trigger, not a static or an activation",
                    expected.id
                );
            }
            Rider::PowerEvasion | Rider::DoubleLifeGain | Rider::FlyingOnlyBlocker => {
                assert_eq!(
                    f.static_abilities.len(),
                    1,
                    "{}: exactly one static rider",
                    expected.id
                );
                assert_eq!(
                    f.triggered_abilities.len(),
                    0,
                    "{}: the rider is a static, not a trigger",
                    expected.id
                );
                assert_eq!(
                    f.activated_abilities.len(),
                    0,
                    "{}: the rider is a static, not an activation",
                    expected.id
                );
            }
            Rider::SelfReachActivation => {
                assert_eq!(
                    f.activated_abilities.len(),
                    1,
                    "{}: exactly one activation rider",
                    expected.id
                );
                assert_eq!(
                    f.triggered_abilities.len(),
                    0,
                    "{}: the rider is an activation, not a trigger",
                    expected.id
                );
                assert_eq!(
                    f.static_abilities.len(),
                    0,
                    "{}: the rider is an activation, not a static",
                    expected.id
                );
            }
        }
    }
}

#[test]
fn q111_lifelink_riders_carry_their_printed_rider_shapes() {
    // Baleful Ammit: one -1/-1 counter on a target creature you control.
    let ammit = face("baleful_ammit");
    let [trigger] = ammit.triggered_abilities.as_slice() else {
        panic!("baleful_ammit: exactly one trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(
        matches!(
            trigger.effect.as_slice(),
            [SpellEffectKind::PutCounters {
                counter: tricerules_cards::CounterKind::MinusOneMinusOne,
                count: tricerules_cards::primitives::Amount::Fixed(1),
                subject: EffectSubject::Chosen(_),
            }]
        ),
        "baleful_ammit: the printed counter payload, got {:?}",
        trigger.effect
    );
    assert_eq!(
        trigger
            .targeting
            .as_ref()
            .map(|targeting| (targeting.groups[0].min, targeting.groups[0].max)),
        Some((1, 1)),
        "baleful_ammit: one required target"
    );

    // Beloved Princess: the printed power threshold.
    let princess = face("beloved_princess");
    let [restriction] = princess.static_abilities.as_slice() else {
        panic!("beloved_princess: exactly one static");
    };
    assert!(
        matches!(
            &restriction.definition,
            StaticAbilityDef::SelfCombatRestriction {
                restriction: CombatRestriction {
                    cant_be_blocked_by,
                    ..
                },
                ..
            } if cant_be_blocked_by.len() == 1
        ),
        "beloved_princess: the printed evasion restriction, got {:?}",
        restriction.definition
    );

    // Rhox Faithmender: the life-gain replacement.
    let rhox = face("rhox_faithmender");
    let [replacement] = rhox.static_abilities.as_slice() else {
        panic!("rhox_faithmender: exactly one static");
    };
    assert_eq!(
        replacement.definition,
        StaticAbilityDef::DoubleControllerLifeGain,
        "rhox_faithmender: the printed x2 replacement"
    );
}

#[test]
fn q111_deathtouch_riders_carry_their_printed_rider_shapes() {
    // Moopsy: the printed {2} self reach grant.
    let moopsy = face("moopsy");
    let [activation] = moopsy.activated_abilities.as_slice() else {
        panic!("moopsy: exactly one activation");
    };
    assert!(
        matches!(
            activation.costs.as_slice(),
            [AbilityCost::Mana(mana)] if mana.to_string() == "{2}"
        ),
        "moopsy: the printed {{2}}, got {:?}",
        activation.costs
    );
    assert!(
        matches!(
            activation.effect.as_slice(),
            [SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Source,
                keywords,
            }] if keywords.as_slice() == [Keyword::Reach]
        ),
        "moopsy: the printed self reach grant, got {:?}",
        activation.effect
    );

    // Toxic Scorpion: the printed deathtouch grant to another creature.
    let scorpion = face("toxic_scorpion");
    let [trigger] = scorpion.triggered_abilities.as_slice() else {
        panic!("toxic_scorpion: exactly one trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(
        matches!(
            trigger.effect.as_slice(),
            [SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Chosen(_),
                keywords,
            }] if keywords.as_slice() == [Keyword::Deathtouch]
        ),
        "toxic_scorpion: the printed deathtouch grant, got {:?}",
        trigger.effect
    );

    // Venomous Hierophant: the printed three-card mill.
    let hierophant = face("venomous_hierophant");
    let [trigger] = hierophant.triggered_abilities.as_slice() else {
        panic!("venomous_hierophant: exactly one trigger");
    };
    assert!(
        matches!(
            trigger.effect.as_slice(),
            [SpellEffectKind::Mill {
                count: tricerules_cards::primitives::Amount::Fixed(3),
                who: tricerules_cards::primitives::PlayerRecipient::Controller,
            }]
        ),
        "venomous_hierophant: the printed mill three, got {:?}",
        trigger.effect
    );
}

#[test]
fn q111_reach_riders_carry_their_printed_rider_shapes() {
    // Gloomwidow: the printed flying-only block restriction.
    let gloomwidow = face("gloomwidow");
    let [restriction] = gloomwidow.static_abilities.as_slice() else {
        panic!("gloomwidow: exactly one static");
    };
    assert!(
        matches!(
            &restriction.definition,
            StaticAbilityDef::SelfCombatRestriction {
                restriction: CombatRestriction {
                    cant_block_creatures_matching,
                    ..
                },
                ..
            } if cant_block_creatures_matching.len() == 1
                && cant_block_creatures_matching[0].excluded_keywords == [Keyword::Flying]
                && cant_block_creatures_matching[0].required_keywords.is_empty()
        ),
        "gloomwidow: the printed flying-only block restriction, got {:?}",
        restriction.definition
    );

    // Haradrim Spearmaster: the printed beginning-of-combat pump of another creature.
    let spearmaster = face("haradrim_spearmaster");
    let [trigger] = spearmaster.triggered_abilities.as_slice() else {
        panic!("haradrim_spearmaster: exactly one trigger");
    };
    assert_eq!(
        trigger.trigger,
        TriggerCondition::AtBeginningOfCombat {
            player: tricerules_cards::CastTriggerPlayer::Controller
        }
    );
    assert!(
        matches!(
            trigger.effect.as_slice(),
            [SpellEffectKind::PumpTarget {
                power: 1,
                toughness: 0,
                subject: EffectSubject::Chosen(_),
                ..
            }]
        ),
        "haradrim_spearmaster: the printed +1/+0 pump, got {:?}",
        trigger.effect
    );

    // Silicate Surveyor: the printed exile-and-play permission.
    let surveyor = face("silicate_surveyor");
    let [trigger] = surveyor.triggered_abilities.as_slice() else {
        panic!("silicate_surveyor: exactly one trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(
        matches!(
            trigger.effect.as_slice(),
            [SpellEffectKind::ExileTopWithPlayPermission {
                player: tricerules_cards::primitives::PlayerRecipient::Controller,
                ..
            }]
        ),
        "silicate_surveyor: the printed exile-and-play, got {:?}",
        trigger.effect
    );
}

#[test]
fn q111_keyword_riders_never_carry_a_different_shared_keyword() {
    // The family is the keyword; a definition that printed a second keyword would silently change
    // the composition the scenarios assert.
    for expected in LIFELINK_RIDERS
        .iter()
        .chain(DEATHTTOUCH_RIDERS)
        .chain(REACH_RIDERS)
    {
        let f = face(expected.id);
        assert_eq!(
            f.keywords.len(),
            1,
            "{}: exactly one printed keyword, got {:?}",
            expected.id,
            f.keywords
        );
    }
    // And the three cohorts use three distinct keywords, not one keyword three times.
    assert_eq!(
        LIFELINK_RIDERS[0].keyword,
        Keyword::Lifelink,
        "family 01 shares lifelink"
    );
    assert_eq!(
        DEATHTTOUCH_RIDERS[0].keyword,
        Keyword::Deathtouch,
        "family 02 shares deathtouch"
    );
    assert_eq!(
        REACH_RIDERS[0].keyword,
        Keyword::Reach,
        "family 03 shares reach"
    );
}

#[test]
fn q111_batch_a_fingerprints_match_the_pinned_oracle_text() {
    for expected in LIFELINK_RIDERS
        .iter()
        .chain(DEATHTTOUCH_RIDERS)
        .chain(REACH_RIDERS)
    {
        // The row must describe a card that is actually implemented, so this guard cannot pass in a
        // state where the definition is missing.
        assert!(
            registry::global().get(expected.id).is_some(),
            "{}: the fingerprint row must describe an implemented card",
            expected.id
        );
        let row = fingerprint_row(expected.id);
        assert_eq!(row[0], expected.id, "{}: row id", expected.id);
        assert_eq!(row[1], expected.name, "{}: row names the card", expected.id);
        assert_eq!(row[2], expected.face_id, "{}: row face id", expected.id);
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
}
