//! CR 702.170: Plot. The plot special action (CR 116.2k) exiles a card from its owner's hand,
//! and effects can make an exiled card plotted (CR 702.170c). Either way the card is plotted:
//! one generation-bound exile cast permission with origin `Plot`, which lets the card's owner
//! cast it without paying its mana cost, at sorcery timing, on a later turn (CR 702.170d).
//! The permission lives while the exact exile incarnation does, so leaving exile ends it.

use super::events::object_display_name;
use super::*;

/// One plot special action a card currently offers and its plot cost. `face_index` is the face
/// that prints the ability; plot given to the whole card for its mana cost names the front face.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PlotOption {
    pub face_index: usize,
    pub for_mana_cost: bool,
    pub cost: ManaCost,
}

impl GameEngine {
    /// CR 702.170a: "Any time you have priority during your main phase while the stack is
    /// empty." The caller owns the priority check.
    pub(super) fn plot_timing_available(&self, player: PlayerId) -> bool {
        super::priority::sorcery_speed_available(&self.state, player)
    }

    /// The plot abilities `player` may use on this card: a printed one on a card in their hand
    /// (CR 702.170a), and with Fblthp, Lost on the Range also on the nonland top card of their
    /// library, which then has plot for its mana cost as well (CR 702.170f).
    pub(super) fn plot_options(&self, player: PlayerId, object_id: ObjectId) -> Vec<PlotOption> {
        let Some(object) = self.state.objects.get(&object_id) else {
            return Vec::new();
        };
        let Some(index) = self
            .state
            .player_idx(player)
            .filter(|_| object.owner == player)
        else {
            return Vec::new();
        };
        let Some(definition) = self.registry.get(&object.card_id) else {
            return Vec::new();
        };
        let from_library = match object.zone {
            Zone::Hand if self.state.players[index].hand.contains(&object_id) => false,
            Zone::Library
                if self.state.players[index].library.front() == Some(&object_id)
                    && !definition.matches_card_type_outside_stack(CardTypeFilter::Land)
                    && self.may_plot_library_top(player) =>
            {
                true
            }
            _ => return Vec::new(),
        };
        // CR 118.6: a card with no mana cost would have an unpayable plot cost.
        let granted = Some(definition.mana_cost_outside_stack())
            .filter(|cost| from_library && !cost.is_empty())
            .map(|mut cost| {
                // CR 107.3g: X is 0 everywhere but on the stack.
                cost.pips.retain(|pip| *pip != ManaSymbol::X);
                if cost.is_empty() {
                    cost.pips.push(ManaSymbol::Generic(0));
                }
                PlotOption {
                    face_index: 0,
                    for_mana_cost: true,
                    cost,
                }
            });
        let printed = definition
            .faces_iter()
            .enumerate()
            .filter(|(face_index, _)| definition.face_available_from_hand(*face_index))
            .filter_map(|(face_index, face)| {
                face.plot_cost.as_ref().map(|cost| PlotOption {
                    face_index,
                    for_mana_cost: false,
                    // Doc Aurlock, Grizzled Genius reduces only plotting from hand.
                    cost: if from_library {
                        cost.clone()
                    } else {
                        self.reduced_special_action_cost(
                            player,
                            SpecialActionManaPurpose::Plot,
                            cost,
                        )
                    },
                })
            });
        granted.into_iter().chain(printed).collect()
    }

    /// The validated plot option named by a special-action command.
    pub(super) fn plot_option(
        &self,
        player: PlayerId,
        command: &rv1::ExecutePermanentAction,
    ) -> Result<PlotOption, EngineError> {
        let face_index = command
            .face_index
            .map(|index| index as usize)
            .ok_or(EngineError::Illegal("plot action has no face index"))?;
        self.plot_options(player, command.object_id)
            .into_iter()
            .find(|option| {
                option.face_index == face_index
                    && option.for_mana_cost == command.plot_for_mana_cost
            })
            .ok_or(EngineError::Illegal("that card cannot be plotted"))
    }

    /// CR 116.2k / 702.170a-b: the plot special action, after its cost has been paid. The card
    /// moves from hand or library to exile face up (a public move) and becomes plotted.
    pub(super) fn perform_plot_action(
        &mut self,
        player: PlayerId,
        object_id: ObjectId,
        cost: &ManaCost,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let card_name = object_display_name(&self.state, self.registry, object_id);
        move_object_to_zone(&mut self.state, self.registry, object_id, Zone::Exile, None)?;
        events.push(permanent_moved_event(
            &self.state,
            object_id,
            player,
            rv1::permanent_moved::Destination::Exile,
        ));
        events.push(events::ev_log(format!(
            "P{player} plots {card_name} for {cost}"
        )));
        self.make_plotted(object_id, events)
    }

    /// CR 702.170c-d: make a card in exile plotted. Its owner, not its exiler, receives the
    /// permission, which becomes usable on the next turn. Every way a card becomes plotted
    /// shares this, so "becomes plotted" triggers (Aloe Alchemist) see one event.
    pub(super) fn make_plotted(
        &mut self,
        object_id: ObjectId,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let object = self
            .state
            .objects
            .get(&object_id)
            .ok_or(EngineError::Illegal("unknown plotted card"))?;
        if object.zone != Zone::Exile || object.is_token() {
            return Err(EngineError::Illegal(
                "only a card in exile can become plotted",
            ));
        }
        let owner = object.owner;
        let label = format!(
            "Plot — {}",
            object_display_name(&self.state, self.registry, object_id)
        );
        self.grant_exile_play_permission(
            owner,
            object_id,
            &label,
            crate::state::ExilePlayPermissionGrant {
                scope: ExilePlayPermissionScope::CastCard,
                // CR 702.170d / 118.9: cast without paying its mana cost, an alternative cost.
                cast_cost: crate::state::ExilePermissionCastCost::AlternativeManaCost(
                    ManaCost::default(),
                ),
                origin: crate::state::ExilePlayPermissionOrigin::Plot,
                available_after_turn_instance: Some(self.state.turn_instance),
                expiry: crate::state::ExilePlayPermissionExpiry::WhileExiled,
                mana: Default::default(),
            },
        )?;
        let object = TriggerObjectRef {
            object_id,
            zone_change_generation: self
                .state
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or(0),
            controller_at_event: owner,
        };
        self.fire_triggers(&[GameEvent::BecamePlotted { object }], events);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;

    fn engine() -> GameEngine {
        let registry = CardRegistry::from_chunks_and_tokens(
            &[
                include_str!("../../../tricerules-cards/data/forest.ron"),
                r#"(id: "plot_instant", name: "Plot Instant", face_id: "plot_instant",
                mana_cost: "{X}{U}", plot_cost: Some("{1}"), types: ["Instant"],
                spell_effect: [Draw(count: 1)])"#,
            ],
            &[],
        )
        .unwrap();
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            320,
            &[0, 1],
            20,
            Some(vec![vec!["forest".into(); 20]; 2]),
            true,
        )
        .unwrap();
        engine.registry = Box::leak(Box::new(registry));
        engine.state.turn_step = TurnStep::Main1;
        engine.state.priority_idx = 0;
        engine
    }

    /// CR 702.170c: an effect makes a card in exile plotted.
    fn exile_and_plot(engine: &mut GameEngine) -> ObjectId {
        let oid = engine.state.next_object_id;
        engine.state.next_object_id += 1;
        let face = engine.registry.get("plot_instant").unwrap().primary_face();
        let object = new_object_from_card(
            oid,
            engine.state.players[0].id,
            "plot_instant",
            Zone::Hand,
            face,
        );
        engine.state.objects.insert(oid, object);
        engine.state.players[0].hand.push(oid);
        move_object_to_zone(&mut engine.state, engine.registry, oid, Zone::Exile, None).unwrap();
        let mut events = Vec::new();
        engine.make_plotted(oid, &mut events).unwrap();
        oid
    }

    fn cast_actions(engine: &mut GameEngine, oid: ObjectId) -> Vec<rv1::LegalZoneCastAction> {
        engine.initial_response_batch().legal_by_player[&0]
            .zone_cast_actions
            .iter()
            .filter(|action| action.object_id == oid)
            .cloned()
            .collect()
    }

    fn cast(engine: &mut GameEngine, oid: ObjectId) -> Result<RuledEventBatch, EngineError> {
        let permission = engine
            .state
            .active_exile_play_permissions
            .iter()
            .find(|permission| permission.object_id == oid)
            .map(|permission| permission.group_id);
        let generation = engine.state.zone_change_generation[&oid];
        engine.apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(rv1::ruled_command::Cmd::CastSpell(rv1::CastSpell {
                    cast_method: rv1::CastMethod::Permission as i32,
                    casting_permission_id: permission,
                    source: Some(rv1::CastSource {
                        expected_zone_change_generation: Some(generation),
                        location: Some(rv1::cast_source::Location::ExileObjectId(oid)),
                    }),
                    ..Default::default()
                })),
            },
        )
    }

    #[test]
    fn issue_320_plotted_instant_is_cast_only_at_sorcery_timing_with_x_zero() {
        let mut engine = engine();
        let oid = exile_and_plot(&mut engine);
        let permission = engine.state.active_exile_play_permissions[0].clone();
        assert_eq!(permission.player_id, 0);
        assert_eq!(
            permission.origin,
            crate::state::ExilePlayPermissionOrigin::Plot
        );
        assert!(cast_actions(&mut engine, oid).is_empty(), "not this turn");

        engine.state.turn_instance += 1;
        // An instant, but plotted: no cast during combat (CR 702.170d).
        engine.state.turn_step = TurnStep::BeginCombat;
        assert!(cast_actions(&mut engine, oid).is_empty());
        assert!(cast(&mut engine, oid).is_err());
        // Nor during an opponent's turn.
        engine.state.turn_step = TurnStep::Main1;
        engine.state.active_player_idx = 1;
        engine.state.priority_idx = 0;
        assert!(cast_actions(&mut engine, oid).is_empty());
        assert!(cast(&mut engine, oid).is_err());
        assert_eq!(engine.state.objects[&oid].zone, Zone::Exile);

        engine.state.active_player_idx = 0;
        let [action] = cast_actions(&mut engine, oid).try_into().unwrap();
        assert_eq!(action.cost, "", "cast without paying its mana cost");
        cast(&mut engine, oid).expect("main phase, empty stack");
        assert_eq!(engine.state.objects[&oid].zone, Zone::Stack);
        assert_eq!(engine.state.stack[0].chosen_x, 0, "CR 107.3b: X is 0");
    }

    #[test]
    fn issue_320_a_new_exile_object_is_not_plotted() {
        let mut engine = engine();
        let oid = exile_and_plot(&mut engine);
        engine.state.turn_instance += 1;
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            oid,
            Zone::Graveyard,
            None,
        )
        .unwrap();
        move_object_to_zone(&mut engine.state, engine.registry, oid, Zone::Exile, None).unwrap();
        assert!(cast_actions(&mut engine, oid).is_empty());
        assert!(cast(&mut engine, oid).is_err());
    }

    #[test]
    fn issue_320_only_a_card_in_exile_can_become_plotted() {
        let mut engine = engine();
        let oid = exile_and_plot(&mut engine);
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            oid,
            Zone::Graveyard,
            None,
        )
        .unwrap();
        assert!(engine.make_plotted(oid, &mut Vec::new()).is_err());
    }
}
