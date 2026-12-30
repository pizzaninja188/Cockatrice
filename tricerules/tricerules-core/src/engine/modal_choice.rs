//! How many modes a player may choose for one modal spell or ability (CR 700.2), and whether a
//! submitted choice fits.

use super::targeting::TargetSourceIdentity;
use super::*;
use crate::state::{LinkedExileOccurrence, ModalAbilityOrigin, ModeMemoryKey};
use tricerules_card_model::{ModalDef, ModeId, ModeMemory};

pub(super) const MODE_ALREADY_CHOSEN: EngineError =
    EngineError::Illegal("that mode has already been chosen");

/// The choice a player has right now: the printed bounds after any limit read from game state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ModeAllowance {
    pub(super) min: u32,
    pub(super) max: u32,
    /// The most the chosen modes' `budget_cost` may total (CR 700.2i).
    pub(super) budget: Option<u32>,
    /// The same mode may be chosen more than once (CR 700.2d).
    pub(super) repeatable: bool,
}

/// What an offer publishes for one modal spell.
pub(super) struct ModalOffer {
    pub(super) allowance: ModeAllowance,
    pub(super) all_modes_cast_cost: Option<rv1::LinkedCastCostOption>,
    pub(super) modes: Vec<rv1::LegalSpellMode>,
}

impl ModeAllowance {
    /// The number of modes fixed by the definition alone, for abilities whose limits never vary.
    pub(super) fn printed(modal: &ModalDef) -> Self {
        Self {
            min: modal.min_modes,
            max: modal.max_modes,
            budget: modal.mode_budget,
            repeatable: modal.repeatable_modes,
        }
    }

    /// Whether some legal choice exists among the offered modes.
    pub(super) fn can_be_met_by(&self, modes: &[rv1::LegalSpellMode]) -> bool {
        if self.max < self.min {
            return false;
        }
        let mut costs = modes
            .iter()
            .filter(|mode| mode.selectable)
            .map(|mode| u64::from(mode.budget_cost))
            .collect::<Vec<_>>();
        costs.sort_unstable();
        let needed = self.min as usize;
        let cheapest = if needed == 0 {
            0
        } else if self.repeatable {
            match costs.first() {
                Some(cost) => cost * u64::from(self.min),
                None => return false,
            }
        } else if costs.len() >= needed {
            costs[..needed].iter().sum()
        } else {
            return false;
        };
        self.budget
            .is_none_or(|budget| cheapest <= u64::from(budget))
    }

    /// Check a submitted choice and return it in printed order. Repeats of one mode keep the order
    /// they were submitted in, because each has its own targets.
    pub(super) fn order_selection<'a>(
        &self,
        modal: &ModalDef,
        selected: &'a [rv1::SelectedSpellMode],
    ) -> Result<Vec<&'a rv1::SelectedSpellMode>, EngineError> {
        let mut seen = HashSet::new();
        let mut spent = 0u64;
        for selection in selected {
            let mode = modal
                .modes
                .get(selection.mode_index as usize)
                .ok_or(EngineError::Illegal("bad mode index"))?;
            if !seen.insert(selection.mode_index) && !self.repeatable {
                return Err(EngineError::Illegal("a mode may be selected only once"));
            }
            spent += u64::from(mode.budget_cost);
        }
        if selected.len() < self.min as usize || selected.len() > self.max as usize {
            return Err(EngineError::Illegal("illegal number of selected modes"));
        }
        if self.budget.is_some_and(|budget| spent > u64::from(budget)) {
            return Err(EngineError::Illegal(
                "selected modes cost more than the mode budget",
            ));
        }
        let mut ordered = selected.iter().collect::<Vec<_>>();
        ordered.sort_by_key(|selection| selection.mode_index);
        Ok(ordered)
    }
}

/// "Choose one that hasn't been chosen": one ability's memory, and reading and adding to it.
impl GameEngine {
    fn mode_memory_key(
        &self,
        modal: &ModalDef,
        (object_id, zone_change_generation): (ObjectId, u64),
        ability: ModalAbilityOrigin,
        copy_occurrence: Option<LinkedExileOccurrence>,
    ) -> Option<ModeMemoryKey> {
        let turn_instance = match modal.unchosen_modes? {
            ModeMemory::ThisTurn => Some(self.state.turn_instance),
            ModeMemory::ThisObject => None,
        };
        // Only an ability in the object's copiable values comes and goes with a copy effect.
        let copiable = matches!(
            ability,
            ModalAbilityOrigin::Triggered(TriggerAbilityOrigin::Printed(_))
                | ModalAbilityOrigin::Activated(ActivatedAbilityOccurrence::Printed(_))
        );
        Some(ModeMemoryKey {
            object_id,
            zone_change_generation,
            ability,
            copy_occurrence: copy_occurrence.filter(|_| copiable),
            turn_instance,
        })
    }

    /// The memory of a trigger waiting for its modes, as it was identified when it triggered.
    pub(super) fn trigger_mode_memory(
        &self,
        trigger: &PendingTrigger,
    ) -> Result<Option<ModeMemoryKey>, EngineError> {
        let Some(modal) = trigger
            .ability
            .modal
            .as_ref()
            .filter(|modal| modal.unchosen_modes.is_some())
        else {
            return Ok(None);
        };
        let origin = trigger.ability_origin.clone().ok_or(EngineError::Illegal(
            "a remembered mode choice requires ability provenance",
        ))?;
        Ok(self.mode_memory_key(
            modal,
            (trigger.source_permanent_id, trigger.source_zone_change),
            ModalAbilityOrigin::Triggered(origin),
            trigger.trigger_context.linked_exile_occurrence,
        ))
    }

    /// The memory of an activated ability its source has now.
    pub(super) fn activation_mode_memory(
        &self,
        source: ObjectId,
        occurrence: &ActivatedAbilityOccurrence,
        modal: &ModalDef,
    ) -> Option<ModeMemoryKey> {
        self.mode_memory_key(
            modal,
            (
                source,
                self.payment_object_ref(source).zone_change_generation,
            ),
            ModalAbilityOrigin::Activated(occurrence.clone()),
            self.linked_exile_occurrence(source),
        )
    }

    pub(super) fn mode_was_chosen(&self, key: Option<&ModeMemoryKey>, mode: &ModeId) -> bool {
        key.and_then(|key| self.state.modes_chosen.get(key))
            .is_some_and(|chosen| chosen.contains(mode))
    }

    /// CR 602.2b / 700.2a: with every mode chosen before, the ability can't be activated.
    pub(super) fn activation_has_unchosen_mode(
        &self,
        source: ObjectId,
        occurrence: &ActivatedAbilityOccurrence,
        modal: &ModalDef,
    ) -> bool {
        let key = self.activation_mode_memory(source, occurrence, modal);
        modal
            .modes
            .iter()
            .any(|mode| !self.mode_was_chosen(key.as_ref(), &mode.mode_id))
    }

    pub(super) fn remember_chosen_modes(
        &mut self,
        key: Option<ModeMemoryKey>,
        chosen: &[ChosenMode],
    ) {
        if let Some(key) = key {
            self.state
                .modes_chosen
                .entry(key)
                .or_default()
                .extend(chosen.iter().map(|mode| mode.mode_id.clone()));
        }
    }

    /// The allowance while `controller` announces the modes of a spell (CR 601.2b) or puts a
    /// triggered ability on the stack (CR 603.3c). `casting` is the card being cast: it is already
    /// on the stack by then (CR 601.2a), so it never counts among the cards of the zone it left.
    pub(super) fn mode_allowance(
        &self,
        modal: &ModalDef,
        controller: PlayerId,
        source: &TargetSourceIdentity,
        casting: Option<ObjectId>,
    ) -> ModeAllowance {
        let mut allowance = ModeAllowance::printed(modal);
        if let Some(limit) = &modal.mode_limit {
            let live = self.resolve_amount(
                limit,
                AmountContext {
                    affected_player: None,
                    entry_cast_cost_receipts: &[],
                    entry_cast_cost_origin: None,
                    entry_mana_spent: None,
                    stack_item: None,
                    controller,
                    source_object_id: source.object_id(),
                    source_zone_change: source.zone_change_generation().unwrap_or(0),
                    resolving_spell_id: casting,
                    chosen_x: 0,
                    previous_effect_result: None,
                },
            );
            allowance.max = allowance.max.min(live);
        }
        allowance
    }
}
