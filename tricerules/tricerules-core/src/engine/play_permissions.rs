//! Permissions a permanent gives its controller to play cards from another zone.
//!
//! [`LibraryTopPermission`] is what they may do with the top card of their library (CR 401.5): look
//! at it, play a land or cast a spell from there, or plot it. [`GraveyardPlayPermission`] lets them
//! play lands or cast spells from their graveyard. [`LinkedExileCastPermission`] lets them cast the
//! cards exiled with it. Each is read live from the static ability that
//! grants it, so it follows its source's controller, condition and abilities, and applies to
//! whichever cards are there now.

use super::graveyard_keywords::static_grant_id;
use super::*;
use crate::state::{
    ActiveExilePlayPermission, ExilePermissionCastCost, ExilePlayPermissionOrigin, OnceEachTurnUse,
};
use std::borrow::Cow;
use tricerules_card_model::primitives::{
    GraveyardPlayPermission, LibraryTopPermission, LinkedExileCastPermission,
};

/// One active permission and the static ability it comes from.
struct ActivePermission<T> {
    source: ObjectId,
    ability_index: u32,
    ability_id: tricerules_card_model::AbilityId,
    definition: T,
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

/// The values of X a permission is checked with: the announced one, or every value while it is open.
fn x_values(face: &CardFace, x: Option<u32>) -> std::ops::RangeInclusive<u32> {
    match x {
        Some(x) => x..=x,
        None if face.mana_cost.has_x() => 0..=MAX_X,
        None => 0..=0,
    }
}

impl GameEngine {
    /// Every applying permission that `select` reads from the static abilities of permanents
    /// `player` controls, by source and printed order.
    fn static_permissions<T>(
        &self,
        player: PlayerId,
        select: impl Fn(&StaticAbilityDef) -> Option<&T>,
    ) -> Vec<ActivePermission<T>>
    where
        T: Clone,
    {
        // Most games have no such static; the memoized cohort settles that cheaply.
        if !self
            .battlefield_static_sources()
            .iter()
            .flat_map(|source| &source.abilities)
            .any(|ability| select(ability).is_some())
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
        let mut permissions = Vec::new();
        for source in sources {
            for (index, ability) in self.applying_layer_free_statics(source) {
                if let Some(definition) = select(&ability.definition) {
                    permissions.push(ActivePermission {
                        source,
                        ability_index: index as u32,
                        definition: definition.clone(),
                        ability_id: ability.ability_id,
                    });
                }
            }
        }
        permissions
    }

    fn library_top_permissions(
        &self,
        player: PlayerId,
    ) -> Vec<ActivePermission<LibraryTopPermission>> {
        self.static_permissions(player, |ability| match ability {
            StaticAbilityDef::LibraryTopPermission(permission) => Some(permission),
            _ => None,
        })
    }

    fn graveyard_permissions(
        &self,
        player: PlayerId,
    ) -> Vec<ActivePermission<GraveyardPlayPermission>> {
        self.static_permissions(player, |ability| match ability {
            StaticAbilityDef::GraveyardPlayPermission(permission) => Some(permission),
            _ => None,
        })
    }

    /// Every permission `player` now has to play an exiled card: those a resolved effect gave, and
    /// those a permanent's static ability gives for the cards exiled with it. The caller checks that
    /// a card is still the object the permission names.
    pub(super) fn exile_play_permissions(
        &self,
        player: PlayerId,
    ) -> impl Iterator<Item = Cow<'_, ActiveExilePlayPermission>> {
        self.state
            .active_exile_play_permissions
            .iter()
            .filter(move |permission| self.exile_permission_controller(permission) == Some(player))
            .map(Cow::Borrowed)
            .chain(
                self.linked_exile_cast_permissions(player)
                    .into_iter()
                    .map(Cow::Owned),
            )
    }

    /// CR 607.2a: the cards exiled with each permanent whose static ability lets `player` cast them
    /// (Azula, Cunning Usurper).
    fn linked_exile_cast_permissions(&self, player: PlayerId) -> Vec<ActiveExilePlayPermission> {
        self.static_permissions(player, |ability| match ability {
            StaticAbilityDef::LinkedExileCastPermission(permission) => Some(permission),
            _ => None,
        })
        .into_iter()
        .flat_map(|permission: ActivePermission<LinkedExileCastPermission>| {
            let source = permission.source;
            let definition = permission.definition;
            let source_label = self
                .effective_face(source)
                .map(|face| face.name.clone())
                .unwrap_or_default();
            super::characteristics::printed_exile_link_key(
                &self.state,
                self.registry,
                source,
                &definition.producer_ability_id,
                &definition.linked_exile_id,
            )
            .map(|key| self.face_up_linked_exiled_cards(&key))
            .unwrap_or_default()
            .into_iter()
            .map(move |card| ActiveExilePlayPermission {
                group_id: static_grant_id(source, permission.ability_index),
                player_id: player,
                source_label: source_label.clone(),
                object_id: card.object_id,
                zone_change_generation: card.zone_change_generation,
                scope: ExilePlayPermissionScope::CastCard,
                max_face_mana_value: None,
                cast_cost: ExilePermissionCastCost::PrintedManaCost,
                origin: ExilePlayPermissionOrigin::LinkedStatic {
                    as_though_flash: definition.as_though_flash,
                },
                available_after_turn_instance: None,
                expires: None,
                mana: definition.mana,
            })
            .collect::<Vec<_>>()
        })
        .collect()
    }

    /// CR 609.4b: how mana may be spent on a spell cast with the linked-exile permission `id`, while
    /// the static ability that gives it still applies.
    pub(super) fn linked_exile_mana_permission(
        &self,
        player: PlayerId,
        id: Option<u64>,
    ) -> ManaSpendPermission {
        let Some(id) = id else {
            return ManaSpendPermission::None;
        };
        self.static_permissions(player, |ability| match ability {
            StaticAbilityDef::LinkedExileCastPermission(permission) => Some(permission),
            _ => None,
        })
        .into_iter()
        .find(|permission| static_grant_id(permission.source, permission.ability_index) == id)
        .map_or(ManaSpendPermission::None, |permission| {
            permission.definition.mana
        })
    }

    /// The cards one linked ability exiled that are still those face-up objects in exile, in the
    /// order they were exiled.
    pub(super) fn face_up_linked_exiled_cards(
        &self,
        key: &LinkedExileKey,
    ) -> Vec<TriggerObjectRef> {
        let mut seen = HashSet::new();
        self.state
            .linked_exile_records
            .get(key)
            .into_iter()
            .flatten()
            .filter(|card| seen.insert(card.object_id))
            .filter(|card| {
                self.state.is_card_object(card.object_id)
                    && self
                        .payment_object_ref(card.object_id)
                        .zone_change_generation
                        == card.zone_change_generation
            })
            .filter_map(|card| {
                let object = self.state.objects.get(&card.object_id)?;
                (object.zone == Zone::Exile && !object.face_down).then_some(TriggerObjectRef {
                    object_id: card.object_id,
                    zone_change_generation: card.zone_change_generation,
                    controller_at_event: object.controller,
                })
            })
            .collect()
    }

    pub(super) fn may_play_graveyard_lands(&self, player: PlayerId) -> bool {
        self.graveyard_permissions(player)
            .iter()
            .any(|permission| permission.definition.play_lands)
    }

    /// The filters of every permission that lets `player` cast spells from their graveyard.
    pub(super) fn graveyard_cast_filters(&self, player: PlayerId) -> Vec<ZoneCardFilter> {
        self.graveyard_permissions(player)
            .into_iter()
            .filter_map(|permission| permission.definition.cast_filter)
            .collect()
    }

    /// CR 601.3b: whether `player` may cast their graveyard card `oid` as `face`, the spell it would
    /// become, for its ordinary cost: the smallest X some permission accepts, reading `face` and `x`
    /// as [`Self::library_top_casts`] does. `filters` is [`Self::graveyard_cast_filters`]. The
    /// permissions don't change the spell and have no limit to spend, so which one applies is never
    /// a choice.
    pub(super) fn graveyard_cast_min_x(
        &self,
        player: PlayerId,
        oid: ObjectId,
        face: &CardFace,
        x: Option<u32>,
        filters: &[ZoneCardFilter],
    ) -> Option<u32> {
        if self.may_cast_self_from_graveyard(oid) {
            return Some(x.unwrap_or(0));
        }
        if filters.is_empty() {
            return None;
        }
        let spell = super::card_predicates::ProposedSpell::new(
            &self.state,
            self.registry,
            oid,
            player,
            face,
        )?;
        filters
            .iter()
            .filter_map(|filter| x_values(face, x).find(|x| spell.matches(*x, filter)))
            .min()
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
                let min_x = x_values(face, x).find(|x| spell.matches(*x, &filter))?;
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

#[cfg(test)]
mod tests {
    use super::super::casting::cast_snapshot_tests::{add, engine_with_extra};
    use super::*;

    /// "You may cast creature spells with mana value 3 or greater from your graveyard" reads the spell
    /// as it would be cast, and gives no land play.
    #[test]
    fn a_filtered_graveyard_permission_reads_the_proposed_spell() {
        let mut e = engine_with_extra(
            "",
            &[
                r#"(id: "caller", name: "Caller", face_id: "caller", mana_cost: "{1}", types: ["Artifact"],
                    static_abilities: [(ability_id: "static_01", presentation: Fallback,
                        definition: GraveyardPlayPermission((cast_filter: Some((card_type: Some(Creature),
                            min_mana_value: Some(3))))))])"#,
                r#"(id: "hydra", name: "Hydra", face_id: "hydra", mana_cost: "{X}{G}", types: ["Creature", "Hydra"],
                    power: 1, toughness: 1)"#,
                r#"(id: "ogre", name: "Ogre", face_id: "ogre", mana_cost: "{2}{R}", types: ["Creature", "Ogre"],
                    power: 3, toughness: 3)"#,
            ],
        );
        let hydra = add(&mut e, 0, "hydra", Zone::Graveyard);
        let ogre = add(&mut e, 0, "ogre", Zone::Graveyard);
        for card in ["snapshot_faerie", "snapshot_spell", "forest"] {
            add(&mut e, 0, card, Zone::Graveyard);
        }
        let offers = |e: &GameEngine| {
            let mut offers: Vec<_> = super::super::legal_actions::legal_zone_cast_actions(e, 0)
                .iter()
                .map(|action| (action.object_id, action.min_x_value))
                .collect();
            offers.sort_unstable();
            offers
        };
        assert!(offers(&e).is_empty());
        add(&mut e, 0, "caller", Zone::Battlefield);
        assert_eq!(offers(&e), [(hydra, 2), (ogre, 0)]);
        assert!(!e.may_play_graveyard_lands(0));

        let cast = |x_value| rv1::RuledCommand {
            cmd: Some(rv1::ruled_command::Cmd::CastSpell(rv1::CastSpell {
                cast_method: rv1::CastMethod::Normal as i32,
                source: Some(rv1::CastSource {
                    location: Some(rv1::cast_source::Location::GraveyardObjectId(hydra)),
                    expected_zone_change_generation: Some(0),
                }),
                x_value,
                ..Default::default()
            })),
        };
        let pool = e.state.players[0].mana_pool.ordinary_mut();
        (pool.green, pool.colorless) = (1, 2);
        assert!(e.apply_scenario_command(0, &cast(1)).is_err());
        assert_eq!(e.state.objects[&hydra].zone, Zone::Graveyard);
        e.apply_scenario_command(0, &cast(2)).expect("X is 2");
    }
}
