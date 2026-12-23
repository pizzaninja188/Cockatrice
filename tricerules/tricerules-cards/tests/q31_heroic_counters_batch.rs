//! Registry conformance for the queue-v31 heroic counter cohort.
use tricerules_cards::primitives::{
    Amount, CastTriggerPlayer, EffectSubject, Keyword, SpellEffectKind, TargetingSourceFilter,
    TriggerCondition,
};
use tricerules_cards::{CounterKind, Layout};

struct Card {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    types: &'static [&'static str],
    body: (i32, i32),
    counters: u32,
    flying: bool,
}

const CARDS: &[Card] = &[
    Card {
        id: "lagonna-band_trailblazer",
        name: "Lagonna-Band Trailblazer",
        mana: "{W}",
        types: &["Creature", "Centaur", "Scout"],
        body: (0, 4),
        counters: 1,
        flying: false,
    },
    Card {
        id: "akroan_skyguard",
        name: "Akroan Skyguard",
        mana: "{1}{W}",
        types: &["Creature", "Human", "Soldier"],
        body: (1, 1),
        counters: 1,
        flying: true,
    },
    Card {
        id: "wingsteed_rider",
        name: "Wingsteed Rider",
        mana: "{1}{W}{W}",
        types: &["Creature", "Human", "Knight"],
        body: (2, 2),
        counters: 1,
        flying: true,
    },
    Card {
        id: "pheres-band_thunderhoof",
        name: "Pheres-Band Thunderhoof",
        mana: "{4}{G}",
        types: &["Creature", "Centaur", "Warrior"],
        body: (3, 4),
        counters: 2,
        flying: false,
    },
    Card {
        id: "setessan_oathsworn",
        name: "Setessan Oathsworn",
        mana: "{1}{G}{G}",
        types: &["Creature", "Satyr", "Warrior"],
        body: (1, 1),
        counters: 2,
        flying: false,
    },
    Card {
        id: "staunch-hearted_warrior",
        name: "Staunch-Hearted Warrior",
        mana: "{3}{G}",
        types: &["Creature", "Human", "Warrior"],
        body: (2, 2),
        counters: 2,
        flying: false,
    },
];

#[test]
fn q31_heroic_counters_batch_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for card in CARDS {
        let definition = registry
            .get(card.id)
            .unwrap_or_else(|| panic!("missing {}", card.id));
        let f = definition.primary_face();
        assert_eq!(registry.id_for_name(card.name), Some(card.id));
        assert_eq!(f.face_id.as_str(), card.id.replace('-', "_"));
        assert_eq!(f.name, card.name);
        assert_eq!(f.mana_cost.to_string(), card.mana);
        assert_eq!(f.types, card.types, "{}", card.id);
        assert_eq!(
            (f.power, f.toughness),
            (Some(card.body.0), Some(card.body.1))
        );
        assert_eq!(definition.layout, Layout::Normal);
        assert_eq!(
            f.keywords.contains(&Keyword::Flying),
            card.flying,
            "{}",
            card.id
        );
        assert!(f.activated_abilities.is_empty());
        assert!(f.spell_effect.is_empty());
        let [triggered] = f.triggered_abilities.as_slice() else {
            panic!("{}: one trigger", card.id);
        };
        assert_eq!(
            triggered.trigger,
            TriggerCondition::WheneverSelfBecomesTarget {
                source: TargetingSourceFilter::SpellCast,
                source_controller: CastTriggerPlayer::Controller,
                first_time_each_turn: false,
            },
            "{}",
            card.id
        );
        let [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(count),
            subject: EffectSubject::Source,
        }] = triggered.effect.as_slice()
        else {
            panic!("{}: self +1/+1 counters", card.id);
        };
        assert_eq!(*count, card.counters, "{}", card.id);
    }
}
