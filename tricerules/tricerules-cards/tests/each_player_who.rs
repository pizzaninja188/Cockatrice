//! `PlayerRecipient::EachPlayerWho` and the `HasMost` / `HasFewest` player predicates: "each
//! player who controls the most ...". Expectations are printed Oracle values; scenario behaviour
//! lives in tricerules-core's each_player_who suite.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    PlayerComparisonMetric, PlayerPredicate, PlayerRecipient, RelativePlayerSet, SpellEffectKind,
    TargetKind, TriggerCondition,
};
use tricerules_cards::{AbilityPresentation, Amount, Keyword};

fn each_player_with_the_most(metric: PlayerComparisonMetric) -> PlayerRecipient {
    PlayerRecipient::EachPlayerWho {
        players: RelativePlayerSet::All,
        predicate: PlayerPredicate::HasMost { metric },
    }
}

#[test]
fn each_player_who_no_witnesses_investigates_for_the_most_creatures_then_destroys_all() {
    FaceExpectation {
        id: "no_witnesses",
        name: "No Witnesses",
        face_id: "no_witnesses",
        mana_cost: "{2}{W}{W}",
        types: &["Sorcery"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    let definition = tricerules_cards::registry::global()
        .get("no_witnesses")
        .expect("No Witnesses");
    let face = definition.primary_face();
    let [SpellEffectKind::Investigate { count, who }, SpellEffectKind::DestroyAll {
        kind,
        prevent_regeneration: false,
    }] = face.spell_effect.as_slice()
    else {
        panic!("investigate, then destroy all creatures");
    };
    assert_eq!(*count, Amount::Fixed(1));
    assert_eq!(
        *who,
        each_player_with_the_most(PlayerComparisonMetric::CreatureCount)
    );
    assert_eq!(kind.kind, TargetKind::Creature);
}

#[test]
fn each_player_who_tectonic_hellion_has_the_land_leaders_sacrifice_two() {
    let face = FaceExpectation {
        id: "tectonic_hellion",
        name: "Tectonic Hellion",
        face_id: "tectonic_hellion",
        mana_cost: "{5}{R}{R}",
        types: &["Creature", "Hellion"],
        keywords: &[Keyword::Haste],
        power_toughness: Some((8, 5)),
    }
    .check();
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("one triggered ability");
    };
    assert_eq!(
        trigger.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
        }
    );
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let [SpellEffectKind::ChooseAndSacrifice {
        players,
        count,
        filter,
        ..
    }] = trigger.effect.as_slice()
    else {
        panic!("one player-set sacrifice");
    };
    assert_eq!(
        *players,
        each_player_with_the_most(PlayerComparisonMetric::LandCount)
    );
    assert_eq!(*count, 2);
    assert_eq!(filter.kind, TargetKind::AnyPermanent);
    assert_eq!(
        filter.permanent_types,
        [tricerules_cards::primitives::PermanentTypeFilter::Land]
    );
}

#[test]
fn each_player_who_is_admitted_only_by_effects_that_resolve_player_sets() {
    use tricerules_cards::EffectContext;
    let recipient = "EachPlayerWho(players: All, predicate: HasMost(metric: CreatureCount))";
    for effect in [
        format!("Investigate(count: 1, who: {recipient})"),
        format!("ChooseAndSacrifice(players: {recipient}, count: 1)"),
        format!("DamagePlayer(amount: 2, who: {recipient})"),
    ] {
        let effect: SpellEffectKind = ron::from_str(&effect).expect(&effect);
        assert!(effect.validate(EffectContext::Spell).is_ok(), "{effect:?}");
    }
    for effect in [
        format!("Draw(count: 1, who: {recipient})"),
        format!("LoseLife(amount: Fixed(1), who: {recipient})"),
        "Investigate(count: 1, who: EachPlayerWho(players: TargetedPlayer(group_index: 0, kind: AnyPlayer), predicate: HasMost(metric: CreatureCount)))".to_string(),
    ] {
        let effect: SpellEffectKind = ron::from_str(&effect).expect(&effect);
        assert!(effect.validate(EffectContext::Spell).is_err(), "{effect:?}");
    }
}

#[test]
fn each_player_who_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name) in [
        ("no_witnesses", "No Witnesses"),
        ("tectonic_hellion", "Tectonic Hellion"),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[..4], [id, name, id, name], "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
    }
}
