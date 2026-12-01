//! Issue #516: the snow mana symbol `{S}` and snow-source mana provenance.
//!
//! CR 107.4h: `{S}` is paid with one mana of any type produced by a snow source; CR 205.4g: a
//! snow permanent has the snow supertype. Rimebound Dead (`{S}: Regenerate this creature.`) and
//! Chilling Shade (`{S}: This creature gets +1/+1 until end of turn.`) are the actual cards.
//! Expectations are printed Oracle values; snow mana comes only from tapping Snow-Covered Swamp.
use super::helpers::*;
use tricerules_core::Zone;

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("island", &[])]);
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

fn black(e: &GameEngine) -> u32 {
    e.state.players[0].mana_pool.unrestricted().black
}

/// Tap `land` (a Swamp or Snow-Covered Swamp) for its black mana.
fn tap_for_black(e: &mut GameEngine, land: u32) {
    let before = black(e);
    apply_ability(e, 0, land, 0, vec![]).expect("tap the swamp for mana");
    assert_eq!(black(e), before + 1, "the swamp adds one black mana");
}

#[test]
fn snow_cards_print_the_snow_supertype_and_an_s_cost() {
    let registry = tricerules_cards::registry::global();
    for (id, mana_value) in [("rimebound_dead", 1), ("chilling_shade", 3)] {
        let face = registry.get(id).expect(id).primary_face();
        assert_eq!(face.supertypes, ["Snow"], "{id}");
        assert_eq!(face.mana_cost.mana_value(), mana_value, "{id}");
        let [ability] = face.activated_abilities.as_slice() else {
            panic!("{id}: one activated ability");
        };
        assert_eq!(
            ability.costs,
            [tricerules_cards::primitives::AbilityCost::Mana(
                tricerules_cards::ManaCost::parse("{S}").unwrap()
            )],
            "{id}"
        );
    }
}

#[test]
fn rimebound_dead_regenerates_with_mana_from_a_snow_source() {
    let mut e = engine(516_001);
    let dead = inject_permanent_on_battlefield(&mut e, 0, "rimebound_dead");
    let swamp = inject_permanent_on_battlefield(&mut e, 0, "snow-covered_swamp");
    tap_for_black(&mut e, swamp);

    apply_ability(&mut e, 0, dead, 0, vec![]).expect("{S} is paid with snow mana");
    assert_eq!(black(&e), 0, "the snow black mana paid {{S}}");
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&dead].regeneration_shields, 1);

    e.state.objects.get_mut(&dead).unwrap().damage = 1;
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&dead].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&dead].regeneration_shields, 0);
    assert!(e.state.objects[&dead].tapped, "regeneration taps it");
    assert_eq!(e.state.objects[&dead].damage, 0);
}

#[test]
fn rimebound_dead_rejects_mana_from_a_nonsnow_source_without_changing_state() {
    let mut e = engine(516_002);
    let dead = inject_permanent_on_battlefield(&mut e, 0, "rimebound_dead");
    let swamp = inject_permanent_on_battlefield(&mut e, 0, "swamp");
    tap_for_black(&mut e, swamp);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let before = format!("{:?}", e.state.players[0].mana_pool);

    assert!(
        apply_ability(&mut e, 0, dead, 0, vec![]).is_err(),
        "nonsnow mana cannot pay {{S}}"
    );
    assert_eq!(format!("{:?}", e.state.players[0].mana_pool), before);
    assert_eq!(e.state.objects[&dead].regeneration_shields, 0);
    assert!(e.state.stack.is_empty());
}

#[test]
fn other_costs_spend_nonsnow_mana_first_and_keep_snow_mana_for_s() {
    // Snow B and ordinary B float together. Drudge Skeletons' {B} must not consume the snow
    // unit, so Rimebound Dead can still pay {S} afterwards.
    let mut e = engine(516_003);
    let skeletons = inject_permanent_on_battlefield(&mut e, 0, "drudge_skeletons");
    let dead = inject_permanent_on_battlefield(&mut e, 0, "rimebound_dead");
    let snow = inject_permanent_on_battlefield(&mut e, 0, "snow-covered_swamp");
    let plain = inject_permanent_on_battlefield(&mut e, 0, "swamp");
    tap_for_black(&mut e, snow);
    tap_for_black(&mut e, plain);

    apply_ability(&mut e, 0, skeletons, 0, vec![]).expect("{B} from either swamp");
    assert_eq!(black(&e), 1);
    apply_ability(&mut e, 0, dead, 0, vec![]).expect("the snow unit is still available");
    assert_eq!(black(&e), 0);
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&skeletons].regeneration_shields, 1);
    assert_eq!(e.state.objects[&dead].regeneration_shields, 1);
}

#[test]
fn chilling_shade_pumps_once_per_snow_mana() {
    let mut e = engine(516_004);
    let shade = inject_permanent_on_battlefield(&mut e, 0, "chilling_shade");
    let first = inject_permanent_on_battlefield(&mut e, 0, "snow-covered_swamp");
    let second = inject_permanent_on_battlefield(&mut e, 0, "snow-covered_swamp");
    let plain = inject_permanent_on_battlefield(&mut e, 0, "swamp");
    tap_for_black(&mut e, first);
    tap_for_black(&mut e, second);
    tap_for_black(&mut e, plain);

    for _ in 0..2 {
        apply_ability(&mut e, 0, shade, 0, vec![]).expect("pay {S} with snow mana");
        pass_both_players(&mut e);
    }
    assert_eq!(e.effective_power(shade), Some(3));
    assert_eq!(e.effective_toughness(shade), Some(3));
    assert_eq!(black(&e), 1, "the nonsnow black mana is left");
    assert!(
        apply_ability(&mut e, 0, shade, 0, vec![]).is_err(),
        "the remaining nonsnow mana cannot pay {{S}}"
    );
    assert_eq!(black(&e), 1);
    assert_eq!(e.effective_power(shade), Some(3));
}
