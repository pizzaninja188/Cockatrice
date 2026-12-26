//! "Has all activated abilities of all [cards] in [graveyards]" (Thranduil, the Elvenking).
use super::helpers::*;
use tricerules_cards::primitives::*;
use tricerules_core::{AffectedScope, ContinuousEffect, Zone};
use tricerules_proto::ruled::v1::{AbilityInfo, TargetRefKind};

const THRANDUIL: &str = "thranduil,_the_elvenking";

fn setup() -> (GameEngine, u32) {
    let mut engine = engine_at_main1(
        365_001,
        Some([deck_with("forest", &[THRANDUIL]), deck_with("forest", &[])]),
    );
    let thranduil = move_ready_to_battlefield(&mut engine, 0, THRANDUIL);
    (engine, thranduil)
}

fn abilities(engine: &mut GameEngine, permanent: u32) -> Vec<AbilityInfo> {
    engine
        .initial_response_batch()
        .events
        .into_iter()
        .find_map(|event| match event.ev {
            Some(Ev::ZoneView(view)) => view
                .per_player
                .into_iter()
                .flat_map(|player| player.battlefield_objects)
                .find(|object| object.object_id == permanent)
                .map(|object| object.activated_abilities),
            _ => None,
        })
        .unwrap_or_default()
}

/// The card each published ability was printed on, in published order.
fn printed_on(engine: &mut GameEngine, permanent: u32) -> Vec<String> {
    abilities(engine, permanent)
        .into_iter()
        .map(|info| info.presentation.expect("Oracle line").card_id)
        .collect()
}

fn slots(engine: &mut GameEngine, permanent: u32, card_id: &str) -> Vec<u32> {
    abilities(engine, permanent)
        .into_iter()
        .filter(|info| {
            info.presentation
                .as_ref()
                .is_some_and(|p| p.card_id == card_id)
        })
        .map(|info| info.ability_index)
        .collect()
}

fn leave_graveyard(engine: &mut GameEngine, player: usize, card: u32) {
    engine.state.players[player]
        .graveyard
        .retain(|&id| id != card);
    engine.state.players[player].exile.push(card);
    engine.state.objects.get_mut(&card).unwrap().zone = Zone::Exile;
    *engine.state.zone_change_generation.entry(card).or_default() += 1;
}

fn return_to_graveyard(engine: &mut GameEngine, player: usize, card: u32) {
    engine.state.players[player].exile.retain(|&id| id != card);
    engine.state.players[player].graveyard.push(card);
    engine.state.objects.get_mut(&card).unwrap().zone = Zone::Graveyard;
    *engine.state.zone_change_generation.entry(card).or_default() += 1;
}

fn temporary_effect(engine: &mut GameEngine, permanent: u32, kind: ContinuousEffectKind) {
    engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Single(permanent),
        kind,
        condition: None,
        duration: EffectDuration::UntilEndOfTurn,
        timestamp: engine.state.command_index + 1,
    });
}

/// Rewrites Thranduil's clause to read other cards, as Necrotic Ooze's does.
fn read_cards(engine: &mut GameEngine, read: RelativePlayerSet, card_type: CardTypeFilter) {
    let kind = engine
        .state
        .continuous_effects
        .iter_mut()
        .map(|effect| &mut effect.kind)
        .find(|kind| {
            matches!(
                kind,
                ContinuousEffectKind::GrantActivatedAbilitiesOfGraveyardCards { .. }
            )
        })
        .expect("Thranduil's static ability");
    *kind = ContinuousEffectKind::GrantActivatedAbilitiesOfGraveyardCards {
        players: read,
        filter: Box::new(ZoneCardFilter {
            card_type: Some(card_type),
            ..Default::default()
        }),
    };
}

#[test]
fn only_battlefield_abilities_of_elf_cards_in_the_controllers_graveyard_are_had() {
    let (mut engine, thranduil) = setup();
    assert!(abilities(&mut engine, thranduil).is_empty());

    inject_graveyard_card(&mut engine, 0, "seeker_of_skybreak");
    inject_graveyard_card(&mut engine, 0, "merfolk_looter");
    // Forestcycling works only from a hand (CR 113.6), so Thranduil can't activate it.
    inject_graveyard_card(&mut engine, 0, "wirewood_guardian");
    inject_graveyard_card(&mut engine, 0, "llanowar_elves");
    inject_graveyard_card(&mut engine, 1, "elvish_hexhunter");

    assert_eq!(
        printed_on(&mut engine, thranduil),
        ["seeker_of_skybreak", "llanowar_elves"]
    );
    let mana = slots(&mut engine, thranduil, "llanowar_elves")[0];
    apply_ability(&mut engine, 0, thranduil, mana, vec![]).expect("Thranduil taps for mana");
    assert!(engine.state.objects[&thranduil].tapped);
    assert_eq!(engine.state.players[0].mana_pool.unrestricted().green, 1);

    // "Your graveyard" follows Thranduil's controller.
    temporary_effect(
        &mut engine,
        thranduil,
        ContinuousEffectKind::Layer2Control {
            controller: ControllerReference::Fixed(1),
        },
    );
    assert_eq!(printed_on(&mut engine, thranduil), ["elvish_hexhunter"]);
}

#[test]
fn each_copy_has_its_own_limit_and_a_card_that_left_takes_its_ability_away() {
    let (mut engine, thranduil) = setup();
    let first = inject_graveyard_card(&mut engine, 0, "twinblade_slasher");
    inject_graveyard_card(&mut engine, 0, "twinblade_slasher");
    let [one, two] = slots(&mut engine, thranduil, "twinblade_slasher")[..] else {
        panic!("one ability for each copy")
    };
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 10,
            ..Default::default()
        },
    );

    apply_ability(&mut engine, 0, thranduil, one, vec![]).expect("first copy");
    apply_ability(&mut engine, 0, thranduil, one, vec![])
        .expect_err("the first copy's ability is limited to once each turn");
    apply_ability(&mut engine, 0, thranduil, two, vec![]).expect("second copy");

    // An activated ability resolves even if the card that gave it is gone, and pumps Thranduil.
    leave_graveyard(&mut engine, 0, first);
    assert_eq!(slots(&mut engine, thranduil, "twinblade_slasher"), [two]);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(thranduil), Some(9));
    assert_eq!(engine.effective_toughness(thranduil), Some(10));
    apply_ability(&mut engine, 0, thranduil, one, vec![]).expect_err("that ability is gone");

    // The returned card is a new object (CR 400.7), so its ability has not been activated.
    return_to_graveyard(&mut engine, 0, first);
    let [_, returned] = slots(&mut engine, thranduil, "twinblade_slasher")[..] else {
        panic!("both abilities again")
    };
    assert!(returned != one && returned != two);
    apply_ability(&mut engine, 0, thranduil, returned, vec![]).expect("a new ability");
}

#[test]
fn losing_abilities_takes_the_graveyard_abilities_away_until_it_ends() {
    let (mut engine, thranduil) = setup();
    inject_graveyard_card(&mut engine, 0, "llanowar_elves");
    let before = slots(&mut engine, thranduil, "llanowar_elves");
    assert_eq!(before.len(), 1);
    temporary_effect(
        &mut engine,
        thranduil,
        ContinuousEffectKind::Layer6RemoveAllAbilities,
    );
    assert!(abilities(&mut engine, thranduil).is_empty());
    apply_ability(&mut engine, 0, thranduil, before[0], vec![]).expect_err("no abilities");
    engine.state.continuous_effects.pop();
    assert_eq!(slots(&mut engine, thranduil, "llanowar_elves"), before);
}

#[test]
fn a_card_that_sacrifices_itself_by_name_sacrifices_thranduil() {
    let (mut engine, thranduil) = setup();
    let hexhunter = inject_graveyard_card(&mut engine, 0, "elvish_hexhunter");
    let enchantment = inject_permanent_on_battlefield(&mut engine, 1, "propaganda");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    let slot = slots(&mut engine, thranduil, "elvish_hexhunter")[0];
    apply_ability(&mut engine, 0, thranduil, slot, target_object(enchantment))
        .expect("Thranduil activates Hexhunter's ability");
    assert_eq!(engine.state.objects[&thranduil].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&hexhunter].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&enchantment].zone, Zone::Graveyard);
}

#[test]
fn a_land_cards_basic_type_gives_its_mana_ability_from_any_graveyard() {
    let (mut engine, thranduil) = setup();
    inject_graveyard_card(&mut engine, 1, "forest");
    read_cards(&mut engine, RelativePlayerSet::All, CardTypeFilter::Land);
    let [info] = &abilities(&mut engine, thranduil)[..] else {
        panic!("one basic land mana ability")
    };
    assert!(info.is_mana_ability);
    apply_ability(&mut engine, 0, thranduil, info.ability_index, vec![]).expect("tap for mana");
    assert_eq!(engine.state.players[0].mana_pool.unrestricted().green, 1);
}

/// CR 607.2a: "exiled with" means exiled by the other ability from the same card.
#[test]
fn abilities_from_one_graveyard_card_are_linked_only_to_each_other() {
    let (mut engine, thranduil) = setup();
    inject_graveyard_card(&mut engine, 0, "ghost_vacuum");
    inject_graveyard_card(&mut engine, 0, "ghost_vacuum");
    let bears = inject_graveyard_card(&mut engine, 1, "grizzly_bears");
    let looter = inject_graveyard_card(&mut engine, 1, "merfolk_looter");
    read_cards(
        &mut engine,
        RelativePlayerSet::Controller,
        CardTypeFilter::Artifact,
    );
    let [exile_one, release_one, exile_two, _] = slots(&mut engine, thranduil, "ghost_vacuum")[..]
    else {
        panic!("two abilities for each copy")
    };
    for (slot, card) in [(exile_one, bears), (exile_two, looter)] {
        let target = TargetRef {
            kind: TargetRefKind::Graveyard as i32,
            ..target_object(card)[0]
        };
        apply_ability(&mut engine, 0, thranduil, slot, vec![target]).expect("exile a card");
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(engine.state.objects[&card].zone, Zone::Exile);
        engine.state.objects.get_mut(&thranduil).unwrap().tapped = false;
    }
    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 6,
            ..Default::default()
        },
    );
    apply_ability(&mut engine, 0, thranduil, release_one, vec![]).expect("release");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&bears].zone, Zone::Battlefield);
    assert_eq!(engine.state.objects[&looter].zone, Zone::Exile);
}
