//! `PlayerRecipient::EachPlayerWho` and the `HasMost` / `HasFewest` player predicates: "each
//! player who controls the most ...". Expectations are printed Oracle values; scenario behaviour
//! lives in tricerules-core's each_player_who suite.

use tricerules_cards::primitives::SpellEffectKind;

#[test]
fn each_player_who_is_admitted_only_by_effects_that_resolve_player_sets() {
    use tricerules_cards::EffectContext;
    let recipient = "EachPlayerWho(players: All, predicate: HasMost(metric: CreatureCount))";
    for effect in [
        format!("Investigate(count: 1, who: {recipient})"),
        format!("ChooseAndSacrifice(players: {recipient}, count: Some(1))"),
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
