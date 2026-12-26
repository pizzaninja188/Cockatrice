use super::*;

fn filter_checks_color(filter: &ZoneCardFilter) -> bool {
    filter.has_color_leaf()
        || filter
            .any_of
            .as_ref()
            .is_some_and(|branches| branches.iter().any(filter_checks_color))
}

/// Whether `oid` is a card with characteristics of its own in a zone other than the battlefield
/// or stack: not a face-down exiled card (CR 406.3a) or a non-card object.
pub(super) fn is_zone_card_with_characteristics(state: &GameState, oid: ObjectId) -> bool {
    state.objects.get(&oid).is_some_and(|object| {
        let public_zone_card = match object.zone {
            Zone::Battlefield | Zone::Stack => false,
            Zone::Exile => !object.face_down,
            _ => true,
        };
        public_zone_card && state.is_card_object(oid)
    })
}

/// The derived characteristics of a card in a zone other than the battlefield or stack, the
/// reader behind graveyard power and toughness aggregates. It runs the whole layer pipeline, so a
/// characteristic-defining ability sets the card's values in that zone (CR 604.3), and a split
/// card or Room has both halves' characteristics (CR 709.4). `None` for a battlefield or stack
/// object, a non-card object, or a face-down exiled card (CR 406.3a).
pub(super) fn zone_card_characteristics(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
) -> Option<super::characteristics::Characteristics> {
    is_zone_card_with_characteristics(state, oid)
        .then(|| super::characteristics::physical_card_characteristics_from(state, registry, oid))
        .flatten()
}

/// [`zone_card_characteristics`] through layer 5: names, types (Changeling included), supertypes,
/// colors and mana value, which is everything a [`ZoneCardFilter`] and a graveyard count, name
/// or card-type aggregate read. Stopping before layer 7 keeps those readers out of the cards'
/// power/toughness-defining abilities, so a CDA that counts cards in its own zone, such as Enigma
/// Drake's in its owner's graveyard, does not evaluate itself (CR 604.3, 613.8).
pub(super) fn zone_card_characteristics_through_layer_5(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
) -> Option<super::characteristics::Characteristics> {
    is_zone_card_with_characteristics(state, oid)
        .then(|| {
            super::characteristics::physical_card_characteristics_through_layer_5(
                state, registry, oid,
            )
        })
        .flatten()
}

/// [`zone_card_characteristics_through_layer_5`] for every graveyard and exile card.
pub(super) fn graveyard_and_exile_characteristics(
    state: &GameState,
    registry: &'static CardRegistry,
) -> BTreeMap<ObjectId, super::characteristics::Characteristics> {
    let mut cards = state
        .objects
        .values()
        .filter(|object| matches!(object.zone, Zone::Graveyard | Zone::Exile))
        .map(|object| object.id)
        .filter(|&oid| is_zone_card_with_characteristics(state, oid))
        .collect::<Vec<_>>();
    cards.sort_unstable();
    super::characteristics::physical_cards_characteristics_through_layer_5(state, registry, &cards)
}

/// [`ZoneCardFilter`] reads an in-game card's derived characteristics through this view.
struct DerivedZoneCard<'a>(&'a super::characteristics::Characteristics);

/// A spell being cast, or a land being played, as the face its player chose.
struct ProposedFace<'a> {
    derived: DerivedZoneCard<'a>,
    face: &'a CardFace,
    power: Option<i32>,
    x: u32,
}

impl tricerules_card_model::ZoneCardCharacteristics for ProposedFace<'_> {
    fn has_name(&self, name: &str) -> bool {
        self.derived.has_name(name)
    }

    fn matches_card_type(&self, filter: CardTypeFilter) -> bool {
        self.derived.matches_card_type(filter)
    }

    fn colors(&self) -> Vec<Color> {
        self.derived.colors()
    }

    fn mana_value(&self) -> u32 {
        self.face.mana_cost.mana_value_on_stack(self.x)
    }

    fn has_subtype(&self, subtype: &str) -> bool {
        self.derived.has_subtype(subtype)
    }

    fn has_supertype(&self, supertype: &str) -> bool {
        self.derived.has_supertype(supertype)
    }

    fn printed_power(&self, _definition: &CardDefinition) -> Option<i32> {
        self.power
    }
}

impl tricerules_card_model::ZoneCardCharacteristics for DerivedZoneCard<'_> {
    fn has_name(&self, name: &str) -> bool {
        self.0.has_name(name)
    }

    fn matches_card_type(&self, filter: CardTypeFilter) -> bool {
        self.0.matches_card_type(filter)
    }

    fn colors(&self) -> Vec<Color> {
        self.0.colors.clone()
    }

    fn mana_value(&self) -> u32 {
        self.0.mana_value
    }

    fn has_subtype(&self, subtype: &str) -> bool {
        self.0.has_type(subtype)
    }

    fn has_supertype(&self, supertype: &str) -> bool {
        self.0.has_supertype(supertype)
    }
}

/// `filter` against a zone card's derived characteristics through layer 5
/// ([`zone_card_characteristics_through_layer_5`]); its printed-only leaves read `definition`.
pub(super) fn zone_card_filter_matches(
    filter: &ZoneCardFilter,
    card: &super::characteristics::Characteristics,
    definition: &CardDefinition,
) -> bool {
    filter.matches_card(&DerivedZoneCard(card), definition)
}

/// Keep each printed non-color predicate intact while evaluating color in the current layer view.
/// OR branches must be evaluated independently so their other constraints remain associated.
/// `colors` is `None` when current colors are unknown; any color leaf then fails closed.
pub(super) fn matches_filter_with_current_color(
    definition: &CardDefinition,
    filter: &ZoneCardFilter,
    colors: Option<&[Color]>,
) -> bool {
    if let Some(branches) = &filter.any_of {
        return branches
            .iter()
            .any(|branch| matches_filter_with_current_color(definition, branch, colors));
    }
    let printed = if filter.has_color_leaf() {
        if !colors.is_some_and(|colors| filter.color_leaves_match(colors)) {
            return false;
        }
        &filter.without_color_leaves()
    } else {
        filter
    };
    definition.matches_zone_card_filter(printed)
}

/// A proposed spell as a casting permission reads it (CR 601.3e): one face, prototyped or
/// face-down form of a card, with {X} at a chosen value.
pub(super) struct ProposedSpell<'a> {
    definition: &'a CardDefinition,
    face: &'a CardFace,
    power: Option<i32>,
    characteristics: super::characteristics::Characteristics,
}

impl<'a> ProposedSpell<'a> {
    pub(super) fn new(
        state: &GameState,
        registry: &'static CardRegistry,
        oid: ObjectId,
        controller: PlayerId,
        face: &'a CardFace,
    ) -> Option<Self> {
        Some(Self {
            definition: registry.get(&state.objects.get(&oid)?.card_id)?,
            face,
            power: super::characteristics::proposed_spell_power(
                state, registry, oid, controller, face,
            )
            .map(|power| power.clamp(i32::MIN.into(), i32::MAX.into()) as i32),
            characteristics: super::characteristics::spell_cast_characteristics(
                state, registry, oid, controller, face,
            ),
        })
    }

    pub(super) fn is_creature(&self) -> bool {
        self.characteristics.is_creature()
    }

    pub(super) fn matches(&self, x: u32, filter: &ZoneCardFilter) -> bool {
        filter.matches_card(
            &ProposedFace {
                derived: DerivedZoneCard(&self.characteristics),
                face: self.face,
                power: self.power,
                x,
            },
            self.definition,
        )
    }
}

/// Resolve the printed card definition for library searches, hand costs, and graveyard counts.
/// The caller supplies the zone cohort and handles visibility and generation checks.
pub(super) fn zone_card_matches_filter(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
    filter: Option<&ZoneCardFilter>,
) -> bool {
    if !state.is_card_object(oid) {
        return false;
    }
    let Some(filter) = filter else {
        return true;
    };
    let Some(object) = state.objects.get(&oid) else {
        return false;
    };
    // CR 406.3a: a face-down exiled card has no characteristics for public card filters.
    // Unfiltered effects may still act on a card without reading those characteristics.
    if object.zone == Zone::Exile && object.face_down {
        return false;
    }
    if !matches!(object.zone, Zone::Battlefield | Zone::Stack) {
        let Some(definition) = registry.get(&object.card_id) else {
            return false;
        };
        return zone_card_characteristics_through_layer_5(state, registry, oid)
            .is_some_and(|card| zone_card_filter_matches(filter, &card, definition));
    }
    // A permanent or spell checked against a card filter keeps its printed card reading, with
    // only color taken from the current layer view.
    registry.get(&object.card_id).is_some_and(|definition| {
        let colors = filter_checks_color(filter)
            .then(|| {
                super::characteristics::characteristics_from(state, registry, oid)
                    .map(|values| values.colors)
            })
            .flatten();
        matches_filter_with_current_color(definition, filter, colors.as_deref())
    })
}

/// A linked Hideaway permission may use the underlying identity only for a player who retained
/// CR 702.75a look permission for this exact source incarnation and exiled-card generation.
pub(super) fn linked_exile_card_matches_filter(
    state: &GameState,
    registry: &'static CardRegistry,
    linked_key: &LinkedExileKey,
    viewer: PlayerId,
    oid: ObjectId,
    generation: u64,
    filter: Option<&ZoneCardFilter>,
) -> bool {
    if !state.is_card_object(oid) {
        return false;
    }
    let Some(object) = state.objects.get(&oid) else {
        return false;
    };
    if object.zone == Zone::Exile && object.face_down {
        let may_look = state
            .hideaway_look_permissions
            .get(&(linked_key.clone(), oid, generation))
            .is_some_and(|viewers| viewers.contains(&viewer));
        if !may_look {
            return false;
        }
    }
    filter.is_none_or(|filter| {
        registry.get(&object.card_id).is_some_and(|definition| {
            let colors = filter_checks_color(filter)
                .then(|| {
                    super::characteristics::characteristics_from(state, registry, oid)
                        .map(|values| values.colors)
                })
                .flatten();
            matches_filter_with_current_color(definition, filter, colors.as_deref())
        })
    })
}
