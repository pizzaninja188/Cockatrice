//! Shared setup for scenarios and registry conformance; resources are not semantic proof.
use super::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::Zone;

/// Seed independently named draws in order; card expectations belong to the caller.
/// Injection is fixture setup, not a simulated rules command or entry-event proof.
pub(crate) fn library_top(engine: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let objects: Vec<u32> = card_ids
        .iter()
        .map(|card_id| inject_library_card(engine, player, card_id))
        .collect();
    engine.state.players[player]
        .library
        .retain(|object_id| !objects.contains(object_id));
    for object_id in objects.iter().rev() {
        engine.state.players[player].library.push_front(*object_id);
    }
    objects
}

pub(crate) fn game(seed: u64, players: &[i32], card: &str, ability: Option<usize>) -> GameEngine {
    let artifact_return_fixture = matches!(
        (card, ability),
        ("trading_post", Some(2))
            | ("goblin_engineer", Some(0))
            | ("goblin_welder", Some(0))
            | ("daretti,_scrap_savant", Some(1))
    );
    let mut cards = vec![
        card,
        "grizzly_bears",
        "grizzly_bears",
        "grizzly_bears",
        "island",
        "explosive_apparatus",
    ];
    if card == "decimate" {
        cards.push("ominous_seas");
    }
    match card {
        "champion_of_the_clachan" => cards.push("goldmeadow_harrier"),
        "champions_of_the_perfect" => cards.push("elvish_visionary"),
        "urgent_necropsy" => cards.push("hill_giant"),
        _ => {}
    }
    if card == "primevals_glorious_rebirth" {
        cards.extend(["ghalta,_primal_hunger", "alhammarrets_archive"]);
    }
    if card == "inventors_fair" {
        cards.extend(["sol_ring", "sol_ring"]);
    }
    if card == "trash_for_treasure" {
        cards.push("mind_stone");
    }
    if card == "kuldotha_forgemaster" && ability == Some(0) {
        cards.push("sol_ring");
    }
    if card == "metalwork_colossus" && ability == Some(0) {
        cards.push("sol_ring");
    }
    if artifact_return_fixture {
        // This ability targets an artifact already in the graveyard before paying its cost.
        cards.push("sol_ring");
    }
    if card == "fanatic_of_rhonas" && ability == Some(1) {
        cards.push("air_elemental");
    }
    let deck = super::deck_with("forest", &cards);
    let mut e = if card == "war_room" {
        // War Room's draw cost is undefined without a declaration. Supply a real commander
        // for this exact card fixture rather than weakening activation legality or baseline.
        let decks = players
            .iter()
            .map(|_| tricerules_core::EngineDeck {
                mainboard: deck.clone(),
                commanders: vec!["kami_of_the_crescent_moon".into()],
            })
            .collect();
        GameEngine::new_with_commander_decks(
            tricerules_cards::registry::global(),
            seed,
            players,
            20,
            Some(decks),
            true,
        )
        .unwrap()
    } else {
        GameEngine::new(
            tricerules_cards::registry::global(),
            seed,
            players,
            20,
            Some(vec![deck; players.len()]),
            true,
        )
        .unwrap()
    };
    super::advance_to_main1_from_game_start(&mut e);
    for player in 0..e.state.players.len() {
        if card == "primevals_glorious_rebirth" && player == 0 {
            // This exact legendary sorcery needs a controlled legendary creature before casting.
            // A separate legendary graveyard permanent exercises a nonempty return.
            super::relocate_to_battlefield(&mut e, player, "ghalta,_primal_hunger", false);
            let dead = super::take_oid_from_library_or_hand(&mut e, player, "alhammarrets_archive");
            e.state.players[player].graveyard.push(dead);
            e.state.objects.get_mut(&dead).unwrap().zone = Zone::Graveyard;
        }
        super::relocate_to_battlefield(&mut e, player, "grizzly_bears", false);
        super::relocate_to_battlefield(&mut e, player, "explosive_apparatus", false);
        if card == "metalwork_colossus" && ability == Some(0) && player == 0 {
            // The graveyard source is not a battlefield sacrifice candidate. Supply both costs.
            super::relocate_to_battlefield(&mut e, player, "sol_ring", false);
        }
        if card == "kuldotha_forgemaster" && ability == Some(0) && player == 0 {
            // The source and Explosive Apparatus supply two of the three artifacts.
            // Complete this exact activation fixture without changing the baseline.
            super::relocate_to_battlefield(&mut e, player, "sol_ring", false);
        }
        if card == "decimate" {
            super::relocate_to_battlefield(&mut e, player, "ominous_seas", false);
        }
        if card == "inventors_fair" {
            // The search activation requires three artifacts before its costs are paid.
            // Explosive Apparatus is already present; add the two missing fixture resources.
            super::relocate_to_battlefield(&mut e, player, "sol_ring", false);
            super::relocate_to_battlefield(&mut e, player, "sol_ring", false);
        }
        super::relocate_to_hand(&mut e, player, "grizzly_bears");
        super::relocate_to_battlefield(&mut e, player, "forest", false);
        super::relocate_to_battlefield(&mut e, player, "island", false);
        let dead = super::take_oid_from_library_or_hand(&mut e, player, "grizzly_bears");
        e.state.players[player].graveyard.push(dead);
        e.state.objects.get_mut(&dead).unwrap().zone = tricerules_core::Zone::Graveyard;
        if card == "trash_for_treasure" {
            // A separate graveyard artifact is required before paying the sacrifice cost.
            let dead = super::take_oid_from_library_or_hand(&mut e, player, "mind_stone");
            e.state.players[player].graveyard.push(dead);
            e.state.objects.get_mut(&dead).unwrap().zone = tricerules_core::Zone::Graveyard;
        }
        if artifact_return_fixture && player == 0 {
            let dead = super::take_oid_from_library_or_hand(&mut e, player, "sol_ring");
            e.state.players[player].graveyard.push(dead);
            e.state.objects.get_mut(&dead).unwrap().zone = tricerules_core::Zone::Graveyard;
        }
        super::grant_pool(&mut e, player);
        if card == "autochthon_wurm" && ability.is_none() && player == 0 {
            // Generic payment uses colorless for generic costs. Nine is one short of this
            // fifteen-mana Convoke creature's ten generic symbols; the shared fixture does
            // not select Convoke contributions.
            e.state.players[player].mana_pool.ordinary_mut().colorless = 10;
        }
        if card == "metalwork_colossus" && ability.is_none() && player == 0 {
            // Generic payment uses colorless for generic costs. Nine is insufficient for
            // this eleven-mana creature's ten-mana cost with the one-MV Apparatus fixture.
            e.state.players[player].mana_pool.ordinary_mut().colorless = 11;
        }
    }
    // Beheld from the battlefield as the cast cost.
    match card {
        "champion_of_the_clachan" => {
            super::relocate_to_battlefield(&mut e, 0, "goldmeadow_harrier", false);
        }
        "champions_of_the_perfect" => {
            super::relocate_to_battlefield(&mut e, 0, "elvish_visionary", false);
        }
        "urgent_necropsy" => {
            // Evidence for the mana value of an artifact and a creature.
            let dead = super::take_oid_from_library_or_hand(&mut e, 0, "hill_giant");
            e.state.players[0].graveyard.push(dead);
            e.state.objects.get_mut(&dead).unwrap().zone = Zone::Graveyard;
        }
        "treacherous_greed" => {
            // The sacrificed creature must have dealt damage this turn.
            let bears = e.state.players[0]
                .battlefield
                .iter()
                .copied()
                .find(|oid| e.state.objects[oid].card_id == "grizzly_bears")
                .unwrap();
            let generation = super::generation_of(&e, bears);
            e.state
                .turn_history
                .current
                .dealt_damage_objects
                .push((bears, generation));
        }
        _ => {}
    }
    if card == "fanatic_of_rhonas" && ability == Some(1) {
        // Ferocious needs a controlled creature with current power at least four.
        super::relocate_to_battlefield(&mut e, 0, "air_elemental", false);
    }
    if card == "maze_of_ith" && ability == Some(0) {
        // Supply a legally declared attacker; do not weaken the target or baseline.
        let actor = e.state.active_player_id();
        e.apply_scenario_command(actor, &super::primitive_yield())
            .unwrap();
        super::pass_priority_round(&mut e);
        let assignment =
            e.initial_response_batch().legal_by_player[&actor].legal_attack_assignments[0];
        e.apply_scenario_command(
            actor,
            &RuledCommand {
                cmd: Some(Cmd::DeclareAttackers(DeclareAttackers {
                    assignments: vec![assignment],
                })),
            },
        )
        .unwrap();
    }
    e
}

/// Direct relocation skips entry, so seed what the definition says the source would carry:
/// fixed self enters-with-counters replacements, then enough of each counter kind named by this
/// ability's own source-paid removal cost. Actual-card scenarios prove how counters are earned.
fn seed_definition_counters(
    e: &mut GameEngine,
    oid: u32,
    face: &tricerules_cards::CardFace,
    ability: usize,
) {
    use tricerules_cards::primitives::{EntersWithCountersAffected, StaticAbilityDef};
    use tricerules_cards::{AbilityCost, Amount, CounterRemovalPaymentSource};
    let mut seeds = vec![];
    for identified in &face.static_abilities {
        if let StaticAbilityDef::EntersWithCounters {
            affected: EntersWithCountersAffected::Self_,
            counter,
            amount: Amount::Fixed(amount),
            cast_cost_condition: None,
            ..
        } = &identified.definition
        {
            seeds.push((*counter, *amount));
        }
    }
    for cost in face
        .activated_abilities
        .get(ability)
        .into_iter()
        .flat_map(|definition| &definition.costs)
    {
        if let AbilityCost::RemoveCounters {
            counter: Some(counter),
            count,
            payment_source: CounterRemovalPaymentSource::Source,
        } = cost
        {
            seeds.push((*counter, *count));
        }
    }
    let object = e.state.objects.get_mut(&oid).unwrap();
    for (counter, amount) in seeds {
        let current = object.counters.get(&counter).copied().unwrap_or_default();
        object.set_counter(counter, current.max(amount));
    }
}

/// Existing reviewed conformance source setup. Other zone abilities need explicit fixtures.
pub(crate) fn ability_source(
    e: &mut GameEngine,
    player: usize,
    card: &str,
    face: usize,
    ability: usize,
) -> u32 {
    let card_face = tricerules_cards::registry::global()
        .get(card)
        .and_then(|definition| definition.face(face))
        .expect("conformance source face exists in the card registry");
    // The printed ability's own functioning zone decides where the source starts.
    let source_zone = card_face
        .activated_abilities
        .get(ability)
        .map(|definition| definition.source_zone)
        .unwrap_or_default();
    let oid = match source_zone {
        tricerules_cards::AbilitySourceZone::Hand => super::relocate_to_hand(e, player, card),
        tricerules_cards::AbilitySourceZone::Graveyard => {
            let oid = super::take_oid_from_library_or_hand(e, player, card);
            e.state.players[player].graveyard.push(oid);
            e.state.objects.get_mut(&oid).unwrap().zone = Zone::Graveyard;
            oid
        }
        tricerules_cards::AbilitySourceZone::Exile => {
            unreachable!(
                "registry validation admits no activated ability that functions from exile"
            )
        }
        tricerules_cards::AbilitySourceZone::Battlefield => {
            // Select the fixture face before the first battlefield publication seeds its slots.
            // This is initial setup, not a front-face permanent changing faces in play.
            let oid = super::relocate_to_hand(e, player, card);
            e.state.objects.get_mut(&oid).unwrap().face_up_index = face;
            super::relocate_to_battlefield(e, player, card, false)
        }
    };
    e.state.objects.get_mut(&oid).unwrap().face_up_index = face;
    let printed_loyalty = card_face.loyalty.unwrap_or_default();
    let required_loyalty = card_face
        .activated_abilities
        .get(ability)
        .into_iter()
        .flat_map(|definition| &definition.costs)
        .filter_map(|cost| match cost {
            tricerules_cards::AbilityCost::Loyalty(delta) if *delta < 0 => {
                Some(delta.unsigned_abs())
            }
            _ => None,
        })
        .max()
        .unwrap_or_default();
    if card_face.loyalty.is_some() || required_loyalty > 0 {
        // Direct relocation skips entry. Seed printed loyalty, raising it only enough for this
        // exact negative-cost ability so generic registry conformance can exercise ultimates.
        e.state.objects.get_mut(&oid).unwrap().set_counter(
            tricerules_cards::CounterKind::Loyalty,
            printed_loyalty.max(required_loyalty),
        );
    }
    if source_zone == tricerules_cards::AbilitySourceZone::Battlefield {
        seed_definition_counters(e, oid, card_face, ability);
        // CR 107.6: an untap-symbol cost is payable only while the source is tapped. Seed the
        // tap state this exact ability's own `{Q}` cost requires.
        if card_face
            .activated_abilities
            .get(ability)
            .is_some_and(|definition| {
                definition
                    .costs
                    .contains(&tricerules_cards::AbilityCost::Untap)
            })
        {
            e.state.objects.get_mut(&oid).unwrap().tapped = true;
        }
    }
    if card == "pentad_prism" {
        // Direct relocation skips casting/entry. Dedicated paid scenarios prove Sunburst.
        e.state
            .objects
            .get_mut(&oid)
            .unwrap()
            .set_counter(tricerules_cards::CounterKind::Charge, 2);
    }
    if card == "pentavus" && ability == 1 {
        // Any controlled Pentavite creature pays, including a real non-token creature.
        let payment = e.state.players[player]
            .battlefield
            .iter()
            .copied()
            .find(|id| e.state.objects[id].card_id == "grizzly_bears")
            .expect("existing conformance creature resource");
        e.state
            .continuous_effects
            .push(tricerules_core::ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: tricerules_core::AffectedScope::Single(payment),
                kind: tricerules_cards::ContinuousEffectKind::Layer4SetCreatureTypes(vec![
                    "Pentavite".into(),
                ]),
                condition: None,
                duration: tricerules_cards::EffectDuration::Indefinite,
                timestamp: e.state.command_index,
            });
    }
    oid
}
