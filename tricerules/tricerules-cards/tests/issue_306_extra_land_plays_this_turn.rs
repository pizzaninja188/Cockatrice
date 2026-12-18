//! Issue #306: "You may play [up to N] additional land[s] this turn" (CR 305.2, 611.2a, 514.2)
//! through `SpellEffectKind::ExtraLandPlaysThisTurn`.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    Amount, ExilePlayPermissionDuration, LifeAmount, PermanentEventFilter, PermanentTypeFilter,
    PlayerRecipient, ProtectionQuality, SpellEffectKind, StaticAbilityDef,
};
use tricerules_cards::{AbilityCost, Color, Keyword, Layout, TriggerCondition};

fn draw(count: u32) -> SpellEffectKind {
    SpellEffectKind::Draw {
        who: PlayerRecipient::Controller,
        count: Amount::Fixed(count),
    }
}

const ONE_MORE_LAND: SpellEffectKind = SpellEffectKind::ExtraLandPlaysThisTurn { count: 1 };

#[test]
fn issue_306_extra_land_plays_this_turn_round_trips() {
    let parsed: SpellEffectKind = ron::from_str("ExtraLandPlaysThisTurn(count: 3)").expect("parse");
    assert_eq!(parsed, SpellEffectKind::ExtraLandPlaysThisTurn { count: 3 });
    assert_eq!(
        ron::to_string(&parsed).expect("serialize"),
        "ExtraLandPlaysThisTurn(count:3)"
    );
}

#[test]
fn issue_306_registers_explore_urban_evolution_and_summer_bloom() {
    for (id, name, cost, types, effect) in [
        (
            "explore",
            "Explore",
            "{1}{G}",
            &["Sorcery"][..],
            vec![ONE_MORE_LAND, draw(1)],
        ),
        (
            "urban_evolution",
            "Urban Evolution",
            "{3}{G}{U}",
            &["Sorcery"][..],
            vec![draw(3), ONE_MORE_LAND],
        ),
        (
            "summer_bloom",
            "Summer Bloom",
            "{1}{G}",
            &["Sorcery"][..],
            vec![SpellEffectKind::ExtraLandPlaysThisTurn { count: 3 }],
        ),
    ] {
        assert_eq!(
            tricerules_cards::registry::global().id_for_name(name),
            Some(id)
        );
        let face = FaceExpectation {
            id,
            name,
            face_id: id,
            mana_cost: cost,
            types,
            keywords: &[],
            power_toughness: None,
        }
        .check();
        assert_eq!(face.spell_effect, effect, "{name}");
        assert!(face.targeting.is_none(), "{name} targets nothing");
    }
}

#[test]
fn issue_306_registers_both_adventurers_with_their_land_play_adventures() {
    let registry = tricerules_cards::registry::global();
    for (id, name, creature, adventure, types, keyword, pt, legendary) in [
        (
            "beanstalk_wurm_plant_beans",
            "Beanstalk Wurm // Plant Beans",
            "Beanstalk Wurm",
            "Plant Beans",
            &["Creature", "Plant", "Wurm"][..],
            Keyword::Reach,
            (5, 4),
            false,
        ),
        (
            "beorn,_reluctant_host_till_and_tend",
            "Beorn, Reluctant Host // Till and Tend",
            "Beorn, Reluctant Host",
            "Till and Tend",
            &["Creature", "Human", "Bear", "Shapeshifter"][..],
            Keyword::Trample,
            (5, 5),
            true,
        ),
    ] {
        assert_eq!(registry.id_for_name(name), Some(id));
        let definition = registry.get(id).expect(name);
        assert_eq!(definition.layout, Layout::Adventure);
        let [front, story] = definition.faces.as_slice() else {
            panic!("an Adventure has two faces");
        };
        assert_eq!(front.name, creature);
        assert_eq!(front.mana_cost.to_string(), "{4}{G}");
        assert_eq!(front.types, types);
        assert_eq!(
            front.supertypes.contains(&"Legendary".to_owned()),
            legendary
        );
        assert_eq!((front.power, front.toughness), (Some(pt.0), Some(pt.1)));
        assert_eq!(front.keywords, [keyword]);
        assert!(front.spell_effect.is_empty());

        assert_eq!(story.name, adventure);
        assert_eq!(story.mana_cost.to_string(), "{1}{G}");
        assert_eq!(story.types, ["Sorcery", "Adventure"]);
        assert_eq!(story.spell_effect, [ONE_MORE_LAND]);
        assert!(story.targeting.is_none());
    }
}

#[test]
fn issue_306_registers_scale_the_heights_and_enter_the_unknown() {
    let face = FaceExpectation {
        id: "scale_the_heights",
        name: "Scale the Heights",
        face_id: "scale_the_heights",
        mana_cost: "{2}{G}",
        types: &["Sorcery"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    let [counter, life, land, card] = face.spell_effect.as_slice() else {
        panic!("four instructions in printed order");
    };
    assert!(matches!(counter, SpellEffectKind::PutCounters { .. }));
    assert_eq!(
        life,
        &SpellEffectKind::GainLife {
            amount: Amount::Fixed(2),
            who: PlayerRecipient::Controller,
        }
    );
    assert_eq!(land, &ONE_MORE_LAND);
    assert_eq!(card, &draw(1));
    let group = &face.targeting.as_ref().expect("up to one target").groups[0];
    assert_eq!((group.min, group.max), (0, 1), "up to one target creature");
    assert_eq!(group.effect_indices, [0]);

    let face = FaceExpectation {
        id: "enter_the_unknown",
        name: "Enter the Unknown",
        face_id: "enter_the_unknown",
        mana_cost: "{G}",
        types: &["Sorcery"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    let [explore, land] = face.spell_effect.as_slice() else {
        panic!("explore, then the land play");
    };
    assert!(matches!(explore, SpellEffectKind::Explore { .. }));
    assert_eq!(land, &ONE_MORE_LAND);
    let group = &face.targeting.as_ref().expect("one target").groups[0];
    assert_eq!((group.min, group.max), (1, 1));
}

#[test]
fn issue_306_registers_escape_to_the_wilds_and_sword_of_forge_and_frontier() {
    let face = FaceExpectation {
        id: "escape_to_the_wilds",
        name: "Escape to the Wilds",
        face_id: "escape_to_the_wilds",
        mana_cost: "{3}{R}{G}",
        types: &["Sorcery"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    assert_eq!(
        face.spell_effect,
        [
            SpellEffectKind::ExileTopWithPlayPermission {
                player: PlayerRecipient::Controller,
                count: 5,
                count_by_cast_cost: None,
                duration: ExilePlayPermissionDuration::default(),
            },
            ONE_MORE_LAND,
        ],
        "until the end of your next turn is the permission's default"
    );

    let face = FaceExpectation {
        id: "sword_of_forge_and_frontier",
        name: "Sword of Forge and Frontier",
        face_id: "sword_of_forge_and_frontier",
        mana_cost: "{3}",
        types: &["Artifact", "Equipment"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    let [modifier] = face.static_abilities.as_slice() else {
        panic!("one equipped-creature modifier");
    };
    let StaticAbilityDef::AttachedModifier {
        delta_power,
        delta_toughness,
        protections,
        ..
    } = &modifier.definition
    else {
        panic!("attached modifier");
    };
    assert_eq!((*delta_power, *delta_toughness), (2, 2));
    assert_eq!(
        protections.as_ref(),
        [
            ProtectionQuality::Color(Color::Red),
            ProtectionQuality::Color(Color::Green)
        ]
    );
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("one combat damage trigger");
    };
    assert_eq!(
        trigger.trigger,
        TriggerCondition::WheneverAttachedObjectDealsCombatDamageToPlayer
    );
    assert_eq!(
        trigger.effect,
        [
            SpellEffectKind::ExileTopWithPlayPermission {
                player: PlayerRecipient::Controller,
                count: 2,
                count_by_cast_cost: None,
                duration: ExilePlayPermissionDuration::ThisTurn,
            },
            ONE_MORE_LAND,
        ]
    );
    let [equip] = face.activated_abilities.as_slice() else {
        panic!("equip");
    };
    assert!(matches!(
        equip.costs.as_slice(),
        [AbilityCost::Mana(cost)] if cost.to_string() == "{2}"
    ));
    assert!(matches!(
        equip.effect.as_slice(),
        [SpellEffectKind::Equip { .. }]
    ));
}

#[test]
fn issue_306_registers_hearthhull_the_worldseed() {
    let face = FaceExpectation {
        id: "hearthhull,_the_worldseed",
        name: "Hearthhull, the Worldseed",
        face_id: "hearthhull_the_worldseed",
        mana_cost: "{1}{B}{R}{G}",
        types: &["Artifact", "Spacecraft"],
        keywords: &[],
        power_toughness: Some((6, 7)),
    }
    .check();
    assert_eq!(face.supertypes, ["Legendary"]);
    let [station] = face.activated_abilities.as_slice() else {
        panic!("only Station is printed without a station symbol");
    };
    assert!(matches!(
        station.effect.as_slice(),
        [SpellEffectKind::PutCounters { .. }]
    ));
    let [two, eight] = face.static_abilities.as_slice() else {
        panic!("a 2+ and an 8+ striation");
    };
    let StaticAbilityDef::ConditionalSelfModifier {
        activated_abilities,
        add_types,
        ..
    } = &two.definition
    else {
        panic!("2+ striation");
    };
    assert!(add_types.card_types.is_empty(), "not a creature at 2+");
    let [draw_ability] = activated_abilities.as_slice() else {
        panic!("one 2+ ability");
    };
    assert!(
        matches!(
            draw_ability.costs.as_slice(),
            [AbilityCost::Mana(cost), AbilityCost::Tap, AbilityCost::SacrificePermanent { filter, .. }]
                if cost.to_string() == "{1}" && filter.permanent_types == [PermanentTypeFilter::Land]
        ),
        "{:?}",
        draw_ability.costs
    );
    assert_eq!(draw_ability.effect, [draw(2), ONE_MORE_LAND]);
    let StaticAbilityDef::ConditionalSelfModifier {
        keywords,
        base_power,
        base_toughness,
        ..
    } = &eight.definition
    else {
        panic!("8+ striation");
    };
    assert_eq!(
        keywords,
        &[Keyword::Flying, Keyword::Vigilance, Keyword::Haste]
    );
    assert_eq!((*base_power, *base_toughness), (Some(6), Some(7)));
    let [drain] = face.triggered_abilities.as_slice() else {
        panic!("one sacrifice trigger");
    };
    let TriggerCondition::WheneverPlayerSacrificesPermanent { filter, .. } = &drain.trigger else {
        panic!("whenever you sacrifice a land");
    };
    assert_eq!(
        filter,
        &PermanentEventFilter {
            permanent_type: Some(PermanentTypeFilter::Land),
            ..PermanentEventFilter::default()
        }
    );
    assert_eq!(
        drain.effect,
        [SpellEffectKind::LoseLife {
            amount: LifeAmount::Fixed(2),
            who: PlayerRecipient::EachOpponent,
        }]
    );
}
