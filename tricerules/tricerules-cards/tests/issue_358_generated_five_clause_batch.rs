//! Registry and presentation conformance for issue #358.
//!
//! The five generated Standard identities must register with their complete typed payloads: CR
//! 614.1c/122.6/119.3 the opponent-life-loss conditional entry counter; CR 119.4/602.2b/602.5b
//! the pay-two-life once-per-turn self pump; CR 601.2f/700.4 the conditional {3} cost reduction;
//! CR 113.6b/602.2/701.13/121.2 the graveyard exile-self draw-then-lose-life; and CR
//! 603.6c/603.10a/700.4/115.1 the self-inclusive creature-or-artifact leaves-the-battlefield
//! drain.

use tricerules_cards::primitives::{
    ConditionPlayerSet, EntersWithCountersAffected, GameCondition, LifeChangeKind,
    PlayerQuantifier, StaticAbilityDef,
};
use tricerules_cards::{AbilityPresentation, Amount, Color, CounterKind, Keyword};

#[test]
fn issue_358_frilled_sparkshooter_keeps_keywords_and_opponent_life_counter() {
    let definition = tricerules_cards::registry::global()
        .get("frilled_sparkshooter")
        .expect("Frilled Sparkshooter");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{3}{R}");
    assert_eq!(face.types, ["Creature", "Lizard", "Archer"]);
    assert_eq!((face.power, face.toughness), (Some(3), Some(3)));
    assert_eq!(face.colors(), vec![Color::Red]);
    assert_eq!(face.keywords, [Keyword::Reach, Keyword::Menace]);
    let [ability] = face.static_abilities.as_slice() else {
        panic!("Frilled Sparkshooter must have exactly one static ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.definition,
        StaticAbilityDef::EntersWithCounters {
            affected: EntersWithCountersAffected::Self_,
            counter: CounterKind::PlusOnePlusOne,
            amount: Amount::Conditional {
                condition: GameCondition::ForPlayers {
                    players: ConditionPlayerSet::Relative(
                        tricerules_cards::RelativePlayerSet::Opponents
                    ),
                    quantifier: PlayerQuantifier::Any,
                    predicate: tricerules_cards::primitives::PlayerPredicate::LifeChangedThisTurn {
                        change: LifeChangeKind::Loss
                    }
                },
                when_true: 1,
                otherwise: 0,
            },
            also: Vec::new(),
            cast_cost_condition: None,
        }
    );
}
