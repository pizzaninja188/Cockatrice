//! Source-bound additional effects carried by individual mana contributions (CR 106.6).

use super::triggers::CollectedTrigger;
use super::*;
use crate::state::{ManaSpendingOrigin, SpellCastFact};
use std::borrow::Cow;
use std::collections::BTreeMap;
use tricerules_card_model::primitives::{ManaSpendingEffect, ManaSpendingRestriction};
use tricerules_card_model::{AbilityId, AbilityPresentation, ChoiceId, ChoicePresentation};

impl GameEngine {
    /// CR 107.4h and 205.4g: mana produced now by `source` comes from a snow source when the
    /// source currently has the snow supertype. Callers capture this as the mana is produced.
    pub(super) fn mana_source_is_snow(&self, source: ObjectId) -> bool {
        self.characteristics(source).is_some_and(|characteristics| {
            characteristics
                .supertypes
                .iter()
                .any(|supertype| supertype == "Snow")
        })
    }

    /// Whether `source` has, or on another of its faces will have, a trigger that asks which casts
    /// used mana it produced. A face-down permanent answers only for the abilities it shows.
    pub(super) fn tracks_mana_it_produces(&self, source: ObjectId, card_id: &str) -> bool {
        let Some(object) = self.state.objects.get(&source) else {
            return false;
        };
        let on_a_printed_face = !object.face_down
            && self.registry.get(&object.card_id).is_some_and(|card| {
                card.faces
                    .iter()
                    .flat_map(|face| &face.triggered_abilities)
                    .any(|ability| ability.trigger.reads_mana_from_source())
            });
        on_a_printed_face
            || self
                .effective_triggered_abilities(source, card_id, object.face_up_index)
                .iter()
                .any(|(_, ability, _)| ability.trigger.reads_mana_from_source())
    }

    /// The permanents whose tracked mana was in one committed payment, each once.
    pub(super) fn tracked_mana_producers(
        &self,
        restricted_mana_spent: &[(u32, ManaAmount)],
    ) -> Vec<(ObjectId, u64)> {
        let mut producers = Vec::new();
        for (group_id, amount) in restricted_mana_spent {
            let origin = self
                .state
                .mana_restriction_groups
                .get(*group_id)
                .and_then(|group| group.origin.as_ref())
                .filter(|_| mana_amount_total(*amount) > 0);
            if let Some(origin) = origin {
                let producer = (
                    origin.source_object_id,
                    origin.source_zone_change_generation,
                );
                if !producers.contains(&producer) {
                    producers.push(producer);
                }
            }
        }
        producers
    }
}

/// The group of mana that is tracked only for its producer: it can pay any cost.
pub(super) fn tracked_mana_group() -> ManaSpendingRestriction {
    ManaSpendingRestriction {
        restriction_id: ChoiceId::new("mana_from_source").expect("valid choice id"),
        presentation: ChoicePresentation::Generated,
        unrestricted: true,
        cast_spell: Vec::new(),
        activate_ability: Vec::new(),
        activate_any_ability: false,
        all_nonspell_costs: false,
        special_actions: Vec::new(),
        spending_effects: Vec::new(),
    }
}

/// `trigger` with "using mana produced by [this permanent]" answered for `source` and one cast.
pub(super) fn bind_mana_producer<'a>(
    trigger: &'a TriggerCondition,
    fact: &SpellCastFact,
    source: (ObjectId, u64),
) -> Cow<'a, TriggerCondition> {
    fn clear(filter: &mut SpellCastFilter) {
        filter.mana_from_source = false;
        filter.any_of.iter_mut().flatten().for_each(clear);
    }
    if !trigger.reads_mana_from_source() || !fact.mana_producers.contains(&source) {
        return Cow::Borrowed(trigger);
    }
    let mut bound = trigger.clone();
    if let TriggerCondition::WheneverPlayerCastsSpell { filter, .. } = &mut bound {
        clear(filter);
    }
    Cow::Owned(bound)
}

pub(super) fn restriction_requires_source_tracking(restriction: &ManaSpendingRestriction) -> bool {
    restriction.spending_effects.iter().any(|effect| {
        matches!(
            effect,
            ManaSpendingEffect::Scry1IfSpellSharesCreatureTypeWithCommander
        )
    })
}

pub(super) fn source_bound_mana_group_label(
    restriction: &ManaSpendingRestriction,
    origin: &ManaSpendingOrigin,
    restriction_group_id: u32,
) -> String {
    format!(
        "{} (player {}, mana group #{}) — {}",
        origin.source_label,
        origin.controller,
        restriction_group_id,
        restriction.fallback_label()
    )
}

fn mana_amount_total(amount: ManaAmount) -> u64 {
    [amount.w, amount.u, amount.b, amount.r, amount.g, amount.c]
        .into_iter()
        .map(u64::from)
        .sum()
}

fn shares_creature_type(
    left: &[String],
    left_all_creature_types: bool,
    right: &[String],
    right_all_creature_types: bool,
) -> bool {
    if left_all_creature_types && right_all_creature_types {
        return true;
    }
    if left_all_creature_types {
        return right.iter().any(|subtype| is_creature_type(subtype));
    }
    if right_all_creature_types {
        return left.iter().any(|subtype| is_creature_type(subtype));
    }
    left.iter().any(|left_type| {
        is_creature_type(left_type) && right.iter().any(|right_type| left_type == right_type)
    })
}

fn scry_trigger_ability() -> TriggeredAbilityDef {
    TriggeredAbilityDef {
        ability_id: AbilityId::new("commander_creature_scry")
            .expect("synthetic Path of Ancestry ability id is valid"),
        presentation: AbilityPresentation::Fallback,
        // The trigger is collected explicitly from its spent-mana event. This event descriptor is
        // retained for deterministic trigger presentation and stack resolution only.
        trigger: TriggerCondition::WheneverPlayerCastsSpell {
            caster: CastTriggerPlayer::Controller,
            filter: SpellCastFilter {
                card_type: Some(CardTypeFilter::Creature),
                ..Default::default()
            },
            ordinal: None,
            ordinal_scope: CastOrdinalScope::AllSpells,
        },
        effect: vec![SpellEffectKind::Scry {
            who: tricerules_card_model::primitives::PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }],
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
    }
}

impl GameEngine {
    /// Evaluate an object using the characteristics that apply in its current rules zone. An
    /// object that is a spell on the stack uses the face selected for that spell, even when the
    /// physical card's face-up index still names its front face (CR 715.3b).
    fn current_rules_characteristics(
        &self,
        object_id: ObjectId,
    ) -> Option<super::characteristics::Characteristics> {
        let Some(item) = self.state.stack.iter().find(|item| item.id == object_id) else {
            return self.characteristics(object_id);
        };
        super::characteristics::stack_spell_characteristics(&self.state, self.registry, item)
    }

    /// Keep the public mana group id stable while giving each source-bound trigger rider a
    /// separate group, even when two mana sources carry structurally identical restrictions.
    pub(super) fn register_mana_restriction_group(
        &mut self,
        restriction: &ManaSpendingRestriction,
        restriction_presentation: Option<rv1::PresentationRef>,
        origin: Option<ManaSpendingOrigin>,
        preferred_group_id: Option<u32>,
    ) -> Result<u32, EngineError> {
        let source_bound = origin.is_some();
        if restriction_requires_source_tracking(restriction) && !source_bound {
            return Err(EngineError::Illegal(
                "mana with this spending effect needs its origin",
            ));
        }

        if let Some(group_id) = preferred_group_id {
            if group_id == 0 {
                return Err(EngineError::Illegal(
                    "invalid preferred mana restriction group",
                ));
            }
            let matches_registry = self
                .state
                .mana_restriction_groups
                .get(group_id)
                .is_some_and(|group| {
                    &group.restriction == restriction && group.origin.as_ref() == origin.as_ref()
                });
            if !matches_registry {
                return Err(EngineError::Illegal(
                    "replayed mana restriction group no longer matches its source",
                ));
            }
            return Ok(group_id);
        }

        if !source_bound {
            if let Some((group_id, _)) = self
                .state
                .mana_restriction_groups
                .iter()
                .find(|(_, group)| group.origin.is_none() && &group.restriction == restriction)
            {
                return Ok(group_id);
            }
        }

        Ok(self
            .state
            .mana_restriction_groups
            .push(crate::state::ManaRestrictionGroup {
                restriction: restriction.clone(),
                presentation: restriction_presentation,
                origin,
            }))
    }

    /// Produce the delayed triggers for the *committed* restricted mana in one completed spell
    /// cast. Cost previews and client-supplied selections are never trigger evidence.
    pub(super) fn collect_mana_spending_triggers(
        &self,
        fact: &SpellCastFact,
        restricted_mana_spent: &[(u32, ManaAmount)],
    ) -> Vec<CollectedTrigger> {
        let Some(spell_characteristics) =
            self.current_rules_characteristics(fact.occurrence.object_id)
        else {
            return Vec::new();
        };
        if !spell_characteristics.has_type("Creature") {
            return Vec::new();
        }

        let mut units_by_group = BTreeMap::<u32, u64>::new();
        for (group_id, amount) in restricted_mana_spent {
            let units = mana_amount_total(*amount);
            if units > 0 {
                let total = units_by_group.entry(*group_id).or_default();
                *total = total.saturating_add(units);
            }
        }

        let mut triggers = Vec::new();
        for (group_id, units) in units_by_group {
            let Some(group) = self.state.mana_restriction_groups.get(group_id) else {
                continue;
            };
            let restriction = &group.restriction;
            if !restriction.spending_effects.iter().any(|effect| {
                matches!(
                    effect,
                    ManaSpendingEffect::Scry1IfSpellSharesCreatureTypeWithCommander
                )
            }) {
                continue;
            }
            let Some(origin) = group.origin.as_ref() else {
                continue;
            };
            let shares_commander_type = self
                .state
                .players
                .iter()
                // “Your commander” remains anchored to the player who controlled the mana
                // ability, even if CR 106.13 transfers the mana to a different spell caster.
                .find(|player| player.id == origin.controller)
                .into_iter()
                .flat_map(|player| player.declared_commander_object_ids.iter().copied())
                .filter_map(|commander| {
                    let object = self.state.objects.get(&commander)?;
                    // CR 406.3a: a face-down exiled card has no characteristics.
                    if object.zone == Zone::Exile && object.face_down {
                        return None;
                    }
                    self.current_rules_characteristics(commander)
                })
                .any(|commander| {
                    shares_creature_type(
                        &spell_characteristics.types,
                        spell_characteristics.all_creature_types,
                        &commander.types,
                        commander.all_creature_types,
                    )
                });
            if !shares_commander_type {
                continue;
            }

            let total_instances = units;
            let ability = scry_trigger_ability();
            // The printed rider sits inside the mana ability's Oracle line, so a mapped parent
            // line remains the exact display; this text is the engine's own description.
            let ability_text = "When that mana is spent to cast a creature spell that shares a \
                                creature type with your commander, scry 1."
                .to_owned();
            let presentation = origin.ability_presentation.as_ref().map(|reference| {
                let mut reference = reference.clone();
                reference.fallback_text = ability_text.clone();
                reference
            });
            let mut remaining = total_instances;
            while remaining > 0 {
                // `additional_instances` encodes one base trigger plus up to u32::MAX more.
                let instances = remaining.min(u64::from(u32::MAX) + 1);
                triggers.push(CollectedTrigger {
                    captured_spell: None,
                    source_id: origin.source_object_id,
                    card_id: origin.card_id.clone(),
                    source_label: origin.source_label.clone(),
                    face_index: origin.source_face_index,
                    source_zone_change: origin.source_zone_change_generation,
                    source_face_change: origin.source_face_change_generation,
                    source_fact: None,
                    additional_instances: (instances - 1) as u32,
                    caused_by_entering: Vec::new(),
                    exiled_group: Vec::new(),
                    controller: origin.controller,
                    ability_index: usize::MAX,
                    ability_origin: None,
                    presentation: presentation.clone(),
                    ability: ability.clone(),
                    ability_text: ability_text.clone(),
                    trigger_context: TriggerContext::default(),
                });
                remaining -= instances;
            }
        }
        triggers
    }
}

#[cfg(test)]
mod group_contract_tests {
    use super::*;

    fn restriction() -> ManaSpendingRestriction {
        ManaSpendingRestriction {
            restriction_id: tricerules_card_model::ChoiceId::new("contract").unwrap(),
            presentation: tricerules_card_model::ChoicePresentation::Generated,
            unrestricted: true,
            cast_spell: vec![],
            activate_ability: vec![],
            activate_any_ability: false,
            all_nonspell_costs: false,
            special_actions: vec![],
            spending_effects: vec![],
        }
    }

    #[test]
    fn group_registration_preserves_interning_source_identity_and_diagnostic_shape() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            u64::MAX,
            &[17, 29],
            20,
            None,
            false,
        )
        .unwrap();
        let initial = engine.diagnostic_snapshot().unwrap();
        let ordinary = restriction();
        assert_eq!(
            engine
                .register_mana_restriction_group(&ordinary, None, None, None)
                .unwrap(),
            1
        );
        let presentation = rv1::PresentationRef {
            fallback_text: "source-bound mana".into(),
            ..Default::default()
        };
        assert_eq!(
            engine
                .register_mana_restriction_group(&ordinary, Some(presentation.clone()), None, None)
                .unwrap(),
            1
        );

        let mut source_bound = ordinary.clone();
        source_bound.spending_effects =
            vec![ManaSpendingEffect::Scry1IfSpellSharesCreatureTypeWithCommander];
        let origin = ManaSpendingOrigin {
            source_object_id: 42,
            source_zone_change_generation: u64::MAX,
            source_face_change_generation: 3,
            source_face_index: 0,
            controller: 17,
            card_id: "path_of_ancestry".into(),
            source_label: "Path of Ancestry".into(),
            ability_presentation: Some(presentation.clone()),
        };
        for expected_id in [2, 3] {
            assert_eq!(
                engine
                    .register_mana_restriction_group(
                        &source_bound,
                        Some(presentation.clone()),
                        Some(origin.clone()),
                        None
                    )
                    .unwrap(),
                expected_id
            );
        }
        assert_eq!(
            engine
                .register_mana_restriction_group(&source_bound, None, Some(origin.clone()), Some(2))
                .unwrap(),
            2
        );
        let before_invalid = engine.diagnostic_snapshot().unwrap();
        let mut different_origin = origin.clone();
        different_origin.source_zone_change_generation = 0;
        assert!(engine
            .register_mana_restriction_group(&source_bound, None, Some(different_origin), Some(2))
            .is_err());
        assert!(engine
            .register_mana_restriction_group(&ordinary, None, None, Some(0))
            .is_err());
        assert!(engine
            .register_mana_restriction_group(&source_bound, None, None, None)
            .is_err());
        assert_eq!(engine.diagnostic_snapshot().unwrap(), before_invalid);

        let state = &before_invalid["state"];
        assert_eq!(state["_type"], "GameState");
        assert_eq!(state["seed"], u64::MAX.to_string());
        assert_eq!(state["players"][0]["id"], 17);
        assert!(state["objects"].is_object());
        assert!(state["pending_resolution"].is_null());
        assert!(state.get("mana_restriction_groups").is_none());
        assert_eq!(
            state["mana_restrictions"],
            crate::diagnostic_json::to_value(&vec![&ordinary, &source_bound, &source_bound])
                .unwrap()
        );
        assert_eq!(
            state["mana_restriction_presentations"],
            crate::diagnostic_json::to_value(&vec![None, Some(&presentation), Some(&presentation)])
                .unwrap()
        );
        assert_eq!(
            state["mana_restriction_origins"],
            crate::diagnostic_json::to_value(&vec![None, Some(&origin), Some(&origin)]).unwrap()
        );
        assert_eq!(
            state["mana_restriction_origins"][1]["source_zone_change_generation"],
            u64::MAX.to_string()
        );
        let raw_state = crate::diagnostic_json::to_value(&engine.state).unwrap();
        assert_eq!(
            raw_state["mana_restriction_groups"]["groups"]
                .as_array()
                .unwrap()
                .len(),
            3,
            "raw state serialization retains the complete store for rejection snapshots"
        );
        let mut initial_state = initial["state"].as_object().unwrap().clone();
        let mut final_state = state.as_object().unwrap().clone();
        for field in [
            "mana_restrictions",
            "mana_restriction_presentations",
            "mana_restriction_origins",
        ] {
            initial_state.remove(field);
            final_state.remove(field);
        }
        assert_eq!(
            initial_state, final_state,
            "all unrelated snapshot fields are unchanged"
        );
    }
}
