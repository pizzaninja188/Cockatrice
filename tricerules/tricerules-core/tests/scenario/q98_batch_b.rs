//! Actual-card scenarios for the queue-v98 "deals N damage to target creature" rider cohort:
//! Alchemist's Greeting, Bituminous Blast and Marvelous Melee.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 115.1a: the printed "target creature" is a genuine target that may be a creature controlled by
//! any player. CR 608.2b: if the only target is illegal when the spell would resolve, the spell does
//! not resolve. CR 702.35a-d: madness discards into exile and casts from there. CR 702.85a-c: cascade
//! triggers on cast and offers the first cheaper nonland exiled. CR 702.29a-b: basic landcycling is a
//! hand-zone activated ability, not a spell.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

/// One cohort member: printed id, printed damage and printed mana value.
struct Case {
    id: &'static str,
    /// Printed damage. The amount is a parameter of one typed `DamageTarget` effect.
    amount: u32,
    mana_value: u32,
    /// Printed mana cost as a pool gift.
    mana: ManaGift,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "alchemists_greeting",
            // {4}{R}; deals 4 damage to target creature.
            amount: 4,
            mana_value: 5,
            mana: ManaGift {
                r: 1,
                c: 4,
                ..Default::default()
            },
        },
        Case {
            id: "bituminous_blast",
            // {3}{B}{R}; deals 4 damage to target creature.
            amount: 4,
            mana_value: 5,
            mana: ManaGift {
                b: 1,
                r: 1,
                c: 3,
                ..Default::default()
            },
        },
        Case {
            id: "marvelous_melee",
            // {4}{R}; deals 6 damage to target creature.
            amount: 6,
            mana_value: 5,
            mana: ManaGift {
                r: 1,
                c: 4,
                ..Default::default()
            },
        },
    ]
}

fn engine(seed: u64, deck_card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("mountain", &[deck_card]),
        deck_with("forest", &["grizzly_bears"]),
    ]);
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

fn gift(m: &ManaGift) -> ManaGift {
    ManaGift {
        w: m.w,
        u: m.u,
        b: m.b,
        r: m.r,
        g: m.g,
        c: m.c,
    }
}

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

/// Cast `id` from hand for its printed cost at `targets` and resolve the whole stack, declining any
/// optional offer (cascade's special cast).
fn cast_and_resolve(
    e: &mut GameEngine,
    case: &Case,
    targets: Vec<tricerules_proto::ruled::v1::TargetRef>,
) {
    give_mana(e, 0, gift(&case.mana));
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
    resolve_declining_offers(e);
}

/// Resolve the stack, declining every optional offer (cascade's SpecialCast included).
///
/// A declined cascade puts the exiled cards on the bottom in random order, so the final library
/// state is not a cascade observable and is never asserted.
fn resolve_declining_offers(e: &mut GameEngine) {
    for _ in 0..32 {
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        if e.state.pending_resolution.is_some() {
            e.apply_scenario_command(
                0,
                &submit_resolution_decision(
                    tricerules_proto::ruled::v1::ResolutionChoiceDecision::Decline,
                ),
            )
            .expect("decline the optional offer");
            continue;
        }
        if e.state.stack.is_empty() {
            return;
        }
        pass_both_players(e);
    }
    panic!("the stack did not resolve");
}

/// CR 602.2 + 702.29a: a hand-zone activated ability names its source zone explicitly.
fn hand_ability(e: &GameEngine, source: u32) -> tricerules_proto::ruled::v1::RuledCommand {
    tricerules_proto::ruled::v1::RuledCommand {
        cmd: Some(
            tricerules_proto::ruled::v1::ruled_command::Cmd::ActivateAbility(
                tricerules_proto::ruled::v1::ActivateAbility {
                    source_object_id: source,
                    source_zone: tricerules_proto::ruled::v1::AbilitySourceZone::Hand as i32,
                    expected_zone_change_generation: e
                        .state
                        .zone_change_generation
                        .get(&source)
                        .copied()
                        .unwrap_or(0),
                    ability_index: 0,
                    ..Default::default()
                },
            ),
        ),
    }
}

fn put_on_top_of_library(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_library_card(e, player, card);
    e.state.players[player].library.retain(|&oid| oid != object);
    e.state.players[player].library.insert(0, object);
    object
}

#[test]
fn q98_creature_damage_canary_simplest_alchemists_greeting_deals_its_printed_four() {
    // Alchemist's Greeting is the simplest member: no cast trigger, one targeted payload and a
    // madness line that a normal cast never touches. A 9/9 is used so the creature survives and the
    // marked damage is readable.
    let case = &cases()[0];
    let mut e = engine(98_110_000, case.id);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    inject_card_into_hand(&mut e, 0, case.id);
    cast_and_resolve(&mut e, case, target_object(target));
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "{}: exact printed cost",
        case.id
    );
    assert_eq!(
        e.state.objects[&target].damage, 4,
        "{}: the printed 4 damage is marked",
        case.id
    );
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "{}: the 9/9 survives",
        case.id
    );
    assert_eq!(
        e.state.players[0].graveyard.len(),
        1,
        "{}: the resolved sorcery went to its owner's graveyard",
        case.id
    );
}

#[test]
fn q98_creature_damage_canary_hardest_bituminous_blast_cascades_and_still_deals_four() {
    // Bituminous Blast is the hardest member: a cast trigger that resolves above the spell, plus the
    // targeted payload. CR 702.85a is the claim - cascade compares the *printed* mana value 5 - and
    // the damage must still land after the cascade offer is declined.
    let case = &cases()[1];
    let mut e = engine(98_120_000, case.id);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    // A deterministic window: `accelerate` (mana value 2 < 5) is on top, so cascade stops at the
    // first card it exiles and `opt` and `forest` below it are never reached.
    put_on_top_of_library(&mut e, 0, "forest");
    put_on_top_of_library(&mut e, 0, "opt");
    put_on_top_of_library(&mut e, 0, "accelerate");
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, gift(&case.mana));
    let slot = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast Bituminous Blast");
    // CR 702.85a: the cascade trigger sits above the spell and carries the printed mana value.
    let spell = e
        .state
        .stack
        .iter()
        .find(|item| item.card_id == case.id)
        .expect("Bituminous Blast on the stack")
        .id;
    let cascade = e
        .state
        .stack
        .iter()
        .find(|item| item.ability_text.as_deref() == Some("Cascade"))
        .unwrap_or_else(|| {
            panic!(
                "cascade must trigger on cast; stack holds {:?}",
                e.state
                    .stack
                    .iter()
                    .map(|item| (item.card_id.clone(), item.ability_text.clone()))
                    .collect::<Vec<_>>()
            )
        });
    assert_eq!(
        cascade.source_permanent_id,
        Some(spell),
        "the cascade trigger belongs to the cast spell"
    );
    assert_eq!(
        cascade
            .triggered_ability
            .as_ref()
            .expect("a trigger carries its definition")
            .effect,
        [tricerules_cards::primitives::SpellEffectKind::Cascade {
            source_mana_value: case.mana_value
        }],
        "CR 702.85a: cascade compares the printed mana value 5, not the total cost paid"
    );
    // CR 702.85a: resolve the cast trigger. The offered card is the single top-most cheaper nonland
    // card (`accelerate`, mana value 2 < 5), which simultaneously proves the exile happened, that it
    // stopped at the first cheaper nonland, and that the exiled card is publicly offered.
    pass_both_players(&mut e);
    let offer = e
        .state
        .pending_resolution
        .as_ref()
        .expect("cascade offers the found card");
    assert_eq!(offer.deciding_player, 0, "the caster is offered the cast");
    assert_eq!(
        offer.presentation.choice_kind,
        tricerules_proto::ruled::v1::ChoiceKind::SpecialCast,
        "cascade's special cast is the offer kind"
    );
    let accelerate = e.state.players[0]
        .library
        .iter()
        .chain(e.state.players[0].exile.iter())
        .copied()
        .find(|&oid| e.state.objects[&oid].card_id == "accelerate")
        .expect("Accelerate was exiled by cascade");
    assert_eq!(
        offer.presentation.candidates,
        vec![accelerate],
        "CR 702.85a: the only offer is the first cheaper nonland card, so the exile stopped there"
    );
    assert_eq!(
        e.state.objects[&accelerate].zone,
        Zone::Exile,
        "CR 702.85c: the exiled card is in the public exile zone, not hidden"
    );
    e.apply_scenario_command(
        0,
        &submit_resolution_decision(tricerules_proto::ruled::v1::ResolutionChoiceDecision::Decline),
    )
    .expect("decline the free cast");
    resolve_declining_offers(&mut e);
    assert_eq!(
        e.state.objects[&target].damage, 4,
        "the printed 4 damage still lands after the cascade offer is declined"
    );
    assert!(
        e.state.objects[&target].zone == Zone::Battlefield,
        "the 9/9 survives the 4 damage"
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "the exact printed three generic, one black and one red were spent"
    );
}

#[test]
fn q98_creature_damage_each_member_deals_its_printed_amount() {
    // The family's claim: one typed payload, a per-card printed amount, three different riders.
    // A 9/9 survives every member (max printed damage is 6), so the marked damage is the observable.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(98_130_000 + index as u64, case.id);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
        let bystander = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 9, 9);
        inject_card_into_hand(&mut e, 0, case.id);
        cast_and_resolve(&mut e, &case, target_object(target));
        assert_eq!(
            e.state.objects[&target].damage, case.amount,
            "{}: printed {} damage",
            case.id, case.amount
        );
        assert_eq!(
            e.state.objects[&bystander].damage, 0,
            "{}: only the chosen target was damaged",
            case.id
        );
        assert_eq!(
            e.state.objects[&target].counter_count(tricerules_cards::CounterKind::MinusOneMinusOne),
            0,
            "{}: no member has wither, so no counters",
            case.id
        );
        assert!(
            e.state.stack.is_empty(),
            "{}: the stack is empty after resolution",
            case.id
        );
    }
}

#[test]
fn q98_creature_damage_targets_a_creature_of_either_player() {
    // CR 115.1a: "target creature" is not restricted by controller. Alchemist's Greeting is used
    // because it has no cast trigger, so the only variable is which creature is chosen.
    let case = &cases()[0];
    for (seed, victim_player) in [(98_140_000u64, 0usize), (98_141_000, 1)] {
        let mut e = engine(seed, case.id);
        let victim = inject_creature_with_stats(&mut e, victim_player, "grizzly_bears", 9, 9);
        let other = inject_creature_with_stats(&mut e, 1 - victim_player, "grizzly_bears", 9, 9);
        inject_card_into_hand(&mut e, 0, case.id);
        cast_and_resolve(&mut e, case, target_object(victim));
        assert_eq!(
            e.state.objects[&victim].damage, 4,
            "a creature controlled by player {victim_player} is a legal target"
        );
        assert_eq!(
            e.state.objects[&other].damage, 0,
            "the untargeted creature was not damaged"
        );
    }
}

#[test]
fn q98_creature_damage_alchemists_greeting_casts_for_its_printed_madness_cost() {
    // CR 702.35a-b: a discarded madness card is exiled and its triggered ability offers a cast for
    // the printed madness cost {1}{R}, not the printed {4}{R}. The payload then deals the same
    // printed 4 damage. The controller discards it by resolving "each player discards a card".
    let decks = Some(vec![
        deck_with("mountain", &["mind_rot"]),
        deck_with("mountain", &["alchemists_greeting"]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        98_150_000,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    relocate_to_hand(&mut e, 0, "mind_rot");
    let card = relocate_to_hand(&mut e, 1, "alchemists_greeting");
    // The discard needs a second card in hand so the madness card is a choice, not a forced one.
    let spare = inject_card_into_hand(&mut e, 1, "forest");
    e.state.players[1]
        .hand
        .retain(|&oid| oid == card || oid == spare);
    let victim = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 9, 9);
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
    );
    // Player 0 casts Mind Rot targeting player 1. Player 1 chooses which cards to discard.
    let slot = hand_index_for_card(&e, 0, "mind_rot");
    e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
        .expect("cast Mind Rot");
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    e.apply_scenario_command(1, &pass())
        .expect("opponent passes");
    e.apply_scenario_command(1, &submit_resolution_choice(vec![card, spare]))
        .expect("discard the madness card and the filler");
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    e.apply_scenario_command(1, &pass())
        .expect("the madness triggered ability resolves to its cast offer");
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Exile,
        "CR 702.35a: a discarded madness card is exiled, not put in the graveyard"
    );
    // Player 1 now has the madness cast offer.
    let offer = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the madness triggered ability offers a cast");
    let permission = offer.continuation.stack().expect("stack ability").item.id as u64;
    give_mana(
        &mut e,
        1,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let cast = tricerules_proto::ruled::v1::CastSpell {
        source: Some(tricerules_proto::ruled::v1::CastSource {
            location: Some(tricerules_proto::ruled::v1::cast_source::Location::ExileObjectId(card)),
            expected_zone_change_generation: Some(e.state.zone_change_generation[&card]),
        }),
        cast_method: tricerules_proto::ruled::v1::CastMethod::Madness as i32,
        casting_permission_id: Some(permission),
        targets: target_object(victim),
        ..Default::default()
    };
    e.apply_scenario_command(
        1,
        &tricerules_proto::ruled::v1::RuledCommand {
            cmd: Some(
                tricerules_proto::ruled::v1::ruled_command::Cmd::SubmitResolutionChoice(
                    tricerules_proto::ruled::v1::SubmitResolutionChoice {
                        resolution_prompt_id: 0,
                        decision: tricerules_proto::ruled::v1::ResolutionChoiceDecision::CastSpell
                            as i32,
                        cast_spell: Some(cast),
                        ..Default::default()
                    },
                ),
            ),
        },
    )
    .expect("cast for the madness cost {1}{R}");
    assert_eq!(
        e.state.players[1].mana_pool.unrestricted().red,
        0,
        "the printed madness cost of one generic and one red was paid exactly"
    );
    assert_eq!(
        e.state.players[1].mana_pool.unrestricted().colorless,
        0,
        "the printed madness cost spent its generic too"
    );
    // CR 202.3: the madness cast cost 2 mana against a printed 5, and the stack spell's mana value
    // is still the printed 5. This is the observed total-cost-versus-mana-value distinction.
    let madness_spell = e
        .state
        .stack
        .iter()
        .find(|item| item.card_id == "alchemists_greeting")
        .expect("the madness cast is a stack object");
    assert_eq!(
        e.characteristics(madness_spell.id).map(|c| c.mana_value),
        Some(5),
        "the printed mana value 5 is unchanged by the 2-mana madness cost"
    );
    resolve_declining_offers(&mut e);
    assert_eq!(
        e.state.objects[&victim].damage, 4,
        "the payload deals its printed 4 whether cast normally or for madness"
    );
    // Ruling 3's second half: a resolved madness instant or sorcery goes to its owner's graveyard.
    // The graveyard holds the resolved Greeting plus the filler discarded to Mind Rot.
    assert_eq!(
        e.state.players[1].graveyard.len(),
        2,
        "the madness sorcery and the discarded filler are both in the graveyard"
    );
    assert!(
        e.state.players[1].graveyard.iter().any(|&oid| {
            e.state.objects[&oid].card_id == "alchemists_greeting"
                && e.state.objects[&oid].zone == Zone::Graveyard
        }),
        "the resolved madness sorcery itself is in its owner's graveyard"
    );
}

#[test]
fn q98_creature_damage_marvelous_melee_cycles_for_a_basic_land_as_an_ability() {
    // CR 702.29a-b: basic landcycling is an activated ability paid from hand, so it discards the card
    // as a cost and never becomes a spell. The printed cost is {2}, and the search must find a basic
    // land.
    let case = &cases()[2];
    let mut e = engine(98_160_000, case.id);
    let card = inject_card_into_hand(&mut e, 0, case.id);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let spells_before = e.state.turn_history.current.player(0).spells_cast;
    let mountain = inject_library_card(&mut e, 0, "mountain");
    let forest = inject_library_card(&mut e, 0, "forest");
    // A shipped NONBASIC land. "Basic landcycling" must not find it, which is the only assertion
    // that can distinguish the printed `BasicLand` filter from a plain `Land` filter.
    let nonbasic = inject_library_card(&mut e, 0, "abandoned_campground");
    e.apply_scenario_command(0, &hand_ability(&e, card))
        .unwrap_or_else(|error| panic!("marvelous_melee: activate landcycling: {error:?}"));
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "CR 702.29a: discarding the card is part of the cost"
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "the printed {{2}} was paid exactly"
    );
    assert_eq!(
        e.state.turn_history.current.player(0).spells_cast,
        spells_before,
        "CR 702.29a: cycling is an activated ability, not a spell"
    );
    // The ability resolves to a private library search controlled by the activating player.
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    let search = e
        .apply_scenario_command(1, &pass())
        .expect("basic landcycling resolves to a private search");
    let choice = find_resolution_choice(&search).expect("private library search");
    assert_eq!(
        choice.deciding_player_id, 0,
        "only the activating player chooses"
    );
    // CR 701.23a: every candidate is a card the printed filter admits, and both injected basic
    // lands are among them. The deck is otherwise basic lands, so the discriminating assertion is
    // the injected NONBASIC land: a `Land` filter instead of `BasicLand` would offer it.
    assert!(
        choice.candidate_object_ids.contains(&mountain)
            && choice.candidate_object_ids.contains(&forest),
        "both basic lands in the library are search candidates"
    );
    assert!(
        !choice.candidate_object_ids.contains(&nonbasic),
        "CR 702.29e: 'basic landcycling' must not offer a nonbasic land"
    );
    for &candidate in &choice.candidate_object_ids {
        let id = &e.state.objects[&candidate].card_id;
        assert!(
            matches!(
                id.as_str(),
                "mountain" | "forest" | "island" | "plains" | "swamp"
            ),
            "candidate {id} is a basic land, which is what 'basic landcycling' admits"
        );
    }
    e.apply_scenario_command(0, &submit_resolution_choice(vec![forest]))
        .expect("choose the basic land");
    assert_eq!(
        e.state.objects[&forest].zone,
        Zone::Hand,
        "CR 701.23a: the chosen basic land went to hand"
    );
    assert_eq!(
        e.state.objects[&mountain].zone,
        Zone::Library,
        "the unchosen basic land stayed in the library"
    );
}

#[test]
fn q98_creature_damage_stale_target_removes_the_spell_before_resolution() {
    // CR 608.2b: with every target illegal, the spell does not resolve and none of its effects
    // happen. Alchemist's Greeting is used because it has no cast trigger that would otherwise have
    // to resolve first.
    let case = &cases()[0];
    let mut e = engine(98_170_000, case.id);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    let survivor = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, gift(&case.mana));
    let slot = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast at the first creature");
    assert_eq!(e.state.stack.len(), 1, "the spell is on the stack");
    e.state.objects.get_mut(&target).expect("target").zone = Zone::Graveyard;
    e.state.players[1].battlefield.retain(|&oid| oid != target);
    // CR 400.7: a zone change gives the object a new identity, so the spell's stored generation is
    // stale. This exercises the stale-identity path, not merely the zone recheck.
    *e.state.zone_change_generation.entry(target).or_insert(0) += 1;
    e.initial_response_batch();
    resolve_declining_offers(&mut e);
    assert_eq!(
        e.state.objects[&survivor].damage, 0,
        "CR 608.2b: no other creature was damaged"
    );
    assert_eq!(
        e.state.players[0].graveyard.len(),
        1,
        "the spell went to the graveyard without resolving"
    );
}

#[test]
fn q98_creature_damage_leaves_opponent_hidden_zones_untouched() {
    // Privacy and scope: a targeted creature spell must not touch the opponent's hand, library or
    // graveyard, and must not reveal anything.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(98_180_000 + index as u64, case.id);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
        inject_card_into_hand(&mut e, 0, case.id);
        let hand_before = e.state.players[1].hand.len();
        let library_before = e.state.players[1].library.len();
        let graveyard_before = e.state.players[1].graveyard.len();
        cast_and_resolve(&mut e, &case, target_object(target));
        assert_eq!(
            e.state.players[1].hand.len(),
            hand_before,
            "{}: the opponent's hand is untouched",
            case.id
        );
        assert_eq!(
            e.state.players[1].library.len(),
            library_before,
            "{}: the opponent's library is untouched",
            case.id
        );
        assert_eq!(
            e.state.players[1].graveyard.len(),
            graveyard_before,
            "{}: the opponent's graveyard is untouched",
            case.id
        );
        assert_eq!(
            e.state.players[1].life, 20,
            "{}: a creature-only spell cannot damage a player",
            case.id
        );
    }
}

#[test]
fn q98_creature_damage_requires_a_creature_target() {
    // CR 601.2c plus the printed restriction: a player is not a creature, so casting one of these at
    // a player must be rejected. This is what distinguishes this family from family 01's "any
    // target" payload, and it is the reason the two families are separate cohorts.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(98_190_000 + index as u64, case.id);
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, gift(&case.mana));
        let slot = hand_index_for_card(&e, 0, case.id);
        let hand_before = e.state.players[0].hand.len();
        let pool_before = pool(&e);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
                .is_err(),
            "{}: a player is not a legal target for 'target creature'",
            case.id
        );
        assert_eq!(
            pool(&e),
            pool_before,
            "{}: the rejected cast spent nothing",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before,
            "{}: the rejected card stayed in hand",
            case.id
        );
        assert!(
            e.state.stack.is_empty(),
            "{}: nothing reached the stack",
            case.id
        );
        assert_eq!(
            e.state.players[1].life, 20,
            "{}: no player life was lost",
            case.id
        );
    }
}
