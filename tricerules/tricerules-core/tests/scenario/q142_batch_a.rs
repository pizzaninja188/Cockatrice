//! Actual-card scenarios for the queue-v142 three-family batch:
//!
//! * `q142-01-pay-life-regenerate`: Deepwood Ghoul, Marrow Bats, Mischievous Poltergeist;
//! * `q142-02-etb-sacrifice`: Accursed Centaur, Kjeldoran Dead, Spined Fluke;
//! * `q142-03-damage-self`: Char, Psionic Blast, Orcish Cannonade.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 118.4/119.4 (paying life), 603.6a (entry trigger), 101.4 (controller chooses), 701.19a-b
//! (regeneration shield), 701.21a (sacrifice), 115.1/601.2c (targets), 120.3 (damage), 121.1
//! (draw) and 608.2b (all-illegal targets fizzle the whole spell).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;

fn engine(seed: u64, _own: &[&str], _opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("swamp", &[]), deck_with("mountain", &[])]);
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

fn cast_creature(e: &mut GameEngine, id: &str, mana: ManaGift) -> u32 {
    give_mana(e, 0, gift(&mana));
    let slot = inject_card_into_hand(e, 0, id);
    let hand_slot = hand_index_for_card(e, 0, id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {id}: {error}"));
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Battlefield,
        "{id}: resolves onto the battlefield"
    );
    slot
}

fn cast_entry_creature(e: &mut GameEngine, id: &str, mana: ManaGift) -> u32 {
    give_mana(e, 0, gift(&mana));
    let slot = inject_card_into_hand(e, 0, id);
    let hand_slot = hand_index_for_card(e, 0, id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {id}: {error}"));
    pass_priority_round(e); // the creature spell resolves and the entry trigger stacks
    pass_priority_round(e); // the trigger reaches its sacrifice choice (or resolves a forced one)
    slot
}

// ── 01 pay-life regeneration ──────────────────────────────────────────────

struct LifeRegenerateCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    life: u32,
    flying: bool,
}

fn pay_life_cases() -> [LifeRegenerateCase; 3] {
    [
        LifeRegenerateCase {
            id: "deepwood_ghoul",
            mana: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            power: 2,
            toughness: 1,
            life: 2,
            flying: false,
        },
        LifeRegenerateCase {
            id: "marrow_bats",
            mana: ManaGift {
                b: 1,
                c: 4,
                ..Default::default()
            },
            power: 4,
            toughness: 1,
            life: 4,
            flying: true,
        },
        LifeRegenerateCase {
            id: "mischievous_poltergeist",
            mana: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            power: 1,
            toughness: 1,
            life: 1,
            flying: true,
        },
    ]
}

#[test]
fn q142_pay_life_regenerate_canary_deepwood_ghoul_pays_two_and_survives_destruction() {
    let case = &pay_life_cases()[0];
    let mut e = engine(142_010_001, &[case.id], &[]);
    let creature = cast_creature(&mut e, case.id, gift(&case.mana));
    assert_eq!(
        (e.effective_power(creature), e.effective_toughness(creature)),
        (Some(case.power), Some(case.toughness)),
        "printed body"
    );
    assert!(!e.effective_has_keyword(creature, Keyword::Flying));

    e.apply_scenario_command(0, &activate_ability_for(&e, creature, 0, vec![]))
        .expect("activate the printed life-cost regeneration");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.players[0].life,
        20 - case.life as i32,
        "exactly two life is paid"
    );
    assert_eq!(
        e.state.objects[&creature].regeneration_shields, 1,
        "the activation creates one regeneration shield"
    );
    assert!(
        !e.state.objects[&creature].tapped,
        "creating a shield does not tap the creature"
    );

    e.state.objects.get_mut(&creature).expect("creature").damage = case.toughness;
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&creature].zone,
        Zone::Battlefield,
        "the shield replaces lethal destruction"
    );
    assert_eq!(
        e.state.objects[&creature].regeneration_shields, 0,
        "the shield is consumed"
    );
    assert!(
        e.state.objects[&creature].tapped,
        "regeneration taps the creature"
    );
    assert_eq!(
        e.state.objects[&creature].damage, 0,
        "regeneration removes the marked damage"
    );
}

#[test]
fn q142_pay_life_regenerate_canary_hardest_marrow_bats_pays_four_and_keeps_flying() {
    let case = &pay_life_cases()[1];
    let mut e = engine(142_010_002, &[case.id], &[]);
    let creature = cast_creature(&mut e, case.id, gift(&case.mana));
    assert_eq!(
        (e.effective_power(creature), e.effective_toughness(creature)),
        (Some(case.power), Some(case.toughness)),
        "printed 4/1 body"
    );
    assert!(
        e.effective_has_keyword(creature, Keyword::Flying),
        "printed flying"
    );
    e.apply_scenario_command(0, &activate_ability_for(&e, creature, 0, vec![]))
        .expect("activate the printed life-cost regeneration");
    pass_both_players(&mut e);
    assert_eq!(e.state.players[0].life, 16, "exactly four life is paid");
    assert_eq!(
        e.state.objects[&creature].regeneration_shields, 1,
        "the activation creates one regeneration shield"
    );
}

#[test]
fn q142_pay_life_regenerate_cards_pay_their_printed_life_and_keep_their_keywords() {
    for (index, case) in pay_life_cases().into_iter().enumerate() {
        let mut e = engine(142_011_000 + index as u64, &[case.id], &[]);
        let creature = cast_creature(&mut e, case.id, gift(&case.mana));
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            e.effective_has_keyword(creature, Keyword::Flying),
            case.flying,
            "{}: printed flying",
            case.id
        );

        let before = e.state.players[0].life;
        e.apply_scenario_command(0, &activate_ability_for(&e, creature, 0, vec![]))
            .unwrap_or_else(|error| panic!("{}: activate regeneration: {error}", case.id));
        assert_eq!(
            e.state.players[0].life,
            before - case.life as i32,
            "{}: the printed life is paid at activation",
            case.id
        );
        pass_both_players(&mut e);
        assert_eq!(
            e.state.players[0].life,
            before - case.life as i32,
            "{}: resolution does not charge the life again",
            case.id
        );
        assert_eq!(
            e.state.objects[&creature].regeneration_shields, 1,
            "{}: one shield",
            case.id
        );
        e.state.objects.get_mut(&creature).expect("creature").damage = case.toughness;
        pass_both_players(&mut e);
        assert_eq!(
            e.state.objects[&creature].zone,
            Zone::Battlefield,
            "{}: the shield replaces lethal destruction",
            case.id
        );
        assert_eq!(
            e.state.objects[&creature].regeneration_shields, 0,
            "{}: the shield is consumed",
            case.id
        );
        assert!(
            e.state.objects[&creature].tapped,
            "{}: regeneration taps the creature",
            case.id
        );
        assert_eq!(
            e.state.objects[&creature].damage, 0,
            "{}: regeneration clears the marked damage",
            case.id
        );
    }
}

#[test]
fn q142_pay_life_regenerate_cards_reject_a_payment_below_the_printed_amount() {
    for case in pay_life_cases().into_iter().filter(|case| case.life > 1) {
        let mut e = engine(142_012_000 + case.life as u64, &[case.id], &[]);
        let creature = cast_creature(&mut e, case.id, gift(&case.mana));
        e.state.players[0].life = case.life as i32 - 1;
        let before = e.state.players[0].life;
        assert!(
            e.apply_scenario_command(0, &activate_ability_for(&e, creature, 0, vec![]))
                .is_err(),
            "{}: CR 118.4 forbids paying more life than the player has",
            case.id
        );
        assert_eq!(
            e.state.players[0].life, before,
            "{}: a rejected activation spends no life",
            case.id
        );
        assert_eq!(
            e.state.objects[&creature].regeneration_shields, 0,
            "{}: a rejected activation creates no shield",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}: no stack object", case.id);
    }
}

// ── 02 entry sacrifice ───────────────────────────────────────────────────

struct EntrySacrificeCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    regenerate: bool,
}

fn entry_sacrifice_cases() -> [EntrySacrificeCase; 3] {
    [
        EntrySacrificeCase {
            id: "accursed_centaur",
            mana: ManaGift {
                b: 1,
                ..Default::default()
            },
            power: 2,
            toughness: 2,
            regenerate: false,
        },
        EntrySacrificeCase {
            id: "kjeldoran_dead",
            mana: ManaGift {
                b: 1,
                ..Default::default()
            },
            power: 3,
            toughness: 1,
            regenerate: true,
        },
        EntrySacrificeCase {
            id: "spined_fluke",
            mana: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            power: 5,
            toughness: 1,
            regenerate: true,
        },
    ]
}

fn choose_sacrifice(e: &mut GameEngine, victim: u32) {
    let deciding = e
        .state
        .pending_resolution
        .as_ref()
        .expect("a sacrifice choice is pending")
        .deciding_player;
    let seat = e.state.player_idx(deciding).expect("known deciding player");
    let player = e.state.players[seat].id;
    e.apply_scenario_command(player, &submit_resolution_choice(vec![victim]))
        .expect("choose the sacrificed creature");
}

#[test]
fn q142_etb_sacrifice_canary_accursed_centaur_sacrifices_a_chosen_creature() {
    let case = &entry_sacrifice_cases()[0];
    let mut e = engine(142_020_001, &[case.id], &[]);
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let slot = cast_entry_creature(&mut e, case.id, gift(&case.mana));
    assert_eq!(
        (e.effective_power(slot), e.effective_toughness(slot)),
        (Some(case.power), Some(case.toughness)),
        "printed body"
    );
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Battlefield,
        "the creature enters before its trigger resolves"
    );
    choose_sacrifice(&mut e, other);
    assert_eq!(
        e.state.objects[&other].zone,
        Zone::Graveyard,
        "the chosen creature is sacrificed"
    );
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Battlefield,
        "the source survives when another creature is chosen"
    );
}

#[test]
fn q142_etb_sacrifice_canary_hardest_kjeldoran_dead_sacrifices_then_regenerates() {
    let case = &entry_sacrifice_cases()[1];
    let mut e = engine(142_020_002, &[case.id], &[]);
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let slot = cast_entry_creature(&mut e, case.id, gift(&case.mana));
    choose_sacrifice(&mut e, other);
    assert_eq!(
        e.state.objects[&other].zone,
        Zone::Graveyard,
        "the entry trigger sacrifices the chosen creature"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, slot, 0, vec![]).expect("activate the printed regeneration");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&slot].regeneration_shields, 1,
        "the printed {{B}} activation creates a shield"
    );
    e.state.objects.get_mut(&slot).expect("creature").damage = case.toughness;
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Battlefield,
        "the shield replaces lethal destruction"
    );
}

#[test]
fn q142_etb_sacrifice_cards_force_the_source_when_it_is_the_only_creature() {
    for (index, case) in entry_sacrifice_cases().into_iter().enumerate() {
        let mut e = engine(142_021_000 + index as u64, &[case.id], &[]);
        let slot = cast_entry_creature(&mut e, case.id, gift(&case.mana));
        if e.state.pending_resolution.is_some() {
            choose_sacrifice(&mut e, slot);
        }
        assert_eq!(
            e.state.objects[&slot].zone,
            Zone::Graveyard,
            "{}: the only creature must sacrifice itself",
            case.id
        );
    }
}

#[test]
fn q142_etb_sacrifice_cards_keep_the_printed_regeneration_activation() {
    for case in entry_sacrifice_cases()
        .into_iter()
        .filter(|case| case.regenerate)
    {
        let mut e = engine(142_022_000 + case.power as u64, &[case.id], &[]);
        let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let slot = cast_entry_creature(&mut e, case.id, gift(&case.mana));
        choose_sacrifice(&mut e, other);
        assert_eq!(
            e.state.objects[&other].zone,
            Zone::Graveyard,
            "{}: the chosen other creature is sacrificed",
            case.id
        );
        assert_eq!(
            e.state.objects[&slot].zone,
            Zone::Battlefield,
            "{}: the source survives the entry sacrifice",
            case.id
        );

        give_mana(
            &mut e,
            0,
            ManaGift {
                b: 1,
                ..Default::default()
            },
        );
        apply_ability(&mut e, 0, slot, 0, vec![])
            .unwrap_or_else(|error| panic!("{}: activate regeneration: {error}", case.id));
        pass_both_players(&mut e);
        assert_eq!(
            e.state.objects[&slot].regeneration_shields, 1,
            "{}: the printed {{B}} regeneration creates a shield",
            case.id
        );
        e.state.objects.get_mut(&slot).expect("creature").damage = case.toughness;
        pass_both_players(&mut e);
        assert_eq!(
            e.state.objects[&slot].zone,
            Zone::Battlefield,
            "{}: the shield replaces lethal destruction",
            case.id
        );
        assert_eq!(
            e.state.objects[&slot].regeneration_shields, 0,
            "{}: the shield is consumed",
            case.id
        );
    }
}

// ── 03 damage with a self-damage rider ───────────────────────────────────

struct DamageSelfCase {
    id: &'static str,
    mana: ManaGift,
    damage: u32,
    self_damage: i32,
    draws: bool,
}

fn damage_self_cases() -> [DamageSelfCase; 3] {
    [
        DamageSelfCase {
            id: "char",
            mana: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            damage: 4,
            self_damage: 2,
            draws: false,
        },
        DamageSelfCase {
            id: "psionic_blast",
            mana: ManaGift {
                u: 1,
                c: 2,
                ..Default::default()
            },
            damage: 4,
            self_damage: 2,
            draws: false,
        },
        DamageSelfCase {
            id: "orcish_cannonade",
            mana: ManaGift {
                r: 2,
                c: 1,
                ..Default::default()
            },
            damage: 2,
            self_damage: 3,
            draws: true,
        },
    ]
}

fn cast_spell_at(
    e: &mut GameEngine,
    id: &str,
    mana: ManaGift,
    target: Vec<tricerules_proto::ruled::v1::TargetRef>,
) -> u32 {
    give_mana(e, 0, gift(&mana));
    let slot = inject_card_into_hand(e, 0, id);
    let hand_slot = hand_index_for_card(e, 0, id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, target))
        .unwrap_or_else(|error| panic!("cast {id}: {error}"));
    slot
}

#[test]
fn q142_damage_self_canary_char_hits_the_target_and_its_controller() {
    let case = &damage_self_cases()[0];
    let mut e = engine(142_030_001, &[case.id], &[]);
    let p1_life = e.state.players[1].life;
    let slot = cast_spell_at(&mut e, case.id, gift(&case.mana), target_player(1));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life,
        p1_life - case.damage as i32,
        "exactly four damage to the chosen player"
    );
    assert_eq!(
        e.state.players[0].life,
        20 - case.self_damage,
        "exactly two damage to the caster"
    );
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Graveyard,
        "the resolving spell leaves the stack"
    );
}

#[test]
fn q142_damage_self_char_self_damage_is_preventable_damage_not_life_loss() {
    // Char's rider is damage (CR 120.3a), so Heal's one-point prevention shield absorbs part of
    // it. A LoseLife instruction would ignore the shield and cost the full two life.
    let case = &damage_self_cases()[0];
    let mut e = engine(142_030_003, &[case.id], &[]);
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            ..Default::default()
        },
    );
    let heal = inject_card_into_hand(&mut e, 0, "heal");
    let heal_slot = e.state.players[0]
        .hand
        .iter()
        .position(|candidate| *candidate == heal)
        .expect("Heal is in hand");
    e.apply_scenario_command(0, &cast_spell(heal_slot, target_player(0)))
        .expect("cast Heal on yourself");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 20, "Heal does not change life");

    let p1_life = e.state.players[1].life;
    cast_spell_at(&mut e, case.id, gift(&case.mana), target_player(1));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life,
        p1_life - case.damage as i32,
        "the targeted player still takes all four damage"
    );
    assert_eq!(
        e.state.players[0].life, 19,
        "the shield absorbs one of Char's two self-damage points"
    );
}

#[test]
fn q142_damage_self_canary_hardest_orcish_cannonade_draws_after_its_printed_damage() {
    let case = &damage_self_cases()[2];
    let mut e = engine(142_030_002, &[case.id], &[]);
    let p1_life = e.state.players[1].life;
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let slot = cast_spell_at(&mut e, case.id, gift(&case.mana), target_player(1));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life,
        p1_life - case.damage as i32,
        "exactly two damage to the chosen player"
    );
    assert_eq!(
        e.state.players[0].life,
        20 - case.self_damage,
        "exactly three damage to the caster"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "the injected spell leaves hand and the printed draw adds one card"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "the printed draw moves exactly one library card"
    );
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Graveyard,
        "the resolving spell leaves the stack"
    );
}

#[test]
fn q142_damage_self_cards_apply_their_printed_damage_and_draw_rider() {
    for (index, case) in damage_self_cases().into_iter().enumerate() {
        let mut e = engine(142_031_000 + index as u64, &[case.id], &[]);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 20, 20);
        let p1_life = e.state.players[1].life;
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();
        cast_spell_at(&mut e, case.id, gift(&case.mana), target_object(target));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&target].damage, case.damage,
            "{}: exact damage to the chosen creature",
            case.id
        );
        assert_eq!(
            e.state.players[1].life, p1_life,
            "{}: a creature target deals no damage to its controller",
            case.id
        );
        assert_eq!(
            e.state.players[0].life,
            20 - case.self_damage,
            "{}: exact printed self-damage",
            case.id
        );
        let drawn = if case.draws { 1 } else { 0 };
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before + drawn,
            "{}: printed draw rider",
            case.id
        );
        assert_eq!(
            e.state.players[0].library.len(),
            library_before - drawn,
            "{}: only the printed draw moves a library card",
            case.id
        );
    }
}

#[test]
fn q142_damage_self_cards_fizzle_entirely_when_the_only_target_is_illegal() {
    // Pinned 2021-03-19 Orcish Cannonade ruling: no draw and no self-damage when the target is
    // illegal. The same all-targets-illegal rule (CR 608.2b) applies to every member.
    for (index, case) in damage_self_cases().into_iter().enumerate() {
        let mut e = engine(142_032_000 + index as u64, &[case.id], &[]);
        let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let p1_life = e.state.players[1].life;
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();
        let slot = cast_spell_at(&mut e, case.id, gift(&case.mana), target_object(target));
        e.state.players[1]
            .battlefield
            .retain(|candidate| *candidate != target);
        e.state.objects.get_mut(&target).expect("target").zone = Zone::Graveyard;
        // CR 400.7: the zone change gives the target a new identity, so the stored generation is
        // stale. This exercises the stale-identity path, not merely the zone recheck.
        *e.state.zone_change_generation.entry(target).or_insert(0) += 1;
        e.initial_response_batch();
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.players[1].life, p1_life,
            "{}: the spell fizzles without damaging the player",
            case.id
        );
        assert_eq!(
            e.state.players[0].life, 20,
            "{}: the fizzled spell deals no self-damage",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before,
            "{}: the fizzled spell does not draw",
            case.id
        );
        assert_eq!(
            e.state.players[0].library.len(),
            library_before,
            "{}: the library is unchanged",
            case.id
        );
        assert_eq!(
            e.state.objects[&target].damage, 0,
            "{}: the stale target took no damage",
            case.id
        );
        assert_eq!(
            e.state.objects[&slot].zone,
            Zone::Graveyard,
            "{}: the fizzled spell went to the graveyard",
            case.id
        );
        assert!(
            e.state.stack.is_empty(),
            "{}: no spell remains on the stack",
            case.id
        );
    }
}

#[test]
fn q142_damage_self_cards_reject_an_unfunded_cast_atomically() {
    for (index, case) in damage_self_cases().into_iter().enumerate() {
        let mut e = engine(142_033_000 + index as u64, &[case.id], &[]);
        inject_card_into_hand(&mut e, 0, case.id);
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();
        let hand_slot = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(hand_slot, target_player(1)))
                .is_err(),
            "{}: the full printed cost is required",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before,
            "{}: the rejected cast leaves the hand unchanged",
            case.id
        );
        assert_eq!(
            e.state.players[0].library.len(),
            library_before,
            "{}: the rejected cast leaves the library unchanged",
            case.id
        );
        assert_eq!(e.state.players[0].life, 20, "{}: no self-damage", case.id);
        assert!(e.state.stack.is_empty(), "{}: no stack object", case.id);
    }
}
