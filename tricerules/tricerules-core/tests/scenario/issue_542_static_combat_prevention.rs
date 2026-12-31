//! Issue #542: actual-card scenarios for static combat-damage prevention with attached,
//! controller-scoped and source-filtered subjects, dealt to and/or dealt by them.
//!
//! CR 615.1a makes each line a prevention effect; CR 611.3a re-evaluates what a static ability
//! covers continuously, so a moved Equipment, a removed Aura or a creature that is not attacking
//! changes coverage immediately. CR 120.2a-b / 510.2 limit every line to combat damage. Expected
//! values come from printed Oracle bodies: Grizzly Bears 2/2, Craw Wurm 6/4, Serra Angel 4/4
//! flying, Fog Bank 0/2, Armored Transport 2/1.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::state::AttachmentRecipient;
use tricerules_core::Zone;

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("plains", &[]), deck_with("island", &[])]),
    )
}

fn creature(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_card_into_hand(e, player, card);
    put_creature_on_battlefield(e, player, card)
}

/// Cast an actual card for its printed cost from player 0's hand and resolve it.
fn cast(e: &mut GameEngine, card: &str, mana: ManaGift, targets: Vec<TargetRef>) -> u32 {
    let object = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("{card}: cast for its printed cost: {error:?}"));
    resolve_entire_stack_two_player(e);
    assert_eq!(e.state.objects[&object].zone, Zone::Battlefield, "{card}");
    object
}

fn mana(w: u32, u: u32, b: u32, c: u32) -> ManaGift {
    ManaGift {
        w,
        u,
        b,
        c,
        ..Default::default()
    }
}

fn to_declare_attackers(e: &mut GameEngine, active: i32) {
    e.apply_scenario_command(active, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
}

/// `attacker` (controlled by `active`) attacks; `blocker` blocks it, or nobody does; combat
/// damage is dealt.
fn fight(e: &mut GameEngine, active: i32, attacker: u32, blocker: Option<u32>) {
    let defender = 1 - active;
    to_declare_attackers(e, active);
    e.apply_scenario_command(active, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    pass_both_players(e);
    let blocks = blocker
        .map(|blocker_id| {
            vec![BlockPair {
                attacker_id: attacker,
                blocker_id,
            }]
        })
        .unwrap_or_default();
    // With no untapped creature able to block, the engine records the empty declaration itself.
    let awaiting_blocks = e
        .state
        .combat
        .as_ref()
        .is_some_and(|combat| !combat.blockers_declared_by.contains(&defender));
    assert!(
        awaiting_blocks || blocker.is_none(),
        "the block is declarable"
    );
    if awaiting_blocks {
        e.apply_scenario_command(defender, &declare_blockers(blocks))
            .expect("declare blockers");
    }
    e.apply_scenario_command(active, &pass())
        .expect("active player passes declare blockers");
    e.apply_scenario_command(defender, &pass())
        .expect("defender passes to combat damage");
}

/// Advance from anywhere in the current turn to the next player's first main phase, declaring no
/// attackers on the way.
fn next_turn(e: &mut GameEngine) {
    let active = e.state.active_player_idx;
    for _ in 0..64 {
        if e.state.active_player_idx != active
            && e.state.turn_step == tricerules_core::TurnStep::Main1
        {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        if e.state.turn_step == tricerules_core::TurnStep::DeclareAttackers
            && e.state.active_player_idx == active
        {
            let player = e.state.players[active].id;
            if e.apply_scenario_command(player, &primitive_yield()).is_ok() {
                continue;
            }
        }
        pass_priority_round(e);
    }
    panic!("did not reach the next turn's first main phase");
}

fn bolt(e: &mut GameEngine, target: u32) {
    inject_card_into_hand(e, 0, "lightning_bolt");
    give_mana(
        e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("Lightning Bolt targets it");
    resolve_entire_stack_two_player(e);
}

/// Sandskin, Gaseous Form and Ghostly Possession: "Prevent all combat damage that would be dealt
/// to and dealt by enchanted creature." The enchanted Bears block Craw Wurm; neither takes damage.
#[test]
fn issue_542_to_and_by_auras_prevent_both_sides_of_the_enchanted_creatures_combat() {
    for (index, (aura, gift, flying)) in [
        ("sandskin", mana(1, 0, 0, 2), false),
        ("gaseous_form", mana(0, 1, 0, 2), false),
        ("ghostly_possession", mana(1, 0, 0, 2), true),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(5_420_100 + index as u64);
        let bears = creature(&mut e, 0, "grizzly_bears");
        let aura_id = cast(&mut e, aura, gift, target_object(bears));
        assert_eq!(
            e.state.objects[&aura_id].attached_to,
            Some(AttachmentRecipient::Object(bears)),
            "{aura}"
        );
        assert_eq!(
            e.effective_has_keyword(bears, tricerules_cards::Keyword::Flying),
            flying,
            "{aura}: only Ghostly Possession grants flying"
        );
        next_turn(&mut e);
        let wurm = creature(&mut e, 1, "craw_wurm");
        fight(&mut e, 1, wurm, Some(bears));

        assert_eq!(e.state.objects[&bears].zone, Zone::Battlefield, "{aura}");
        assert_eq!(
            e.state.objects[&bears].damage, 0,
            "{aura}: combat damage to it is prevented"
        );
        assert_eq!(
            e.state.objects[&wurm].damage, 0,
            "{aura}: combat damage dealt by it is prevented"
        );
    }
}

/// The aura's prevention leaves with it: once Naturalize destroys Sandskin, the Bears take the
/// Wurm's combat damage and deal their own.
#[test]
fn issue_542_attached_prevention_ends_when_the_aura_leaves() {
    let mut e = engine(5_420_200);
    let bears = creature(&mut e, 0, "grizzly_bears");
    let sandskin = cast(&mut e, "sandskin", mana(1, 0, 0, 2), target_object(bears));
    inject_card_into_hand(&mut e, 0, "naturalize");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "naturalize");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(sandskin)))
        .expect("Naturalize targets Sandskin");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&sandskin].zone, Zone::Graveyard);

    next_turn(&mut e);
    let wurm = creature(&mut e, 1, "craw_wurm");
    fight(&mut e, 1, wurm, Some(bears));
    assert_eq!(e.state.objects[&bears].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&wurm].damage, 2);
}

/// General's Kabuto: "Prevent all combat damage that would be dealt to equipped creature."
/// Re-equipping moves the protection; the equipped creature still deals its damage (to only),
/// the formerly equipped creature is unprotected, and noncombat damage is not prevented.
#[test]
fn issue_542_equipment_prevention_follows_the_equipped_creature() {
    let mut e = engine(5_420_300);
    let kabuto = cast(&mut e, "generals_kabuto", mana(0, 0, 0, 4), vec![]);
    let first = creature(&mut e, 0, "grizzly_bears");
    let second = creature(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 0, 0, 2));
    apply_ability(&mut e, 0, kabuto, 0, target_object(first)).expect("equip the first Bears");
    pass_both_players(&mut e);
    give_mana(&mut e, 0, mana(0, 0, 0, 2));
    apply_ability(&mut e, 0, kabuto, 0, target_object(second)).expect("re-equip");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&kabuto].attached_to,
        Some(AttachmentRecipient::Object(second))
    );

    next_turn(&mut e);
    let attacker = creature(&mut e, 1, "grizzly_bears");
    fight(&mut e, 1, attacker, Some(second));
    assert_eq!(
        e.state.objects[&second].damage, 0,
        "the equipped creature takes no combat damage"
    );
    assert_eq!(
        e.state.objects[&attacker].zone,
        Zone::Graveyard,
        "the equipped creature still deals its own combat damage"
    );

    next_turn(&mut e);
    let wurm = creature(&mut e, 1, "craw_wurm");
    next_turn(&mut e);
    fight(&mut e, 1, wurm, Some(first));
    assert_eq!(
        e.state.objects[&first].zone,
        Zone::Graveyard,
        "the formerly equipped creature is no longer protected"
    );
    next_turn(&mut e);
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, target_object(second)))
            .is_err(),
        "the equipped creature has shroud"
    );
    assert!(e.state.stack.is_empty());
}

/// Demonic Torment: "Enchanted creature can't attack. Prevent all combat damage that would be
/// dealt by enchanted creature." The enchanted Wurm cannot attack; when it blocks, its damage is
/// prevented while damage dealt to it is not.
#[test]
fn issue_542_dealt_by_aura_prevents_only_the_enchanted_creatures_damage() {
    let mut e = engine(5_420_400);
    let wurm = creature(&mut e, 1, "craw_wurm");
    let torment = cast(
        &mut e,
        "demonic_torment",
        mana(0, 0, 1, 2),
        target_object(wurm),
    );
    assert_eq!(
        e.state.objects[&torment].attached_to,
        Some(AttachmentRecipient::Object(wurm))
    );
    let bears = creature(&mut e, 0, "grizzly_bears");
    fight(&mut e, 0, bears, Some(wurm));
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Battlefield,
        "the Wurm's combat damage is prevented"
    );
    assert_eq!(e.state.objects[&bears].damage, 0);
    assert_eq!(
        e.state.objects[&wurm].damage, 2,
        "damage dealt to the enchanted creature is not prevented"
    );

    next_turn(&mut e);
    to_declare_attackers(&mut e, 1);
    assert!(
        e.apply_scenario_command(1, &declare_attackers(vec![wurm]))
            .is_err(),
        "the enchanted creature can't attack"
    );
}

/// Fog Bank: "Prevent all combat damage that would be dealt to and dealt by this creature."
/// Giant Growth makes it 3/5 so the dealt-by half is observable against Grizzly Bears.
#[test]
fn issue_542_fog_bank_prevents_combat_damage_to_and_by_itself() {
    let mut e = engine(5_420_500);
    let fog_bank = cast(&mut e, "fog_bank", mana(0, 1, 0, 1), vec![]);
    assert_eq!(e.effective_power(fog_bank), Some(0));
    assert_eq!(e.effective_toughness(fog_bank), Some(2));
    next_turn(&mut e);
    let wurm = creature(&mut e, 1, "craw_wurm");
    fight(&mut e, 1, wurm, Some(fog_bank));
    assert_eq!(e.state.objects[&fog_bank].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&fog_bank].damage, 0);
    assert_eq!(
        e.state.players[0].life, 20,
        "a blocked Wurm deals no damage"
    );

    next_turn(&mut e);
    next_turn(&mut e);
    let bears = creature(&mut e, 1, "grizzly_bears");
    to_declare_attackers(&mut e, 1);
    e.apply_scenario_command(1, &declare_attackers(vec![bears]))
        .expect("the Bears attack");
    pass_both_players(&mut e);
    e.apply_scenario_command(
        0,
        &declare_blockers(vec![BlockPair {
            attacker_id: bears,
            blocker_id: fog_bank,
        }]),
    )
    .expect("Fog Bank blocks");
    inject_card_into_hand(&mut e, 0, "giant_growth");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(1, &pass())
        .expect("active player passes declare blockers");
    let slot = hand_index_for_card(&e, 0, "giant_growth");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(fog_bank)))
        .expect("Giant Growth on Fog Bank");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.effective_power(fog_bank), Some(3));
    if e.state.turn_step == tricerules_core::TurnStep::DeclareBlockers {
        e.apply_scenario_command(1, &pass()).expect("active passes");
        e.apply_scenario_command(0, &pass())
            .expect("defender passes");
    }
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Battlefield,
        "Fog Bank's own 3 combat damage is prevented"
    );
    assert_eq!(e.state.objects[&bears].damage, 0);
    assert_eq!(e.state.objects[&fog_bank].damage, 0);
}

/// Statecraft: "Prevent all combat damage that would be dealt to and dealt by creatures you
/// control." An unblocked attacker deals no damage to the player; a blocked one neither deals
/// nor takes damage; the opponent's creatures are not covered; noncombat damage is dealt.
#[test]
fn issue_542_statecraft_covers_creatures_you_control_to_and_by() {
    let mut e = engine(5_420_600);
    cast(&mut e, "statecraft", mana(0, 1, 0, 3), vec![]);
    let attacker = creature(&mut e, 0, "grizzly_bears");
    let bears = creature(&mut e, 0, "grizzly_bears");
    fight(&mut e, 0, attacker, None);
    assert_eq!(
        e.state.players[1].life, 20,
        "combat damage dealt by a creature you control to a player is prevented"
    );

    next_turn(&mut e);
    let wurm = creature(&mut e, 1, "craw_wurm");
    fight(&mut e, 1, wurm, Some(bears));
    assert_eq!(e.state.objects[&bears].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&bears].damage, 0,
        "damage to it is prevented"
    );
    assert_eq!(
        e.state.objects[&wurm].damage, 0,
        "damage by it is prevented"
    );

    // An opponent's creature is not a creature you control: its unblocked damage is dealt.
    next_turn(&mut e);
    next_turn(&mut e);
    let opposing = creature(&mut e, 1, "grizzly_bears");
    fight(&mut e, 1, opposing, None);
    assert_eq!(
        e.state.players[0].life, 18,
        "an opponent's creature is not covered"
    );

    next_turn(&mut e);
    bolt(&mut e, bears);
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Graveyard,
        "noncombat damage is dealt"
    );
}

/// Dolmen Gate: "Prevent all combat damage that would be dealt to attacking creatures you
/// control." The attacking Bears take no damage; the same Bears blocking later are not covered.
#[test]
fn issue_542_dolmen_gate_covers_only_attacking_creatures_you_control() {
    let mut e = engine(5_420_700);
    cast(&mut e, "dolmen_gate", mana(0, 0, 0, 2), vec![]);
    let bears = creature(&mut e, 0, "grizzly_bears");
    let blocker = creature(&mut e, 0, "grizzly_bears");
    let angel = creature(&mut e, 1, "serra_angel");
    fight(&mut e, 0, bears, Some(angel));
    assert_eq!(e.state.objects[&bears].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&bears].damage, 0,
        "an attacking creature you control takes no combat damage"
    );
    assert_eq!(
        e.state.objects[&angel].damage, 2,
        "damage dealt by it is not prevented"
    );

    next_turn(&mut e);
    let wurm = creature(&mut e, 1, "craw_wurm");
    fight(&mut e, 1, wurm, Some(blocker));
    assert_eq!(
        e.state.objects[&blocker].zone,
        Zone::Graveyard,
        "a blocking creature you control is not attacking"
    );
}

/// Armored Transport: "Prevent all combat damage that would be dealt to this creature by
/// creatures blocking it." Attacking into Bears it survives; blocking Bears it does not.
#[test]
fn issue_542_armored_transport_prevents_only_damage_from_its_blockers() {
    let mut e = engine(5_420_800);
    let transport = cast(&mut e, "armored_transport", mana(0, 0, 0, 3), vec![]);
    assert_eq!(e.effective_power(transport), Some(2));
    assert_eq!(e.effective_toughness(transport), Some(1));
    e.state.objects.get_mut(&transport).unwrap().summoning_sick = false;
    let bears = creature(&mut e, 1, "grizzly_bears");
    fight(&mut e, 0, transport, Some(bears));
    assert_eq!(
        e.state.objects[&transport].zone,
        Zone::Battlefield,
        "damage from the creature blocking it is prevented"
    );
    assert_eq!(e.state.objects[&transport].damage, 0);
    assert_eq!(e.state.objects[&bears].zone, Zone::Graveyard);

    // Let it untap during its controller's next untap step, then block on the opponent's turn.
    next_turn(&mut e);
    next_turn(&mut e);
    next_turn(&mut e);
    let attacker = creature(&mut e, 1, "grizzly_bears");
    fight(&mut e, 1, attacker, Some(transport));
    assert_eq!(
        e.state.objects[&transport].zone,
        Zone::Graveyard,
        "an attacker it blocks is not blocking it"
    );
}

/// Marble Priest: "All Walls able to block this creature do so. Prevent all combat damage that
/// would be dealt to this creature by Walls." Battle Rampart is a 1/3 Wall, Avian Changeling is
/// every creature type (CR 702.73a), so a 2/2 Wall. Grizzly Bears is free (CR 509.1c), and its
/// damage is not prevented.
#[test]
fn issue_542_marble_priest_is_blocked_by_every_wall_and_takes_no_damage_from_them() {
    let mut e = engine(5_420_900);
    let priest = cast(&mut e, "marble_priest", mana(0, 0, 0, 5), vec![]);
    e.state.objects.get_mut(&priest).unwrap().summoning_sick = false;
    let other = creature(&mut e, 0, "grizzly_bears");
    let rampart = creature(&mut e, 1, "battle_rampart");
    let changeling = creature(&mut e, 1, "avian_changeling");
    let bears = creature(&mut e, 1, "grizzly_bears");
    assert_eq!(
        e.effective_combat_restriction(priest).labels(),
        ["All creatures with subtype Wall able to block this do so"]
    );
    to_declare_attackers(&mut e, 0);
    e.apply_scenario_command(0, &declare_attackers(vec![priest, other]))
        .expect("both attack");
    pass_both_players(&mut e);

    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert_eq!(legal.required_blocker_ids, vec![rampart, changeling]);
    assert!(legal
        .legal_block_pairs
        .iter()
        .all(|pair| pair.attacker_id == priest || pair.blocker_id == bears));
    let blocks = |pairs: &[(u32, u32)]| {
        declare_blockers(
            pairs
                .iter()
                .map(|&(blocker_id, attacker_id)| BlockPair {
                    attacker_id,
                    blocker_id,
                })
                .collect(),
        )
    };
    for illegal in [
        blocks(&[]),
        blocks(&[(rampart, priest)]),
        blocks(&[(rampart, priest), (changeling, other)]),
    ] {
        let before = e.diagnostic_snapshot().unwrap();
        assert!(e.apply_scenario_command(1, &illegal).is_err());
        assert_eq!(e.diagnostic_snapshot().unwrap(), before);
    }
    e.apply_scenario_command(
        1,
        &blocks(&[(rampart, priest), (changeling, priest), (bears, priest)]),
    )
    .expect("every Wall blocks the Priest; the Bears may join them");
    // The Priest's controller divides its 3 damage among three blockers.
    for player in [0, 1] {
        e.apply_scenario_command(player, &pass())
            .expect("pass declare blockers");
    }
    e.apply_scenario_command(
        0,
        &assign_combat_damage_cmd(priest, vec![(rampart, 3), (changeling, 0), (bears, 0)]),
    )
    .expect("assign lethal damage to Battle Rampart");
    assert_eq!(e.state.objects[&rampart].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&priest].damage, 2,
        "only the Bears' damage is dealt"
    );
}

/// Enchanted Being: "Prevent all combat damage that would be dealt to this creature by enchanted
/// creatures." An Aura, whoever controls it, makes the damage preventable (CR 303.4b); Equipment
/// does not, and once the Aura is gone the damage is dealt.
#[test]
fn issue_542_enchanted_being_prevents_only_damage_from_enchanted_creatures() {
    // (attachment on the 2/2 blocker, removed again, whether the Being survives)
    for (index, (attachment, removed, survives)) in [
        ("flight", false, true),
        ("flight", true, false),
        ("bonesplitter", false, false),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(5_421_000 + index as u64);
        let being = cast(&mut e, "enchanted_being", mana(2, 0, 0, 1), vec![]);
        e.state.objects.get_mut(&being).unwrap().summoning_sick = false;
        let bears = creature(&mut e, 1, "grizzly_bears");
        let attached = if attachment == "flight" {
            cast(&mut e, attachment, mana(0, 1, 0, 0), target_object(bears))
        } else {
            let equipment = cast(&mut e, attachment, mana(0, 0, 0, 1), vec![]);
            // Its controller could only equip their own creature, so attach it directly.
            e.state.objects.get_mut(&equipment).unwrap().attached_to =
                Some(AttachmentRecipient::Object(bears));
            equipment
        };
        if removed {
            inject_card_into_hand(&mut e, 0, "naturalize");
            give_mana(
                &mut e,
                0,
                ManaGift {
                    g: 1,
                    c: 1,
                    ..Default::default()
                },
            );
            let slot = hand_index_for_card(&e, 0, "naturalize");
            e.apply_scenario_command(0, &cast_spell(slot, target_object(attached)))
                .expect("Naturalize targets the Aura");
            resolve_entire_stack_two_player(&mut e);
        } else {
            assert_eq!(
                e.state.objects[&attached].attached_to,
                Some(AttachmentRecipient::Object(bears))
            );
        }
        fight(&mut e, 0, being, Some(bears));
        assert_eq!(
            e.state.objects[&being].zone == Zone::Battlefield,
            survives,
            "{attachment}, removed: {removed}"
        );
        if survives {
            assert_eq!(e.state.objects[&being].damage, 0);
        }
        assert_eq!(e.state.objects[&bears].zone, Zone::Graveyard);
    }
}
