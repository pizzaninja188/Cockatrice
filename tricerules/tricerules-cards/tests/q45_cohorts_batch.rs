//! Registry conformance for the queue-v45 reuse-only cohorts.
#![allow(clippy::type_complexity)]
use tricerules_cards::mana::ManaCost;
use tricerules_cards::primitives::{
    CastTriggerPlayer, EffectSubject, GameCondition, InstructionKind, PlayerRecipient,
    ResolutionCost, SpellEffectKind, TriggerCondition,
};
use tricerules_cards::{AbilityPresentation, CardDefinition, CardFace, Layout};

fn definition(id: &str) -> &'static CardDefinition {
    tricerules_cards::registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
}

fn identity(
    id: &str,
    name: &str,
    mana: &str,
    types: &[&str],
    body: Option<(i32, i32)>,
) -> &'static CardFace {
    let definition = definition(id);
    assert_eq!(definition.layout, Layout::Normal, "{id}");
    assert_eq!(
        tricerules_cards::registry::global().id_for_name(name),
        Some(id),
        "{id}"
    );
    let f = definition.primary_face();
    assert_eq!(f.face_id.as_str(), id, "{id} face id");
    assert_eq!(f.name, name, "{id} name");
    assert_eq!(f.mana_cost.to_string(), mana, "{id} mana");
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        types,
        "{id} types"
    );
    assert_eq!(
        (f.power, f.toughness),
        body.map_or((None, None), |(p, t)| (Some(p), Some(t))),
        "{id} body"
    );
    f
}

fn single_choose(
    ability: &tricerules_cards::primitives::TriggeredAbilityDef,
) -> (&InstructionKind, bool) {
    let program = ability.program.as_ref().expect("typed program");
    let [step] = program.body.steps.as_slice() else {
        panic!("one Choose step");
    };
    (&step.kind, true)
}

// ── 01 spell-life artifacts with an optional {1} ─────────────────────────────

// ── 02 spell-life artifacts without a payment ────────────────────────────────

// ── 03 upkeep sacrifice unless the printed mana is paid ──────────────────────

#[test]
fn q45_upkeep_sacrifice_maps_definitions() {
    for (id, name, mana, cost, body, line) in [
        ("darba", "Darba", "{3}{G}", "{G}{G}", Some((5, 4)), 1u16),
        (
            "hungry_mist",
            "Hungry Mist",
            "{2}{G}{G}",
            "{G}{G}",
            Some((6, 2)),
            1,
        ),
        (
            "school_of_piranha",
            "School of Piranha",
            "{1}{U}",
            "{1}{U}",
            Some((3, 3)),
            1,
        ),
        (
            "phantasmal_forces",
            "Phantasmal Forces",
            "{3}{U}",
            "{U}",
            Some((4, 1)),
            2,
        ),
        (
            "spindrift_drake",
            "Spindrift Drake",
            "{U}",
            "{U}",
            Some((2, 1)),
            2,
        ),
        (
            "molting_harpy",
            "Molting Harpy",
            "{B}",
            "{2}",
            Some((2, 1)),
            2,
        ),
    ] {
        let types: &[&str] = if id == "phantasmal_forces" {
            &["Creature", "Illusion"]
        } else if id == "spindrift_drake" {
            &["Creature", "Drake"]
        } else if id == "molting_harpy" {
            &["Creature", "Harpy", "Mercenary"]
        } else if id == "school_of_piranha" {
            &["Creature", "Fish"]
        } else if id == "hungry_mist" {
            &["Creature", "Elemental"]
        } else {
            &["Creature", "Bird", "Beast"]
        };
        let f = identity(id, name, mana, types, body);
        assert_eq!(
            ability_copy(f).presentation,
            AbilityPresentation::OracleLines(vec![line]),
            "{id}"
        );
        let ability = &f.triggered_abilities[0];
        assert!(
            matches!(
                ability.trigger,
                TriggerCondition::AtBeginningOfUpkeep {
                    player: CastTriggerPlayer::Controller
                }
            ),
            "{id}: your upkeep"
        );
        let (kind, _) = single_choose(ability);
        let InstructionKind::Choose {
            optional: true,
            branches,
            otherwise,
            ..
        } = kind
        else {
            panic!("{id}: optional Choose");
        };
        let [branch] = branches.as_slice() else {
            panic!("{id}: one paid branch");
        };
        assert_eq!(
            branch.cost,
            ResolutionCost::Mana(ManaCost::parse(cost).unwrap()),
            "{id}"
        );
        assert!(
            matches!(
                otherwise.steps.as_slice(),
                [step] if matches!(
                    &step.kind,
                    InstructionKind::Perform(effect)
                        if matches!(
                            effect.as_ref(),
                            SpellEffectKind::Sacrifice { subject: EffectSubject::Source }
                        )
                )
            ),
            "{id}: otherwise sacrifice the source"
        );
    }
}

fn ability_copy(
    face: &'static CardFace,
) -> &'static tricerules_cards::primitives::TriggeredAbilityDef {
    &face.triggered_abilities[0]
}

// ── 04 opponent-upkeep hand-size damage ─────────────────────────────────────

#[test]
fn q45_upkeep_hand_damage_maps_definitions() {
    for (id, name, mana, types, body, damage) in [
        (
            "lavaborn_muse",
            "Lavaborn Muse",
            "{3}{R}",
            &["Creature", "Spirit"][..],
            Some((3, 3)),
            3u32,
        ),
        (
            "paupers_cage",
            "Paupers' Cage",
            "{3}",
            &["Artifact"][..],
            None,
            2,
        ),
        (
            "hellfire_mongrel",
            "Hellfire Mongrel",
            "{2}{R}",
            &["Creature", "Elemental", "Dog"][..],
            Some((2, 2)),
            2,
        ),
    ] {
        let f = identity(id, name, mana, types, body);
        let [ability] = f.triggered_abilities.as_slice() else {
            panic!("{id}: one trigger");
        };
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{id}"
        );
        assert!(
            matches!(
                ability.trigger,
                TriggerCondition::AtBeginningOfUpkeep {
                    player: CastTriggerPlayer::Opponent
                }
            ),
            "{id}: opponent upkeep"
        );
        assert!(
            matches!(
                ability.intervening_if,
                Some(GameCondition::Quantity {
                    count: tricerules_cards::primitives::CountExpression::CardsInHand { .. },
                    max: Some(2),
                    ..
                })
            ),
            "{id}: two-or-fewer intervening if"
        );
        assert!(
            matches!(
                ability.effect.as_slice(),
                [SpellEffectKind::DamagePlayer { amount: tricerules_cards::Amount::Fixed(value), who: PlayerRecipient::AffectedPlayer }] if *value == damage
            ),
            "{id}: printed damage to that player"
        );
    }
}

// ── 05 dies into Insect tokens ──────────────────────────────────────────────

#[test]
fn q45_dies_insect_tokens_maps_definitions() {
    for (id, name, mana, types, body, count) in [
        (
            "symbiotic_beast",
            "Symbiotic Beast",
            "{4}{G}{G}",
            &["Creature", "Insect", "Beast"][..],
            Some((4, 4)),
            4u32,
        ),
        (
            "symbiotic_wurm",
            "Symbiotic Wurm",
            "{5}{G}{G}{G}",
            &["Creature", "Wurm"][..],
            Some((7, 7)),
            7,
        ),
        (
            "symbiotic_elf",
            "Symbiotic Elf",
            "{3}{G}",
            &["Creature", "Elf"][..],
            Some((2, 2)),
            2,
        ),
    ] {
        let f = identity(id, name, mana, types, body);
        let [ability] = f.triggered_abilities.as_slice() else {
            panic!("{id}: one trigger");
        };
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{id}"
        );
        assert_eq!(ability.trigger, TriggerCondition::WhenSelfDies, "{id}");
        assert!(
            matches!(
                ability.effect.as_slice(),
                [SpellEffectKind::CreateTokens { token, count: amount, .. }]
                    if token == "insect_g_1_1" && *amount == tricerules_cards::Amount::Fixed(count)
            ),
            "{id}: printed Insect count"
        );
    }
}

// ── 06 enters with Eldrazi Spawn ────────────────────────────────────────────

// ── 07 sacrifice for a pump ─────────────────────────────────────────────────

// ── 08 return up to N target creatures ──────────────────────────────────────

// ── 09 tap up to N target creatures ─────────────────────────────────────────

// ── fingerprints ────────────────────────────────────────────────────────────
