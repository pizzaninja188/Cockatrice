//! Keywords granted to cards in graveyards. A resolving effect grants one to an exact card object
//! until end of turn (Flashback, Sphinx of Forgotten Lore); a static ability grants one to every
//! matching card in its controller's graveyard while it applies (Iroh, Grand Lotus; Green Goblin).
//!
//! Granted flashback, harmonize and mayhem join the printed costs as offers for casting the card
//! (CR 702.34a, 702.180a, 702.187b). Granted embalm joins the card's graveyard activated abilities, because
//! embalm is an activated ability and never a way to cast the card (CR 702.128a).
//!
//! "You may cast this card from your graveyard" (Lightwheel Enhancements) is offered as an ordinary
//! cast for the card's mana cost while its condition holds.
//!
//! Mayhem, printed or granted, is offered only for a card its owner discarded this turn, and
//! it doesn't exile the spell afterwards (CR 702.187b).

use super::events::{ev_log, object_display_name};
use super::*;
use crate::state::ActiveGraveyardKeywordGrant;
use tricerules_card_model::{GraveyardKeyword, GraveyardKeywordCost, IdentifiedStaticAbility};

/// Separates a static grant's derived identity from ids drawn from the permission counter.
const STATIC_GRANT_ID: u64 = 1 << 63;

/// The permission id of the static ability at `index` on `source`. Offers and cast commands use it
/// for every permission a static ability gives, so ids from different abilities never collide.
pub(super) fn static_grant_id(source: ObjectId, index: u32) -> u64 {
    STATIC_GRANT_ID | (u64::from(source) << 16) | u64::from(index)
}

/// One keyword instance an effect currently gives a graveyard card.
struct LiveGraveyardGrant {
    keyword: GraveyardKeyword,
    cost: GraveyardKeywordCost,
    id: u64,
    origin: TriggerAbilityOrigin,
}

/// One flashback, harmonize or mayhem instance, or one of the card's own permissions, that can cast
/// a graveyard card's face. A card may have several, and its owner chooses which cost to pay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct GraveyardCastOffer {
    pub method: SpellCastMethod,
    pub cost: ManaCost,
    /// `None` for the printed keyword or permission; otherwise the exact grant, echoed by the cast command.
    pub permission_id: Option<u64>,
}

impl GameEngine {
    /// The keywords effects currently give the card `object_id`: temporary grants in creation
    /// order, then static grants by source and printed order.
    fn live_graveyard_grants(&self, object_id: ObjectId) -> Vec<LiveGraveyardGrant> {
        super::read_memo::count_probe(super::read_memo::Probe::GraveyardGrantQuery);
        let Some(owner) = self
            .state
            .objects
            .get(&object_id)
            .filter(|object| object.zone == Zone::Graveyard)
            .map(|object| object.owner)
            .filter(|_| self.state.is_card_object(object_id))
        else {
            return Vec::new();
        };
        let generation = self.payment_object_ref(object_id).zone_change_generation;
        let mut grants: Vec<_> = self
            .state
            .graveyard_keyword_grants
            .iter()
            .filter(|grant| {
                grant.object_id == object_id && grant.zone_change_generation == generation
            })
            .map(|grant| LiveGraveyardGrant {
                keyword: grant.keyword,
                cost: grant.cost.clone(),
                id: grant.id,
                origin: grant.origin.clone(),
            })
            .collect();
        // Most games have no such static; the memoized cohort settles that cheaply.
        if !self
            .battlefield_static_sources()
            .iter()
            .flat_map(|source| &source.abilities)
            .any(|ability| matches!(ability, StaticAbilityDef::GrantGraveyardKeyword { .. }))
        {
            return grants;
        }
        let mut sources: Vec<_> = self
            .state
            .objects
            .values()
            .filter(|object| object.zone == Zone::Battlefield)
            .map(|object| object.id)
            .collect();
        sources.sort_unstable();
        for source in sources {
            for (index, ability) in self.active_static_abilities(source).iter().enumerate() {
                let StaticAbilityDef::GrantGraveyardKeyword {
                    filter,
                    keyword,
                    cost,
                } = &ability.definition
                else {
                    continue;
                };
                if self.controller_of(source) == Some(owner)
                    && self.printed_static_source_available(source)
                    && self.static_wrapper_condition_holds(source, ability)
                    && super::card_predicates::zone_card_matches_filter(
                        &self.state,
                        self.registry,
                        object_id,
                        Some(filter),
                    )
                {
                    grants.push(LiveGraveyardGrant {
                        keyword: *keyword,
                        cost: cost.clone(),
                        id: static_grant_id(source, index as u32),
                        origin: self.static_graveyard_grant_origin(source, ability, *keyword),
                    });
                }
            }
        }
        grants
    }

    fn static_graveyard_grant_origin(
        &self,
        source: ObjectId,
        ability: &IdentifiedStaticAbility,
        keyword: GraveyardKeyword,
    ) -> TriggerAbilityOrigin {
        let face_index = self.state.objects[&source].face_up_index;
        let child = tricerules_card_model::AbilityId::new(keyword.label())
            .expect("intrinsic graveyard keyword ability id");
        TriggerAbilityOrigin::StaticGrant {
            source_id: source,
            source_zone_change: self.payment_object_ref(source).zone_change_generation,
            // The child id keeps the granted ability distinct from the static that grants it.
            definition: self.ability_definition(
                source,
                face_index,
                vec![ability.ability_id.clone(), child],
            ),
        }
    }

    /// CR 601.3b: whether a printed "you may cast this card from your graveyard" currently lets the
    /// owner cast `object_id`. A card in a graveyard has only its primary face's abilities
    /// (CR 712.8a, 715.4), and "you" is its owner (CR 109.5).
    fn may_cast_self_from_graveyard(
        &self,
        object_id: ObjectId,
        definition: &CardDefinition,
    ) -> bool {
        let Some(owner) = self
            .state
            .objects
            .get(&object_id)
            .filter(|object| object.zone == Zone::Graveyard)
            .map(|object| object.owner)
        else {
            return false;
        };
        definition
            .primary_face()
            .static_abilities
            .iter()
            .filter(|ability| {
                matches!(
                    ability.definition,
                    StaticAbilityDef::MayCastSelfFromGraveyard
                )
            })
            .any(|ability| {
                ability.condition.as_ref().is_none_or(|condition| {
                    self.condition_holds(
                        condition,
                        self.static_source_condition_context(object_id, owner),
                    )
                })
            })
    }

    /// Every flashback, harmonize or mayhem instance, or permission of the card itself, that can cast face `face_index` of the
    /// graveyard card `object_id`. Instances with the same keyword and cost are one offer, printed first.
    pub(super) fn graveyard_cast_offers(
        &self,
        object_id: ObjectId,
        definition: &CardDefinition,
        face_index: usize,
    ) -> Vec<GraveyardCastOffer> {
        let Some(face) = definition.face(face_index) else {
            return Vec::new();
        };
        // CR 702.187b: mayhem works only on a card its owner discarded this turn.
        let discarded_this_turn = self.card_was_discarded_this_turn(object_id);
        let mayhem_cost = face.mayhem_cost.as_ref().filter(|_| discarded_this_turn);
        let mut offers: Vec<GraveyardCastOffer> = [
            (SpellCastMethod::Flashback, face.flashback_cost.as_ref()),
            (SpellCastMethod::Harmonize, face.harmonize_cost.as_ref()),
            (SpellCastMethod::Mayhem, mayhem_cost),
        ]
        .into_iter()
        .filter_map(|(method, cost)| {
            cost.map(|cost| GraveyardCastOffer {
                method,
                cost: cost.clone(),
                permission_id: None,
            })
        })
        .collect();
        if face.is_land || !definition.face_available_from_hand(face_index) {
            return offers;
        }
        if self.may_cast_self_from_graveyard(object_id, definition) {
            offers.push(GraveyardCastOffer {
                method: SpellCastMethod::Normal,
                cost: face.mana_cost.clone(),
                permission_id: None,
            });
        }
        for grant in self.live_graveyard_grants(object_id) {
            let method = match grant.keyword {
                // CR 702.34a: only "if the resulting spell is an instant or sorcery spell".
                GraveyardKeyword::Flashback if face.is_instant || face.is_sorcery => {
                    SpellCastMethod::Flashback
                }
                GraveyardKeyword::Harmonize => SpellCastMethod::Harmonize,
                GraveyardKeyword::Mayhem if discarded_this_turn => SpellCastMethod::Mayhem,
                GraveyardKeyword::Flashback
                | GraveyardKeyword::Embalm
                | GraveyardKeyword::Mayhem => continue,
            };
            // CR 702.1b: "equal to its mana cost" follows the characteristics of the spell being
            // cast, so each half or face of a multi-face card uses its own mana cost.
            let Some(cost) = grant.cost.resolve(&face.mana_cost) else {
                continue;
            };
            if !offers
                .iter()
                .any(|offer| offer.method == method && offer.cost == cost)
            {
                offers.push(GraveyardCastOffer {
                    method,
                    cost,
                    permission_id: Some(grant.id),
                });
            }
        }
        offers
    }

    /// The activated abilities `object_id` has in `source_zone` (hand or graveyard): its printed
    /// ones at their authored slots, then embalm abilities granted to a graveyard card.
    pub(super) fn zone_activated_abilities(
        &self,
        object_id: ObjectId,
        source_zone: AbilitySourceZone,
    ) -> Vec<EffectiveActivatedAbility> {
        let mut abilities: Vec<_> = self
            .authored_zone_activated_abilities(object_id, source_zone)
            .into_iter()
            .map(|(index, ability, face_index)| {
                let definition = self.ability_definition(
                    object_id,
                    face_index,
                    vec![ability.ability_id.clone()],
                );
                EffectiveActivatedAbility::authored(
                    u32::try_from(index).expect("authored slot fits wire"),
                    ability,
                    definition,
                )
            })
            .collect();
        if source_zone != AbilitySourceZone::Graveyard {
            return abilities;
        }
        let Some(definition) = self
            .state
            .objects
            .get(&object_id)
            .and_then(|object| self.registry.get(&object.card_id))
        else {
            return abilities;
        };
        // Past every authored slot, whatever zone each authored ability functions in.
        let first_slot: usize = definition
            .faces_iter()
            .map(|face| face.activated_abilities.len())
            .sum();
        let mut costs: Vec<ManaCost> = Vec::new();
        for grant in self.live_graveyard_grants(object_id) {
            if grant.keyword != GraveyardKeyword::Embalm {
                continue;
            }
            let Some(cost) = grant.cost.resolve(&definition.primary_face().mana_cost) else {
                continue;
            };
            if costs.contains(&cost) {
                continue;
            }
            abilities.push(EffectiveActivatedAbility {
                slot: u32::try_from(first_slot + costs.len()).expect("granted slot fits wire"),
                definition: ActivatedAbilityDef::embalm(cost.clone()),
                occurrence: ActivatedAbilityOccurrence::Granted(grant.origin),
                presentation_definition: None,
                granted: true,
                alternative_cost: None,
            });
            costs.push(cost);
        }
        abilities
    }

    /// CR 611.2a / 611.2c: give one exact graveyard card a keyword until end of turn.
    pub(super) fn grant_graveyard_keyword(
        &mut self,
        object_id: ObjectId,
        keyword: GraveyardKeyword,
        cost: GraveyardKeywordCost,
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        // The cast command names an offer in the same field as an exile permission, so both draw
        // from one counter and an id never means two things.
        let id = self.state.next_exile_play_permission_group_id;
        self.state.next_exile_play_permission_group_id = id.saturating_add(1);
        let origin = self.state.allocate_resolving_grant_origin(None, None);
        let zone_change_generation = self.payment_object_ref(object_id).zone_change_generation;
        self.state
            .graveyard_keyword_grants
            .push(ActiveGraveyardKeywordGrant {
                id,
                object_id,
                zone_change_generation,
                keyword,
                cost,
                origin,
            });
        events.push(ev_log(format!(
            "{} gains {} until end of turn",
            object_display_name(&self.state, self.registry, object_id),
            keyword.label()
        )));
    }
}
