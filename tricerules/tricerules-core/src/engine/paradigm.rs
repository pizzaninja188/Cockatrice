//! CR 702.192: Paradigm's delayed trigger, which outlives the spell and its card in exile.
use super::events::ev_log;
use super::*;
use tricerules_card_model::{AbilityPresentation, PresentationPathComponent};

impl GameEngine {
    /// The first of Paradigm's two instructions. A resolving spell with paradigm always follows it,
    /// so the trigger its first resolution made is also the record that the name has resolved
    /// under that player's control.
    pub(super) fn establish_paradigm(
        &mut self,
        spell: &StackItem,
        controller: PlayerId,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        // CR 800.4a: a player who has left the game has no more main phases.
        if self
            .state
            .players
            .iter()
            .any(|player| player.id == controller && player.has_lost)
        {
            return Ok(());
        }
        let name = self
            .registry
            .get(&spell.card_id)
            .and_then(|definition| definition.face(spell.face_index))
            .map(|face| face.name.clone())
            .ok_or_else(|| EngineError::MissingCard(spell.card_id.clone()))?;
        let has_resolved_before = self.state.active_event_observers.iter().any(|observer| {
            observer.matcher == EventObserverMatcher::EachFirstMainPhase { controller }
                && matches!(
                    &observer.payload,
                    EventObserverPayload::StageDelayedTrigger(trigger)
                        if trigger.ability.effect == [SpellEffectKind::CastParadigmCopy]
                            && trigger.card_name == name
                )
        });
        if has_resolved_before {
            return Ok(());
        }
        let ability = TriggeredAbilityDef {
            ability_id: tricerules_card_model::AbilityId::new("cast_paradigm_copy")
                .expect("static ability id"),
            presentation: AbilityPresentation::Fallback,
            trigger: TriggerCondition::AtBeginningOfFirstMainPhase {
                player: CastTriggerPlayer::Controller,
            },
            effect: vec![SpellEffectKind::CastParadigmCopy],
            program: None,
            modal: None,
            targeting: None,
            may: false,
            while_condition: None,
            intervening_if: None,
            triggers_only_once: false,
            max_triggers_per_turn: None,
            once_each_turn_action: false,
            source_zone: Default::default(),
        };
        let presentation = super::presentation::stack_child_presentation_ref(
            self.registry,
            &spell.card_id,
            spell.face_index,
            super::presentation::StackPresentationSource::for_stack(
                self.state
                    .stack_presentations
                    .get(&spell.id)
                    .and_then(|presentation| presentation.primary.as_ref()),
                true,
            ),
            PresentationPathComponent::Ability(ability.ability_id.clone()),
            &ability.presentation,
            format!(
                "At the beginning of each of your first main phases, you may cast a copy of {name} \
                 from exile without paying its mana cost."
            ),
        );
        events.push(ev_log(format!(
            "P{controller} may cast a copy of {name} at the beginning of each of their first main \
             phases."
        )));
        self.state.active_event_observers.push(ActiveEventObserver {
            watched: None,
            matcher: EventObserverMatcher::EachFirstMainPhase { controller },
            payload: EventObserverPayload::StageDelayedTrigger(Box::new(DelayedTriggerPayload {
                source: spell.created_ability_source(controller),
                controller,
                affected_player: None,
                memory_jar_cohort: None,
                damage_prevention_shield: None,
                delayed_phasing_cohort: None,
                card_id: spell.card_id.clone(),
                card_name: name,
                source_face_index: spell.face_index,
                presentation,
                program_definition: None,
                ability,
            })),
        });
        Ok(())
    }
}
