//! Actual-card scenarios for the queue-v126 three-family batch.
//!
//! * `q126-01-aura-modifiers`: Astral Wingspan, Riot Spikes, Shiv's Embrace;
//! * `q126-02-colorless-mana-riders`: Nightshade Dryad, Sea Scryer, Unstable Obelisk;
//! * `q126-03-etb-lifegain-riders`: Temple Acolyte, Priest of Ancient Lore, Pious Interdiction.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 106.1a-b, 115.1a, 118.3, 119.3, 121.1, 302.6, 303.4a, 508.1, 509.1, 514.2, 602.1/602.2,
//! 603.6a, 605.1a/605.3b, 608.2b, 611.2a, 613.4c, 701.8, 701.21a, 702.2a-c, 702.9a-b,
//! 702.51a-c and 704.5m.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::{ruled_command::Cmd, CastMethod, RuledCommand};

// ============================================================================
// Shared helpers
// ============================================================================

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("forest", opposing),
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

fn gift(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn hand_size(e: &GameEngine, player: usize) -> usize {
    e.state.players[player].hand.len()
}

fn library_size(e: &GameEngine, player: usize) -> usize {
    e.state.players[player].library.len()
}

fn untap(e: &mut GameEngine, object: u32) {
    e.state.objects.get_mut(&object).expect("object").tapped = false;
}

/// Select a printed `ProduceMana` option while activating a mana ability.
fn activate_with_mana_option(
    engine: &GameEngine,
    source: u32,
    ability_index: u32,
    option: u32,
) -> RuledCommand {
    let mut command = activate_ability_for(engine, source, ability_index, Vec::new());
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activation.mana_option_index = option;
    command
}

fn object_ref(engine: &GameEngine, oid: u32) -> rv1::CostObjectRef {
    rv1::CostObjectRef {
        object_id: oid,
        zone_change_generation: engine
            .state
            .zone_change_generation
            .get(&oid)
            .copied()
            .unwrap_or(0),
    }
}

/// `convoked` pairs each tapped creature with its contribution kind: 1 white, 2 blue, 3 black,
/// 4 red, 5 green, 6 generic (the wire `ObjectPaymentKind` spellings for CR 702.51a).
fn draft_convoke(
    engine: &GameEngine,
    card: &str,
    convoked: &[(u32, i32)],
    mana: rv1::PaymentMana,
    targets: Vec<rv1::TargetRef>,
) -> rv1::CastSpell {
    let hand = hand_index_for_card(engine, 0, card);
    rv1::CastSpell {
        cast_method: CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        payment: Some(rv1::PaymentSelection {
            waterbend: vec![],
            source: Some(object_ref(engine, engine.state.players[0].hand[hand])),
            expected_state_revision: engine.state.command_index,
            convoke: convoked
                .iter()
                .map(|&(oid, kind)| rv1::ObjectPaymentContribution {
                    object: Some(object_ref(engine, oid)),
                    kind,
                })
                .collect(),
            mana: Some(mana),
        }),
        targets,
        ..Default::default()
    }
}

fn cast_aura(e: &mut GameEngine, card: &str, mana: ManaGift, target: u32) -> u32 {
    give_mana(e, 0, mana);
    inject_card_into_hand(e, 0, card);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    resolve_entire_stack_two_player(e);
    battlefield_object_for_card(e, 0, card)
}

// ============================================================================
// q126-01-aura-modifiers
// ============================================================================

#[test]
fn q126_aura_canary_riot_spikes_attaches_and_pumps() {
    let mut e = engine(126_010_001, &["riot_spikes"], &[]);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let aura = cast_aura(&mut e, "riot_spikes", gift(0, 0, 1, 0, 0, 0), target);
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(target)),
        "the Aura is attached"
    );
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(4), Some(1)),
        "the printed +2/-1 applies to the attached 2/2"
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the hybrid {{B/R}} cost was paid exactly"
    );

    let mut lethal = engine(126_010_002, &["riot_spikes"], &[]);
    let one_one = inject_creature_with_stats(&mut lethal, 0, "grizzly_bears", 1, 1);
    give_mana(&mut lethal, 0, gift(0, 0, 0, 1, 0, 0));
    inject_card_into_hand(&mut lethal, 0, "riot_spikes");
    let slot = hand_index_for_card(&lethal, 0, "riot_spikes");
    let aura_slot = lethal.state.players[0].hand[slot];
    lethal
        .apply_scenario_command(0, &cast_spell(slot, target_object(one_one)))
        .expect("cast at the one-toughness creature");
    resolve_entire_stack_two_player(&mut lethal);
    assert_eq!(
        lethal.state.objects[&one_one].zone,
        Zone::Graveyard,
        "a 1/1 enchanted by +2/-1 dies to state-based actions"
    );
    assert_eq!(
        lethal.state.objects[&aura_slot].zone,
        Zone::Graveyard,
        "the Aura is unattached and cleaned up by 704.5m"
    );
}

#[test]
fn q126_aura_hardest_astral_wingspan_convokes_draws_and_pumps() {
    let mut e = engine(126_011_001, &["astral_wingspan"], &[]);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "astral_wingspan");
    let hand_before = hand_size(&e, 0);
    let library_before = library_size(&e, 0);
    let opponent_hand = hand_size(&e, 1);
    let opponent_library = library_size(&e, 1);
    let top = e.state.players[0].library[0];

    let mut convoked = Vec::new();
    for _ in 0..4 {
        convoked.push((
            inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"),
            6,
        ));
    }
    convoked.push((inject_creature_on_battlefield(&mut e, 0, "cloud_spirit"), 2));

    let cast = draft_convoke(
        &e,
        "astral_wingspan",
        &convoked,
        rv1::PaymentMana::default(),
        target_object(target),
    );
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(cast)),
        },
    )
    .expect("convoke pays the whole printed {{4}}{{U}} cost");
    assert_eq!(e.state.stack.len(), 1, "one Aura spell");
    resolve_entire_stack_two_player(&mut e);

    for (oid, _) in &convoked {
        assert!(
            e.state.objects[oid].tapped,
            "every convoked creature tapped for CR 702.51a"
        );
    }
    let aura = battlefield_object_for_card(&e, 0, "astral_wingspan");
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(target)),
        "the Aura is attached"
    );
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(4), Some(4)),
        "the printed +2/+2 applies"
    );
    assert!(e.effective_has_keyword(target, Keyword::Flying));
    assert_eq!(
        library_size(&e, 0),
        library_before - 1,
        "the entry trigger drew exactly one card"
    );
    assert_eq!(
        hand_size(&e, 0),
        hand_before,
        "the Aura left hand and the trigger drew one card"
    );
    assert!(
        e.state.players[0].hand.contains(&top),
        "the drawn card is the former top card"
    );
    assert_eq!(hand_size(&e, 1), opponent_hand, "the opponent did not draw");
    assert_eq!(
        library_size(&e, 1),
        opponent_library,
        "the opponent's library is unchanged"
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "convoke paid the whole cost without mana"
    );
}

#[test]
fn q126_aura_shivs_embrace_activation_follows_the_attachment_and_expires() {
    let mut e = engine(126_012_001, &["shivs_embrace", "naturalize"], &[]);
    let first = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let second = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let aura = cast_aura(&mut e, "shivs_embrace", gift(0, 0, 0, 2, 0, 2), first);
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the printed {{2}}{{R}}{{R}} cost was paid exactly"
    );
    assert_eq!(
        (e.effective_power(first), e.effective_toughness(first)),
        (Some(4), Some(4)),
        "the printed +2/+2 static applies"
    );
    assert!(e.effective_has_keyword(first, Keyword::Flying));
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(2), Some(2)),
        "only the attached creature is pumped"
    );

    e.apply_scenario_command(0, &pass())
        .expect("pass priority to the noncontroller");
    let before = format!("{:?}", e.state);
    assert!(
        e.apply_scenario_command(1, &activate_ability_for(&e, aura, 0, Vec::new()))
            .is_err(),
        "only the Aura's controller may activate the printed ability"
    );
    assert_eq!(
        format!("{:?}", e.state),
        before,
        "the noncontroller activation is rejected atomically"
    );
    e.apply_scenario_command(1, &pass())
        .expect("return priority to the Aura's controller");

    give_mana(&mut e, 0, gift(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, aura, 0, Vec::new()).expect("activate the {{R}} pump");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the printed {{R}} activation cost was paid exactly"
    );
    e.state.objects.get_mut(&aura).expect("Aura").attached_to =
        Some(tricerules_core::AttachmentRecipient::Object(second));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(5), Some(4)),
        "the creature enchanted at resolution receives the static +2/+2 and the pump"
    );
    assert_eq!(
        (e.effective_power(first), e.effective_toughness(first)),
        (Some(2), Some(2)),
        "the former recipient loses the static modifier and is not pumped"
    );

    give_mana(&mut e, 0, gift(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, aura, 0, Vec::new()).expect("activate again");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the second activation cost was paid exactly"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(6), Some(4)),
        "a second activation stacks on the current recipient"
    );

    give_mana(&mut e, 0, gift(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, aura, 0, Vec::new()).expect("activate a third time");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the third activation cost was paid exactly"
    );
    cast_targeted_instant_and_resolve(
        &mut e,
        0,
        "naturalize",
        gift(0, 0, 0, 0, 1, 1),
        target_object(aura),
    );
    assert_eq!(
        e.state.objects[&aura].zone,
        Zone::Graveyard,
        "Naturalize destroys the Aura before the pump resolves"
    );
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(4), Some(2)),
        "the departed Aura's static modifier is gone; the two resolved pumps remain"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(5), Some(2)),
        "the pump applies to the creature enchanted when the Aura left the battlefield"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(2), Some(2)),
        "all temporary pumps expire at cleanup"
    );
}

// ============================================================================
// q126-02-colorless-mana-riders
// ============================================================================

#[test]
fn q126_colorless_mana_canary_sea_scryer_produces_exact_mana() {
    let mut e = engine(126_020_001, &["sea_scryer"], &[]);
    let scryer = move_ready_to_battlefield(&mut e, 0, "sea_scryer");
    assert_eq!(
        (e.effective_power(scryer), e.effective_toughness(scryer)),
        (Some(1), Some(1))
    );

    e.apply_scenario_command(0, &activate_with_mana_option(&e, scryer, 0, 0))
        .expect("activate the {{T}} colorless mana ability");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 1),
        "exactly one colorless mana"
    );
    assert!(e.state.objects[&scryer].tapped);

    untap(&mut e, scryer);
    e.apply_scenario_command(0, &activate_with_mana_option(&e, scryer, 1, 0))
        .expect("activate the {{1}}, {{T}} blue mana ability");
    assert_eq!(pool(&e, 0), (0, 1, 0, 0, 0, 0), "one blue mana for {{1}}");
    assert!(e.state.objects[&scryer].tapped);

    assert_eq!(
        pool(&e, 1),
        (0, 0, 0, 0, 0, 0),
        "the opponent gains no mana"
    );
}

#[test]
fn q126_colorless_mana_hardest_unstable_obelisk_sacrifices_and_destroys() {
    let mut e = engine(126_021_001, &["unstable_obelisk"], &[]);
    let obelisk = move_ready_to_battlefield(&mut e, 0, "unstable_obelisk");
    e.apply_scenario_command(0, &activate_with_mana_option(&e, obelisk, 0, 0))
        .expect("activate the {{T}} colorless mana ability");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 1));
    assert!(e.state.objects[&obelisk].tapped);

    untap(&mut e, obelisk);
    e.state.players[0].mana_pool = Default::default();
    let target = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
    give_mana(&mut e, 0, gift(0, 0, 0, 0, 0, 7));
    apply_ability(&mut e, 0, obelisk, 1, target_object(target))
        .expect("activate the sacrifice-destroy ability");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exactly the printed {{7}} is consumed"
    );
    assert_eq!(
        e.state.objects[&obelisk].zone,
        Zone::Graveyard,
        "sacrificing the artifact is an activation cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Graveyard,
        "the chosen permanent is destroyed"
    );

    let mut rejected = engine(126_021_002, &["unstable_obelisk"], &[]);
    let obelisk = move_ready_to_battlefield(&mut rejected, 0, "unstable_obelisk");
    let bystander = inject_creature_on_battlefield(&mut rejected, 1, "hill_giant");
    give_mana(&mut rejected, 0, gift(0, 0, 0, 0, 0, 6));
    let before = format!("{:?}", rejected.state);
    assert!(
        apply_ability(&mut rejected, 0, obelisk, 1, target_object(bystander)).is_err(),
        "six mana cannot pay the printed {{7}}"
    );
    assert_eq!(
        format!("{:?}", rejected.state),
        before,
        "rejected activation is atomic"
    );
    assert_eq!(rejected.state.objects[&obelisk].zone, Zone::Battlefield);
    assert_eq!(rejected.state.objects[&bystander].zone, Zone::Battlefield);
}

#[test]
fn q126_colorless_mana_nightshade_dryad_two_abilities_and_deathtouch() {
    let expected = [
        (0u32, (1, 0, 0, 0, 0, 0)),
        (1, (0, 1, 0, 0, 0, 0)),
        (2, (0, 0, 1, 0, 0, 0)),
        (3, (0, 0, 0, 1, 0, 0)),
        (4, (0, 0, 0, 0, 1, 0)),
    ];
    for (option, expected_pool) in expected {
        let mut e = engine(126_022_000 + u64::from(option), &["nightshade_dryad"], &[]);
        let dryad = move_ready_to_battlefield(&mut e, 0, "nightshade_dryad");
        assert_eq!(
            (e.effective_power(dryad), e.effective_toughness(dryad)),
            (Some(1), Some(2)),
            "printed 1/2 body"
        );
        assert!(e.effective_has_keyword(dryad, Keyword::Deathtouch));

        e.apply_scenario_command(0, &activate_with_mana_option(&e, dryad, 0, 0))
            .expect("activate the {{T}} colorless mana ability");
        assert_eq!(
            pool(&e, 0),
            (0, 0, 0, 0, 0, 1),
            "exactly one colorless mana"
        );
        assert!(e.state.objects[&dryad].tapped);

        untap(&mut e, dryad);
        e.state.players[0].mana_pool = Default::default();
        e.apply_scenario_command(0, &activate_with_mana_option(&e, dryad, 1, option))
            .expect("activate the {{T}} any-color mana ability");
        assert_eq!(
            pool(&e, 0),
            expected_pool,
            "option {option} produces exactly its printed color"
        );
        assert_eq!(
            pool(&e, 1),
            (0, 0, 0, 0, 0, 0),
            "the opponent gains no mana"
        );
    }
}

// ============================================================================
// q126-03-etb-lifegain-riders
// ============================================================================

#[test]
fn q126_etb_life_canary_temple_acolyte_gains_three() {
    let mut e = engine(126_030_001, &["temple_acolyte"], &[]);
    let own_life = e.state.players[0].life;
    let other_life = e.state.players[1].life;
    move_ready_to_battlefield(&mut e, 0, "temple_acolyte");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, own_life + 3, "printed three life");
    assert_eq!(
        e.state.players[1].life, other_life,
        "the opponent gains no life"
    );
}

#[test]
fn q126_etb_life_hardest_pious_interdiction_fizzles_without_gaining() {
    let mut e = engine(126_031_001, &["pious_interdiction"], &[]);
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let own_life = e.state.players[0].life;
    inject_card_into_hand(&mut e, 0, "pious_interdiction");
    give_mana(&mut e, 0, gift(1, 0, 0, 0, 0, 3));
    let slot = hand_index_for_card(&e, 0, "pious_interdiction");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast at the creature");
    move_permanent_to_graveyard(&mut e, 1, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life, own_life,
        "an illegal enchant target prevents entry and its life gain"
    );
    assert_eq!(
        e.state.players[0].graveyard.len(),
        1,
        "the Aura spell itself went to the graveyard"
    );
    assert!(
        e.state.players[0]
            .battlefield
            .iter()
            .all(|oid| e.state.objects[oid].card_id != "pious_interdiction"),
        "the Aura never entered the battlefield"
    );

    let mut success = engine(126_031_002, &["pious_interdiction"], &[]);
    let target = inject_creature_on_battlefield(&mut success, 0, "grizzly_bears");
    let own_life = success.state.players[0].life;
    let aura = cast_aura(
        &mut success,
        "pious_interdiction",
        gift(1, 0, 0, 0, 0, 3),
        target,
    );
    assert_eq!(
        success.state.players[0].life,
        own_life + 2,
        "printed two life"
    );
    assert_eq!(
        success.state.objects[&aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(target)),
        "the Aura is attached"
    );
    assert_eq!(
        zone_view_rules_annotation_labels(&mut success, 0, target),
        vec!["Can't attack", "Can't block"],
        "both printed combat restrictions are visible"
    );
}

#[test]
fn q126_etb_life_priest_of_ancient_lore_gains_one_and_draws() {
    let mut e = engine(126_032_001, &["priest_of_ancient_lore"], &[]);
    let own_life = e.state.players[0].life;
    let other_life = e.state.players[1].life;
    let other_hand = hand_size(&e, 1);
    let other_library = library_size(&e, 1);
    let library_before = library_size(&e, 0);
    move_ready_to_battlefield(&mut e, 0, "priest_of_ancient_lore");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, own_life + 1, "printed one life");
    assert_eq!(
        library_size(&e, 0),
        library_before - 1,
        "the entry trigger drew exactly one card"
    );
    assert_eq!(
        e.state.players[1].life, other_life,
        "the opponent gains no life"
    );
    assert_eq!(hand_size(&e, 1), other_hand, "the opponent did not draw");
    assert_eq!(
        library_size(&e, 1),
        other_library,
        "the opponent's library is unchanged"
    );
}
