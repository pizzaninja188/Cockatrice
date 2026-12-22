//! Actual-card scenarios for the queue-v158 cohorts.
//!
//! Adventure vanilla fronts, counted life gain, and Eldrazi Scion entry triggers. Expectations are
//! printed Oracle values or Comprehensive Rules consequences, never values read back from the
//! definitions under test.
//!
//! CR 119.3 (life gain), 122.1 (counters), 201.5/716.1-716.3 (Adventure), 601.2b/h (alternative
//! costs), 603.6a (entry triggers), 608.2b (stale targets), 608.2h (resolution-time counts),
//! 702.9 (flying), 702.34 (flashback) and 702.114 (devoid).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{CastMethod, CastSpell, RuledCommand, TargetRef};

fn target(object_id: u32) -> Vec<TargetRef> {
    target_object(object_id)
}

fn game(seed: u64, ours: &[&str], theirs: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("forest", ours), deck_with("island", theirs)]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn flashback_command(engine: &GameEngine, object_id: u32, targets: Vec<TargetRef>) -> RuledCommand {
    let generation = engine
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
            x_value: 0,
            ..Default::default()
        })),
    }
}

fn adventure_exile_card(engine: &mut GameEngine, card_id: &str, face_name: &str) -> u32 {
    let card = engine.state.players[0]
        .exile
        .iter()
        .copied()
        .find(|&object| engine.state.objects[&object].card_id == card_id)
        .unwrap_or_else(|| panic!("{card_id}: not in exile"));
    assert!(
        engine.initial_response_batch().legal_by_player[&0]
            .zone_cast_actions
            .iter()
            .any(|action| action.object_id == card && action.card_name == face_name),
        "{card_id}: missing the Adventure creature cast permission"
    );
    card
}

fn cast_creature_from_adventure_exile(engine: &mut GameEngine, card_id: &str) -> u32 {
    let face_name = tricerules_cards::registry::global()
        .get(card_id)
        .expect("registered Adventure card")
        .primary_face()
        .name
        .clone();
    let action = engine.initial_response_batch().legal_by_player[&0]
        .zone_cast_actions
        .iter()
        .find(|action| action.card_name == face_name)
        .unwrap_or_else(|| panic!("{card_id}: Adventure exile action"))
        .clone();
    let cast = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(exile_cast_source(
                action.object_id,
                engine.state.zone_change_generation[&action.object_id],
            )),
            face_index: 0,
            casting_permission_id: action.casting_permission_id,
            ..Default::default()
        })),
    };
    engine
        .apply_scenario_command(0, &cast)
        .expect("cast the creature from Adventure exile");
    resolve_entire_stack_two_player(engine);
    action.object_id
}

fn move_to_graveyard(engine: &mut GameEngine, player: usize, object: u32) {
    engine.state.players[player]
        .battlefield
        .retain(|candidate| *candidate != object);
    engine.state.players[player].graveyard.push(object);
    engine.state.objects.get_mut(&object).expect("object").zone = Zone::Graveyard;
    *engine
        .state
        .zone_change_generation
        .entry(object)
        .or_default() += 1;
}

fn assert_scion_token(engine: &mut GameEngine, token_id: &str, power: u32) {
    let tokens = battlefield_token_oids(engine, 0, token_id);
    assert_eq!(tokens.len(), 1, "exactly one Scion token was created");
    assert!(
        battlefield_token_oids(engine, 1, token_id).is_empty(),
        "only the caster creates the Scion"
    );
    let token = tokens[0];
    let characteristics = engine
        .characteristics(token)
        .expect("token characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Eldrazi"));
    assert!(characteristics.has_type("Scion"));
    assert!(characteristics.colors.is_empty(), "the Scion is colorless");
    assert_eq!(characteristics.power, Some(power));
    assert_eq!(characteristics.toughness, Some(1));

    let definition = tricerules_cards::registry::global()
        .get(token_id)
        .expect("Scion token definition");
    let ability = definition
        .primary_face()
        .activated_abilities
        .first()
        .expect("sacrifice-for-colorless ability");
    assert!(ability.is_mana_ability());

    let mana_before = engine.state.players[0].mana_pool.unrestricted().colorless;
    apply_ability(engine, 0, token, 0, vec![]).expect("sacrifice the Scion for {C}");
    assert_eq!(
        engine.state.players[0].mana_pool.unrestricted().colorless,
        mana_before + 1
    );
    assert!(
        engine.state.stack.is_empty(),
        "the mana ability uses no stack"
    );
    assert!(battlefield_token_oids(engine, 0, token_id).is_empty());
}

// ── Adventure vanilla fronts ───────────────────────────────────────────────

#[test]
fn q158_adventure_canary_simplest_embereth_shieldbreaker_destroys_artifact_and_returns_creature() {
    let mut engine = game(158_010_001, &[], &[]);
    let artifact = inject_permanent_on_battlefield(&mut engine, 1, "golden_egg");
    let card = inject_card_into_hand(&mut engine, 0, "embereth_shieldbreaker_battle_display");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "embereth_shieldbreaker_battle_display");
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target(artifact), 1))
        .expect("cast Battle Display for {R}");
    resolve_entire_stack_two_player(&mut engine);

    assert_eq!(
        engine.state.objects[&artifact].zone,
        Zone::Graveyard,
        "Battle Display destroys the chosen artifact"
    );
    adventure_exile_card(
        &mut engine,
        "embereth_shieldbreaker_battle_display",
        "Embereth Shieldbreaker",
    );

    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let returned =
        cast_creature_from_adventure_exile(&mut engine, "embereth_shieldbreaker_battle_display");
    assert_eq!(returned, card);
    assert_eq!(engine.state.objects[&returned].zone, Zone::Battlefield);
    let characteristics = engine
        .characteristics(returned)
        .expect("creature characteristics");
    assert_eq!(characteristics.power, Some(2));
    assert_eq!(characteristics.toughness, Some(1));
    assert!(characteristics.has_type("Human"));
    assert!(characteristics.has_type("Knight"));
}

#[test]
fn q158_adventure_canary_hardest_on_alert_pumps_and_untaps_already_untapped() {
    let mut engine = game(158_010_002, &[], &[]);
    let bears = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 2, 2);
    assert!(!engine.state.objects[&bears].tapped);
    inject_card_into_hand(&mut engine, 0, "silverflame_squire_on_alert");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "silverflame_squire_on_alert");
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target(bears), 1))
        .expect("cast On Alert for {2}{W}");
    resolve_entire_stack_two_player(&mut engine);

    let characteristics = engine.characteristics(bears).expect("pumped creature");
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(4), Some(4)),
        "On Alert gives exactly +2/+2 to an already-untapped creature"
    );
    assert!(
        !engine.state.objects[&bears].tapped,
        "the target stays untapped"
    );
    adventure_exile_card(
        &mut engine,
        "silverflame_squire_on_alert",
        "Silverflame Squire",
    );

    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let returned = cast_creature_from_adventure_exile(&mut engine, "silverflame_squire_on_alert");
    let characteristics = engine
        .characteristics(returned)
        .expect("creature characteristics");
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(2), Some(1))
    );
}

#[test]
fn q158_adventure_on_alert_untaps_a_tapped_creature() {
    let mut engine = game(158_010_006, &[], &[]);
    let bears = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 2, 2);
    engine
        .state
        .objects
        .get_mut(&bears)
        .expect("tapped creature")
        .tapped = true;
    inject_card_into_hand(&mut engine, 0, "silverflame_squire_on_alert");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "silverflame_squire_on_alert");
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target(bears), 1))
        .expect("cast On Alert for {2}{W}");
    resolve_entire_stack_two_player(&mut engine);

    assert!(
        !engine.state.objects[&bears].tapped,
        "the printed untap clause untaps a tapped target"
    );
    let characteristics = engine.characteristics(bears).expect("pumped creature");
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(4), Some(4))
    );
    adventure_exile_card(
        &mut engine,
        "silverflame_squire_on_alert",
        "Silverflame Squire",
    );
}

#[test]
fn q158_adventure_canaries_shields_might_and_oaken_boon_apply_exact_printed_values() {
    let mut engine = game(158_010_003, &[], &[]);
    let bears = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut engine, 0, "garenbrig_carver_shields_might");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "garenbrig_carver_shields_might");
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target(bears), 1))
        .expect("cast Shield's Might for {1}{G}");
    resolve_entire_stack_two_player(&mut engine);
    let characteristics = engine.characteristics(bears).expect("pumped creature");
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(4), Some(4))
    );
    adventure_exile_card(
        &mut engine,
        "garenbrig_carver_shields_might",
        "Garenbrig Carver",
    );

    end_active_turn(&mut engine, 0);
    let characteristics = engine
        .characteristics(bears)
        .expect("creature after cleanup");
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(2), Some(2)),
        "the +2/+2 ends with the turn"
    );

    let mut engine = game(158_010_004, &[], &[]);
    let bears = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut engine, 0, "tuinvale_treefolk_oaken_boon");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "tuinvale_treefolk_oaken_boon");
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target(bears), 1))
        .expect("cast Oaken Boon for {3}{G}");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&bears].counters[&CounterKind::PlusOnePlusOne],
        2,
        "Oaken Boon puts exactly two +1/+1 counters on the target"
    );
    let characteristics = engine.characteristics(bears).expect("countered creature");
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(4), Some(4))
    );
    adventure_exile_card(
        &mut engine,
        "tuinvale_treefolk_oaken_boon",
        "Tuinvale Treefolk",
    );
}

#[test]
fn q158_adventure_stale_and_nonartifact_targets_keep_the_card_in_hand() {
    let mut engine = game(158_010_005, &[], &[]);
    let bears = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut engine, 0, "embereth_shieldbreaker_battle_display");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "embereth_shieldbreaker_battle_display");
    let card = engine.state.players[0].hand[slot];
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell_face(slot, target(bears), 1))
            .is_err(),
        "Battle Display must reject a nonartifact target"
    );
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Hand,
        "the rejected card stays in hand"
    );

    let artifact = inject_permanent_on_battlefield(&mut engine, 1, "golden_egg");
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target(artifact), 1))
        .expect("cast Battle Display at the artifact");
    move_to_graveyard(&mut engine, 1, artifact);
    resolve_entire_stack_two_player(&mut engine);

    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Graveyard,
        "a resolving Adventure spell whose only target is stale is not exiled"
    );
    assert!(
        engine.initial_response_batch().legal_by_player[&0]
            .zone_cast_actions
            .iter()
            .all(|action| action.object_id != card),
        "no creature cast permission is created when the Adventure spell fails to resolve"
    );
}

#[test]
fn q158_adventure_targeted_halves_reject_noncreature_and_fizzle_on_stale_targets() {
    let cases = [
        (
            "garenbrig_carver_shields_might",
            ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "silverflame_squire_on_alert",
            ManaGift {
                w: 2,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "tuinvale_treefolk_oaken_boon",
            ManaGift {
                g: 1,
                c: 3,
                ..Default::default()
            },
        ),
    ];
    for (index, (card_id, gift)) in cases.into_iter().enumerate() {
        let mut engine = game(158_010_010 + index as u64, &[], &[]);
        inject_card_into_hand(&mut engine, 0, card_id);
        give_mana(&mut engine, 0, gift);
        let slot = hand_index_for_card(&engine, 0, card_id);
        let card = engine.state.players[0].hand[slot];
        assert!(
            engine
                .apply_scenario_command(0, &cast_spell_face(slot, target_player(1), 1))
                .is_err(),
            "{card_id}: the Adventure half must reject a noncreature target"
        );
        assert_eq!(
            engine.state.objects[&card].zone,
            Zone::Hand,
            "{card_id}: the rejected card stays in hand"
        );

        let creature = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
        engine
            .apply_scenario_command(0, &cast_spell_face(slot, target(creature), 1))
            .expect("cast the Adventure half at a legal creature target");
        move_to_graveyard(&mut engine, 1, creature);
        resolve_entire_stack_two_player(&mut engine);

        assert_eq!(
            engine.state.objects[&card].zone,
            Zone::Graveyard,
            "{card_id}: a fizzled Adventure spell is not exiled"
        );
        assert!(
            engine.initial_response_batch().legal_by_player[&0]
                .zone_cast_actions
                .iter()
                .all(|action| action.object_id != card),
            "{card_id}: no creature cast permission is created when the Adventure fizzles"
        );
    }
}

// ── Counted life gain ──────────────────────────────────────────────────────

#[test]
fn q158_life_canary_festival_of_trokin_counts_creatures_at_resolution() {
    let mut engine = game(158_020_001, &[], &[]);
    inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    inject_creature_on_battlefield(&mut engine, 0, "silvercoat_lion");
    inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "festival_of_trokin");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            ..Default::default()
        },
    );
    assert_eq!(engine.state.players[0].life, 20);
    let slot = hand_index_for_card(&engine, 0, "festival_of_trokin");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Festival of Trokin for {W}");

    // The count is taken as the spell resolves, so a creature that arrives while it is on the
    // stack is included; the opponent's creature is not.
    inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.players[0].life, 26,
        "three creatures you control produce exactly six life"
    );
    assert_eq!(
        engine.state.players[1].life, 20,
        "the opponent's creature is excluded"
    );
}

#[test]
fn q158_life_canary_hardest_folk_medicine_flashbacks_and_exiles() {
    let mut engine = game(158_020_002, &[], &[]);
    for _ in 0..3 {
        inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    }
    let medicine = inject_card_into_hand(&mut engine, 0, "folk_medicine");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "folk_medicine");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Folk Medicine for {2}{G}");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[0].life, 23, "one life per creature");
    assert_eq!(engine.state.objects[&medicine].zone, Zone::Graveyard);

    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &flashback_command(&engine, medicine, vec![]))
        .expect("flashback Folk Medicine for {1}{W}");
    let printed = engine.state.stack.last().expect("spell on stack");
    let printed_face = tricerules_cards::registry::global()
        .get("folk_medicine")
        .expect("definition")
        .primary_face();
    assert_eq!(
        printed_face.mana_cost.mana_value_on_stack(printed.chosen_x),
        3,
        "flashback keeps the printed mana value, not the alternative cost"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.players[0].life, 26,
        "the flashback gains three more life"
    );
    assert_eq!(
        engine.state.objects[&medicine].zone,
        Zone::Exile,
        "a flashback spell is exiled instead of changing zones"
    );
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    assert!(
        engine
            .apply_scenario_command(0, &flashback_command(&engine, medicine, vec![]))
            .is_err(),
        "an exiled flashback card cannot be cast again"
    );
}

#[test]
fn q158_life_peach_garden_oath_zero_creatures_gains_nothing() {
    let mut engine = game(158_020_003, &[], &[]);
    inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "peach_garden_oath");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "peach_garden_oath");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Peach Garden Oath for {W}");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.players[0].life, 20,
        "zero creatures you control means no life gain"
    );
}

// ── Eldrazi Scion entry triggers ───────────────────────────────────────────

#[test]
fn q158_scion_canary_scion_summoner_creates_one_colorless_1_1() {
    let mut engine = game(158_030_001, &[], &[]);
    let summoner = inject_card_into_hand(&mut engine, 0, "scion_summoner");
    let in_hand = engine
        .characteristics(summoner)
        .expect("card characteristics");
    assert!(
        in_hand.colors.is_empty(),
        "Devoid makes the card colorless in hand"
    );
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "scion_summoner");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Scion Summoner for {2}{G}");
    resolve_entire_stack_two_player(&mut engine);

    assert_eq!(engine.state.objects[&summoner].zone, Zone::Battlefield);
    let characteristics = engine
        .characteristics(summoner)
        .expect("Summoner characteristics");
    assert!(
        characteristics.colors.is_empty(),
        "Devoid is colorless on the battlefield"
    );
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(2), Some(2))
    );
    assert_scion_token(&mut engine, "eldrazi_scion_c_1_1", 1);
}

#[test]
fn q158_scion_canary_hardest_skyspawner_devoid_flying_and_token() {
    let mut engine = game(158_030_002, &[], &[]);
    let skyspawner = inject_card_into_hand(&mut engine, 0, "eldrazi_skyspawner");
    let in_hand = engine
        .characteristics(skyspawner)
        .expect("Skyspawner characteristics in hand");
    assert!(
        in_hand.colors.is_empty(),
        "Devoid makes the card colorless in hand"
    );
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "eldrazi_skyspawner");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Eldrazi Skyspawner for {2}{U}");
    resolve_entire_stack_two_player(&mut engine);

    let characteristics = engine
        .characteristics(skyspawner)
        .expect("Skyspawner characteristics");
    assert!(
        characteristics.colors.is_empty(),
        "Devoid is colorless on the battlefield"
    );
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(2), Some(1))
    );
    assert!(
        characteristics.keywords.contains(&Keyword::Flying),
        "the Skyspawner has flying"
    );
    assert_scion_token(&mut engine, "eldrazi_scion_c_1_1", 1);
}

#[test]
fn q158_scion_incubator_drone_creates_one_colorless_1_1_scion() {
    let mut engine = game(158_030_003, &[], &[]);
    let drone = inject_card_into_hand(&mut engine, 0, "incubator_drone");
    let in_hand = engine
        .characteristics(drone)
        .expect("Drone characteristics in hand");
    assert!(
        in_hand.colors.is_empty(),
        "Devoid makes the card colorless in hand"
    );
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "incubator_drone");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Incubator Drone for {3}{U}");
    resolve_entire_stack_two_player(&mut engine);

    let characteristics = engine
        .characteristics(drone)
        .expect("Drone characteristics");
    assert!(
        characteristics.colors.is_empty(),
        "Devoid is colorless on the battlefield"
    );
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(2), Some(3))
    );
    assert_scion_token(&mut engine, "eldrazi_scion_c_1_1", 1);
}
