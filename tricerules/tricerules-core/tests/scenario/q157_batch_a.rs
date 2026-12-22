//! Actual-card scenarios for the queue-v157 cohorts.
//!
//! Flashback compositions, creature-damage spells, and tap-a-creature self-pump activations.
//! Expectations are printed Oracle values or Comprehensive Rules consequences, never values read
//! back from the definitions under test.
//!
//! CR 107.3 (X), 111.1 (tokens), 115.1/601.2c (targets), 120.3 (damage), 301.5/702.6 (Equipment),
//! 601.2b (alternative costs), 601.2h (cost payment), 602.2b (activation costs), 608.2b (stale targets), 611.2a/
//! 514.2 (pump until end of turn), 701.8 (destroy), 701.26 (tap), 702.34a-d (flashback) and 707.2
//! (copiable values).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    cost_selection::Selection, ruled_command::Cmd, CastMethod, CastSpell, CostObjectRef,
    CostObjectRefs, CostSelection, RuledCommand, TargetRef,
};

fn target(object_id: u32) -> Vec<TargetRef> {
    target_object(object_id)
}

fn grouped_targets(pairs: &[(u32, u32)]) -> Vec<TargetRef> {
    pairs
        .iter()
        .map(|&(object_id, group_index)| TargetRef {
            object_id,
            group_index,
            ..Default::default()
        })
        .collect()
}

fn tap_selection(e: &GameEngine, cost_index: u32, object: u32) -> CostSelection {
    CostSelection {
        cost_index,
        selection: Some(Selection::BattlefieldObjects(CostObjectRefs {
            objects: vec![CostObjectRef {
                object_id: object,
                zone_change_generation: e
                    .state
                    .zone_change_generation
                    .get(&object)
                    .copied()
                    .unwrap_or(0),
            }],
        })),
    }
}

fn flashback_command(
    e: &GameEngine,
    object_id: u32,
    targets: Vec<TargetRef>,
    x_value: u32,
) -> RuledCommand {
    let generation = e
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0);
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(object_id, generation)),
            targets,
            x_value,
            ..Default::default()
        })),
    }
}

fn main1_engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("swamp", own), deck_with("island", opposing)]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

// ── Flashback compositions ───────────────────────────────────────────────

#[test]
fn q157_flashback_canary_simplest_moan_creates_two_zombies_and_flashbacks() {
    let mut e = main1_engine(157_010_001, &[], &[]);
    let moan = inject_card_into_hand(&mut e, 0, "moan_of_the_unhallowed");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "moan_of_the_unhallowed");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Moan for {2}{B}{B}");
    resolve_entire_stack_two_player(&mut e);

    let printed = battlefield_token_oids(&e, 0, "zombie_b_2_2");
    assert_eq!(printed.len(), 2, "two printed 2/2 Zombie tokens");
    for token in &printed {
        assert!(e.state.objects[token].is_token(), "the Zombie is a token");
        let c = e.characteristics(*token).expect("token characteristics");
        assert_eq!((c.power, c.toughness), (Some(2), Some(2)));
        assert_eq!(c.colors, [tricerules_cards::Color::Black]);
        assert!(c.types.iter().any(|t| t == "Zombie"));
    }
    assert!(
        battlefield_token_oids(&e, 1, "zombie_b_2_2").is_empty(),
        "only the caster creates Zombies"
    );
    assert_eq!(e.state.objects[&moan].zone, Zone::Graveyard);

    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 5,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &flashback_command(&e, moan, vec![], 0))
        .expect("flashback for {5}{B}{B}");
    resolve_entire_stack_two_player(&mut e);

    let after = battlefield_token_oids(&e, 0, "zombie_b_2_2");
    assert_eq!(after.len(), 4, "the flashback creates two more Zombies");
    for token in &after {
        assert!(e.state.objects[token].is_token(), "every Zombie is a token");
    }
    assert_eq!(
        e.state.objects[&moan].zone,
        Zone::Exile,
        "CR 702.34a: a flashback spell is exiled instead of changing zones"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 5,
            ..Default::default()
        },
    );
    assert!(
        e.apply_scenario_command(0, &flashback_command(&e, moan, vec![], 0))
            .is_err(),
        "an exiled flashback card cannot be cast again"
    );
}

#[test]
fn q157_flashback_canary_hardest_devils_play_uses_x_on_both_casts() {
    let mut e = main1_engine(157_010_002, &[], &[]);
    let play = inject_card_into_hand(&mut e, 0, "devils_play");
    let bears = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "devils_play");
    e.apply_scenario_command(0, &cast_spell_x(slot, target_player(1), 2))
        .expect("cast Devil's Play with X=2");
    let devils_play_face = tricerules_cards::registry::global()
        .get("devils_play")
        .expect("definition")
        .primary_face();
    let printed = e.state.stack.last().expect("spell on stack");
    assert_eq!(printed.chosen_x, 2);
    assert_eq!(
        devils_play_face
            .mana_cost
            .mana_value_on_stack(printed.chosen_x),
        3,
        "printed {{X}}{{R}} with X=2 has mana value 3"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 18, "2 damage to the chosen player");

    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 3,
            c: 3,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &flashback_command(&e, play, target(bears), 3))
        .expect("flashback with X=3 for {3}{R}{R}{R}");
    let printed = e.state.stack.last().expect("spell on stack");
    assert_eq!(printed.chosen_x, 3);
    assert_eq!(
        devils_play_face
            .mana_cost
            .mana_value_on_stack(printed.chosen_x),
        4,
        "flashback keeps the printed mana value, not the alternative cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bears].damage, 3,
        "3 damage to the creature"
    );
    assert_eq!(e.state.objects[&play].zone, Zone::Exile);

    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 3,
            c: 3,
            ..Default::default()
        },
    );
    assert!(
        e.apply_scenario_command(0, &flashback_command(&e, play, target(bears), 3))
            .is_err(),
        "an exiled flashback card cannot be recast"
    );
}

#[test]
fn q157_flashback_self_reflection_copies_the_chosen_creature_and_exiles() {
    let mut e = main1_engine(157_010_003, &[], &[]);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let lion = inject_creature_on_battlefield(&mut e, 0, "silvercoat_lion");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let reflection = inject_card_into_hand(&mut e, 0, "self-reflection");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            c: 4,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "self-reflection");
    let before = e.state.command_index;
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, target(opposing)))
            .is_err(),
        "the printed target is a creature you control"
    );
    assert_eq!(e.state.command_index, before);
    e.apply_scenario_command(0, &cast_spell(slot, target(bears)))
        .expect("cast Self-Reflection");
    resolve_entire_stack_two_player(&mut e);

    let tokens = battlefield_token_oids(&e, 0, "grizzly_bears");
    let copy = tokens
        .iter()
        .copied()
        .find(|oid| *oid != bears)
        .expect("one token copy");
    assert!(e.state.objects[&copy].is_token(), "the copy is a token");
    let c = e.characteristics(copy).expect("copy characteristics");
    assert_eq!((c.power, c.toughness), (Some(2), Some(2)));
    assert_eq!(c.colors, [tricerules_cards::Color::Green]);
    assert!(c.types.iter().any(|t| t == "Bear"));
    assert_ne!(copy, bears, "the copy is a new object, not the original");

    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &flashback_command(&e, reflection, target(lion), 0))
        .expect("flashback for {3}{U}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&reflection].zone, Zone::Exile);
    let bears_copies = battlefield_token_oids(&e, 0, "grizzly_bears");
    assert_eq!(
        bears_copies.len(),
        2,
        "the copy joined the original Grizzly Bears"
    );
    for oid in bears_copies.iter().filter(|oid| **oid != bears) {
        assert!(
            e.state.objects[oid].is_token(),
            "the flashback copy is a token"
        );
    }
    let lion_copies = battlefield_token_oids(&e, 0, "silvercoat_lion");
    assert_eq!(
        lion_copies.len(),
        2,
        "the flashback copied the second chosen creature"
    );
    for oid in lion_copies.iter().filter(|oid| **oid != lion) {
        assert!(
            e.state.objects[oid].is_token(),
            "the flashback copy is a token"
        );
    }
    assert!(
        battlefield_token_oids(&e, 1, "zombie_b_2_2").is_empty(),
        "Self-Reflection creates no Zombies for the opponent either"
    );
}

#[test]
fn q157_flashback_self_reflection_fizzles_a_stale_copy_target() {
    let mut e = main1_engine(157_010_004, &[], &[]);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let reflection = inject_card_into_hand(&mut e, 0, "self-reflection");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            c: 4,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "self-reflection");
    e.apply_scenario_command(0, &cast_spell(slot, target(bears)))
        .expect("cast Self-Reflection");
    move_permanent_to_graveyard(&mut e, 0, bears);
    resolve_entire_stack_two_player(&mut e);
    assert!(
        battlefield_token_oids(&e, 0, "grizzly_bears").is_empty(),
        "a stale sole creature target creates no token"
    );
    assert_eq!(e.state.objects[&reflection].zone, Zone::Graveyard);
}

// ── Creature-damage spells ───────────────────────────────────────────────

#[test]
fn q157_damage_canary_simplest_first_volley_hits_creature_and_controller() {
    let mut e = main1_engine(157_020_001, &[], &[]);
    let bears = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    inject_card_into_hand(&mut e, 0, "first_volley");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "first_volley");
    let before = e.state.command_index;
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
            .is_err(),
        "First Volley targets only a creature"
    );
    assert_eq!(e.state.command_index, before);
    e.apply_scenario_command(0, &cast_spell(slot, target(bears)))
        .expect("cast First Volley");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bears].damage, 1,
        "1 damage to the creature"
    );
    assert_eq!(e.state.players[1].life, 19, "1 damage to its controller");
}

#[test]
fn q157_damage_canary_hardest_ambuscade_pumps_then_deals_its_power() {
    let mut e = main1_engine(157_020_002, &[], &[]);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opposing = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 3);
    inject_card_into_hand(&mut e, 0, "ambuscade");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "ambuscade");
    let before = e.state.command_index;
    for illegal in [
        grouped_targets(&[(own, 1), (opposing, 0)]),
        grouped_targets(&[(opposing, 0), (own, 1)]),
        grouped_targets(&[(own, 0), (own, 1)]),
    ] {
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, illegal))
                .is_err(),
            "each printed target group keeps its own controller scope"
        );
        assert_eq!(e.state.command_index, before);
    }
    e.apply_scenario_command(
        0,
        &cast_spell(slot, grouped_targets(&[(own, 0), (opposing, 1)])),
    )
    .expect("cast Ambuscade");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.effective_power(own), Some(3), "+1/+0 until end of turn");
    assert_eq!(e.effective_toughness(own), Some(2));
    assert_eq!(
        e.state.objects[&opposing].zone,
        Zone::Graveyard,
        "the pumped 3 power is lethal to a 3/3"
    );
}

#[test]
fn q157_damage_ambuscade_keeps_the_pump_when_the_opposing_target_leaves() {
    let mut e = main1_engine(157_020_003, &[], &[]);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opposing = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 3);
    inject_card_into_hand(&mut e, 0, "ambuscade");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "ambuscade");
    e.apply_scenario_command(
        0,
        &cast_spell(slot, grouped_targets(&[(own, 0), (opposing, 1)])),
    )
    .expect("cast Ambuscade");
    move_permanent_to_graveyard(&mut e, 1, opposing);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(own),
        Some(3),
        "the 2017-07-14 ruling keeps the pump even without a damage recipient"
    );
    assert_eq!(e.effective_toughness(own), Some(2));
}

#[test]
fn q157_damage_ambuscade_has_no_effect_when_your_creature_leaves() {
    let mut e = main1_engine(157_020_005, &[], &[]);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opposing = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 3);
    inject_card_into_hand(&mut e, 0, "ambuscade");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "ambuscade");
    e.apply_scenario_command(
        0,
        &cast_spell(slot, grouped_targets(&[(own, 0), (opposing, 1)])),
    )
    .expect("cast Ambuscade");
    move_permanent_to_graveyard(&mut e, 0, own);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&opposing].damage, 0,
        "the 2017-07-14 ruling says the whole spell has no effect"
    );
    assert_eq!(e.state.objects[&opposing].zone, Zone::Battlefield);
}

#[test]
fn q157_damage_blastfire_bolt_deals_five_and_destroys_each_attached_equipment() {
    let mut e = main1_engine(157_020_004, &[], &[]);
    let target_creature = inject_creature_with_stats(&mut e, 1, "colossal_dreadmaw", 6, 6);
    let bonesplitter = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let short_sword = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    let aura = inject_permanent_on_battlefield(&mut e, 0, "holy_strength");
    for attachment in [bonesplitter, short_sword, aura] {
        e.state
            .objects
            .get_mut(&attachment)
            .expect("attachment")
            .attached_to = Some(tricerules_core::AttachmentRecipient::Object(
            target_creature,
        ));
    }
    inject_card_into_hand(&mut e, 0, "blastfire_bolt");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 5,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "blastfire_bolt");
    let before = e.state.command_index;
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
            .is_err(),
        "Blastfire Bolt targets only a creature"
    );
    assert_eq!(e.state.command_index, before);
    e.apply_scenario_command(0, &cast_spell(slot, target(target_creature)))
        .expect("cast Blastfire Bolt");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target_creature].damage, 5);
    assert_eq!(e.state.objects[&bonesplitter].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&short_sword].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&aura].zone,
        Zone::Battlefield,
        "only Equipment is destroyed"
    );
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(
            target_creature
        ))
    );
}

#[test]
fn q157_damage_blastfire_bolt_targets_a_bare_creature_and_fizzles_a_stale_target() {
    let mut e = main1_engine(157_020_006, &[], &[]);
    let bare = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    let equipped = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    let short_sword = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    e.state
        .objects
        .get_mut(&short_sword)
        .expect("sword")
        .attached_to = Some(tricerules_core::AttachmentRecipient::Object(equipped));

    for target_creature in [bare, equipped] {
        inject_card_into_hand(&mut e, 0, "blastfire_bolt");
        give_mana(
            &mut e,
            0,
            ManaGift {
                r: 1,
                c: 5,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&e, 0, "blastfire_bolt");
        e.apply_scenario_command(0, &cast_spell(slot, target(target_creature)))
            .expect("cast Blastfire Bolt");
        if target_creature == equipped {
            move_permanent_to_graveyard(&mut e, 1, equipped);
        }
        resolve_entire_stack_two_player(&mut e);
    }

    assert_eq!(
        e.state.objects[&bare].damage, 5,
        "a creature with no Equipment is still a legal target"
    );
    assert_eq!(
        e.state.objects[&short_sword].zone,
        Zone::Battlefield,
        "a stale sole target destroys no Equipment"
    );
    assert_eq!(
        e.state.objects[&short_sword].attached_to, None,
        "the Equipment becomes unattached when its creature leaves, but is not destroyed"
    );
}

#[test]
fn q157_damage_ground_assault_and_stonefury_scale_with_your_lands() {
    for (index, card) in ["ground_assault", "stonefury"].into_iter().enumerate() {
        let mut e = main1_engine(157_020_010 + index as u64, &[], &[]);
        let target_creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
        for _ in 0..3 {
            inject_permanent_on_battlefield(&mut e, 0, "forest");
        }
        inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
        inject_permanent_on_battlefield(&mut e, 1, "forest");
        let slot = if card == "ground_assault" {
            inject_card_into_hand(&mut e, 0, card);
            give_mana(
                &mut e,
                0,
                ManaGift {
                    r: 1,
                    g: 1,
                    ..Default::default()
                },
            );
            hand_index_for_card(&e, 0, card)
        } else {
            inject_card_into_hand(&mut e, 0, card);
            give_mana(
                &mut e,
                0,
                ManaGift {
                    r: 2,
                    c: 3,
                    ..Default::default()
                },
            );
            hand_index_for_card(&e, 0, card)
        };
        e.apply_scenario_command(0, &cast_spell(slot, target(target_creature)))
            .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
        inject_permanent_on_battlefield(&mut e, 0, "forest");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&target_creature].damage, 4,
            "{card}: the count is read at resolution and only the caster's lands count"
        );
    }
}

#[test]
fn q157_damage_spells_fizzle_stale_sole_targets() {
    let mut e = main1_engine(157_020_020, &[], &[]);
    let bears = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    inject_card_into_hand(&mut e, 0, "first_volley");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "first_volley");
    e.apply_scenario_command(0, &cast_spell(slot, target(bears)))
        .expect("cast First Volley");
    move_permanent_to_graveyard(&mut e, 1, bears);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life, 20,
        "the controller damage depends on the same stale creature target"
    );
}

// ── Tap-a-creature self-pump ─────────────────────────────────────────────

#[test]
fn q157_tap_pump_canary_simplest_bramblesnap_taps_another_creature_and_pumps() {
    let mut e = main1_engine(157_030_001, &[], &[]);
    let snap = inject_creature_with_stats(&mut e, 0, "bramblesnap", 1, 1);
    let helper = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(e.effective_has_keyword(snap, Keyword::Trample));
    e.apply_scenario_command(
        0,
        &activate_ability_with_costs(snap, 0, vec![], vec![tap_selection(&e, 0, helper)]),
    )
    .expect("tap another creature as the cost");
    assert!(
        e.state.objects[&helper].tapped,
        "the chosen creature is tapped"
    );
    assert!(!e.state.objects[&snap].tapped, "the source is not tapped");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.effective_power(snap), Some(2));
    assert_eq!(e.effective_toughness(snap), Some(2));
}

#[test]
fn q157_tap_pump_canary_hardest_llanowar_behemoth_can_tap_itself_and_repeat() {
    let mut e = main1_engine(157_030_002, &[], &[]);
    let behemoth = inject_creature_with_stats(&mut e, 0, "llanowar_behemoth", 4, 4);
    e.apply_scenario_command(
        0,
        &activate_ability_with_costs(behemoth, 0, vec![], vec![tap_selection(&e, 0, behemoth)]),
    )
    .expect("the 2008-04-01 ruling permits tapping the source itself");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&behemoth].tapped);
    assert_eq!(e.effective_power(behemoth), Some(5));
    assert_eq!(e.effective_toughness(behemoth), Some(5));

    let helper = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.apply_scenario_command(
        0,
        &activate_ability_with_costs(behemoth, 0, vec![], vec![tap_selection(&e, 0, helper)]),
    )
    .expect("a tapped source can still pay by tapping another creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.effective_power(behemoth), Some(6));
    assert_eq!(e.effective_toughness(behemoth), Some(6));
}

#[test]
fn q157_tap_pump_rejects_tapped_and_opposing_creatures_as_the_cost() {
    let mut e = main1_engine(157_030_003, &[], &[]);
    let ascetic = inject_creature_with_stats(&mut e, 0, "topan_ascetic", 2, 2);
    let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let own_tapped = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state.objects.get_mut(&own_tapped).expect("own").tapped = true;
    for selection in [opponent, own_tapped] {
        let before = e.state.command_index;
        assert!(
            e.apply_scenario_command(
                0,
                &activate_ability_with_costs(
                    ascetic,
                    0,
                    vec![],
                    vec![tap_selection(&e, 0, selection)]
                )
            )
            .is_err(),
            "only an untapped creature you control can pay"
        );
        assert_eq!(e.state.command_index, before);
        assert!(!e.state.objects[&ascetic].tapped);
        assert_eq!(e.effective_power(ascetic), Some(2));
    }
}

#[test]
fn q157_tap_pump_accepts_a_zero_power_payer_and_rejects_two_payers() {
    let mut e = main1_engine(157_030_005, &[], &[]);
    let snap = inject_creature_with_stats(&mut e, 0, "bramblesnap", 1, 1);
    let zero = inject_creature_with_stats(&mut e, 0, "ornithopter", 0, 2);
    e.apply_scenario_command(
        0,
        &activate_ability_with_costs(snap, 0, vec![], vec![tap_selection(&e, 0, zero)]),
    )
    .expect("the cost is one creature, not one power");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.effective_power(snap), Some(2));
    assert!(e.state.objects[&zero].tapped);

    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let mut two = tap_selection(&e, 0, first);
    let Some(Selection::BattlefieldObjects(refs)) = two.selection.as_mut() else {
        unreachable!()
    };
    refs.objects.push(CostObjectRef {
        object_id: second,
        zone_change_generation: e
            .state
            .zone_change_generation
            .get(&second)
            .copied()
            .unwrap_or(0),
    });
    let before = e.state.command_index;
    assert!(
        e.apply_scenario_command(0, &activate_ability_with_costs(snap, 0, vec![], vec![two]))
            .is_err(),
        "the printed cost taps exactly one creature"
    );
    assert_eq!(e.state.command_index, before);
    assert_eq!(e.effective_power(snap), Some(2));
}

#[test]
fn q157_tap_pump_requires_an_untapped_creature_you_control() {
    let mut e = main1_engine(157_030_006, &[], &[]);
    let ascetic = inject_creature_with_stats(&mut e, 0, "topan_ascetic", 2, 2);
    let only_other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state.objects.get_mut(&ascetic).expect("ascetic").tapped = true;
    e.state.objects.get_mut(&only_other).expect("other").tapped = true;
    let before = e.state.command_index;
    assert!(
        e.apply_scenario_command(0, &activate_ability_with_costs(ascetic, 0, vec![], vec![]))
            .is_err(),
        "with no untapped creature you control the cost cannot be paid"
    );
    assert_eq!(e.state.command_index, before);
    assert_eq!(e.effective_power(ascetic), Some(2));
}

#[test]
fn q157_tap_pump_a_summoning_sick_creature_can_pay_the_tap_cost() {
    let mut e = main1_engine(157_030_004, &[], &[]);
    let snap = inject_creature_with_stats(&mut e, 0, "bramblesnap", 1, 1);
    let fresh = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state
        .objects
        .get_mut(&fresh)
        .expect("fresh")
        .summoning_sick = true;
    e.apply_scenario_command(
        0,
        &activate_ability_with_costs(snap, 0, vec![], vec![tap_selection(&e, 0, fresh)]),
    )
    .expect("the cost has no tap symbol, so summoning sickness does not stop it");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&fresh].tapped);
    assert_eq!(e.effective_power(snap), Some(2));
}
