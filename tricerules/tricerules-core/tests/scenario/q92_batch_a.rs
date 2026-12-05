//! Actual-card scenarios for the queue-v92 card data.
//!
//! Module 1 covers the four "{1}{colored}: This creature gets +N/+M until end of turn" creatures,
//! module 2 the four "{T}: Target creature gets +N/+M until end of turn" bodies, and module 3 the
//! three "Whenever you cast a noncreature spell, this creature gets +N/+M until end of turn"
//! creatures. Expectations are printed Oracle values: CR 602.1/602.2 for the activation and its
//! exact cost, CR 611.2a/613.4c for the layer-7c pump, CR 514.2 for cleanup expiry, CR 702.73a for
//! changeling, CR 702.8a for flash, CR 702.41a/601.2f for affinity, and the pinned 2019-05-03 Sky
//! Theater Strix ruling for trigger-before-spell and trigger-through-counter.

use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

/// The active player's exact five-color plus colorless mana pool.
fn q92_pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let pool = e.state.players[0].mana_pool.unrestricted();
    (
        pool.white,
        pool.blue,
        pool.black,
        pool.red,
        pool.green,
        pool.colorless,
    )
}

fn q92_gift(m: ManaGift) -> ManaGift {
    ManaGift {
        w: m.w,
        u: m.u,
        b: m.b,
        r: m.r,
        g: m.g,
        c: m.c,
    }
}

/// Rebuild a `ManaGift` so a case field can be reused without moving it.
fn q92_gift_copy(m: &ManaGift) -> ManaGift {
    ManaGift {
        w: m.w,
        u: m.u,
        b: m.b,
        r: m.r,
        g: m.g,
        c: m.c,
    }
}

/// Cast `card` from hand for exactly `mana` and assert the pool is fully consumed.
fn q92_cast(e: &mut GameEngine, id: &str, mana: ManaGift) -> u32 {
    give_mana(e, 0, mana);
    let slot = inject_card_into_hand(e, 0, id);
    let hand_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == slot)
        .expect("the injected card is in hand");
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .expect("cast the spell");
    assert_eq!(q92_pool(e), (0, 0, 0, 0, 0, 0), "{id}: exact cast cost");
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Battlefield,
        "{id}: resolves onto the battlefield"
    );
    slot
}

/// Activate ability 0 on `source` for exactly `mana` and resolve it.
fn q92_activate(e: &mut GameEngine, source: u32, mana: ManaGift, id: &str) {
    q92_activate_targeting(e, source, mana, id, vec![]);
}

/// Activate ability 0 on `source` for exactly `mana`, with the printed targets, then resolve it.
fn q92_activate_targeting(
    e: &mut GameEngine,
    source: u32,
    mana: ManaGift,
    id: &str,
    targets: Vec<TargetRef>,
) {
    give_mana(e, 0, mana);
    apply_ability(e, 0, source, 0, targets).expect("activate the printed ability");
    assert_eq!(e.state.stack.len(), 1, "{id}: one ability is on the stack");
    resolve_entire_stack_two_player(e);
    assert_eq!(
        q92_pool(e),
        (0, 0, 0, 0, 0, 0),
        "{id}: exact activation cost"
    );
}

/// Give the active player's board a full round so summoning sickness (CR 302.6) has ended.
fn q92_clear_summoning_sickness(e: &mut GameEngine) {
    end_active_turn(e, 0);
    advance_to_main1_from_game_start(e);
    end_active_turn(e, 1);
    advance_to_main1_from_game_start(e);
}

// ── 01 Two-mana self pump ───────────────────────────────────────────────

struct SelfPumpCase {
    id: &'static str,
    cast: ManaGift,
    activation: ManaGift,
    power: u32,
    toughness: u32,
    pump_power: u32,
    pump_toughness: u32,
}

fn self_pump_cases() -> Vec<SelfPumpCase> {
    vec![
        SelfPumpCase {
            id: "ghostly_changeling",
            cast: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            activation: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
            power: 2,
            toughness: 2,
            pump_power: 1,
            pump_toughness: 1,
        },
        SelfPumpCase {
            id: "masked_blackguard",
            cast: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
            activation: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            power: 2,
            toughness: 1,
            pump_power: 1,
            pump_toughness: 1,
        },
        SelfPumpCase {
            id: "minotaur_sureshot",
            cast: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            activation: ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
            power: 2,
            toughness: 3,
            pump_power: 1,
            pump_toughness: 0,
        },
        SelfPumpCase {
            id: "capashen_knight",
            cast: ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
            activation: ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
            power: 1,
            toughness: 1,
            pump_power: 1,
            pump_toughness: 0,
        },
    ]
}

fn q92_engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("plains", &[card, "grizzly_bears"]),
        deck_with("island", &[]),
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

#[test]
fn q92_two_mana_self_pump_canary_simplest_pumps_and_expires() {
    // Capashen Knight is the plainest member: a first-strike body whose card cost and activation
    // cost are the same printed string, and whose pump is +1/+0.
    let mut e = q92_engine(92_010_001, "capashen_knight");
    let knight = q92_cast(
        &mut e,
        "capashen_knight",
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    assert_eq!(e.effective_power(knight), Some(1), "printed power");
    assert_eq!(e.effective_toughness(knight), Some(1), "printed toughness");
    assert!(
        e.characteristics(knight)
            .expect("knight characteristics")
            .has_keyword(tricerules_cards::primitives::Keyword::FirstStrike),
        "the printed keyword survives resolution"
    );

    q92_activate(
        &mut e,
        knight,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
        "capashen_knight",
    );
    assert_eq!(e.effective_power(knight), Some(2), "the +1/+0 pump applies");
    assert_eq!(
        e.effective_toughness(knight),
        Some(1),
        "the pump is asymmetric"
    );
    assert!(
        !e.state.objects[&knight].tapped,
        "the pump does not tap its source"
    );

    end_active_turn(&mut e, 0);
    assert_eq!(
        e.effective_power(knight),
        Some(1),
        "CR 514.2 restores power"
    );
    assert_eq!(
        e.effective_toughness(knight),
        Some(1),
        "CR 514.2 restores toughness"
    );
}

#[test]
fn q92_two_mana_self_pump_canary_hardest_changeling_cda_and_cost() {
    // Ghostly Changeling is the hardest member: changeling is a characteristic-defining ability,
    // and the activation {1}{B} is not the card cost {2}{B}.
    let mut e = q92_engine(92_010_002, "ghostly_changeling");
    let changeling = q92_cast(
        &mut e,
        "ghostly_changeling",
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
    );
    assert_eq!(e.effective_power(changeling), Some(2), "printed power");
    assert_eq!(
        e.effective_toughness(changeling),
        Some(2),
        "printed toughness"
    );

    q92_activate(
        &mut e,
        changeling,
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
        "ghostly_changeling",
    );
    assert_eq!(
        e.effective_power(changeling),
        Some(3),
        "the changeling's +1/+1 pump applies"
    );
    assert_eq!(
        e.effective_toughness(changeling),
        Some(3),
        "the pump is symmetric"
    );
    assert!(
        e.characteristics(changeling)
            .expect("changeling characteristics")
            .all_creature_types,
        "CR 702.73a: the changeling is every creature type at runtime"
    );
}

#[test]
fn q92_two_mana_self_pump_cards_pump_only_themselves_and_accumulate() {
    for (index, case) in self_pump_cases().into_iter().enumerate() {
        let mut e = q92_engine(92_011_000 + index as u64, case.id);
        let creature = q92_cast(&mut e, case.id, q92_gift_copy(&case.cast));
        let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);

        q92_activate(&mut e, creature, q92_gift_copy(&case.activation), case.id);
        assert_eq!(
            e.effective_power(creature),
            Some(case.power + case.pump_power),
            "{}: printed power pump",
            case.id
        );
        assert_eq!(
            e.effective_toughness(creature),
            Some(case.toughness + case.pump_toughness),
            "{}: printed toughness pump",
            case.id
        );
        assert_eq!(
            e.effective_power(bystander),
            Some(2),
            "{}: only the source is pumped",
            case.id
        );

        q92_activate(
            &mut e,
            creature,
            q92_gift(q92_gift_copy(&case.activation)),
            case.id,
        );
        assert_eq!(
            e.effective_power(creature),
            Some(case.power + 2 * case.pump_power),
            "{}: two activations accumulate power",
            case.id
        );
        assert_eq!(
            e.effective_toughness(creature),
            Some(case.toughness + 2 * case.pump_toughness),
            "{}: two activations accumulate toughness",
            case.id
        );

        end_active_turn(&mut e, 0);
        assert_eq!(
            e.effective_power(creature),
            Some(case.power),
            "{}: CR 514.2 restores power",
            case.id
        );
        assert_eq!(
            e.effective_toughness(creature),
            Some(case.toughness),
            "{}: CR 514.2 restores toughness",
            case.id
        );
    }
}

#[test]
fn q92_two_mana_self_pump_requires_the_printed_symbol() {
    // Masked Blackguard prints {2}{B} even though the card costs {1}{B}: a {B}-only pool must be
    // refused, and the refusal must leave the creature, the pool and the stack untouched. The
    // refusal is probed on its own engine so the success path below reads an exact pool.
    let mut probe = q92_engine(92_012_001, "masked_blackguard");
    let blackguard = q92_cast(
        &mut probe,
        "masked_blackguard",
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    give_mana(
        &mut probe,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let before = q92_pool(&probe);
    assert!(
        apply_ability(&mut probe, 0, blackguard, 0, vec![]).is_err(),
        "a single black mana cannot pay {{2}}{{B}}"
    );
    assert_eq!(q92_pool(&probe), before, "no mana is spent on the refusal");
    assert_eq!(
        probe.effective_power(blackguard),
        Some(2),
        "the refused activation does not pump"
    );
    assert!(
        probe.state.stack.is_empty(),
        "the refusal leaves the stack empty"
    );

    // The same card is legal once the printed generic amount is available.
    let mut e = q92_engine(92_012_002, "masked_blackguard");
    let blackguard = q92_cast(
        &mut e,
        "masked_blackguard",
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    q92_activate(
        &mut e,
        blackguard,
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
        "masked_blackguard",
    );
    assert_eq!(
        e.effective_power(blackguard),
        Some(3),
        "the legal activation with the full printed cost pumps"
    );
}

// ── 02 Tap target pump ─────────────────────────────────────────────────

struct TapPumpCase {
    id: &'static str,
    cast: ManaGift,
    pump_power: u32,
    pump_toughness: u32,
    fingerprint: &'static str,
}

fn tap_pump_cases() -> Vec<TapPumpCase> {
    vec![
        TapPumpCase {
            id: "scale_of_chiss-goria",
            cast: ManaGift {
                c: 3,
                ..Default::default()
            },
            pump_power: 0,
            pump_toughness: 1,
            fingerprint: "scale",
        },
        TapPumpCase {
            id: "tooth_of_chiss-goria",
            cast: ManaGift {
                c: 3,
                ..Default::default()
            },
            pump_power: 1,
            pump_toughness: 0,
            fingerprint: "tooth",
        },
        TapPumpCase {
            id: "kabuto_moth",
            cast: ManaGift {
                w: 1,
                c: 2,
                ..Default::default()
            },
            pump_power: 1,
            pump_toughness: 2,
            fingerprint: "kabuto",
        },
        TapPumpCase {
            id: "crenellated_wall",
            cast: ManaGift {
                c: 4,
                ..Default::default()
            },
            pump_power: 0,
            pump_toughness: 4,
            fingerprint: "crenellated",
        },
    ]
}

#[test]
fn q92_tap_target_pump_canary_simplest_pumps_a_chosen_creature() {
    // Kabuto Moth is the plainest member: a flier with a symmetric-looking but asymmetric +1/+2.
    let mut e = q92_engine(92_020_001, "kabuto_moth");
    let moth = q92_cast(
        &mut e,
        "kabuto_moth",
        ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
    );
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);

    // CR 302.6: the {T} cost is unavailable while the creature is summoning sick.
    let served = e.state.command_index;
    assert!(
        apply_ability(&mut e, 0, moth, 0, target_object(bear)).is_err(),
        "a summoning-sick creature cannot pay a tap cost"
    );
    assert_eq!(
        e.state.command_index, served,
        "the sick refusal does not advance the command index"
    );
    assert!(!e.state.objects[&moth].tapped, "the refusal does not tap");
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2)),
        "the sick refusal leaves the chosen creature unchanged"
    );

    q92_clear_summoning_sickness(&mut e);
    q92_activate_targeting(
        &mut e,
        moth,
        ManaGift::default(),
        "kabuto_moth",
        target_object(bear),
    );
    assert!(
        e.state.objects[&moth].tapped,
        "the {{T}} cost taps the source"
    );
    assert_eq!(
        e.effective_power(bear),
        Some(3),
        "the +1/+2 pump applies to the chosen creature"
    );
    assert_eq!(
        e.effective_toughness(bear),
        Some(4),
        "the pump is asymmetric"
    );
    assert_eq!(e.effective_power(moth), Some(1), "the source is not pumped");

    end_active_turn(&mut e, 0);
    assert_eq!(
        e.effective_power(bear),
        Some(2),
        "CR 514.2 restores the target"
    );
    assert_eq!(
        e.effective_toughness(bear),
        Some(2),
        "CR 514.2 restores toughness"
    );
}

#[test]
fn q92_tap_target_pump_canary_hardest_affinity_and_off_axis_pump() {
    // Scale of Chiss-Goria is the hardest member: a colorless artifact with flash, an affinity
    // cast reduction and an off-axis +0/+1 pump. Affinity must reduce the *cast* cost, and the
    // tap must still be the whole activation cost.
    let mut e = q92_engine(92_020_002, "scale_of_chiss-goria");
    // Two artifacts already on the battlefield under P0 reduce the {3} generic cost to {1}.
    let _first_artifact = inject_creature_with_stats(&mut e, 0, "ornithopter", 0, 2);
    let _second_artifact = inject_creature_with_stats(&mut e, 0, "ornithopter", 0, 2);
    let scale = q92_cast(
        &mut e,
        "scale_of_chiss-goria",
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    assert_eq!(q92_pool(&e), (0, 0, 0, 0, 0, 0), "affinity cast cost");

    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    // CR 302.6 is a creature rule: a noncreature artifact's {T} ability is not restricted, so this
    // activation happens the same turn the artifact entered.
    q92_activate_targeting(
        &mut e,
        scale,
        ManaGift::default(),
        "scale_of_chiss-goria",
        target_object(bear),
    );
    assert!(
        e.state.objects[&scale].tapped,
        "the {{T}} cost taps the artifact"
    );
    assert_eq!(
        e.effective_power(bear),
        Some(2),
        "an off-axis +0/+1 leaves power alone"
    );
    assert_eq!(
        e.effective_toughness(bear),
        Some(3),
        "the +0/+1 pump raises toughness"
    );
}

#[test]
fn q92_tap_target_pump_cards_need_an_untapped_source() {
    for (index, case) in tap_pump_cases().into_iter().enumerate() {
        let mut e = q92_engine(92_021_000 + index as u64, case.id);
        let source = q92_cast(&mut e, case.id, q92_gift_copy(&case.cast));
        let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        q92_clear_summoning_sickness(&mut e);

        q92_activate_targeting(
            &mut e,
            source,
            ManaGift::default(),
            case.id,
            target_object(bear),
        );
        assert_eq!(
            e.effective_power(bear),
            Some(2 + case.pump_power),
            "{}: printed power pump",
            case.fingerprint
        );
        assert_eq!(
            e.effective_toughness(bear),
            Some(2 + case.pump_toughness),
            "{}: printed toughness pump",
            case.fingerprint
        );
        assert!(
            e.state.objects[&source].tapped,
            "{}: the cost taps the source",
            case.fingerprint
        );

        // A tapped source cannot pay {T} again; the refusal must not change the target.
        assert!(
            apply_ability(&mut e, 0, source, 0, target_object(bear)).is_err(),
            "{}: a tapped source cannot pay the tap cost",
            case.fingerprint
        );
        assert_eq!(
            e.effective_power(bear),
            Some(2 + case.pump_power),
            "{}: the refusal does not pump again",
            case.fingerprint
        );
        assert!(e.state.stack.is_empty(), "{}", case.fingerprint);
    }
}

// ── 03 Noncreature prowess ─────────────────────────────────────────────

struct ProwessCase {
    id: &'static str,
    cast: ManaGift,
    power: u32,
    toughness: u32,
    pump_power: u32,
    pump_toughness: u32,
}

fn prowess_cases() -> Vec<ProwessCase> {
    vec![
        ProwessCase {
            id: "frenzied_devils",
            cast: ManaGift {
                r: 1,
                c: 4,
                ..Default::default()
            },
            power: 3,
            toughness: 3,
            pump_power: 2,
            pump_toughness: 2,
        },
        ProwessCase {
            id: "sky_theater_strix",
            cast: ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
            power: 1,
            toughness: 2,
            pump_power: 1,
            pump_toughness: 0,
        },
        ProwessCase {
            id: "cunning_breezedancer",
            cast: ManaGift {
                w: 1,
                u: 1,
                c: 4,
                ..Default::default()
            },
            power: 4,
            toughness: 4,
            pump_power: 2,
            pump_toughness: 2,
        },
    ]
}

#[test]
fn q92_noncreature_prowess_canary_simplest_triggers_on_a_noncreature_spell() {
    // Sky Theater Strix is the plainest member: {1}{U}, flying, +1/+0. Its pinned 2019-05-03
    // ruling is asserted here: the trigger resolves *before* the spell that caused it.
    let mut e = q92_engine(92_030_001, "sky_theater_strix");
    let strix = q92_cast(
        &mut e,
        "sky_theater_strix",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    assert_eq!(e.effective_power(strix), Some(1), "printed power");

    // Cast a noncreature spell that does not remove the Strix.
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let bolt = inject_card_into_hand(&mut e, 0, "lightning_bolt");
    let hand_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == bolt)
        .expect("lightning bolt in hand");
    e.apply_scenario_command(0, &cast_spell(hand_slot, target_player(1)))
        .expect("cast the noncreature spell");

    // CR 603.3: the trigger is put above the spell, so it resolves first. Both players pass,
    // and the pump must be visible while the bolt is still on the stack.
    assert_eq!(e.state.stack.len(), 2, "the trigger plus the spell");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    e.apply_scenario_command(1, &pass())
        .expect("defender passes");
    assert_eq!(
        e.state.objects[&bolt].zone,
        Zone::Stack,
        "the bolt is still on the stack when the trigger has resolved"
    );
    assert_eq!(
        e.effective_power(strix),
        Some(2),
        "the +1/+0 pump lands before the triggering spell resolves"
    );
    assert_eq!(
        e.effective_toughness(strix),
        Some(2),
        "the pump is asymmetric"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bolt].zone,
        Zone::Graveyard,
        "the bolt resolves afterwards"
    );
    assert_eq!(
        e.effective_power(strix),
        Some(2),
        "one noncreature spell pumps once in total"
    );

    end_active_turn(&mut e, 0);
    assert_eq!(e.effective_power(strix), Some(1), "CR 514.2 restores");
}

#[test]
fn q92_noncreature_prowess_canary_hardest_two_colors() {
    // Cunning Breezedancer is the hardest member: two colors, the largest body, and a +2/+2 pump.
    let mut e = q92_engine(92_030_002, "cunning_breezedancer");
    let dragon = q92_cast(
        &mut e,
        "cunning_breezedancer",
        ManaGift {
            w: 1,
            u: 1,
            c: 4,
            ..Default::default()
        },
    );
    assert_eq!(e.effective_power(dragon), Some(4), "printed power");
    assert_eq!(e.effective_toughness(dragon), Some(4), "printed toughness");

    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let bolt = inject_card_into_hand(&mut e, 0, "lightning_bolt");
    let hand_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == bolt)
        .expect("lightning bolt in hand");
    e.apply_scenario_command(0, &cast_spell(hand_slot, target_player(1)))
        .expect("cast the noncreature spell");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.effective_power(dragon), Some(6), "the +2/+2 pump applies");
    assert_eq!(
        e.effective_toughness(dragon),
        Some(6),
        "the pump is symmetric"
    );
}

#[test]
fn q92_noncreature_prowess_cards_ignore_creature_spells() {
    for (index, case) in prowess_cases().into_iter().enumerate() {
        let mut e = q92_engine(92_031_000 + index as u64, case.id);
        let creature = q92_cast(&mut e, case.id, q92_gift_copy(&case.cast));

        // A creature spell does not trigger the noncreature watcher.
        give_mana(
            &mut e,
            0,
            ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
        );
        let bear = inject_card_into_hand(&mut e, 0, "grizzly_bears");
        let hand_slot = e.state.players[0]
            .hand
            .iter()
            .position(|oid| *oid == bear)
            .expect("grizzly bears in hand");
        e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
            .expect("cast a creature spell");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.effective_power(creature),
            Some(case.power),
            "{}: a creature spell does not pump",
            case.id
        );
        assert_eq!(
            e.effective_toughness(creature),
            Some(case.toughness),
            "{}: a creature spell does not pump toughness",
            case.id
        );

        // Each noncreature spell in the same turn pumps again, and the pumps accumulate.
        for expected in 1..=2 {
            give_mana(
                &mut e,
                0,
                ManaGift {
                    r: 1,
                    c: 1,
                    ..Default::default()
                },
            );
            let bolt = inject_card_into_hand(&mut e, 0, "lightning_bolt");
            let hand_slot = e.state.players[0]
                .hand
                .iter()
                .position(|oid| *oid == bolt)
                .expect("lightning bolt in hand");
            e.apply_scenario_command(0, &cast_spell(hand_slot, target_player(1)))
                .expect("cast a noncreature spell");
            resolve_entire_stack_two_player(&mut e);
            assert_eq!(
                e.effective_power(creature),
                Some(case.power + expected as u32 * case.pump_power),
                "{}: noncreature cast {} pumps",
                case.id,
                expected
            );
            assert_eq!(
                e.effective_toughness(creature),
                Some(case.toughness + expected as u32 * case.pump_toughness),
                "{}: noncreature cast {} pumps toughness",
                case.id,
                expected
            );
        }
    }
}

#[test]
fn q92_sky_theater_strix_triggers_through_a_countered_spell() {
    // Pinned 2019-05-03: "It resolves even if that spell is countered." A countered noncreature
    // spell must still pump the Strix. P0 casts, then passes priority so P1 may respond.
    let mut e = q92_engine(92_032_001, "sky_theater_strix");
    let strix = q92_cast(
        &mut e,
        "sky_theater_strix",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );

    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let bolt = inject_card_into_hand(&mut e, 0, "lightning_bolt");
    let hand_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == bolt)
        .expect("lightning bolt in hand");
    e.apply_scenario_command(0, &cast_spell(hand_slot, target_player(1)))
        .expect("cast the noncreature spell");
    // CR 603.3: the Strix trigger is staged on top of the spell that caused it, so the bolt is
    // the stack object *below* the trigger, not the last one.
    let bolt_oid = e.state.stack.iter().map(|item| item.id).find(|id| {
        e.state
            .objects
            .get(id)
            .is_some_and(|object| object.card_id == "lightning_bolt")
    });
    let bolt_oid = bolt_oid.expect("the bolt is a stack object");
    e.apply_scenario_command(0, &pass())
        .expect("P0 passes priority to P1");
    assert_eq!(
        e.state.stack.len(),
        2,
        "the trigger and the bolt are on the stack"
    );
    assert_eq!(
        e.state.priority_player_id(),
        e.state.players[1].id,
        "P1 holds priority after P0 passes"
    );

    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let counter = inject_card_into_hand(&mut e, 1, "counterspell");
    let counter_slot = e.state.players[1]
        .hand
        .iter()
        .position(|oid| *oid == counter)
        .expect("counterspell in hand");
    assert_ne!(bolt_oid, 0, "the bolt is a stack object");
    e.apply_scenario_command(
        1,
        &cast_spell(
            counter_slot,
            vec![TargetRef {
                counter_amount: 0,
                expected_zone_change_generation: None,
                object_id: bolt_oid,
                damage_amount: 0,
                group_index: 0,
                kind: 0,
            }],
        ),
    )
    .expect("P1 counters the spell");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.players[1].life, 20,
        "the Bolt never dealt damage: it was countered, not resolved"
    );
    assert!(
        e.state.players[0].graveyard.contains(&bolt),
        "the countered spell went to its owner's graveyard"
    );
    assert!(
        e.state.players[1].graveyard.contains(&counter),
        "the counterspell itself resolved to the graveyard"
    );
    assert_eq!(
        e.effective_power(strix),
        Some(2),
        "the Strix still pumped through the countered spell"
    );
}
