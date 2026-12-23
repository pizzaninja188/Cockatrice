//! Registry conformance for issue #482: cards that deal damage to players and permanents in one
//! event (CR 120.2b, 120.4) use a single `DamageAll` with `and_players`. Names, costs, numbers
//! and scopes are printed data; each fingerprint is SHA-256 of the exact pinned Oracle text.
use tricerules_cards::primitives::{EffectContext, PlayerRecipient, SpellEffectKind};
use tricerules_cards::registry;

/// One effect owns at most one player target group, so a targeted `and_players` must name the
/// same group as `players` ("target player and each creature that player controls").
#[test]
fn issue_482_registry_rejects_an_independent_targeted_player_recipient() {
    let parse = |text: &str| -> SpellEffectKind { ron::from_str(text).expect("parses") };
    let same = parse(
        "DamageAll(amount: 2, players: TargetedPlayer(group_index: 0, kind: AnyPlayer), \
         and_players: Some(TargetedPlayer(group_index: 0, kind: AnyPlayer)))",
    );
    assert!(same.validate(EffectContext::Spell).is_ok());
    let independent = parse(
        "DamageAll(amount: 2, and_players: Some(TargetedPlayer(group_index: 0, kind: AnyPlayer)))",
    );
    assert!(independent.validate(EffectContext::Spell).is_err());
    let untargeted = parse("DamageAll(amount: 2, and_players: Some(Opponents))");
    assert!(untargeted.validate(EffectContext::Spell).is_ok());
}

/// "Deals N damage to each creature [...] and each player" is one damage event (CR 120.2b,
/// 120.4). A `DamageAll` followed by an equal each-player `DamagePlayer` would split it, so
/// prevention, replacement and lifelink would see two events.
#[test]
fn issue_482_no_card_splits_a_shared_sweep_into_two_damage_events() {
    let is_split = |effects: &[SpellEffectKind]| {
        effects.windows(2).any(|pair| {
            matches!(
                pair,
                [
                    SpellEffectKind::DamageAll { amount, and_players: None, .. },
                    SpellEffectKind::DamagePlayer { amount: player_amount, who: PlayerRecipient::EachPlayer },
                ] if amount == player_amount
            )
        })
    };
    let mut split = Vec::new();
    for definition in registry::global().definitions() {
        for face in definition.faces_iter() {
            let modes = face
                .modal_spell
                .iter()
                .flat_map(|modal| &modal.modes)
                .map(|mode| mode.effects.as_slice());
            let activated = face.activated_abilities.iter().map(|a| a.effect.as_slice());
            let triggered = face.triggered_abilities.iter().map(|t| t.effect.as_slice());
            if std::iter::once(face.spell_effect.as_slice())
                .chain(modes)
                .chain(activated)
                .chain(triggered)
                .any(is_split)
            {
                split.push(definition.id.as_str());
            }
        }
    }
    split.sort_unstable();
    assert!(split.is_empty(), "split damage events: {split:?}");
}
