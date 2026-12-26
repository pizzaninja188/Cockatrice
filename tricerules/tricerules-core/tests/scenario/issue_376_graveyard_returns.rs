//! Issue #376: Resurrected Cultist returns itself from the graveyard "with a finality counter on
//! it". CR 614.1c makes that an entry replacement, so other counter replacements apply to it
//! before it enters, in the order its controller chooses (CR 616.1); 122.1h covers finality.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::CounterKind;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{ruled_command::Cmd, AbilitySourceZone, ChoiceKind};

const CULTIST: &str = "resurrected_cultist";

#[test]
fn returning_with_a_finality_counter_waits_for_the_counter_replacement_order() {
    let mut outcomes = Vec::new();
    for pick in [0, 1] {
        let mut engine = engine_at_main1(
            376_001,
            Some([deck_with("swamp", &[]), deck_with("forest", &[])]),
        );
        let cultist = inject_graveyard_card(&mut engine, 0, CULTIST);
        for card in ["forest", "sol_ring", "shock"] {
            inject_graveyard_card(&mut engine, 0, card);
        }
        inject_permanent_on_battlefield(&mut engine, 0, "doubling_season");
        // "If an opponent would put one or more counters ..., they put half that many instead."
        inject_permanent_on_battlefield(&mut engine, 1, "vorinclex,_monstrous_raider");
        give_mana(
            &mut engine,
            0,
            ManaGift {
                b: 4,
                ..Default::default()
            },
        );
        let mut command = activate_ability_for(&engine, cultist, 0, vec![]);
        let Some(Cmd::ActivateAbility(ability)) = &mut command.cmd else {
            unreachable!()
        };
        ability.source_zone = AbilitySourceZone::Graveyard as i32;
        engine
            .apply_scenario_command(0, &command)
            .expect("activate from the graveyard");
        pass_both_players(&mut engine);

        let choice = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("replacement order before the card enters");
        assert_eq!(choice.deciding_player, 0);
        assert_eq!(
            choice.presentation.choice_kind,
            ChoiceKind::ReplacementEffect
        );
        assert_eq!(engine.state.objects[&cultist].zone, Zone::Graveyard);
        let selected = choice.presentation.candidates[pick];
        engine
            .apply_scenario_command(0, &submit_resolution_choice(vec![selected]))
            .expect("choose the first replacement");

        assert!(engine.state.pending_resolution.is_none() && engine.state.stack.is_empty());
        let returned = &engine.state.objects[&cultist];
        assert_eq!(returned.zone, Zone::Battlefield);
        outcomes.push(returned.counter_count(CounterKind::Finality));
    }
    outcomes.sort_unstable();
    // Halving first leaves none to double; doubling first leaves two to halve.
    assert_eq!(outcomes, [0, 1]);
}
