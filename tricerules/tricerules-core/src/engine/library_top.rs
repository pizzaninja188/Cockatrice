//! What a player may do with the top card of their library (CR 401.5): look at it, play a land or
//! cast a spell from there, or plot it. Each [`LibraryTopPermission`] is read live from the static
//! ability that grants it, so it follows its source's controller, condition and abilities, and it
//! always applies to whichever card is on top now.

use super::graveyard_keywords::static_grant_id;
use super::*;
use crate::state::OnceEachTurnUse;
use tricerules_card_model::primitives::LibraryTopPermission;

/// One active library-top permission and the static ability it comes from.
struct ActiveLibraryTopPermission {
    source: ObjectId,
    ability_index: u32,
    ability_id: tricerules_card_model::AbilityId,
    definition: LibraryTopPermission,
}

/// A permission that lets one proposed spell be cast from the top of the library.
#[derive(Debug, Clone)]
pub(super) struct LibraryTopCast {
    /// Names this permission in offers and cast commands.
    pub id: u64,
    pub source: ObjectId,
    /// Which static ability of `source` this is.
    pub ability_index: u32,
    /// Set for "once each turn"; recorded when the cast is completed.
    pub once_each_turn: Option<OnceEachTurnUse>,
    /// Extra counters for the permanent, when the proposed spell is a creature spell.
    pub entry_counters: Option<(CounterKind, u32)>,
    /// The smallest X the permission accepts for this spell.
    pub min_x: u32,
    filter: ZoneCardFilter,
}

/// The largest X a permission's filter is checked with; clients prompt for no more.
const MAX_X: u32 = 99;

impl GameEngine {
    fn library_top_permissions(&self, player: PlayerId) -> Vec<ActiveLibraryTopPermission> {
        // Most games have no such static; the memoized cohort settles that cheaply.
        if !self
            .battlefield_static_sources()
            .iter()
            .flat_map(|source| &source.abilities)
            .any(|ability| matches!(ability, StaticAbilityDef::LibraryTopPermission(_)))
        {
            return Vec::new();
        }
        let mut sources: Vec<_> = self
            .state
            .objects
            .values()
            .filter(|object| object.zone == Zone::Battlefield)
            .map(|object| object.id)
            .filter(|source| self.controller_of(*source) == Some(player))
            .collect();
        sources.sort_unstable();
        sources
            .into_iter()
            .flat_map(|source| {
                self.applying_layer_free_statics(source)
                    .filter_map(move |(index, ability)| {
                        let StaticAbilityDef::LibraryTopPermission(definition) = ability.definition
                        else {
                            return None;
                        };
                        Some(ActiveLibraryTopPermission {
                            source,
                            ability_index: index as u32,
                            ability_id: ability.ability_id,
                            definition,
                        })
                    })
            })
            .collect()
    }

    /// CR 401.5: whether `player` may look at the top card of their library.
    pub(super) fn may_look_at_library_top(&self, player: PlayerId) -> bool {
        self.library_top_permissions(player)
            .iter()
            .any(|permission| permission.definition.look_at_top)
    }

    pub(super) fn may_play_library_top_land(&self, player: PlayerId) -> bool {
        self.library_top_permissions(player)
            .iter()
            .any(|permission| permission.definition.play_lands)
    }

    pub(super) fn may_plot_library_top(&self, player: PlayerId) -> bool {
        self.library_top_permissions(player)
            .iter()
            .any(|permission| permission.definition.plot_nonland_cards)
    }

    /// Every permission that lets `player` cast the library card `oid` as `face`, the spell it
    /// would become: a chosen face, a prototyped one or the face-down 2/2 (CR 601.3e). With `x`
    /// as `None` the value of {X} is still open, and a permission qualifies if some value
    /// satisfies it (Glarb, Calamity's Augur needs X high enough for mana value 4).
    pub(super) fn library_top_casts(
        &self,
        player: PlayerId,
        oid: ObjectId,
        face: &CardFace,
        x: Option<u32>,
    ) -> Vec<LibraryTopCast> {
        let permissions = self.library_top_permissions(player);
        if permissions.is_empty() {
            return Vec::new();
        }
        let Some(spell) = super::card_predicates::ProposedSpell::new(
            &self.state,
            self.registry,
            oid,
            player,
            face,
        ) else {
            return Vec::new();
        };
        let x_values = match x {
            Some(x) => x..=x,
            None if face.mana_cost.has_x() => 0..=MAX_X,
            None => 0..=0,
        };
        permissions
            .into_iter()
            .filter_map(|permission| {
                let filter = permission.definition.cast_filter?;
                let once_each_turn = permission
                    .definition
                    .once_each_turn
                    .then(|| self.once_each_turn_use(permission.source, &permission.ability_id));
                if once_each_turn
                    .as_ref()
                    .is_some_and(|turn_use| self.state.once_each_turn_uses.contains(turn_use))
                {
                    return None;
                }
                let min_x = x_values.clone().find(|x| spell.matches(*x, &filter))?;
                Some(LibraryTopCast {
                    id: static_grant_id(permission.source, permission.ability_index),
                    source: permission.source,
                    ability_index: permission.ability_index,
                    once_each_turn,
                    entry_counters: permission
                        .definition
                        .creature_spells_enter_with
                        .filter(|_| spell.is_creature()),
                    min_x,
                    filter,
                })
            })
            .collect()
    }

    /// The permissions worth offering for one proposed spell. A permission is left out when
    /// another does the same for the spell and either has no once-each-turn limit to spend or is
    /// the earlier of two equals.
    pub(super) fn offered_library_top_casts(
        &self,
        player: PlayerId,
        oid: ObjectId,
        face: &CardFace,
    ) -> Vec<LibraryTopCast> {
        let casts = self.library_top_casts(player, oid, face, None);
        let has_x = face.mana_cost.has_x();
        let replaces = |other: usize, this: usize| {
            let (a, b) = (&casts[other], &casts[this]);
            // Two filters that both accept this spell may still accept different values of X.
            let same_reach = a.filter == b.filter || !has_x;
            a.entry_counters == b.entry_counters
                && match (&a.once_each_turn, &b.once_each_turn) {
                    (None, Some(_)) => same_reach,
                    (Some(_), None) => false,
                    (None, None) => same_reach && other < this,
                    // With different filters, which use to spend is the player's choice.
                    (Some(_), Some(_)) => a.filter == b.filter && other < this,
                }
        };
        (0..casts.len())
            .filter(|&this| !(0..casts.len()).any(|other| other != this && replaces(other, this)))
            .map(|index| casts[index].clone())
            .collect()
    }

    /// The name shown beside an offer so its caster can tell permissions apart.
    pub(super) fn library_top_cast_label(&self, cast: &LibraryTopCast) -> String {
        self.effective_face(cast.source)
            .map(|face| face.name.clone())
            .unwrap_or_default()
    }

    /// CR 609.4b: how `player` may spend mana on this one spell because of a static ability about
    /// matching spells (Vizier of the Menagerie). [`Self::mana_spend_permission`] covers effects
    /// about every payment.
    pub(super) fn spell_mana_spend_permission(
        &self,
        player: PlayerId,
        oid: ObjectId,
        face: &CardFace,
    ) -> ManaSpendPermission {
        let sources = self.battlefield_static_sources();
        let mut filters = sources
            .iter()
            .filter(|source| source.controller == player)
            .flat_map(|source| &source.abilities)
            .filter_map(|ability| match ability {
                StaticAbilityDef::ControllerMaySpendManaAsThoughAnyTypeOnSpells {
                    spell_filter,
                } => Some(spell_filter),
                _ => None,
            })
            .peekable();
        if filters.peek().is_none() {
            return ManaSpendPermission::None;
        }
        let spell = super::characteristics::spell_cast_characteristics(
            &self.state,
            self.registry,
            oid,
            player,
            face,
        );
        if filters.any(|filter| super::payment::spell_cost_filter_matches(filter, &spell)) {
            ManaSpendPermission::AnyType
        } else {
            ManaSpendPermission::None
        }
    }
}
