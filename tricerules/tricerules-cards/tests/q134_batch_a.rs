//! Registry conformance for the queue-v134 three-family batch:
//!
//! * `q134-01-etb-triggers`: Maggot Carrier, Prosperous Pirates, Jewel Thief, Interceptor Mechan;
//! * `q134-02-draw-discard`: Daily Bugle Newspaper, Dangerous Wager, Mystic Meditation,
//!   Rummaging Goblin;
//! * `q134-03-flying-riders`: Ambush Paratrooper, Shatterwing Pegasus, Skyreach Manta,
//!   Sphinx of New Prahv.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CountExpression, DiscardQuantity, EffectSubject, GameCondition,
    GraveyardDestination, Keyword, LifeAmount, PlayerRecipient, RelativePlayerSet, SpellEffectKind,
    StaticAbilityDef, TargetingCostAction, TargetingCostProtected, TriggerCondition,
};
use tricerules_cards::{registry, CardDefinition, CardFace, Layout, ManaCost};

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

struct Identity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "maggot_carrier",
        name: "Maggot Carrier",
        cost: "{B}",
        mana_value: 1,
        types: &["Creature", "Zombie"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "b1ddaf54e121033247efb96544f7195a91d28a22421b5d08d205d9b3d51f02ae",
    },
    Identity {
        id: "prosperous_pirates",
        name: "Prosperous Pirates",
        cost: "{4}{U}",
        mana_value: 5,
        types: &["Creature", "Human", "Pirate"],
        power: Some(3),
        toughness: Some(4),
        fingerprint: "50e3c4aa0927f2a772a0ee3d608a95564a0333b11981fb557050932b519f51fe",
    },
    Identity {
        id: "jewel_thief",
        name: "Jewel Thief",
        cost: "{2}{G}",
        mana_value: 3,
        types: &["Creature", "Cat", "Rogue"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "83203c46b35fdd19f228a06b1c369b7c133ad0ab48dbefc52ef5080a32d3cd58",
    },
    Identity {
        id: "interceptor_mechan",
        name: "Interceptor Mechan",
        cost: "{2}{B}{R}",
        mana_value: 4,
        types: &["Artifact", "Creature", "Robot"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "36b04b8de18bfe281809889e527cc8ec1269c781809e0a5b22d50cdaa3f99b60",
    },
    Identity {
        id: "daily_bugle_newspaper",
        name: "Daily Bugle Newspaper",
        cost: "{2}",
        mana_value: 2,
        types: &["Artifact"],
        power: None,
        toughness: None,
        fingerprint: "aabb38b06de8e36baefb2b6334e3762c61b199f342d6477d7117f1573996b01d",
    },
    Identity {
        id: "dangerous_wager",
        name: "Dangerous Wager",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "d47ffd49752c0da8be772d7a2548cef6fdfd839bd1269a7b089a87970fc4c774",
    },
    Identity {
        id: "mystic_meditation",
        name: "Mystic Meditation",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "04a933c5716b3d1bce73bf5ebbd694aad277a5bbbb02a6d98d6b53e050ca6768",
    },
    Identity {
        id: "rummaging_goblin",
        name: "Rummaging Goblin",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Creature", "Goblin", "Rogue"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "70491bb6fe10ce6a1457c4078ee7fe3882acaeaaaa2608db96a68f8d255c80b8",
    },
    Identity {
        id: "ambush_paratrooper",
        name: "Ambush Paratrooper",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Creature", "Human", "Soldier"],
        power: Some(1),
        toughness: Some(2),
        fingerprint: "c6f1e4d7bcd8802d0f5303effeb97390cf37f2bad2f636f28f9dc2ba5c04d4d3",
    },
    Identity {
        id: "shatterwing_pegasus",
        name: "Shatterwing Pegasus",
        cost: "{2}{W}",
        mana_value: 3,
        types: &["Creature", "Pegasus"],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "400da8982c7cd2ee560f08e05034f8b1073ad01c428d1ba16da5da4dcb838e41",
    },
    Identity {
        id: "skyreach_manta",
        name: "Skyreach Manta",
        cost: "{5}",
        mana_value: 5,
        types: &["Artifact", "Creature", "Fish"],
        power: Some(0),
        toughness: Some(0),
        fingerprint: "ffaba7e6cc99dec95b8531ea83d6095b1bbf4adf10737e90c9ffb7657d1bf6bc",
    },
    Identity {
        id: "sphinx_of_new_prahv",
        name: "Sphinx of New Prahv",
        cost: "{W}{W}{U}{U}",
        mana_value: 4,
        types: &["Creature", "Sphinx"],
        power: Some(4),
        toughness: Some(3),
        fingerprint: "afcdeb64a4cd59ec0c46a69276edb772f02085db9678bbacf92206fe65ff7494",
    },
];

#[test]
fn q134_batch_identity_matches_the_pinned_bulk() {
    for expected in CARDS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}: name", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
        let card = face(expected.id);
        assert_eq!(
            card.face_id.as_str(),
            expected.id,
            "{}: face id",
            expected.id
        );
        assert_eq!(
            card.mana_cost,
            cost(expected.cost),
            "{}: printed mana cost",
            expected.id
        );
        assert_eq!(
            card.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        let types: Vec<&str> = card.types.iter().map(String::as_str).collect();
        assert_eq!(types, expected.types, "{}: printed types", expected.id);
        assert!(card.supertypes.is_empty(), "{}: no supertypes", expected.id);
        assert_eq!(card.power, expected.power, "{}: printed power", expected.id);
        assert_eq!(
            card.toughness, expected.toughness,
            "{}: printed toughness",
            expected.id
        );
    }
}

#[test]
fn q134_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(row[2], expected.id, "{}: fingerprint face id", expected.id);
        assert_eq!(
            row[3], expected.name,
            "{}: fingerprint face name",
            expected.id
        );
        assert_eq!(
            row[4], expected.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}

#[test]
fn q134_etb_triggers_match_the_printed_entries() {
    let carrier = face("maggot_carrier");
    let [carrier_trigger] = carrier.triggered_abilities.as_slice() else {
        panic!("Maggot Carrier: one printed triggered ability");
    };
    assert_eq!(
        carrier_trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(matches!(
        carrier_trigger.effect.as_slice(),
        [SpellEffectKind::LoseLife {
            amount: LifeAmount::Fixed(1),
            who: PlayerRecipient::EachPlayer,
        }]
    ));

    let pirates = face("prosperous_pirates");
    let [pirates_trigger] = pirates.triggered_abilities.as_slice() else {
        panic!("Prosperous Pirates: one printed triggered ability");
    };
    assert!(matches!(
        pirates_trigger.effect.as_slice(),
        [SpellEffectKind::CreateTokens {
            token,
            count: Amount::Fixed(2),
            ..
        }] if token == "treasure"
    ));

    let thief = face("jewel_thief");
    assert_eq!(thief.keywords, [Keyword::Vigilance, Keyword::Trample]);
    let [thief_trigger] = thief.triggered_abilities.as_slice() else {
        panic!("Jewel Thief: one printed triggered ability");
    };
    assert!(matches!(
        thief_trigger.effect.as_slice(),
        [SpellEffectKind::CreateTokens {
            token,
            count: Amount::Fixed(1),
            ..
        }] if token == "treasure"
    ));

    let mechan = face("interceptor_mechan");
    assert_eq!(mechan.keywords, [Keyword::Flying]);
    let [etb, void] = mechan.triggered_abilities.as_slice() else {
        panic!("Interceptor Mechan: two printed triggered abilities");
    };
    assert_eq!(etb.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        etb.effect.as_slice(),
        [SpellEffectKind::MoveGraveyardCards {
            destination: GraveyardDestination::Hand,
            ..
        }]
    ));
    assert!(matches!(
        void.trigger,
        TriggerCondition::AtBeginningOfEndStep { .. }
    ));
    assert_eq!(void.intervening_if, Some(GameCondition::Void));
    assert!(matches!(
        void.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: tricerules_cards::primitives::CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }]
    ));
}

#[test]
fn q134_draw_discard_matches_the_printed_instructions() {
    let bugle = face("daily_bugle_newspaper");
    let [bugle_activation] = bugle.activated_abilities.as_slice() else {
        panic!("Daily Bugle Newspaper: one printed activated ability");
    };
    assert_eq!(
        bugle_activation.costs,
        [AbilityCost::Mana(cost("{2}")), AbilityCost::Tap]
    );
    assert!(matches!(
        bugle_activation.effect.as_slice(),
        [
            SpellEffectKind::Draw {
                who: PlayerRecipient::Controller,
                count: Amount::Fixed(1),
            },
            SpellEffectKind::Discard {
                who: PlayerRecipient::Controller,
                quantity: DiscardQuantity::Exact(1),
            },
            SpellEffectKind::CreateTokens {
                token,
                who: PlayerRecipient::Controller,
                count: Amount::Fixed(1),
                ..
            }
        ] if token == "treasure"
    ));

    let wager = face("dangerous_wager");
    assert!(matches!(
        wager.spell_effect.as_slice(),
        [
            SpellEffectKind::Discard {
                who: PlayerRecipient::Controller,
                quantity: DiscardQuantity::All,
            },
            SpellEffectKind::Draw {
                who: PlayerRecipient::Controller,
                count: Amount::Fixed(2),
            }
        ]
    ));

    let meditation = face("mystic_meditation");
    assert!(matches!(
        meditation.spell_effect.as_slice(),
        [
            SpellEffectKind::Draw {
                who: PlayerRecipient::Controller,
                count: Amount::Fixed(3),
            },
            SpellEffectKind::Discard {
                who: PlayerRecipient::Controller,
                quantity: DiscardQuantity::UnlessOne { count: 2, .. },
                ..
            }
        ]
    ));

    let goblin = face("rummaging_goblin");
    assert!(
        goblin.keywords.is_empty(),
        "Rummaging Goblin has no printed keyword (the Mad Prophet analogue's haste is absent)"
    );
    let [goblin_activation] = goblin.activated_abilities.as_slice() else {
        panic!("Rummaging Goblin: one printed activated ability");
    };
    assert_eq!(
        goblin_activation.costs,
        [AbilityCost::Tap, AbilityCost::Discard]
    );
    assert!(matches!(
        goblin_activation.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    ));
}

fn assert_team_pump(face: &CardFace, expected_cost: &str, id: &str) {
    let [activation] = face.activated_abilities.as_slice() else {
        panic!("{id}: one printed activated ability");
    };
    assert_eq!(
        activation.costs,
        [AbilityCost::Mana(cost(expected_cost))],
        "{id}: exact printed activation cost"
    );
    let [SpellEffectKind::PumpAll {
        filter,
        power: 1,
        toughness: 1,
        ..
    }] = activation.effect.as_slice()
    else {
        panic!(
            "{id}: expected a +1/+1 team pump, got {:?}",
            activation.effect
        );
    };
    assert_eq!(
        filter.controller,
        Some(tricerules_cards::primitives::CreatureScopeController::YouControl),
        "{id}: creatures you control"
    );
}

#[test]
fn q134_flying_riders_match_the_printed_keywords_and_riders() {
    let paratrooper = face("ambush_paratrooper");
    assert_eq!(
        paratrooper.keywords,
        [Keyword::Flash, Keyword::Flying],
        "Ambush Paratrooper: printed keyword order"
    );
    assert_team_pump(paratrooper, "{5}", "ambush_paratrooper");

    let pegasus = face("shatterwing_pegasus");
    assert_eq!(pegasus.keywords, [Keyword::Flying]);
    assert_team_pump(pegasus, "{4}{W}", "shatterwing_pegasus");

    let manta = face("skyreach_manta");
    assert_eq!(manta.keywords, [Keyword::Flying]);
    let [manta_static] = manta.static_abilities.as_slice() else {
        panic!("Skyreach Manta: one printed static ability");
    };
    assert!(matches!(
        &manta_static.definition,
        StaticAbilityDef::EntersWithCounters {
            counter: tricerules_cards::primitives::CounterKind::PlusOnePlusOne,
            amount: Amount::Count(CountExpression::ManaColorsSpentToCast),
            ..
        }
    ));

    let sphinx = face("sphinx_of_new_prahv");
    assert_eq!(sphinx.keywords, [Keyword::Flying, Keyword::Vigilance]);
    let [sphinx_static] = sphinx.static_abilities.as_slice() else {
        panic!("Sphinx of New Prahv: one printed static ability");
    };
    assert!(matches!(
        &sphinx_static.definition,
        StaticAbilityDef::TargetingCostIncrease {
            protected: TargetingCostProtected::Source,
            actors: RelativePlayerSet::Opponents,
            actions: TargetingCostAction::Spells,
            amount: 2,
        }
    ));
}
