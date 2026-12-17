//! Issue #420: `SpellCastProhibition` (CR 101.2 / 601.3), shared by the permanent static
//! `ProhibitSpellCasts` and Narset Transcendent's emblem, and its first complete cards.
//! Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    CardTypeFilter, GameCondition, RelativePlayerSet, SpellCastProhibition, StaticAbilityDef,
    StaticEmblemEffect, TargetKind,
};
use tricerules_cards::{AbilityPresentation, CardFace, CardRegistry, Keyword};

/// "You can't cast creature spells." (Steel Golem and Grid Monitor print the same text.)
const GOLEM_FINGERPRINT: &str = "e8b55c0bca67eb89c7a88c8ff51868ce08cc09e472e7b452a9b1db6340a7d864";

const FINGERPRINTS: [(&str, &str, &str); 4] = [
    (
        "voice_of_victory",
        "Voice of Victory",
        "9c590025493f17aca66a152b31de98fdd7949e23580b6806467128e48571c623",
    ),
    (
        "dragonlord_dromoka",
        "Dragonlord Dromoka",
        "ec9b3f6173e95d7def3666ca52e62987dcc25793d870f727759b83ab15c68468",
    ),
    ("steel_golem", "Steel Golem", GOLEM_FINGERPRINT),
    ("grid_monitor", "Grid Monitor", GOLEM_FINGERPRINT),
];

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
fn issue_420_dragonlord_dromoka_maps_its_three_lines() {
    let face = FaceExpectation {
        id: "dragonlord_dromoka",
        name: "Dragonlord Dromoka",
        face_id: "dragonlord_dromoka",
        mana_cost: "{4}{G}{W}",
        types: &["Creature", "Elder", "Dragon"],
        keywords: &[Keyword::Flying, Keyword::Lifelink],
        power_toughness: Some((5, 7)),
    }
    .check();
    assert_eq!(face.supertypes, vec!["Legendary".to_string()]);
    assert_eq!(face.static_abilities.len(), 2);
    let uncounterable = &face.static_abilities[0];
    assert_eq!(
        uncounterable.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(uncounterable.condition, None);
    assert_eq!(
        uncounterable.definition,
        StaticAbilityDef::SpellCannotBeCountered
    );
    assert_during_your_turn_rule(face, 1, 3);
    assert!(face.activated_abilities.is_empty() && face.triggered_abilities.is_empty());
}

#[test]
fn issue_420_golems_map_a_controller_creature_spell_prohibition() {
    for (id, name, cost, subtype, body) in [
        ("steel_golem", "Steel Golem", "{3}", "Golem", (3, 4)),
        ("grid_monitor", "Grid Monitor", "{4}", "Construct", (4, 6)),
    ] {
        let face = FaceExpectation {
            id,
            name,
            face_id: id,
            mana_cost: cost,
            types: &["Artifact", "Creature", subtype],
            keywords: &[],
            power_toughness: Some(body),
        }
        .check();
        let [ability] = face.static_abilities.as_slice() else {
            panic!("{id}: one static ability");
        };
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{id}"
        );
        assert_eq!(ability.condition, None, "{id}: always on");
        assert_eq!(
            ability.definition,
            StaticAbilityDef::ProhibitSpellCasts(SpellCastProhibition {
                players: RelativePlayerSet::Controller,
                spell_type: Some(CardTypeFilter::Creature),
            }),
            "{id}"
        );
        assert!(
            face.activated_abilities.is_empty() && face.triggered_abilities.is_empty(),
            "{id}"
        );
    }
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

#[test]
fn issue_420_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, expected) in FINGERPRINTS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[..4], [id, name, id, name], "{id}");
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}
