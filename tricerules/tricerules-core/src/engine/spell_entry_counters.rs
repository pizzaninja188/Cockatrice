//! Counters an ability gives to the permanent a cast spell will become ("that creature enters with
//! X additional +1/+1 counters on it"), CR 614.1c.
use super::replacement::append_entry_counter_placement;
use super::*;
use crate::state::{EntryCounterSource, SpellEntryCounterGrant, StackObjectRef};

impl GameEngine {
    /// Whether one exact committed cast is still a spell on the stack.
    pub(super) fn cast_occurrence_is_on_stack(&self, occurrence: StackObjectRef) -> bool {
        self.state.stack.iter().any(|spell| {
            spell.id == occurrence.object_id
                && spell.cast_occurrence == Some(occurrence)
                && occurrence.zone_change_generation.is_none_or(|generation| {
                    self.state
                        .objects
                        .get(&occurrence.object_id)
                        .is_some_and(|object| object.zone == Zone::Stack)
                        && self
                            .state
                            .zone_change_generation
                            .get(&occurrence.object_id)
                            .copied()
                            == Some(generation)
                })
        })
    }

    /// Record the counters for the spell whose cast created `trigger`, if it can still enter.
    pub(super) fn grant_triggering_spell_entry_counters(
        &mut self,
        trigger: &StackItem,
        counter: CounterKind,
        count: u32,
        source: EntryCounterSource,
    ) -> Result<(), EngineError> {
        let spell =
            trigger
                .trigger_context
                .triggering_spell
                .ok_or(EngineError::ProgramInvariant(
                    "TriggeringSpellEntersWithCounters requires its captured spell occurrence",
                ))?;
        if count > 0 && self.cast_occurrence_is_on_stack(spell) {
            self.state
                .spell_entry_counter_grants
                .push(SpellEntryCounterGrant {
                    spell,
                    counter,
                    count,
                    source,
                });
        }
        Ok(())
    }

    /// Move a resolving spell's granted counters onto its proposed entry. The permanent's
    /// controller puts them on it (CR 122.6a).
    pub(super) fn take_spell_entry_counters(
        &mut self,
        spell: &StackItem,
        entry: &mut BattlefieldEntryEvent,
    ) {
        let Some(occurrence) = spell.cast_occurrence else {
            return;
        };
        let (taken, kept) = std::mem::take(&mut self.state.spell_entry_counter_grants)
            .into_iter()
            .partition::<Vec<_>, _>(|grant| grant.spell == occurrence);
        self.state.spell_entry_counter_grants = kept;
        for grant in taken {
            append_entry_counter_placement(
                entry,
                entry.destination_controller,
                [(grant.counter, grant.count)],
                grant.source,
                false,
            );
        }
    }
}
