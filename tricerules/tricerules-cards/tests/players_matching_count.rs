//! `CountExpression::PlayersMatching` and `PlayerPredicate::HasFewerThanController`: "for each
//! opponent who ..." counts that share `ForPlayers`'s per-player facts. Expectations are printed
//! Oracle values; scenario behaviour lives in tricerules-core's players_matching_count suite.

use crate::common;
use common::FaceExpectation;
use tricerules_cards::primitives::LifeAmount;
use tricerules_cards::primitives::{
    CastTriggerPlayer, CountExpression, PlayerComparisonMetric, PlayerPredicate, PlayerRecipient,
    QuantityTerm, RelativePlayerSet, SpellEffectKind, TargetKind, TriggerCondition,
};
use tricerules_cards::{AbilityPresentation, Amount, Keyword};

fn opponents_matching(predicate: PlayerPredicate) -> CountExpression {
    CountExpression::PlayersMatching {
        players: RelativePlayerSet::Opponents,
        predicate,
    }
}

fn fewer(metric: PlayerComparisonMetric) -> CountExpression {
    opponents_matching(PlayerPredicate::HasFewerThanController { metric })
}

#[test]
fn players_matching_great_unclean_one_drains_then_counts_opponents_below_your_life() {
    let face = FaceExpectation {
        id: "great_unclean_one",
        name: "Great Unclean One",
        face_id: "great_unclean_one",
        mana_cost: "{4}{B}",
        types: &["Creature", "Demon"],
        keywords: &[],
        power_toughness: Some((4, 5)),
    }
    .check();
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("one triggered ability");
    };
    assert_eq!(
        trigger.trigger,
        TriggerCondition::AtBeginningOfEndStep {
            player: CastTriggerPlayer::Controller
        }
    );
    let [SpellEffectKind::LoseLife { amount, who }, SpellEffectKind::CreateTokens {
        token,
        count,
        who: token_controller,
        tapped: false,
        ..
    }] = trigger.effect.as_slice()
    else {
        panic!("each opponent loses life, then tokens are created");
    };
    assert_eq!(*amount, LifeAmount::Fixed(2));
    assert_eq!(*who, PlayerRecipient::EachOpponent);
    assert_eq!(token, "plaguebearer_of_nurgle");
    assert_eq!(*token_controller, PlayerRecipient::Controller);
    assert_eq!(
        *count,
        Amount::Count(fewer(PlayerComparisonMetric::LifeTotal))
    );

    let registry = tricerules_cards::registry::global();
    assert!(registry.is_token("plaguebearer_of_nurgle"));
    let token = registry
        .get("plaguebearer_of_nurgle")
        .expect("the named Demon token is registered");
    let token_face = token.primary_face();
    assert_eq!(token.name, "Plaguebearer of Nurgle");
    assert_eq!(token_face.types, ["Creature", "Demon"]);
    assert_eq!(token_face.colors(), [tricerules_cards::Color::Black]);
    assert_eq!((token_face.power, token_face.toughness), (Some(1), Some(3)));
    assert!(token_face.keywords.is_empty());
}

#[test]
fn players_matching_birth_of_the_imperium_chapters() {
    let face = FaceExpectation {
        id: "birth_of_the_imperium",
        name: "Birth of the Imperium",
        face_id: "birth_of_the_imperium",
        mana_cost: "{2}{W}{U}{B}",
        types: &["Enchantment", "Saga"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    let [one, two, three] = face.triggered_abilities.as_slice() else {
        panic!("three chapter abilities");
    };
    for (chapter, ability, line) in [(1, one, 2), (2, two, 3), (3, three, 4)] {
        assert_eq!(
            ability.trigger,
            TriggerCondition::SagaChapter {
                chapters: vec![chapter]
            }
        );
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![line])
        );
    }
    assert!(matches!(
        one.effect.as_slice(),
        [SpellEffectKind::CreateTokens { token, count, who: PlayerRecipient::Controller, .. }]
            if token == "astartes_warrior_w_2_2_vigilance"
                && *count == Amount::Count(CountExpression::PlayersInGame {
                    players: RelativePlayerSet::Opponents
                })
    ));
    let [SpellEffectKind::ChooseAndSacrifice {
        players,
        count,
        filter,
        ..
    }] = two.effect.as_slice()
    else {
        panic!("chapter II: each opponent sacrifices");
    };
    assert_eq!(*players, PlayerRecipient::EachOpponent);
    assert_eq!(*count, Some(tricerules_cards::Amount::Fixed(1)));
    assert_eq!(filter.kind, TargetKind::Creature);
    assert!(matches!(
        three.effect.as_slice(),
        [SpellEffectKind::Draw { count, .. }]
            if *count == Amount::Count(CountExpression::Affine {
                constant: 0,
                terms: vec![QuantityTerm {
                    coefficient: 2,
                    quantity: fewer(PlayerComparisonMetric::CreatureCount),
                }],
            })
    ));

    let registry = tricerules_cards::registry::global();
    assert!(registry.is_token("astartes_warrior_w_2_2_vigilance"));
    let token = registry
        .get("astartes_warrior_w_2_2_vigilance")
        .expect("the Astartes Warrior token is registered");
    let token_face = token.primary_face();
    assert_eq!(token.name, "Astartes Warrior");
    assert_eq!(token_face.types, ["Creature", "Astartes", "Warrior"]);
    assert_eq!(token_face.colors(), [tricerules_cards::Color::White]);
    assert_eq!((token_face.power, token_face.toughness), (Some(2), Some(2)));
    assert_eq!(token_face.keywords, [Keyword::Vigilance]);
}
