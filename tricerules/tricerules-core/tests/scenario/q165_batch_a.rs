//! Actual-card scenarios for the queue-v165 cohorts.
//!
//! * `q165-01-shrink-compositions`: Agony Warp, Ichor Slick, Blight Grenade.
//! * `q165-02-counter-entry-creatures`: Krakilin, Spiteful Squad, Suntouched Myr.
//! * `q165-03-static-only-creatures`: Icehide Golem, Yargle, Inkwell Leviathan,
//!   Melira's Keepers, Graceful Adept.
//!
//! Every expected value comes from the pinned printed Oracle text or the Comprehensive Rules.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_cards::CounterKind;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    AbilitySourceZone, ActivateAbility, CastMethod, CastSource, ChooseTriggerTarget,
    ResolutionChoiceDecision, RuledCommand, SubmitResolutionChoice, TargetRefKind,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(engine: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let plain = engine.state.players[0].mana_pool.unrestricted();
    (
        plain.white,
        plain.blue,
        plain.black,
        plain.red,
        plain.green,
        plain.colorless,
    )
}

fn cast_targeted_resolve(engine: &mut GameEngine, card_id: &str, gift: ManaGift, target: u32) {
    cast_from_hand(engine, 0, card_id, gift, target_object(target));
    resolve_entire_stack_two_player(engine);
}

fn game(seed: u64, p0_land: &str, p1_land: &str) -> GameEngine {
    let decks = Some(vec![deck_with(p0_land, &[]), deck_with(p1_land, &[])]);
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

fn put_on_top(engine: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_library_card(engine, player, card);
    engine.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    engine.state.players[player].library.push_front(object);
    object
}

fn hand_ability(engine: &GameEngine, source: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: engine
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index: 0,
            ..Default::default()
        })),
    }
}

fn madness_code(engine: &GameEngine, object: u32, targets: Vec<TargetRef>) -> RuledCommand {
    let offer_id = engine
        .state
        .pending_resolution
        .as_ref()
        .expect("madness offer")
        .continuation
        .stack()
        .unwrap()
        .item
        .id as u64;
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            resolution_prompt_id: 0,
            decision: ResolutionChoiceDecision::CastSpell as i32,
            cast_spell: Some(tricerules_proto::ruled::v1::CastSpell {
                source: Some(CastSource {
                    location: Some(
                        tricerules_proto::ruled::v1::cast_source::Location::ExileObjectId(object),
                    ),
                    expected_zone_change_generation: Some(
                        engine.state.zone_change_generation[&object],
                    ),
                }),
                cast_method: CastMethod::Madness as i32,
                casting_permission_id: Some(offer_id),
                targets,
                ..Default::default()
            }),
            ..Default::default()
        })),
    }
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: vec![TargetRef {
                object_id,
                group_index: 0,
                kind: TargetRefKind::Permanent as i32,
                ..Default::default()
            }],
        })),
    }
}

fn cast_from_hand(
    engine: &mut GameEngine,
    player: i32,
    card_id: &str,
    gift: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(engine, player as usize, card_id);
    give_mana(engine, player, gift);
    let slot = hand_index_for_card(engine, player as usize, card_id);
    engine
        .apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    card
}

// ---------------------------------------------------------------------------
// Canaries, simplest card of each family.

#[test]
fn q165_canary_simplest_blight_grenade_destroys_then_shrinks_all_creatures() {
    let mut engine = game(165_001_001, "swamp", "forest");
    let victim = inject_creature_with_stats(&mut engine, 1, "hill_giant", 4, 4);
    let survivor = inject_creature_with_stats(&mut engine, 1, "hill_giant", 4, 4);
    let own = inject_creature_with_stats(&mut engine, 0, "savannah_lions", 2, 2);
    let spell = cast_from_hand(
        &mut engine,
        0,
        "blight_grenade",
        mana(0, 0, 1, 0, 0, 4),
        target_object(victim),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(pool(&engine), (0, 0, 0, 0, 0, 0), "exact {{4}}{{B}}");
    assert_eq!(
        engine.state.objects[&spell].zone,
        Zone::Graveyard,
        "the sorcery resolves"
    );
    assert_eq!(
        engine.state.objects[&victim].zone,
        Zone::Graveyard,
        "the chosen 4/4 is destroyed; the -3/-3 sweep alone would have left it alive as a 1/1"
    );
    assert_eq!(
        (
            engine.effective_power(survivor),
            engine.effective_toughness(survivor)
        ),
        (Some(1), Some(1)),
        "every remaining creature gets -3/-3"
    );
    assert_eq!(
        engine.state.objects[&own].zone,
        Zone::Graveyard,
        "the caster's own 2/2 also dies to -3/-3"
    );
    end_active_turn(&mut engine, 0);
    assert_eq!(
        (
            engine.effective_power(survivor),
            engine.effective_toughness(survivor)
        ),
        (Some(4), Some(4)),
        "the sweep ends at cleanup"
    );
}

#[test]
fn q165_canary_simplest_suntouched_myr_gets_one_counter_per_color_spent() {
    let mut engine = game(165_001_002, "forest", "island");
    let card = cast_from_hand(
        &mut engine,
        0,
        "suntouched_myr",
        mana(0, 1, 0, 0, 2, 0),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(pool(&engine), (0, 0, 0, 0, 0, 0), "exact {{3}}");
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Battlefield,
        "the artifact creature entered"
    );
    assert_eq!(
        engine.state.objects[&card].counter_count(CounterKind::PlusOnePlusOne),
        2,
        "two colors spent means two +1/+1 counters"
    );
    assert_eq!(
        (
            engine.effective_power(card),
            engine.effective_toughness(card)
        ),
        (Some(2), Some(2)),
        "the printed 0/0 body enters as a 2/2"
    );
}

#[test]
fn q165_canary_simplest_yargle_is_a_vanilla_3_9() {
    let mut engine = game(165_001_003, "island", "forest");
    let card = cast_from_hand(
        &mut engine,
        0,
        "yargle,_goliath_of_otaria",
        mana(0, 1, 0, 0, 0, 4),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(pool(&engine), (0, 0, 0, 0, 0, 0), "exact {{4}}{{U}}");
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Battlefield,
        "the legendary creature entered"
    );
    assert_eq!(
        (
            engine.effective_power(card),
            engine.effective_toughness(card)
        ),
        (Some(3), Some(9)),
        "printed 3/9 body"
    );
    assert!(
        !engine.effective_has_keyword(card, Keyword::Trample),
        "the card has no rules text"
    );
}

// ---------------------------------------------------------------------------
// Canaries, hardest card of each family.

#[test]
fn q165_canary_hardest_ichor_slick_cycles_then_casts_for_madness_before_the_draw() {
    let mut engine = game(165_002_001, "swamp", "forest");
    let card = inject_card_into_hand(&mut engine, 0, "ichor_slick");
    let drawn = put_on_top(&mut engine, 0, "grizzly_bears");
    let victim = inject_creature_with_stats(&mut engine, 1, "hill_giant", 4, 4);
    give_mana(&mut engine, 0, mana(0, 0, 0, 0, 0, 2));
    engine
        .apply_scenario_command(0, &hand_ability(&engine, card))
        .expect("cycle Ichor Slick");
    assert_eq!(pool(&engine), (0, 0, 0, 0, 0, 0), "exact cycling {{2}}");
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Exile,
        "the discard replaces to exile for madness"
    );
    assert_eq!(
        engine.state.objects[&drawn].zone,
        Zone::Library,
        "the cycling draw waits behind the madness trigger"
    );
    for _ in 0..4 {
        if engine.state.pending_resolution.is_some() {
            break;
        }
        pass_both_players(&mut engine);
    }
    assert!(
        engine.state.pending_resolution.is_some(),
        "the madness cast offer is pending before the cycling draw"
    );
    assert_eq!(
        engine.state.objects[&drawn].zone,
        Zone::Library,
        "the cycling draw has not resolved while the madness offer is pending"
    );
    give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 3));
    engine
        .apply_scenario_command(0, &madness_code(&engine, card, target_object(victim)))
        .expect("cast Ichor Slick for madness");
    assert_eq!(
        engine.state.objects[&drawn].zone,
        Zone::Library,
        "the cycling draw waits behind the madness spell on the stack"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        pool(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact madness {{3}}{{B}}"
    );
    assert_eq!(
        (
            engine.effective_power(victim),
            engine.effective_toughness(victim)
        ),
        (Some(1), Some(1)),
        "the madness spell's printed -3/-3 applies"
    );
    assert_eq!(
        engine.state.objects[&drawn].zone,
        Zone::Hand,
        "the cycling ability draws only after the madness spell"
    );
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Graveyard,
        "the sorcery cast for madness ends in the graveyard"
    );
}

#[test]
fn q165_canary_hardest_spiteful_squad_snapshots_every_counter_kind_on_death() {
    let mut engine = game(165_002_002, "swamp", "forest");
    let squad = cast_from_hand(
        &mut engine,
        0,
        "spiteful_squad",
        mana(1, 0, 1, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&squad].counter_count(CounterKind::PlusOnePlusOne),
        2,
        "enters with two +1/+1 counters"
    );
    assert!(engine.effective_has_keyword(squad, Keyword::Deathtouch));
    assert_eq!(
        (
            engine.effective_power(squad),
            engine.effective_toughness(squad)
        ),
        (Some(2), Some(2)),
        "the printed 0/0 body is a 2/2"
    );

    let _kudu = cast_from_hand(
        &mut engine,
        0,
        "ornery_kudu",
        mana(0, 0, 0, 0, 1, 2),
        vec![],
    );
    pass_both_players(&mut engine);
    assert_eq!(
        engine.state.pending_triggers.len(),
        1,
        "Ornery Kudu's entry trigger waits for its target"
    );
    engine
        .apply_scenario_command(0, &choose_trigger_target(squad))
        .expect("target Spiteful Squad with Ornery Kudu");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&squad].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "the Kudu's -1/-1 counter annihilates one +1/+1 counter (CR 122.3)"
    );
    assert_eq!(
        engine.state.objects[&squad].counter_count(CounterKind::MinusOneMinusOne),
        0,
        "the equal pair is removed"
    );
    assert_eq!(
        (
            engine.effective_power(squad),
            engine.effective_toughness(squad)
        ),
        (Some(1), Some(1)),
        "one +1/+1 counter remains"
    );
    // Model a second non-annihilating counter kind so the death snapshot must copy it too.
    engine
        .state
        .objects
        .get_mut(&squad)
        .expect("Spiteful Squad")
        .counters
        .insert(CounterKind::Charge, 1);

    let recipient = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 2, 2);
    let opponent = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut engine, 0, "murder");
    give_mana(&mut engine, 0, mana(0, 0, 2, 0, 0, 1));
    let murder_slot = hand_index_for_card(&engine, 0, "murder");
    engine
        .apply_scenario_command(0, &cast_spell(murder_slot, target_object(squad)))
        .expect("cast Murder");
    pass_both_players(&mut engine);
    assert_eq!(
        engine.state.pending_triggers.len(),
        1,
        "the dies trigger awaits a target creature you control"
    );
    assert!(
        engine
            .apply_scenario_command(0, &choose_trigger_target(opponent))
            .is_err(),
        "an opponent's creature is not a legal target"
    );
    engine
        .apply_scenario_command(0, &choose_trigger_target(recipient))
        .expect("choose the controlled recipient");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&squad].zone, Zone::Graveyard);
    assert_eq!(
        engine.state.objects[&recipient].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "the remaining +1/+1 counter is put onto the target"
    );
    assert_eq!(
        engine.state.objects[&recipient].counter_count(CounterKind::Charge),
        1,
        "the charge counter is put onto the target too (2021-04-16 ruling)"
    );
    assert_eq!(
        (
            engine.effective_power(recipient),
            engine.effective_toughness(recipient)
        ),
        (Some(3), Some(3)),
        "the recipient's printed 2/2 plus the snapshot +1/+1 counter is 3/3"
    );
}

#[test]
fn q165_spiteful_squad_includes_lethal_minus_counters_in_its_death_snapshot() {
    let mut engine = game(165_002_004, "swamp", "forest");
    let squad = cast_from_hand(
        &mut engine,
        0,
        "spiteful_squad",
        mana(1, 0, 1, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    let recipient = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 2, 2);
    let blight = inject_card_into_hand(&mut engine, 0, "blight_rot");
    give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&engine, 0, "blight_rot");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(squad)))
        .expect("cast Blight Rot on Spiteful Squad");
    for _ in 0..4 {
        if engine.state.pending_triggers.len() == 1 {
            break;
        }
        pass_both_players(&mut engine);
    }
    assert_eq!(
        engine.state.objects[&squad].zone,
        Zone::Graveyard,
        "four -1/-1 counters leave two after annihilation and kill the 0/0"
    );
    assert_eq!(
        engine.state.pending_triggers.len(),
        1,
        "the dies trigger waits for a target"
    );
    engine
        .apply_scenario_command(0, &choose_trigger_target(recipient))
        .expect("choose the recipient");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&recipient].zone,
        Zone::Graveyard,
        "the recipient gets two -1/-1 counters and also dies (2021-04-16 ruling)"
    );
    assert_eq!(
        engine.state.objects[&blight].zone,
        Zone::Graveyard,
        "the sorcery resolved"
    );
}

#[test]
fn q165_canary_hardest_meliras_keepers_prohibits_counters_but_not_damage() {
    let mut engine = game(165_002_003, "forest", "mountain");
    for card in [
        "blight_rot",
        "battlegrowth",
        "lightning_bolt",
        "lightning_bolt",
    ] {
        inject_library_card(&mut engine, 0, card);
    }
    let keepers = cast_from_hand(
        &mut engine,
        0,
        "meliras_keepers",
        mana(0, 0, 0, 0, 1, 4),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        (
            engine.effective_power(keepers),
            engine.effective_toughness(keepers)
        ),
        (Some(4), Some(4)),
        "printed 4/4 body"
    );
    cast_targeted_resolve(&mut engine, "blight_rot", mana(0, 0, 1, 0, 0, 2), keepers);
    assert_eq!(
        engine.state.objects[&keepers].counter_count(CounterKind::MinusOneMinusOne),
        0,
        "the four -1/-1 counters are not put on Melira's Keepers"
    );
    assert_eq!(
        (
            engine.effective_power(keepers),
            engine.effective_toughness(keepers)
        ),
        (Some(4), Some(4)),
        "the prohibited counters do not change its body"
    );
    cast_targeted_resolve(&mut engine, "battlegrowth", mana(0, 0, 0, 0, 1, 0), keepers);
    assert_eq!(
        engine.state.objects[&keepers].counter_count(CounterKind::PlusOnePlusOne),
        0,
        "the +1/+1 counter is also prohibited"
    );
    cast_targeted_resolve(
        &mut engine,
        "lightning_bolt",
        mana(0, 0, 0, 1, 0, 0),
        keepers,
    );
    assert_eq!(
        engine.state.objects[&keepers].damage, 3,
        "damage is still dealt normally (2011-06-01 ruling)"
    );
    assert_eq!(
        engine.state.objects[&keepers].zone,
        Zone::Battlefield,
        "three damage does not destroy a 4/4"
    );
    cast_targeted_resolve(
        &mut engine,
        "lightning_bolt",
        mana(0, 0, 0, 1, 0, 0),
        keepers,
    );
    assert_eq!(
        engine.state.objects[&keepers].zone,
        Zone::Graveyard,
        "a second three damage destroys it"
    );
}

// ---------------------------------------------------------------------------
// Remaining cards and clause/illegal-path coverage.

fn two_targets(first: u32, second: u32) -> Vec<TargetRef> {
    vec![
        TargetRef {
            object_id: first,
            group_index: 0,
            ..Default::default()
        },
        TargetRef {
            object_id: second,
            group_index: 1,
            ..Default::default()
        },
    ]
}

fn combat_game(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("island", &["inkwell_leviathan"]),
        deck_with("forest", &[]),
    ]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new game");
    advance_to_declare_attackers(&mut engine);
    engine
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

#[test]
fn q165_agony_warp_allows_the_same_target_for_both_halves_and_penalizes_each_separately() {
    let mut engine = game(165_010_001, "island", "forest");
    let same = inject_creature_with_stats(&mut engine, 1, "hill_giant", 4, 4);
    cast_from_hand(
        &mut engine,
        0,
        "agony_warp",
        mana(0, 1, 1, 0, 0, 0),
        two_targets(same, same),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(pool(&engine), (0, 0, 0, 0, 0, 0), "exact {{U}}{{B}}");
    assert_eq!(
        (
            engine.effective_power(same),
            engine.effective_toughness(same)
        ),
        (Some(1), Some(1)),
        "the same 4/4 gets both -3/-0 and -0/-3"
    );
    end_active_turn(&mut engine, 0);
    assert_eq!(
        (
            engine.effective_power(same),
            engine.effective_toughness(same)
        ),
        (Some(4), Some(4)),
        "both shrink instances end at cleanup"
    );

    let mut engine = game(165_010_002, "island", "forest");
    let power_target = inject_creature_with_stats(&mut engine, 0, "hill_giant", 3, 3);
    let toughness_target = inject_creature_with_stats(&mut engine, 1, "hill_giant", 3, 3);
    cast_from_hand(
        &mut engine,
        0,
        "agony_warp",
        mana(0, 1, 1, 0, 0, 0),
        two_targets(power_target, toughness_target),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        (
            engine.effective_power(power_target),
            engine.effective_toughness(power_target)
        ),
        (Some(0), Some(3)),
        "first target gets only -3/-0"
    );
    assert_eq!(
        engine.state.objects[&toughness_target].zone,
        Zone::Graveyard,
        "the second 3/3 gets -0/-3 and dies with zero toughness"
    );
}

#[test]
fn q165_agony_warp_rejects_illegal_targets_and_resolves_the_legal_half() {
    let mut engine = game(165_010_003, "island", "forest");
    let creature = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    let land = inject_permanent_on_battlefield(&mut engine, 1, "forest");
    let card = inject_card_into_hand(&mut engine, 0, "agony_warp");
    give_mana(&mut engine, 0, mana(0, 1, 1, 0, 0, 0));
    let slot = hand_index_for_card(&engine, 0, "agony_warp");
    let before = pool(&engine);
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, two_targets(land, creature)))
            .is_err(),
        "a land is not a legal creature target"
    );
    assert_eq!(pool(&engine), before, "rejected cast spends nothing");
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Hand,
        "rejected cast keeps the card in hand"
    );

    let first = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    let second = inject_creature_with_stats(&mut engine, 0, "hill_giant", 4, 4);
    give_mana(&mut engine, 0, mana(0, 1, 1, 0, 0, 0));
    let slot = hand_index_for_card(&engine, 0, "agony_warp");
    engine
        .apply_scenario_command(0, &cast_spell(slot, two_targets(first, second)))
        .expect("cast the second Agony Warp from the same card");
    move_to_graveyard(&mut engine, 1, first);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Graveyard,
        "the spell resolves and applies only the remaining legal half"
    );
    assert_eq!(
        (
            engine.effective_power(second),
            engine.effective_toughness(second)
        ),
        (Some(4), Some(1)),
        "the legal half still gets its -0/-3 when the other target is illegal"
    );
}

#[test]
fn q165_ichor_slick_normal_cast_cycles_and_declines_madness() {
    let mut engine = game(165_011_001, "swamp", "forest");
    let target = inject_creature_with_stats(&mut engine, 1, "hill_giant", 4, 4);
    let land = inject_permanent_on_battlefield(&mut engine, 1, "forest");
    let card = inject_card_into_hand(&mut engine, 0, "ichor_slick");
    give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&engine, 0, "ichor_slick");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(land)))
            .is_err(),
        "Ichor Slick cannot target a land"
    );
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Hand,
        "the rejected cast stays in hand"
    );
    let slot = hand_index_for_card(&engine, 0, "ichor_slick");
    assert_eq!(
        pool(&engine),
        (0, 0, 1, 0, 0, 2),
        "the rejection spent nothing"
    );
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "Ichor Slick needs its creature target"
    );
    engine.state.players[0].mana_pool = Default::default();
    give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&engine, 0, "ichor_slick");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast Ichor Slick from the same card");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(pool(&engine), (0, 0, 0, 0, 0, 0), "exact {{2}}{{B}}");
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Graveyard,
        "the normal sorcery resolves to the graveyard"
    );
    assert_eq!(
        (
            engine.effective_power(target),
            engine.effective_toughness(target)
        ),
        (Some(1), Some(1)),
        "the printed -3/-3 applies"
    );
    end_active_turn(&mut engine, 0);
    assert_eq!(
        (
            engine.effective_power(target),
            engine.effective_toughness(target)
        ),
        (Some(4), Some(4)),
        "the shrink ends at cleanup"
    );

    let mut engine = game(165_011_003, "swamp", "forest");
    let target = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut engine, 1, "hill_giant", 4, 4);
    let card = cast_from_hand(
        &mut engine,
        0,
        "ichor_slick",
        mana(0, 0, 1, 0, 0, 2),
        target_object(target),
    );
    move_to_graveyard(&mut engine, 1, target);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Graveyard,
        "the stale-target spell is removed without resolving"
    );
    assert_eq!(
        (
            engine.effective_power(bystander),
            engine.effective_toughness(bystander)
        ),
        (Some(4), Some(4)),
        "the stale-target spell does not shrink another creature"
    );

    let mut engine = game(165_011_002, "swamp", "forest");
    let card = inject_card_into_hand(&mut engine, 0, "ichor_slick");
    let drawn = put_on_top(&mut engine, 0, "grizzly_bears");
    give_mana(&mut engine, 0, mana(0, 0, 0, 0, 0, 2));
    engine
        .apply_scenario_command(0, &hand_ability(&engine, card))
        .expect("cycle Ichor Slick");
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Exile,
        "madness exiles the discarded card"
    );
    for _ in 0..4 {
        if engine.state.pending_resolution.is_some() {
            break;
        }
        pass_both_players(&mut engine);
    }
    assert!(
        engine.state.pending_resolution.is_some(),
        "the madness offer is pending"
    );
    assert_eq!(
        engine.state.objects[&drawn].zone,
        Zone::Library,
        "the cycling draw has not resolved before the madness decision"
    );
    engine
        .apply_scenario_command(
            0,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline),
        )
        .expect("decline madness");
    assert_eq!(
        engine.state.objects[&drawn].zone,
        Zone::Library,
        "declining madness still leaves the cycling draw waiting on the stack"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Graveyard,
        "declining madness puts the card into the graveyard"
    );
    assert_eq!(
        engine.state.objects[&drawn].zone,
        Zone::Hand,
        "the cycling ability still draws one"
    );
}

#[test]
fn q165_blight_grenade_stale_target_fizzles_before_the_sweep() {
    let mut engine = game(165_012_001, "swamp", "forest");
    let target = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut engine, 1, "hill_giant", 4, 4);
    let land = inject_permanent_on_battlefield(&mut engine, 1, "forest");
    let card = inject_card_into_hand(&mut engine, 0, "blight_grenade");
    give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 4));
    let slot = hand_index_for_card(&engine, 0, "blight_grenade");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(land)))
            .is_err(),
        "a land is not a legal creature target"
    );
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Hand,
        "the rejected cast stays in hand"
    );
    give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 4));
    let slot = hand_index_for_card(&engine, 0, "blight_grenade");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast the second Blight Grenade from the same card");
    move_to_graveyard(&mut engine, 1, target);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Graveyard,
        "the spell is removed without resolving"
    );
    assert_eq!(
        (
            engine.effective_power(bystander),
            engine.effective_toughness(bystander)
        ),
        (Some(4), Some(4)),
        "no creature gets -3/-3 on the stale-target path"
    );
}

#[test]
fn q165_krakilin_enters_with_x_counters_and_regenerates_once() {
    let mut engine = game(165_020_001, "forest", "swamp");
    let card = inject_card_into_hand(&mut engine, 0, "krakilin");
    give_mana(&mut engine, 0, mana(0, 0, 0, 0, 2, 3));
    let slot = hand_index_for_card(&engine, 0, "krakilin");
    engine
        .apply_scenario_command(0, &cast_spell_x(slot, vec![], 3))
        .expect("cast Krakilin with X=3");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(pool(&engine), (0, 0, 0, 0, 0, 0), "exact {{3}}{{G}}{{G}}");
    assert_eq!(
        engine.state.objects[&card].counter_count(CounterKind::PlusOnePlusOne),
        3,
        "X=3 means three +1/+1 counters"
    );
    assert_eq!(
        (
            engine.effective_power(card),
            engine.effective_toughness(card)
        ),
        (Some(3), Some(3)),
        "the 0/0 body is a 3/3"
    );
    assert!(
        apply_ability(&mut engine, 0, card, 0, vec![]).is_err(),
        "the regenerate ability needs {{1}}{{G}}"
    );
    give_mana(&mut engine, 0, mana(0, 0, 0, 0, 1, 1));
    engine
        .apply_scenario_command(0, &activate_ability_for(&engine, card, 0, vec![]))
        .expect("activate regenerate");
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&card].regeneration_shields, 1);
    cast_targeted_resolve(&mut engine, "murder", mana(0, 0, 2, 0, 0, 1), card);
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Battlefield,
        "the shield replaces the first destruction"
    );
    assert!(engine.state.objects[&card].tapped);
    assert_eq!(engine.state.objects[&card].regeneration_shields, 0);
    cast_targeted_resolve(&mut engine, "murder", mana(0, 0, 2, 0, 0, 1), card);
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Graveyard,
        "a second destruction is not replaced"
    );
}

#[test]
fn q165_krakilin_x_zero_enters_as_a_zero_zero_and_dies() {
    let mut engine = game(165_020_002, "forest", "swamp");
    let card = cast_from_hand(&mut engine, 0, "krakilin", mana(0, 0, 0, 0, 2, 0), vec![]);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&card].counter_count(CounterKind::PlusOnePlusOne),
        0,
        "X=0 means no counters"
    );
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Graveyard,
        "a 0/0 with no counters dies to state-based actions"
    );
}

#[test]
fn q165_suntouched_myr_counts_zero_one_and_three_colors() {
    for (cards, gift, expected) in [
        (0u32, mana(0, 0, 0, 0, 0, 3), 0u32),
        (1, mana(0, 0, 0, 0, 3, 0), 1),
        (3, mana(1, 1, 1, 0, 0, 0), 3),
    ] {
        let mut engine = game(165_021_000 + u64::from(cards), "forest", "island");
        let card = cast_from_hand(&mut engine, 0, "suntouched_myr", gift, vec![]);
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.objects[&card].counter_count(CounterKind::PlusOnePlusOne),
            expected,
            "{cards} color(s) spent"
        );
        if expected == 0 {
            assert_eq!(
                engine.state.objects[&card].zone,
                Zone::Graveyard,
                "a 0/0 with no counters dies"
            );
        } else {
            assert_eq!(
                (
                    engine.effective_power(card),
                    engine.effective_toughness(card)
                ),
                (Some(expected), Some(expected)),
                "the counters match the colors spent"
            );
        }
    }
}

#[test]
fn q165_icehide_golem_requires_snow_mana_and_enters_as_a_2_2() {
    let mut engine = game(165_030_001, "forest", "island");
    let snow_land = inject_permanent_on_battlefield(&mut engine, 0, "snow-covered_forest");
    let card = inject_card_into_hand(&mut engine, 0, "icehide_golem");
    let slot = hand_index_for_card(&engine, 0, "icehide_golem");
    apply_ability(&mut engine, 0, snow_land, 0, vec![]).expect("tap the snow forest for {G}");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("pay {S} with snow mana");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        pool(&engine),
        (0, 0, 0, 0, 0, 0),
        "the snow mana paid {{S}}"
    );
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Battlefield,
        "the artifact creature entered"
    );
    assert_eq!(
        (
            engine.effective_power(card),
            engine.effective_toughness(card)
        ),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );

    let mut engine = game(165_030_002, "forest", "island");
    let land = inject_permanent_on_battlefield(&mut engine, 0, "forest");
    let card = inject_card_into_hand(&mut engine, 0, "icehide_golem");
    let slot = hand_index_for_card(&engine, 0, "icehide_golem");
    apply_ability(&mut engine, 0, land, 0, vec![]).expect("tap the forest for {G}");
    let before = pool(&engine);
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "ordinary green mana cannot pay {{S}}"
    );
    assert_eq!(pool(&engine), before, "the rejected cast spends nothing");
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Hand,
        "the card stays in hand"
    );
}

#[test]
fn q165_inkwell_leviathan_has_shroud_and_its_evasion_and_trample_work_in_combat() {
    let mut engine = game(165_031_001, "island", "forest");
    let card = cast_from_hand(
        &mut engine,
        0,
        "inkwell_leviathan",
        mana(0, 2, 0, 0, 0, 7),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&card].zone, Zone::Battlefield);
    assert!(engine.effective_has_keyword(card, Keyword::Trample));
    assert!(engine.effective_has_keyword(card, Keyword::Shroud));
    assert_eq!(
        (
            engine.effective_power(card),
            engine.effective_toughness(card)
        ),
        (Some(7), Some(11)),
        "printed 7/11 body"
    );
    let bolt = inject_card_into_hand(&mut engine, 0, "lightning_bolt");
    give_mana(&mut engine, 0, mana(0, 0, 0, 1, 0, 0));
    let bolt_slot = hand_index_for_card(&engine, 0, "lightning_bolt");
    let before = pool(&engine);
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(bolt_slot, target_object(card)))
            .is_err(),
        "shroud rejects a targeted spell"
    );
    assert_eq!(pool(&engine), before, "the rejected spell spends nothing");
    assert_eq!(
        engine.state.objects[&bolt].zone,
        Zone::Hand,
        "the rejected spell stays in hand"
    );

    let mut engine = combat_game(165_031_002);
    inject_permanent_on_battlefield(&mut engine, 1, "island");
    let blocker = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let attacker = move_ready_to_battlefield(&mut engine, 0, "inkwell_leviathan");
    let vanilla = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 0, 2);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![attacker, vanilla]))
        .expect("declare Inkwell Leviathan");
    engine
        .apply_scenario_command(0, &pass())
        .expect("active pass");
    engine
        .apply_scenario_command(1, &pass())
        .expect("defender pass");
    assert_eq!(
        engine.state.turn_step,
        tricerules_core::TurnStep::DeclareBlockers
    );
    let err = engine
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .expect_err("islandwalk rejects a block while the defender controls an Island");
    assert!(
        err.to_string().contains("evasion"),
        "unexpected error: {err}"
    );

    let mut engine = combat_game(165_031_003);
    inject_permanent_on_battlefield(&mut engine, 1, "forest");
    let blocker = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let attacker = move_ready_to_battlefield(&mut engine, 0, "inkwell_leviathan");
    let vanilla = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 0, 2);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![attacker, vanilla]))
        .expect("declare Inkwell Leviathan");
    engine
        .apply_scenario_command(0, &pass())
        .expect("active pass");
    engine
        .apply_scenario_command(1, &pass())
        .expect("defender pass");
    assert_eq!(
        engine.state.turn_step,
        tricerules_core::TurnStep::DeclareBlockers
    );
    engine
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .expect("islandwalk is inactive without an Island");
    engine
        .apply_scenario_command(0, &pass())
        .expect("active pass");
    engine
        .apply_scenario_command(1, &pass())
        .expect("defender pass");
    let life_before = engine.state.players[1].life;
    engine
        .apply_scenario_command(
            0,
            &assign_combat_damage_cmd_with_player(attacker, vec![(blocker, 2)], 5),
        )
        .expect("assign lethal and trample five");
    assert_eq!(
        engine.state.players[1].life,
        life_before - 5,
        "trample sends the excess five damage to the player"
    );
    assert_eq!(engine.state.objects[&blocker].zone, Zone::Graveyard);
}

#[test]
fn q165_graceful_adept_removes_only_its_controllers_hand_limit() {
    let mut engine = game(165_032_001, "island", "forest");
    let card = cast_from_hand(
        &mut engine,
        0,
        "graceful_adept",
        mana(0, 1, 0, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&card].zone, Zone::Battlefield);
    for player in 0..2 {
        while engine.state.players[player].hand.len() < 9 {
            inject_card_into_hand(&mut engine, player, "forest");
        }
    }
    engine.state.turn_step = tricerules_core::TurnStep::EndStep;
    engine
        .apply_scenario_command(0, &pass())
        .expect("active end step");
    engine
        .apply_scenario_command(1, &pass())
        .expect("opponent end step");
    assert_eq!(engine.state.cleanup_discard_player, None);
    assert_eq!(engine.state.players[0].hand.len(), 9);
    engine.state.turn_step = tricerules_core::TurnStep::EndStep;
    engine
        .apply_scenario_command(1, &pass())
        .expect("next active end step");
    engine
        .apply_scenario_command(0, &pass())
        .expect("priority to the next active player");
    assert_eq!(engine.state.cleanup_discard_player, Some(1));
}

#[test]
fn q165_meliras_keepers_enters_without_a_return_entry_counter() {
    let mut engine = game(165_032_002, "forest", "swamp");
    let keepers = cast_from_hand(
        &mut engine,
        0,
        "meliras_keepers",
        mana(0, 0, 0, 0, 1, 4),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    cast_targeted_resolve(&mut engine, "feign_death", mana(0, 0, 1, 0, 0, 0), keepers);
    cast_targeted_resolve(&mut engine, "murder", mana(0, 0, 2, 0, 0, 1), keepers);
    assert_eq!(
        engine.state.objects[&keepers].zone,
        Zone::Battlefield,
        "Feign Death returns the destroyed Melira's Keepers"
    );
    assert!(
        engine.state.objects[&keepers].tapped,
        "Feign Death returns it tapped"
    );
    assert_eq!(
        engine.state.objects[&keepers].counter_count(CounterKind::PlusOnePlusOne),
        0,
        "the return entry counter is prohibited (2011-06-01 ruling)"
    );
    assert_eq!(
        (
            engine.effective_power(keepers),
            engine.effective_toughness(keepers)
        ),
        (Some(4), Some(4)),
        "it returns with its printed 4/4 body"
    );
}

#[test]
fn q165_graceful_adept_and_twenty_toed_toad_use_timestamp_order() {
    for adept_enters_last in [false, true] {
        let decks = Some(vec![
            deck_with("island", &["graceful_adept", "twenty-toed_toad"]),
            deck_with("forest", &[]),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            165_032_010 + u64::from(adept_enters_last),
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("new game");
        advance_to_main1_from_game_start(&mut engine);
        let (first, second) = if adept_enters_last {
            ("twenty-toed_toad", "graceful_adept")
        } else {
            ("graceful_adept", "twenty-toed_toad")
        };
        move_ready_to_battlefield(&mut engine, 0, first);
        move_ready_to_battlefield(&mut engine, 0, second);
        while engine.state.players[0].hand.len() < 21 {
            inject_card_into_hand(&mut engine, 0, "island");
        }
        engine.state.turn_step = tricerules_core::TurnStep::EndStep;
        engine
            .apply_scenario_command(0, &pass())
            .expect("active end step");
        engine
            .apply_scenario_command(1, &pass())
            .expect("opponent end step");
        if adept_enters_last {
            assert_eq!(
                engine.state.cleanup_discard_player, None,
                "Graceful Adept entered last, so its unlimited hand size applies"
            );
            assert_eq!(engine.state.players[0].hand.len(), 21);
        } else {
            assert_eq!(
                engine.state.cleanup_discard_player,
                Some(0),
                "Twenty-Toed Toad entered last, so its twenty-card limit applies"
            );
            engine
                .apply_scenario_command(0, &discard_cleanup_batch(vec![0]))
                .expect("discard one card to the twenty-card limit");
            assert_eq!(engine.state.players[0].hand.len(), 20);
        }
    }
}
