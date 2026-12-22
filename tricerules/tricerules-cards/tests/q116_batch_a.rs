#![allow(unused_imports)]
//! Registry conformance for the queue-v116 three-family batch:
//!
//! * `q116-01-dies-trigger-riders`: Junk Diver, Workshop Assistant, Byway Courier,
//!   Filigree Crawler, Runed Servitor;
//! * `q116-02-independent-pump-instances`: Bounty of Might, Seeds of Strength, Martial Glory,
//!   Wicked Reward;
//! * `q116-03-artifact-entry-draw`: Arcum's Astrolabe, Golden Egg, Spare Supplies.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. Expectations never derive from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CounterKind, EffectSubject, InstructionKind, PlayerRecipient,
    SpellEffectKind, StaticAbilityDef, TargetController, TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, AbilityPresentation, CardFace, Keyword, Layout, ManaCost};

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
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "junk_diver",
        face_id: "junk_diver",
        name: "Junk Diver",
        cost: "{3}",
        mana_value: 3,
        types: &["Artifact", "Creature", "Bird"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "439a7dbebe5cf7a36f092865c6d4f709667c65e2601fcd17479b09ea86291427",
    },
    Identity {
        id: "workshop_assistant",
        face_id: "workshop_assistant",
        name: "Workshop Assistant",
        cost: "{3}",
        mana_value: 3,
        types: &["Artifact", "Creature", "Construct"],
        power: Some(1),
        toughness: Some(2),
        fingerprint: "f3cba3b942515c839aa0d1826f9fab8f5a8043da437e8b2f72340cd1bb612866",
    },
    Identity {
        id: "byway_courier",
        face_id: "byway_courier",
        name: "Byway Courier",
        cost: "{2}{G}",
        mana_value: 3,
        types: &["Creature", "Human", "Scout"],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "3bdb36c03b9eccf0b26d710e8772859cbc50726af7e32bc0a0c72f5076d03ec1",
    },
    Identity {
        id: "filigree_crawler",
        face_id: "filigree_crawler",
        name: "Filigree Crawler",
        cost: "{4}",
        mana_value: 4,
        types: &["Artifact", "Creature", "Insect"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "a09fc9bfe6e78b5908e2d436a08d3c6dc983247797f9ee076e2996184d432a31",
    },
    Identity {
        id: "runed_servitor",
        face_id: "runed_servitor",
        name: "Runed Servitor",
        cost: "{2}",
        mana_value: 2,
        types: &["Artifact", "Creature", "Construct"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "a29fc203943e776a82252d364c65caf3128537277b92ae13935c03f4d000ed38",
    },
    Identity {
        id: "bounty_of_might",
        face_id: "bounty_of_might",
        name: "Bounty of Might",
        cost: "{4}{G}{G}",
        mana_value: 6,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "c581ed604a0504901e8a09c5b52618bd1ea6c85ce6b47750fbb8b578582678f5",
    },
    Identity {
        id: "seeds_of_strength",
        face_id: "seeds_of_strength",
        name: "Seeds of Strength",
        cost: "{G}{W}",
        mana_value: 2,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "b288ea68958eda2c37107e0f1b101563e520993be890045bf92ac50dae1a31a0",
    },
    Identity {
        id: "martial_glory",
        face_id: "martial_glory",
        name: "Martial Glory",
        cost: "{R}{W}",
        mana_value: 2,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "83f0750487c117dba132de66084f86bbaea2ac9ebebc1fc6811da72d2aef804b",
    },
    Identity {
        id: "wicked_reward",
        face_id: "wicked_reward",
        name: "Wicked Reward",
        cost: "{1}{B}",
        mana_value: 2,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "98229179d59710339df2d5d2556bce5a98c440662a15735cf7aa6fd1e933096b",
    },
    Identity {
        id: "arcums_astrolabe",
        face_id: "arcums_astrolabe",
        name: "Arcum's Astrolabe",
        cost: "{S}",
        mana_value: 1,
        types: &["Artifact"],
        power: None,
        toughness: None,
        fingerprint: "f568014021acfe53990ac1a642bc96c60e1241c9365b6ca84e1cdbab66c63eec",
    },
    Identity {
        id: "golden_egg",
        face_id: "golden_egg",
        name: "Golden Egg",
        cost: "{2}",
        mana_value: 2,
        types: &["Artifact", "Food"],
        power: None,
        toughness: None,
        fingerprint: "64be2688c702e0797d666b15241b0e9d819a843ab1a2c4c9c04e937183baf9ad",
    },
    Identity {
        id: "spare_supplies",
        face_id: "spare_supplies",
        name: "Spare Supplies",
        cost: "{2}",
        mana_value: 2,
        types: &["Artifact"],
        power: None,
        toughness: None,
        fingerprint: "480d72358f416533758c3d0642a3cc644bddeefbac3b39f977851289f2b5fd1b",
    },
];

#[test]
fn q116_batch_identities_and_mana_values_match_the_pinned_bulk() {
    for expected in CARDS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}: name", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: registry id equals slugify(name)",
            expected.id
        );
        let f = face(expected.id);
        assert_eq!(
            f.face_id.as_str(),
            expected.face_id,
            "{}: face",
            expected.id
        );
        assert_eq!(f.name, expected.name, "{}: face name", expected.id);
        assert_eq!(
            f.mana_cost.to_string(),
            expected.cost,
            "{}: printed cost",
            expected.id
        );
        assert_eq!(
            f.mana_cost.mana_value(),
            expected.mana_value,
            "{}: mana value",
            expected.id
        );
        assert_eq!(f.types, expected.types, "{}: types", expected.id);
        assert_eq!(f.power, expected.power, "{}: power", expected.id);
        assert_eq!(
            f.toughness, expected.toughness,
            "{}: toughness",
            expected.id
        );
        assert!(
            f.characteristic_defining_abilities.is_empty(),
            "{}: no CDA",
            expected.id
        );
    }
}

fn dies_trigger(id: &str) -> &'static tricerules_cards::TriggeredAbilityDef {
    let f = face(id);
    let [ability] = f.triggered_abilities.as_slice() else {
        panic!("{id}: exactly one triggered ability");
    };
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfDies, "{id}");
    ability
}

#[test]
fn q116_dies_maps_the_shared_trigger_and_each_printed_rider() {
    // Junk Diver: printed Flying plus the source-excluding artifact return.
    let diver = face("junk_diver");
    assert_eq!(diver.keywords, [Keyword::Flying]);
    let trigger = dies_trigger("junk_diver");
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let [SpellEffectKind::MoveGraveyardCards {
        filter,
        destination,
        ..
    }] = trigger.effect.as_slice()
    else {
        panic!("junk_diver: one graveyard move");
    };
    assert_eq!(
        filter.card.as_ref().and_then(|c| c.card_type),
        Some(tricerules_cards::primitives::CardTypeFilter::Artifact)
    );
    assert!(filter
        .excluded_objects
        .contains(&tricerules_cards::primitives::TargetObjectExclusion::Source));
    assert_eq!(
        destination,
        &tricerules_cards::primitives::GraveyardDestination::Hand
    );
    let targeting = trigger.targeting.as_ref().expect("junk_diver: target");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
    assert_eq!(targeting.groups[0].effect_indices, [0]);

    // Workshop Assistant: the same return with no keyword line.
    let assistant = face("workshop_assistant");
    assert!(assistant.keywords.is_empty());
    let trigger = dies_trigger("workshop_assistant");
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::MoveGraveyardCards { .. }]
    ));
    assert!(trigger.targeting.is_some());

    // Byway Courier: investigate under the trigger's controller, untargeted.
    let courier = face("byway_courier");
    assert!(courier.keywords.is_empty());
    let trigger = dies_trigger("byway_courier");
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::Investigate {
            count: Amount::Fixed(1),
            ..
        }]
    ));
    assert!(trigger.targeting.is_none());

    // Filigree Crawler: one printed Thopter token, untargeted.
    let crawler = face("filigree_crawler");
    assert!(crawler.keywords.is_empty());
    let trigger = dies_trigger("filigree_crawler");
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::CreateTokens { token, count: Amount::Fixed(1), .. }]
            if token == "thopter_c_1_1_flying"
    ));
    assert!(trigger.targeting.is_none());

    // Runed Servitor: each player draws exactly one, untargeted.
    let servitor = face("runed_servitor");
    assert!(servitor.keywords.is_empty());
    let trigger = dies_trigger("runed_servitor");
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::EachPlayer,
            count: Amount::Fixed(1),
        }]
    ));
    assert!(trigger.targeting.is_none());
}

fn pump_target(effect: &SpellEffectKind) -> (i32, i32) {
    let SpellEffectKind::PumpTarget {
        power,
        toughness,
        subject: EffectSubject::Chosen(filter),
        ..
    } = effect
    else {
        panic!("expected a chosen-creature pump");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    (*power, *toughness)
}

#[test]
fn q116_pump_maps_one_independent_target_group_per_printed_instance() {
    // Bounty of Might: three +3/+3 instances.
    let bounty = face("bounty_of_might");
    assert_eq!(bounty.spell_effect.len(), 3);
    for effect in &bounty.spell_effect {
        assert_eq!(pump_target(effect), (3, 3));
    }
    let targeting = bounty.targeting.as_ref().expect("bounty: targets");
    assert_eq!(targeting.groups.len(), 3);
    for (index, group) in targeting.groups.iter().enumerate() {
        assert_eq!((group.min, group.max), (1, 1));
        assert_eq!(group.effect_indices, [index as u32]);
    }

    // Seeds of Strength: three +1/+1 instances.
    let seeds = face("seeds_of_strength");
    assert_eq!(seeds.spell_effect.len(), 3);
    for effect in &seeds.spell_effect {
        assert_eq!(pump_target(effect), (1, 1));
    }
    let targeting = seeds.targeting.as_ref().expect("seeds: targets");
    assert_eq!(targeting.groups.len(), 3);

    // Martial Glory: one +3/+0 and one +0/+3, each its own target.
    let martial = face("martial_glory");
    assert_eq!(martial.spell_effect.len(), 2);
    assert_eq!(pump_target(&martial.spell_effect[0]), (3, 0));
    assert_eq!(pump_target(&martial.spell_effect[1]), (0, 3));
    let targeting = martial.targeting.as_ref().expect("martial: targets");
    assert_eq!(targeting.groups.len(), 2);
    assert_eq!(targeting.groups[0].effect_indices, [0]);
    assert_eq!(targeting.groups[1].effect_indices, [1]);

    // Wicked Reward: mandatory additional creature sacrifice, then +4/+2.
    let reward = face("wicked_reward");
    assert_eq!(reward.spell_effect.len(), 1);
    assert_eq!(pump_target(&reward.spell_effect[0]), (4, 2));
    let [group] = reward.cast_cost_groups.as_slice() else {
        panic!("wicked_reward: one cast-cost group");
    };
    assert_eq!(group.min, 1);
    assert_eq!(
        group.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    let [option] = group.options.as_slice() else {
        panic!("wicked_reward: one payment option");
    };
    assert_eq!(
        option.presentation().clone(),
        tricerules_cards::ChoicePresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        option,
        tricerules_cards::primitives::CastCostOptionDef::SacrificePermanent { .. }
    ));
    let targeting = reward.targeting.as_ref().expect("reward: target");
    assert_eq!(targeting.groups.len(), 1);
}

fn etb_draw(id: &str, line: u16) -> &'static tricerules_cards::TriggeredAbilityDef {
    let f = face(id);
    let [ability] = f.triggered_abilities.as_slice() else {
        panic!("{id}: exactly one entry trigger");
    };
    assert_eq!(
        ability.trigger,
        TriggerCondition::WhenSelfEntersBattlefield,
        "{id}"
    );
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![line]),
        "{id}"
    );
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1)
        }]
    ));
    assert!(ability.targeting.is_none());
    ability
}

#[test]
fn q116_artifacts_map_the_shared_entry_draw_and_each_printed_rider() {
    // Arcum's Astrolabe: snow cost, entry draw, any-color mana ability.
    let astrolabe = face("arcums_astrolabe");
    assert_eq!(astrolabe.supertypes, ["Snow"]);
    assert_eq!(
        astrolabe.mana_cost,
        ManaCost::parse("{S}").expect("snow mana cost")
    );
    assert_eq!(astrolabe.mana_cost.mana_value(), 1);
    etb_draw("arcums_astrolabe", 2);
    let [mana] = astrolabe.activated_abilities.as_slice() else {
        panic!("arcums_astrolabe: one activated ability");
    };
    assert_eq!(mana.presentation, AbilityPresentation::OracleLines(vec![3]));
    assert_eq!(
        mana.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{1}").unwrap()),
            AbilityCost::Tap
        ]
    );
    assert!(matches!(
        mana.effect.as_slice(),
        [SpellEffectKind::ProduceMana { options, .. }] if options.len() == 5
    ));

    // Golden Egg: entry draw, sacrifice for any color, sacrifice for three life.
    let egg = face("golden_egg");
    assert_eq!(egg.types, ["Artifact", "Food"]);
    etb_draw("golden_egg", 1);
    let [mana, life] = egg.activated_abilities.as_slice() else {
        panic!("golden_egg: two activated abilities");
    };
    assert_eq!(
        mana.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{1}").unwrap()),
            AbilityCost::Tap,
            AbilityCost::SacrificeSelf
        ]
    );
    assert!(matches!(
        mana.effect.as_slice(),
        [SpellEffectKind::ProduceMana { options, .. }] if options.len() == 5
    ));
    assert_eq!(
        life.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{2}").unwrap()),
            AbilityCost::Tap,
            AbilityCost::SacrificeSelf
        ]
    );
    assert!(matches!(
        life.effect.as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Fixed(3),
            ..
        }]
    ));

    // Spare Supplies: entered tapped, entry draw, sacrifice to draw.
    let supplies = face("spare_supplies");
    etb_draw("spare_supplies", 2);
    let [static_ability] = supplies.static_abilities.as_slice() else {
        panic!("spare_supplies: one static ability");
    };
    assert!(matches!(
        static_ability.definition,
        StaticAbilityDef::EntersTapped { .. }
    ));
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    let [draw] = supplies.activated_abilities.as_slice() else {
        panic!("spare_supplies: one activated ability");
    };
    assert_eq!(
        draw.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{2}").unwrap()),
            AbilityCost::Tap,
            AbilityCost::SacrificeSelf
        ]
    );
    assert!(matches!(
        draw.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    ));
}

#[test]
fn q116_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(
            row[2], expected.face_id,
            "{}: fingerprint face",
            expected.id
        );
        assert_eq!(
            row[3], expected.name,
            "{}: fingerprint face name",
            expected.id
        );
        assert_eq!(
            row[4], expected.fingerprint,
            "{}: pinned Oracle fingerprint",
            expected.id
        );
    }
}
