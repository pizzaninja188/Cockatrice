//! Issue #420: `SpellCastProhibition` (CR 101.2 / 601.3), shared by the permanent static
//! `ProhibitSpellCasts` and Narset Transcendent's emblem, and its first complete cards.
//! Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.

use crate::common;
use common::FaceExpectation;
use tricerules_cards::primitives::{
    CardTypeFilter, GameCondition, RelativePlayerSet, SpellCastProhibition, StaticAbilityDef,
    StaticEmblemEffect, TargetKind,
};
use tricerules_cards::{AbilityPresentation, CardFace, CardRegistry};

fn opponents_during_your_turn() -> SpellCastProhibition {
    SpellCastProhibition {
        players: RelativePlayerSet::Opponents,
        spell_type: None,
    }
}

fn assert_during_your_turn_rule(face: &CardFace, index: usize, line: u16) {
    let ability = &face.static_abilities[index];
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![line])
    );
    assert_eq!(
        ability.condition,
        Some(GameCondition::ActivePlayer {
            players: RelativePlayerSet::Controller
        }),
        "\"during your turn\" is the live wrapper condition"
    );
    assert_eq!(
        ability.definition,
        StaticAbilityDef::ProhibitSpellCasts(opponents_during_your_turn())
    );
}

#[test]
fn issue_420_prohibition_round_trips_and_defaults_to_every_spell() {
    let any: SpellCastProhibition = ron::from_str("(players: Opponents)").expect("parse");
    assert_eq!(any, opponents_during_your_turn());
    assert_eq!(ron::to_string(&any).unwrap(), "(players:Opponents)");
    let creatures = SpellCastProhibition {
        players: RelativePlayerSet::Controller,
        spell_type: Some(CardTypeFilter::Creature),
    };
    let ron = ron::to_string(&creatures).unwrap();
    assert_eq!(ron, "(players:Controller,spell_type:Some(Creature))");
    assert_eq!(
        ron::from_str::<SpellCastProhibition>(&ron).unwrap(),
        creatures
    );
    assert!(
        ron::from_str::<SpellCastProhibition>("(players: All, spells: None)").is_err(),
        "unknown fields are rejected"
    );
    // Rules-changing, layer-free: it takes the "as long as"/"during your turn" wrapper.
    assert!(StaticAbilityDef::ProhibitSpellCasts(any).accepts_ability_condition());
}

#[test]
fn issue_420_prohibition_rejects_an_unbound_target_player_on_both_providers() {
    let targeted = SpellCastProhibition {
        players: RelativePlayerSet::TargetedPlayer {
            group_index: 0,
            kind: TargetKind::AnyPlayer,
        },
        spell_type: None,
    };
    let targeted_ron = ron::to_string(&targeted).unwrap();
    let static_card = format!(
        r#"(id: "prohibition_fixture", name: "Prohibition Fixture", face_id: "prohibition_fixture",
            mana_cost: "{{1}}", types: ["Artifact"],
            static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: ProhibitSpellCasts({targeted_ron}))])"#
    );
    let emblem_card = format!(
        r#"(id: "prohibition_fixture", name: "Prohibition Fixture", face_id: "prohibition_fixture",
            mana_cost: "{{1}}", types: ["Artifact"],
            activated_abilities: [(ability_id: "activated_01", presentation: Fallback, costs: [Tap],
                effect: [CreateStaticEmblem(emblem_id: "fixture", display_name: "Fixture",
                    effects: [ProhibitSpellCasts({targeted_ron})])])])"#
    );
    for (provider, card) in [("static", static_card), ("emblem", emblem_card)] {
        let error = CardRegistry::from_chunks_and_tokens(&[card.as_str()], &[])
            .expect_err(provider)
            .to_string();
        assert!(
            error.contains("unbound target player"),
            "{provider}: {error}"
        );
    }
}

#[test]
fn issue_420_voice_of_victory_maps_mobilize_two_and_the_turn_scoped_rule() {
    let face = FaceExpectation {
        id: "voice_of_victory",
        name: "Voice of Victory",
        face_id: "voice_of_victory",
        mana_cost: "{1}{W}",
        types: &["Creature", "Human", "Bard"],
        keywords: &[],
        power_toughness: Some((1, 3)),
    }
    .check();
    assert_eq!(face.static_abilities.len(), 1);
    assert_during_your_turn_rule(face, 0, 2);
    let [mobilize] = face.triggered_abilities.as_slice() else {
        panic!("one triggered ability");
    };
    assert_eq!(
        mobilize.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        ron::to_string(&mobilize.trigger).unwrap(),
        "WheneverSelfAttacks(minimum_other_attackers:0)"
    );
    assert_eq!(
        ron::to_string(&mobilize.effect).unwrap(),
        r#"[CreateAttackingTokens(token:"warrior_r_1_1",count:2,sacrifice_timing:Some(NextEndStep))]"#
    );
    assert!(face.activated_abilities.is_empty() && face.spell_effect.is_empty());
}

#[test]
fn issue_420_narset_emblem_uses_the_shared_prohibition() {
    let face = tricerules_cards::registry::global()
        .get("narset_transcendent")
        .expect("Narset Transcendent")
        .primary_face();
    let emblem = ron::to_string(&face.activated_abilities[2].effect).unwrap();
    let expected = StaticEmblemEffect::ProhibitSpellCasts(SpellCastProhibition {
        players: RelativePlayerSet::Opponents,
        spell_type: Some(CardTypeFilter::Noncreature),
    });
    assert!(
        emblem.contains(&ron::to_string(&expected).unwrap()),
        "{emblem}"
    );
}
