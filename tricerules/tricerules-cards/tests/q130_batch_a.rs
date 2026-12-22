#![allow(unused_imports)]
//! Registry conformance for the queue-v130 three-family batch:
//!
//! * `q130-01-x-spells`: Death Wind, Stream of Life, Volcanic Geyser;
//! * `q130-02-counter-triggers`: Bloodbriar, Gixian Infiltrator, Celebrity Fencer,
//!   Guardian Kirin, Lat-Nam Adept, Thunder Drake, Lorescale Coatl;
//! * `q130-03-keyword-grants`: Glimmering Angel, Kavu Glider, Pseudodragon Familiar,
//!   War-Spike Changeling.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CardTypeFilter, CastTriggerPlayer, CounterKind, EffectSubject, Keyword,
    PermanentTypeFilter, PtScaleBasis, SpellEffectKind, TargetController, TargetKind,
    TriggerCondition,
};
use tricerules_cards::{
    registry, AbilitySourceZone, CardDefinition, CardFace, CharacteristicDefiningAbility, Layout,
    ManaCost,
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
        id: "death_wind",
        face_id: "death_wind",
        name: "Death Wind",
        cost: "{X}{B}",
        mana_value: 1,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "eccf958202ece0041dd7f0c66750c7a2100204fcd74a2d28a2c9dfd8212d0103",
    },
    Identity {
        id: "stream_of_life",
        face_id: "stream_of_life",
        name: "Stream of Life",
        cost: "{X}{G}",
        mana_value: 1,
        types: &["Sorcery"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "6f494f2ab8ac4f5b87276628af46117b7f69dfb898319688650c6a9867f8fb9c",
    },
    Identity {
        id: "volcanic_geyser",
        face_id: "volcanic_geyser",
        name: "Volcanic Geyser",
        cost: "{X}{R}{R}",
        mana_value: 2,
        types: &["Instant"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "50d469703d89c12c9250b57c9dbaa93db9060b164649b15b84b5f72f93cdbd2d",
    },
    Identity {
        id: "bloodbriar",
        face_id: "bloodbriar",
        name: "Bloodbriar",
        cost: "{2}{G}",
        mana_value: 3,
        types: &["Creature", "Plant", "Elemental"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "ba1e7d8ac8bfc7fd99feb1cdc227c570d9c4d338be6253f24db8dd28c4a34222",
    },
    Identity {
        id: "gixian_infiltrator",
        face_id: "gixian_infiltrator",
        name: "Gixian Infiltrator",
        cost: "{1}{B}",
        mana_value: 2,
        types: &["Creature", "Phyrexian", "Human"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "ba1e7d8ac8bfc7fd99feb1cdc227c570d9c4d338be6253f24db8dd28c4a34222",
    },
    Identity {
        id: "celebrity_fencer",
        face_id: "celebrity_fencer",
        name: "Celebrity Fencer",
        cost: "{3}{W}",
        mana_value: 4,
        types: &["Creature", "Elf", "Druid"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "184a1ebc68a7abdd1d0a7204cea2a7d11c48409d915e09f28f179268caabfc68",
    },
    Identity {
        id: "guardian_kirin",
        face_id: "guardian_kirin",
        name: "Guardian Kirin",
        cost: "{3}{W}",
        mana_value: 4,
        types: &["Creature", "Kirin"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "a945269e6b6e7554c61ac893829337d644e5b3be70560a017db1ded6a6d67a92",
    },
    Identity {
        id: "lat-nam_adept",
        face_id: "lat_nam_adept",
        name: "Lat-Nam Adept",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Creature", "Human", "Wizard"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "66bf9dacc76b1b4c87ee130fda391fddcc60dcb22e67fac4b26cfffe4987722d",
    },
    Identity {
        id: "thunder_drake",
        face_id: "thunder_drake",
        name: "Thunder Drake",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Creature", "Elemental", "Drake"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "9e9973cb92dfad8fe1e2b9a1e5fbee912f7a364171bc0579b12322e4c004aea1",
    },
    Identity {
        id: "lorescale_coatl",
        face_id: "lorescale_coatl",
        name: "Lorescale Coatl",
        cost: "{1}{G}{U}",
        mana_value: 3,
        types: &["Creature", "Snake"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "cb1f80aa9fcdf42801d88d3900c1f2f008c0a98fb6d28d14711043c1d58a66e6",
    },
    Identity {
        id: "glimmering_angel",
        face_id: "glimmering_angel",
        name: "Glimmering Angel",
        cost: "{3}{W}",
        mana_value: 4,
        types: &["Creature", "Angel"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "a67edc027139617c3ec28a46eff915398b20cf41ee1b967ed6cae2dfcd470d68",
    },
    Identity {
        id: "kavu_glider",
        face_id: "kavu_glider",
        name: "Kavu Glider",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Creature", "Kavu"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "05558e07b555f3a573971122039c4236d975a607bbe446dfaff9405b6b35163a",
    },
    Identity {
        id: "pseudodragon_familiar",
        face_id: "pseudodragon_familiar",
        name: "Pseudodragon Familiar",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Creature", "Dragon"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "d1d1de69d1bd93eaadd0a266718f3b81ddbb00240564954c0fe627e837a3e59f",
    },
    Identity {
        id: "war-spike_changeling",
        face_id: "war_spike_changeling",
        name: "War-Spike Changeling",
        cost: "{3}{R}",
        mana_value: 4,
        types: &["Creature", "Shapeshifter"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "2ca8805f597c32580842846ae824d199a70f5806875380e7570e5070c7f1a6de",
    },
];

#[test]
fn q130_batch_identity_matches_the_pinned_bulk() {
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
fn q130_batch_fingerprints_match_the_pinned_oracle_text() {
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
fn q130_x_spells_match_the_printed_x_amounts() {
    let death = face("death_wind");
    let [death_effect] = death.spell_effect.as_slice() else {
        panic!("Death Wind: one printed spell effect");
    };
    match death_effect {
        SpellEffectKind::PumpTarget {
            power,
            toughness,
            scale,
            subject,
        } => {
            assert_eq!((*power, *toughness), (0, 0));
            let EffectSubject::Chosen(filter) = subject else {
                panic!("Death Wind: the pump targets a chosen permanent");
            };
            assert_eq!(filter.kind, TargetKind::Creature);
            assert_eq!(filter.controller, TargetController::Any);
            let scale = scale.as_ref().expect("printed -X/-X scale");
            assert_eq!((scale.power_per_unit, scale.toughness_per_unit), (-1, -1));
            assert!(matches!(scale.basis, PtScaleBasis::Amount(Amount::X)));
        }
        other => panic!("unexpected Death Wind effect: {other:?}"),
    }

    let stream = face("stream_of_life");
    let [stream_effect] = stream.spell_effect.as_slice() else {
        panic!("Stream of Life: one printed spell effect");
    };
    match stream_effect {
        SpellEffectKind::TargetPlayerGainsLife { amount, target } => {
            assert_eq!(*amount, Amount::X);
            assert_eq!(target.kind, TargetKind::AnyPlayer);
        }
        other => panic!("unexpected Stream of Life effect: {other:?}"),
    }

    let geyser = face("volcanic_geyser");
    let [geyser_effect] = geyser.spell_effect.as_slice() else {
        panic!("Volcanic Geyser: one printed spell effect");
    };
    match geyser_effect {
        SpellEffectKind::DamageTarget { amount, target } => {
            assert_eq!(*amount, Amount::X);
            assert_eq!(target.kind, TargetKind::AnyTarget);
        }
        other => panic!("unexpected Volcanic Geyser effect: {other:?}"),
    }
}

fn assert_self_counter_trigger(
    id: &str,
    trigger: &TriggerCondition,
    expected: impl FnOnce(&TriggerCondition) -> bool,
    description: &str,
) {
    assert!(expected(trigger), "{id}: {description}");
    let card = face(id);
    let [ability] = card.triggered_abilities.as_slice() else {
        panic!("{id}: one printed triggered ability");
    };
    assert_eq!(&ability.trigger, trigger, "{id}: trigger identity");
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }]
    ));
}

#[test]
fn q130_counter_triggers_match_the_printed_events_and_effect() {
    let bloodbriar = face("bloodbriar");
    let [bloodbriar_trigger] = bloodbriar.triggered_abilities.as_slice() else {
        panic!("Bloodbriar: one printed trigger");
    };
    assert_self_counter_trigger(
        "bloodbriar",
        &bloodbriar_trigger.trigger,
        |trigger| {
            matches!(
                trigger,
                TriggerCondition::WheneverPlayerSacrificesPermanent {
                    player: CastTriggerPlayer::Controller,
                    filter,
                } if filter.exclude_source
                    && filter.permanent_type.is_none()
                    && filter.required_subtypes.is_empty()
            )
        },
        "the controller sacrifices another permanent of any type",
    );

    let gixian = face("gixian_infiltrator");
    let [gixian_trigger] = gixian.triggered_abilities.as_slice() else {
        panic!("Gixian Infiltrator: one printed trigger");
    };
    assert_self_counter_trigger(
        "gixian_infiltrator",
        &gixian_trigger.trigger,
        |trigger| {
            matches!(
                trigger,
                TriggerCondition::WheneverPlayerSacrificesPermanent {
                    player: CastTriggerPlayer::Controller,
                    filter,
                } if filter.exclude_source
                    && filter.permanent_type.is_none()
                    && filter.required_subtypes.is_empty()
            )
        },
        "the controller sacrifices another permanent of any type",
    );

    let fencer = face("celebrity_fencer");
    let [fencer_trigger] = fencer.triggered_abilities.as_slice() else {
        panic!("Celebrity Fencer: one printed trigger");
    };
    assert_self_counter_trigger(
        "celebrity_fencer",
        &fencer_trigger.trigger,
        |trigger| {
            matches!(
                trigger,
                TriggerCondition::WheneverPermanentEntersBattlefield {
                    controller: CastTriggerPlayer::Controller,
                    filter,
                    ..
                } if filter.permanent_type == Some(PermanentTypeFilter::Creature)
                    && filter.exclude_source
            )
        },
        "another creature you control enters",
    );

    let kirin = face("guardian_kirin");
    assert_eq!(kirin.keywords, [Keyword::Flying]);
    let [kirin_trigger] = kirin.triggered_abilities.as_slice() else {
        panic!("Guardian Kirin: one printed trigger");
    };
    assert_self_counter_trigger(
        "guardian_kirin",
        &kirin_trigger.trigger,
        |trigger| {
            matches!(
                trigger,
                TriggerCondition::WheneverCreatureDies {
                    controller: CastTriggerPlayer::Controller,
                    filter,
                } if filter.permanent_type == Some(PermanentTypeFilter::Creature)
                    && filter.exclude_source
            )
        },
        "another creature you control dies",
    );

    let lat_nam = face("lat-nam_adept");
    let [lat_nam_trigger] = lat_nam.triggered_abilities.as_slice() else {
        panic!("Lat-Nam Adept: one printed trigger");
    };
    assert_self_counter_trigger(
        "lat-nam_adept",
        &lat_nam_trigger.trigger,
        |trigger| {
            matches!(
                trigger,
                TriggerCondition::WheneverPlayerDrawsNthCard {
                    drawer: CastTriggerPlayer::Controller,
                    ordinal: 2,
                }
            )
        },
        "the controller draws their second card",
    );

    let drake = face("thunder_drake");
    assert_eq!(drake.keywords, [Keyword::Flying]);
    let [drake_trigger] = drake.triggered_abilities.as_slice() else {
        panic!("Thunder Drake: one printed trigger");
    };
    assert_self_counter_trigger(
        "thunder_drake",
        &drake_trigger.trigger,
        |trigger| {
            matches!(
                trigger,
                TriggerCondition::WheneverPlayerCastsSpell {
                    caster: CastTriggerPlayer::Controller,
                    ordinal: Some(2),
                    ..
                }
            )
        },
        "the controller casts their second spell",
    );

    let coatl = face("lorescale_coatl");
    let [coatl_trigger] = coatl.triggered_abilities.as_slice() else {
        panic!("Lorescale Coatl: one printed trigger");
    };
    assert_self_counter_trigger(
        "lorescale_coatl",
        &coatl_trigger.trigger,
        |trigger| {
            matches!(
                trigger,
                TriggerCondition::WheneverPlayerDrawsCard {
                    drawer: CastTriggerPlayer::Controller,
                }
            )
        },
        "the controller draws a card",
    );
}

#[test]
fn q130_keyword_grants_match_the_printed_activated_abilities() {
    let angel = face("glimmering_angel");
    assert_eq!(angel.keywords, [Keyword::Flying]);
    let [shroud] = angel.activated_abilities.as_slice() else {
        panic!("Glimmering Angel: one printed activated ability");
    };
    assert_eq!(shroud.costs, [AbilityCost::Mana(cost("{U}"))]);
    assert!(matches!(
        shroud.effect.as_slice(),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords,
        }] if keywords == &[Keyword::Shroud]
    ));

    let kavu = face("kavu_glider");
    assert_eq!(kavu.activated_abilities.len(), 2);
    let pump = &kavu.activated_abilities[0];
    assert_eq!(pump.costs, [AbilityCost::Mana(cost("{W}"))]);
    assert!(matches!(
        pump.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 0,
            toughness: 1,
            subject: EffectSubject::Source,
            ..
        }]
    ));
    let flying = &kavu.activated_abilities[1];
    assert_eq!(flying.costs, [AbilityCost::Mana(cost("{U}"))]);
    assert!(matches!(
        flying.effect.as_slice(),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords,
        }] if keywords == &[Keyword::Flying]
    ));

    let dragon = face("pseudodragon_familiar");
    assert_eq!(dragon.keywords, [Keyword::Flying]);
    let [grant] = dragon.activated_abilities.as_slice() else {
        panic!("Pseudodragon Familiar: one printed activated ability");
    };
    assert_eq!(grant.costs, [AbilityCost::Mana(cost("{2}{U}"))]);
    match grant.effect.as_slice() {
        [SpellEffectKind::GrantKeywords { subject, keywords }] => {
            assert_eq!(keywords, &[Keyword::Flying]);
            let EffectSubject::Chosen(filter) = subject else {
                panic!("Pseudodragon Familiar: the grant targets a creature");
            };
            assert_eq!(filter.kind, TargetKind::Creature);
        }
        other => panic!("unexpected Pseudodragon Familiar effect: {other:?}"),
    }
    let targeting = grant.targeting.as_ref().expect("printed target group");
    assert_eq!(targeting.groups.len(), 1);

    let changeling = face("war-spike_changeling");
    let [cda] = changeling.characteristic_defining_abilities.as_slice() else {
        panic!("War-Spike Changeling: one printed characteristic-defining ability");
    };
    assert_eq!(
        cda.definition,
        CharacteristicDefiningAbility::Changeling,
        "CR 702.73a"
    );
    let [first_strike] = changeling.activated_abilities.as_slice() else {
        panic!("War-Spike Changeling: one printed activated ability");
    };
    assert_eq!(first_strike.costs, [AbilityCost::Mana(cost("{R}"))]);
    assert!(matches!(
        first_strike.effect.as_slice(),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords,
        }] if keywords == &[Keyword::FirstStrike]
    ));
}
