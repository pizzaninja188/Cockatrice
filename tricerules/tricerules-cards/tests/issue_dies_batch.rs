//! Registry conformance for the reviewed dies-trigger and cast/attack-trigger direct-RON batch.
//!
//! Beamsaw Prospector, Mintstrosity, Greedy Freebooter, Maalfeld Twins, Spring Splasher and
//! Crackling Cyclops were promoted after complete-definition review against the pinned Scryfall
//! snapshot (exact records and `rulings_uri` fetched 2026-09-21). Governance: CR 603.6c (dies
//! triggers), 111.1 (tokens), 701.22 (scry), 508.1/603.2c (attack triggers and entity-scoped
//! targets), 611.2c and 613 layer 7c (until-end-of-turn pumps), and 601.2/603.2 (cast triggers).

use tricerules_cards::primitives::{
    Amount, CardTypeFilter, EffectSubject, InstructionKind, ObjectFilter, SpellCastFilter,
    SpellEffectKind, TargetController, TargetKind, TriggerCondition,
};
use tricerules_cards::{Color, Layout};

fn source_pump(power: i32, toughness: i32) -> SpellEffectKind {
    SpellEffectKind::PumpTarget {
        power,
        toughness,
        scale: None,
        subject: EffectSubject::Source,
    }
}

fn defending_player_creature() -> EffectSubject {
    EffectSubject::Chosen(Box::new(ObjectFilter {
        kind: TargetKind::Creature,
        controller: TargetController::DefendingPlayer,
        ..ObjectFilter::default()
    }))
}

#[test]
fn issue_dies_batch_maps_definitions() {
    let registry = tricerules_cards::registry::global();

    // Four dies triggers that make registered tokens.
    for (id, name, mana, types, power, toughness, token, count) in [
        (
            "beamsaw_prospector",
            "Beamsaw Prospector",
            "{1}{B}",
            &["Creature", "Human", "Artificer"][..],
            2,
            1,
            "lander",
            1,
        ),
        (
            "mintstrosity",
            "Mintstrosity",
            "{1}{B}",
            &["Creature", "Horror"][..],
            3,
            1,
            "food",
            1,
        ),
        (
            "maalfeld_twins",
            "Maalfeld Twins",
            "{5}{B}",
            &["Creature", "Zombie"][..],
            4,
            4,
            "zombie_b_2_2",
            2,
        ),
    ] {
        let definition = registry.get(id).expect("registered");
        assert_eq!(definition.layout, Layout::Normal);
        let f = definition.primary_face();
        assert_eq!(f.name, name);
        assert_eq!(f.mana_cost.to_string(), mana, "{id} mana cost");
        assert_eq!(f.types, types, "{id} types");
        assert_eq!((f.power, f.toughness), (Some(power), Some(toughness)));
        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("{id} has one trigger");
        };
        assert_eq!(trigger.trigger, TriggerCondition::WhenSelfDies);
        let [effect] = trigger.effect.as_slice() else {
            panic!("{id} has one effect");
        };
        let SpellEffectKind::CreateTokens {
            token: got,
            count: got_count,
            ..
        } = effect
        else {
            panic!("{id} creates tokens, got {effect:?}");
        };
        assert_eq!(got, token);
        assert_eq!(*got_count, Amount::Fixed(count));
    }

    // The triggered tokens carry the printed characteristics the Oracle text names.
    for (id, types, power, toughness) in [
        (
            "zombie_b_2_2",
            &["Creature", "Zombie"][..],
            Some(2),
            Some(2),
        ),
        ("lander", &["Artifact", "Lander"][..], None, None),
        ("food", &["Artifact", "Food"][..], None, None),
        ("treasure", &["Artifact", "Treasure"][..], None, None),
    ] {
        let definition = registry
            .get(id)
            .unwrap_or_else(|| panic!("missing token {id}"));
        assert!(registry.is_token(id), "{id} is a token");
        let f = definition.primary_face();
        assert_eq!(f.types, types, "{id} types");
        assert_eq!((f.power, f.toughness), (power, toughness), "{id} stats");
    }
    let zombie = registry.get("zombie_b_2_2").expect("token").primary_face();
    assert_eq!(
        zombie.colors_override.as_ref(),
        Some(&vec![Color::Black]),
        "the Zombie token is black"
    );

    // Greedy Freebooter: scry 1 then one Treasure, in that order.
    let freebooter = registry.get("greedy_freebooter").expect("registered");
    let f = freebooter.primary_face();
    assert_eq!(f.name, "Greedy Freebooter");
    assert_eq!(f.mana_cost.to_string(), "{B}");
    assert_eq!(f.types, ["Creature", "Human", "Pirate"]);
    assert_eq!((f.power, f.toughness), (Some(1), Some(1)));
    let [trigger] = f.triggered_abilities.as_slice() else {
        panic!("one trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfDies);
    assert!(trigger.effect.is_empty());
    let program = trigger
        .program
        .as_ref()
        .expect("Scry then Treasure Program");
    assert!(program.body.yields.is_empty());
    let [first, second] = program.body.steps.as_slice() else {
        panic!("Scry then token");
    };
    assert_eq!(
        &first.kind,
        &InstructionKind::Perform(Box::new(SpellEffectKind::Scry {
            who: tricerules_cards::primitives::PlayerRecipient::Controller,
            count: Amount::Fixed(1)
        }))
    );
    assert_eq!(
        &second.kind,
        &InstructionKind::Perform(Box::new(SpellEffectKind::CreateTokens {
            token: "treasure".into(),
            count: Amount::Fixed(1),
            who: tricerules_cards::primitives::PlayerRecipient::Controller,
            tapped: false,
            sacrifice_timing: None,
            power_toughness: None,
        }))
    );

    // Spring Splasher: attack trigger gives a defending-player creature -3/-0.
    let splasher = registry.get("spring_splasher").expect("registered");
    let f = splasher.primary_face();
    assert_eq!(f.name, "Spring Splasher");
    assert_eq!(f.mana_cost.to_string(), "{1}{U}");
    assert_eq!(f.types, ["Creature", "Frog", "Beast"]);
    assert_eq!((f.power, f.toughness), (Some(2), Some(1)));
    let [trigger] = f.triggered_abilities.as_slice() else {
        panic!("one trigger");
    };
    assert_eq!(
        trigger.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
            others_have_greater_power: false
        }
    );
    assert_eq!(
        trigger.effect[0],
        SpellEffectKind::PumpTarget {
            power: -3,
            toughness: 0,
            scale: None,
            subject: defending_player_creature(),
        }
    );
    // Crackling Cyclops: noncreature cast trigger pumps the source +3/+0.
    let cyclops = registry.get("crackling_cyclops").expect("registered");
    let f = cyclops.primary_face();
    assert_eq!(f.name, "Crackling Cyclops");
    assert_eq!(f.mana_cost.to_string(), "{2}{R}");
    assert_eq!(f.types, ["Creature", "Cyclops", "Wizard"]);
    assert_eq!((f.power, f.toughness), (Some(0), Some(4)));
    let [trigger] = f.triggered_abilities.as_slice() else {
        panic!("one trigger");
    };
    let TriggerCondition::WheneverPlayerCastsSpell { caster, filter, .. } = &trigger.trigger else {
        panic!("cast trigger, got {:?}", trigger.trigger);
    };
    assert_eq!(*caster, tricerules_cards::CastTriggerPlayer::Controller);
    assert_eq!(
        *filter,
        SpellCastFilter {
            card_type: Some(CardTypeFilter::Noncreature),
            ..SpellCastFilter::default()
        }
    );
    assert_eq!(trigger.effect, [source_pump(3, 0)]);
}
