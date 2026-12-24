//! CR 118.9: a permanent may let its controller pay another mana cost rather than a spell's mana
//! cost. That changes a cast's base cost only; it grants neither timing nor zone permission.
use super::*;

/// The alternative base cost chosen for one cast, fixed before any cost is paid.
pub(super) struct PreparedAlternativeCost {
    pub(super) mana: ManaCost,
    /// As Foretold's once-per-turn use: turn, source and source incarnation.
    pub(super) as_foretold_use: Option<(u64, ObjectId, u64)>,
}

struct AlternativeCost {
    source: ObjectId,
    generation: u64,
    label: String,
    prepared: PreparedAlternativeCost,
}

impl GameEngine {
    /// Every alternative base cost `player` may pay for this proposed spell, in source order.
    fn alternative_costs(
        &self,
        player: PlayerId,
        spell: ObjectId,
        face: &CardFace,
    ) -> Vec<AlternativeCost> {
        if face.is_land
            || self
                .state
                .player_idx(player)
                .is_none_or(|i| self.state.players[i].has_lost)
        {
            return Vec::new();
        }
        let mut sources = self
            .state
            .objects
            .values()
            .filter(|object| object.zone == Zone::Battlefield)
            .map(|object| object.id)
            .collect::<Vec<_>>();
        sources.sort_unstable();
        sources
            .into_iter()
            .filter(|source| self.controller_of(*source) == Some(player))
            .filter_map(|source| {
                // The command names only the source, so each source offers one cost.
                self.applying_layer_free_static_definitions(source)
                    .into_iter()
                    .find_map(|ability| {
                        self.alternative_cost_from(source, &ability, player, spell, face)
                    })
            })
            .collect()
    }

    fn alternative_cost_from(
        &self,
        source: ObjectId,
        ability: &StaticAbilityDef,
        player: PlayerId,
        spell: ObjectId,
        face: &CardFace,
    ) -> Option<AlternativeCost> {
        let generation = self
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let (label, prepared) = match ability {
            StaticAbilityDef::AsForetoldAlternativeCost => {
                let counters = self.state.objects[&source].counter_count(CounterKind::Time);
                let turn_use = (self.state.turn_instance, source, generation);
                if counters < face.mana_cost.mana_value()
                    || self.state.as_foretold_uses.contains(&turn_use)
                {
                    return None;
                }
                (
                    format!("As Foretold — {counters} time counters"),
                    PreparedAlternativeCost {
                        mana: ManaCost::parse("{0}").expect("constant zero cost"),
                        as_foretold_use: Some(turn_use),
                    },
                )
            }
            StaticAbilityDef::ControllerSpellAlternativeCost { cost, spell_filter } => {
                if spell_filter.as_ref().is_some_and(|filter| {
                    !super::payment::spell_cost_filter_matches(
                        filter,
                        &super::characteristics::spell_cast_characteristics(
                            &self.state,
                            self.registry,
                            spell,
                            player,
                            face,
                        ),
                    )
                }) {
                    return None;
                }
                (
                    self.effective_face(source)?.name.clone(),
                    PreparedAlternativeCost {
                        mana: cost.clone(),
                        as_foretold_use: None,
                    },
                )
            }
            _ => return None,
        };
        Some(AlternativeCost {
            source,
            generation,
            label,
            prepared,
        })
    }

    pub(super) fn alternative_cost_options(
        &self,
        player: PlayerId,
        spell: ObjectId,
        face: &CardFace,
    ) -> Vec<rv1::AlternativeCostOption> {
        // CR 118.9d: the commander tax applies to an alternative cost too. The printed cost beside
        // these offers already shows it; the locked total adds it separately.
        let in_command_zone = self
            .state
            .objects
            .get(&spell)
            .is_some_and(|object| object.zone == Zone::Command);
        let shown = |mana: ManaCost| {
            if in_command_zone {
                self.commander_cost(player, spell, mana)
            } else {
                mana
            }
        };
        self.alternative_costs(player, spell, face)
            .into_iter()
            .map(|option| rv1::AlternativeCostOption {
                source: Some(rv1::CostObjectRef {
                    object_id: option.source,
                    zone_change_generation: option.generation,
                }),
                label: option.label,
                cost: shown(option.prepared.mana).to_string(),
            })
            .collect()
    }

    /// Capture before costs. Successful completion consumes As Foretold's exact receipt without
    /// looking up the source again: paying a cost may remove it or change its counters/controller.
    pub(super) fn prepare_alternative_cost(
        &self,
        player: PlayerId,
        command: &rv1::CastSpell,
        spell: ObjectId,
        face: &CardFace,
        method: SpellCastMethod,
    ) -> Result<Option<PreparedAlternativeCost>, EngineError> {
        let Some(selected) = command.alternative_cost_source else {
            return Ok(None);
        };
        // CR 118.9a: one alternative cost per spell. CR 107.3b: none of these costs has an X.
        if method != SpellCastMethod::Normal || command.x_value != 0 {
            return Err(EngineError::Illegal(
                "an alternative cost cannot combine with another alternative cost or nonzero X",
            ));
        }
        self.alternative_costs(player, spell, face)
            .into_iter()
            .find(|option| {
                option.source == selected.object_id
                    && option.generation == selected.zone_change_generation
            })
            .map(|option| Some(option.prepared))
            .ok_or(EngineError::Illegal(
                "missing, stale or unavailable alternative cost source",
            ))
    }
}
