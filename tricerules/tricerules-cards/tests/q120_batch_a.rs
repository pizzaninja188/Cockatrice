#![allow(unused_imports)]
//! Registry conformance for the queue-v120 three-family batch:
//!
//! * `q120-01-trample-riders`: Excavation Mole, Grizzly Ghoul, Mounted Dreadknight,
//!   Munitions Enthusiast, Siege Rhino, Siegebreaker Giant;
//! * `q120-02-flying-riders`: Advanced Hoverguard, Bloodied Ghost, Foundry Screecher,
//!   Helionaut, Oneirophage, Windborn Muse;
//! * `q120-03-etb-discard`: Fugitive Listener, Mardu Skullhunter, Rank Rat, Ravenous Rats.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. Expectations never derive from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, AttackTaxDefender, CastTriggerPlayer, CombatRestrictionScope,
    ConditionPlayerSet, CounterKind, DiscardQuantity, EffectSubject, EntersTappedAffected,
    GameCondition, HandCardAction, Keyword, LifeChangeKind, PlayerPredicate, PlayerQuantifier,
    PlayerRecipient, RelativePlayerSet, SpellEffectKind, StaticAbilityDef, TargetKind,
    TriggerCondition,
};
use tricerules_cards::{registry, AbilityPresentation, CardFace, Layout, ManaCost};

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

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

struct Identity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    supertypes: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "excavation_mole",
        face_id: "excavation_mole",
        name: "Excavation Mole",
        cost: "{2}{G}",
        mana_value: 3,
        types: &["Creature", "Mole"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "58da4094d47dc49a8f2649d8ae24c259060dc79c862883a417cf2d884939eb06",
    },
    Identity {
        id: "grizzly_ghoul",
        face_id: "grizzly_ghoul",
        name: "Grizzly Ghoul",
        cost: "{2}{B}{G}",
        mana_value: 4,
        types: &["Creature", "Zombie", "Bear"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(3),
        fingerprint: "879ef4d9eef11606de3b97bfdbd079a9717d3a5679d5f7496036e826f71934fc",
    },
    Identity {
        id: "mounted_dreadknight",
        face_id: "mounted_dreadknight",
        name: "Mounted Dreadknight",
        cost: "{4}{R}",
        mana_value: 5,
        types: &["Creature", "Vampire", "Knight"],
        supertypes: &[],
        power: Some(5),
        toughness: Some(4),
        fingerprint: "ab3a515af1166ecbcaad5b01a0bd1eaec15f634c7e32c9f93b544357815c274c",
    },
    Identity {
        id: "munitions_enthusiast",
        face_id: "munitions_enthusiast",
        name: "Munitions Enthusiast",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Creature", "Klingon", "Warrior"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "3e65d7c8d6f544e68befc0efdaacba47e02c682c9ab60c570cfe3d3fd35a8144",
    },
    Identity {
        id: "siege_rhino",
        face_id: "siege_rhino",
        name: "Siege Rhino",
        cost: "{1}{W}{B}{G}",
        mana_value: 4,
        types: &["Creature", "Rhino"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(5),
        fingerprint: "3d27d43b613cc6de5044c71a76cb745bd1fe430ded2623f09a34f49f8262e023",
    },
    Identity {
        id: "siegebreaker_giant",
        face_id: "siegebreaker_giant",
        name: "Siegebreaker Giant",
        cost: "{3}{R}{R}",
        mana_value: 5,
        types: &["Creature", "Giant", "Warrior"],
        supertypes: &[],
        power: Some(6),
        toughness: Some(3),
        fingerprint: "7b0a62135591be6098c19806b374516bcceb8bdd96252ffbc0fa6f61028be4f5",
    },
    Identity {
        id: "advanced_hoverguard",
        face_id: "advanced_hoverguard",
        name: "Advanced Hoverguard",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Creature", "Drone"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "a67edc027139617c3ec28a46eff915398b20cf41ee1b967ed6cae2dfcd470d68",
    },
    Identity {
        id: "bloodied_ghost",
        face_id: "bloodied_ghost",
        name: "Bloodied Ghost",
        cost: "{1}{W/B}{W/B}",
        mana_value: 3,
        types: &["Creature", "Spirit"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "f8daa64e10e5ecca938cd1071bf7bf7fc17780901918a0bd2c1755568a0cdf2f",
    },
    Identity {
        id: "foundry_screecher",
        face_id: "foundry_screecher",
        name: "Foundry Screecher",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Creature", "Bat"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "5561c176f801062b561b5d795f823878430e0e7cddc76fa65754f11e0faf3306",
    },
    Identity {
        id: "helionaut",
        face_id: "helionaut",
        name: "Helionaut",
        cost: "{2}{W}",
        mana_value: 3,
        types: &["Creature", "Human", "Soldier"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(2),
        fingerprint: "4c7fa3616a80c5aa1e7e15ae645e5f8041a3b8abc1b6bd4a800f812cbe594f71",
    },
    Identity {
        id: "oneirophage",
        face_id: "oneirophage",
        name: "Oneirophage",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Creature", "Squid", "Illusion"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(2),
        fingerprint: "acdb4901eae720bef9fddbfa16bfc222fa0079df6e554f411226e9131157a423",
    },
    Identity {
        id: "windborn_muse",
        face_id: "windborn_muse",
        name: "Windborn Muse",
        cost: "{3}{W}",
        mana_value: 4,
        types: &["Creature", "Spirit"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "ce9412d9654c71be17b94c736e3e57166733a171d89291e78b10748044a06cd2",
    },
    Identity {
        id: "fugitive_listener",
        face_id: "fugitive_listener",
        name: "Fugitive Listener",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Creature", "El-Aurian", "Scout"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(1),
        fingerprint: "1edbdf1b4ab3281eebc31f2ed8f502a928a7ddffa90a0131ae4506a85dca5f64",
    },
    Identity {
        id: "mardu_skullhunter",
        face_id: "mardu_skullhunter",
        name: "Mardu Skullhunter",
        cost: "{1}{B}",
        mana_value: 2,
        types: &["Creature", "Human", "Warrior"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "bae251b7b99e775b230ae4efa6c62492faded89e8ec6aaad24b024ec32d3e7ce",
    },
    Identity {
        id: "rank_rat",
        face_id: "rank_rat",
        name: "Rank Rat",
        cost: "{1}{B}",
        mana_value: 2,
        types: &["Creature", "Zombie", "Rat"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "1edbdf1b4ab3281eebc31f2ed8f502a928a7ddffa90a0131ae4506a85dca5f64",
    },
    Identity {
        id: "ravenous_rats",
        face_id: "ravenous_rats",
        name: "Ravenous Rats",
        cost: "{1}{B}",
        mana_value: 2,
        types: &["Creature", "Rat"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "213f1c9a42ab56d9f3ce2301b78ac5887964ebdeb4f9c3270afa558d305f0036",
    },
];

#[test]
fn q120_batch_identity_and_mana_values_match_the_pinned_bulk() {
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
            expected.face_id,
            "{}: face id",
            expected.id
        );
        assert_eq!(
            card.mana_cost,
            ManaCost::parse(expected.cost).expect("printed cost"),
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
        let supertypes: Vec<&str> = card.supertypes.iter().map(String::as_str).collect();
        assert_eq!(
            supertypes, expected.supertypes,
            "{}: printed supertypes",
            expected.id
        );
        assert_eq!(card.power, expected.power, "{}: printed power", expected.id);
        assert_eq!(
            card.toughness, expected.toughness,
            "{}: printed toughness",
            expected.id
        );
    }
}

#[test]
fn q120_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(
            row[2], expected.face_id,
            "{}: fingerprint face id",
            expected.id
        );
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
fn q120_trample_cards_map_the_shared_keyword_and_one_rider() {
    for id in [
        "excavation_mole",
        "grizzly_ghoul",
        "mounted_dreadknight",
        "munitions_enthusiast",
        "siege_rhino",
        "siegebreaker_giant",
    ] {
        let card = face(id);
        assert_eq!(
            card.keywords,
            vec![Keyword::Trample],
            "{id}: printed Trample"
        );
        assert!(card.spell_effect.is_empty(), "{id}: no spell effect");
    }

    for (id, static_count, triggered_count, activated_count) in [
        ("excavation_mole", 0, 1, 0),
        ("grizzly_ghoul", 1, 0, 0),
        ("mounted_dreadknight", 1, 0, 0),
        ("munitions_enthusiast", 0, 1, 0),
        ("siege_rhino", 0, 1, 0),
        ("siegebreaker_giant", 0, 0, 1),
    ] {
        let card = face(id);
        assert_eq!(card.static_abilities.len(), static_count, "{id}: statics");
        assert_eq!(
            card.triggered_abilities.len(),
            triggered_count,
            "{id}: triggers"
        );
        assert_eq!(
            card.activated_abilities.len(),
            activated_count,
            "{id}: activated abilities"
        );
    }

    let mole = &face("excavation_mole").triggered_abilities[0];
    assert_eq!(mole.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        mole.effect.as_slice(),
        [SpellEffectKind::Mill {
            count: Amount::Fixed(3),
            ..
        }]
    ));

    let ghoul = &face("grizzly_ghoul").static_abilities[0];
    assert!(matches!(
        &ghoul.definition,
        StaticAbilityDef::EntersWithCounters {
            counter: CounterKind::PlusOnePlusOne,
            amount: Amount::Count(
                tricerules_cards::primitives::CountExpression::CreatureDeathsThisTurn
            ),
            ..
        }
    ));

    let knight = &face("mounted_dreadknight").static_abilities[0];
    assert!(matches!(
        &knight.definition,
        StaticAbilityDef::EntersWithCounters {
            counter: CounterKind::PlusOnePlusOne,
            amount: Amount::Conditional {
                condition: GameCondition::ForPlayers {
                    players: ConditionPlayerSet::Relative(RelativePlayerSet::Opponents),
                    quantifier: PlayerQuantifier::Any,
                    predicate: PlayerPredicate::LifeChangedThisTurn {
                        change: LifeChangeKind::Loss,
                    },
                },
                when_true: 1,
                otherwise: 0,
            },
            ..
        }
    ));

    let enthusiast = &face("munitions_enthusiast").triggered_abilities[0];
    assert_eq!(enthusiast.trigger, TriggerCondition::WhenSelfDies);
    assert!(matches!(
        enthusiast.effect.as_slice(),
        [SpellEffectKind::DamageTarget { amount: Amount::Fixed(1), target }]
            if target.kind == TargetKind::AnyTarget
    ));

    let rhino = &face("siege_rhino").triggered_abilities[0];
    assert_eq!(rhino.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        rhino.effect.as_slice(),
        [
            SpellEffectKind::LoseLife {
                amount: tricerules_cards::primitives::LifeAmount::Fixed(3),
                who: PlayerRecipient::EachOpponent,
            },
            SpellEffectKind::GainLife {
                amount: Amount::Fixed(3),
                ..
            }
        ]
    ));

    let giant = &face("siegebreaker_giant").activated_abilities[0];
    assert_eq!(
        giant.costs,
        [AbilityCost::Mana(ManaCost::parse("{3}{R}").unwrap())]
    );
    assert!(matches!(
        giant.effect.as_slice(),
        [SpellEffectKind::ApplyCombatRestriction {
            scope: CombatRestrictionScope::Chosen(filter),
            restriction,
        }] if filter.kind == TargetKind::Creature && restriction.cant_block
    ));
    let targeting = giant.targeting.as_ref().expect("single target group");
    assert_eq!(targeting.groups.len(), 1, "exactly one target group");
    assert_eq!(
        (targeting.groups[0].min, targeting.groups[0].max),
        (1, 1),
        "one required creature target"
    );
    assert_eq!(targeting.groups[0].effect_indices, vec![0]);
    assert_eq!(
        giant.presentation,
        AbilityPresentation::OracleLines(vec![2]),
        "the activation presents Oracle line 2"
    );
}

#[test]
fn q120_flying_cards_map_the_shared_keyword_and_one_rider() {
    for id in [
        "advanced_hoverguard",
        "bloodied_ghost",
        "foundry_screecher",
        "helionaut",
        "oneirophage",
        "windborn_muse",
    ] {
        let card = face(id);
        assert_eq!(card.keywords, vec![Keyword::Flying], "{id}: printed Flying");
        assert!(card.spell_effect.is_empty(), "{id}: no spell effect");
    }

    let hoverguard = &face("advanced_hoverguard").activated_abilities[0];
    assert_eq!(
        hoverguard.costs,
        [AbilityCost::Mana(ManaCost::parse("{U}").unwrap())]
    );
    assert!(matches!(
        hoverguard.effect.as_slice(),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords,
        }] if keywords == &vec![Keyword::Shroud]
    ));

    let ghost = &face("bloodied_ghost").static_abilities[0];
    assert!(matches!(
        &ghost.definition,
        StaticAbilityDef::EntersWithCounters {
            counter: CounterKind::MinusOneMinusOne,
            amount: Amount::Fixed(1),
            ..
        }
    ));

    let screecher = &face("foundry_screecher").static_abilities[0];
    assert!(matches!(
        &screecher.definition,
        StaticAbilityDef::ConditionalSelfModifier {
            condition: GameCondition::Quantity { min: Some(1), .. },
            delta_power: 1,
            ..
        }
    ));

    let phage = &face("oneirophage").triggered_abilities[0];
    assert!(matches!(
        phage.trigger,
        TriggerCondition::WheneverPlayerDrawsCard {
            drawer: CastTriggerPlayer::Controller,
        }
    ));
    assert!(matches!(
        phage.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }]
    ));

    let helionaut = &face("helionaut").activated_abilities[0];
    assert_eq!(
        helionaut.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{1}").unwrap()),
            AbilityCost::Tap
        ]
    );
    let [SpellEffectKind::ProduceMana { options, .. }] = helionaut.effect.as_slice() else {
        panic!("helionaut: one mana instruction");
    };
    let colors: Vec<(u32, u32, u32, u32, u32)> = options
        .iter()
        .map(|option| (option.w, option.u, option.b, option.r, option.g))
        .collect();
    assert_eq!(
        colors,
        vec![
            (1, 0, 0, 0, 0),
            (0, 1, 0, 0, 0),
            (0, 0, 1, 0, 0),
            (0, 0, 0, 1, 0),
            (0, 0, 0, 0, 1),
        ],
        "exactly the five distinct single-color options"
    );

    let muse = &face("windborn_muse").static_abilities[0];
    assert!(matches!(
        &muse.definition,
        StaticAbilityDef::AttackTax {
            generic_per_attacker: 2,
            defender: AttackTaxDefender::ControllerPlayer,
        }
    ));
}

#[test]
fn q120_entry_discard_cards_map_their_printed_player_scope() {
    for id in ["fugitive_listener", "rank_rat"] {
        let card = face(id);
        assert!(card.keywords.is_empty(), "{id}: no printed keyword");
        let rider = &card.triggered_abilities[0];
        assert_eq!(rider.trigger, TriggerCondition::WhenSelfEntersBattlefield);
        assert!(matches!(
            rider.effect.as_slice(),
            [SpellEffectKind::Discard {
                who: PlayerRecipient::EachOpponent,
                quantity: DiscardQuantity::Exact(1),
            }]
        ));
    }

    let rats = &face("ravenous_rats").triggered_abilities[0];
    assert_eq!(rats.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        rats.effect.as_slice(),
        [SpellEffectKind::ChooseHandCards {
            action: HandCardAction::Discard,
            count: 1,
            target,
            ..
        }] if target.kind == TargetKind::OpponentPlayer
    ));
    assert_eq!(
        rats.targeting.as_ref().expect("target group").groups[0].min,
        1
    );

    let skullhunter = &face("mardu_skullhunter");
    let enters_tapped = &skullhunter.static_abilities[0];
    assert!(matches!(
        &enters_tapped.definition,
        StaticAbilityDef::EntersTapped {
            affected: EntersTappedAffected::Self_,
            condition: None,
            ..
        }
    ));
    let raid = &skullhunter.triggered_abilities[0];
    assert_eq!(raid.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        raid.intervening_if,
        Some(GameCondition::ForPlayers {
            players: ConditionPlayerSet::Relative(RelativePlayerSet::Controller),
            quantifier: PlayerQuantifier::Any,
            predicate: PlayerPredicate::AttackedThisTurn,
        })
    ));
    assert!(matches!(
        raid.effect.as_slice(),
        [SpellEffectKind::ChooseHandCards {
            action: HandCardAction::Discard,
            count: 1,
            target,
            ..
        }] if target.kind == TargetKind::OpponentPlayer
    ));
}
