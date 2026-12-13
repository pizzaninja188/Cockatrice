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
fn players_matching_wojek_investigator_investigates_per_opponent_with_more_cards() {
    let face = FaceExpectation {
        id: "wojek_investigator",
        name: "Wojek Investigator",
        face_id: "wojek_investigator",
        mana_cost: "{2}{W}",
        types: &["Creature", "Angel", "Detective"],
        keywords: &[Keyword::Flying, Keyword::Vigilance],
        power_toughness: Some((2, 4)),
    }
    .check();
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("one triggered ability");
    };
    assert_eq!(
        trigger.trigger,
        TriggerCondition::AtBeginningOfUpkeep {
            player: CastTriggerPlayer::Controller
        }
    );
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(trigger.intervening_if.is_none(), "counted on resolution");
    assert_eq!(
        trigger.effect,
        [SpellEffectKind::Investigate {
            count: Amount::Count(opponents_matching(PlayerPredicate::HasMoreThanController {
                metric: PlayerComparisonMetric::HandSize
            })),
            who: PlayerRecipient::Controller,
        }]
    );
}

#[test]
fn players_matching_voice_of_many_draws_per_opponent_with_fewer_creatures() {
    let face = FaceExpectation {
        id: "voice_of_many",
        name: "Voice of Many",
        face_id: "voice_of_many",
        mana_cost: "{2}{G}{G}",
        types: &["Creature", "Elf", "Druid"],
        keywords: &[],
        power_toughness: Some((3, 3)),
    }
    .check();
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("one triggered ability");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::Draw { count, .. }]
            if *count == Amount::Count(fewer(PlayerComparisonMetric::CreatureCount))
    ));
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
    assert_eq!(*count, 1);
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

#[test]
fn players_matching_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name) in [
        ("wojek_investigator", "Wojek Investigator"),
        ("voice_of_many", "Voice of Many"),
        ("great_unclean_one", "Great Unclean One"),
        ("birth_of_the_imperium", "Birth of the Imperium"),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[..4], [id, name, id, name], "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
        assert!(
            fields[4].chars().all(|ch| ch.is_ascii_hexdigit()),
            "fingerprint digest for {id}"
        );
    }
}
