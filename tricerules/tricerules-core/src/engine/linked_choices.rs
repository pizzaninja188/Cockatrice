//! CR 607.2d/607.5a: a linked as-enters choice belongs to one ability occurrence and incarnation.
//!
//! This module names the occurrence, looks a recorded choice up, and narrows the shared filters
//! that read one. `engine::replacement::linked_choice` asks for the choice.
use super::*;
use crate::state::{LinkedChoiceKey, LinkedChoiceOccurrence};
use std::borrow::Cow;
use tricerules_card_model::{primitives::Parity, AbilityLinkId, Color};

impl LinkedChoiceValue {
    /// The bare public name of the value: a player, a creature type or a color.
    pub(super) fn label(&self) -> String {
        match self {
            Self::Opponent(player) => format!("P{player}"),
            Self::CreatureType(creature_type) => creature_type.clone(),
            Self::Color(color) => color.label().to_owned(),
            Self::ManaValueParity(parity) => parity.label().to_owned(),
        }
    }

    fn annotation(&self) -> String {
        let quality = match self {
            Self::Opponent(_) => "opponent",
            Self::CreatureType(_) => "creature type",
            Self::Color(_) => "color",
            Self::ManaValueParity(_) => "mana value",
        };
        format!("Chosen {quality}: {}", self.label())
    }

    pub(super) fn color(&self) -> Option<Color> {
        match self {
            Self::Color(color) => Some(*color),
            Self::Opponent(_) | Self::CreatureType(_) | Self::ManaValueParity(_) => None,
        }
    }
}

/// The registry rejects a chosen parity beside a printed one.
fn require_parity(parity: &mut Option<Parity>, value: &LinkedChoiceValue) -> bool {
    let (LinkedChoiceValue::ManaValueParity(chosen), None) = (value, *parity) else {
        return false;
    };
    *parity = Some(*chosen);
    true
}

/// CR 607.5a: abilities acquired by a copy effect are a different occurrence of the pair.
pub(super) fn linked_choice_occurrence(object: &GameObject) -> LinkedChoiceOccurrence {
    if object.copiable_values.is_some() {
        LinkedChoiceOccurrence::AcquiredCopy(
            object
                .active_copy_occurrence
                .unwrap_or(object.copy_revision),
        )
    } else {
        LinkedChoiceOccurrence::NativeOrTokenBase
    }
}

/// A shared filter that can stand for "of the chosen [quality]".
trait LinkedChoiceFilter: Sized {
    fn link(&mut self) -> &mut Option<AbilityLinkId>;
    fn branches(&mut self) -> &mut Option<Vec<Self>>;
    /// Require the chosen value with the filter's ordinary fields. False when it has none for it.
    fn require(&mut self, value: &LinkedChoiceValue) -> bool;

    /// Replace every link that has a recorded choice by that choice. A link that stays set makes
    /// its filter match nothing.
    fn bind<'a>(&mut self, lookup: &impl Fn(&AbilityLinkId) -> Option<&'a LinkedChoiceValue>) {
        for branch in self.branches().iter_mut().flatten() {
            branch.bind(lookup);
        }
        if let Some(value) = self.link().as_ref().and_then(lookup) {
            if self.require(value) {
                *self.link() = None;
            }
        }
    }
}

macro_rules! linked_choice_filter {
    ($filter:ty, |$this:ident, $value:ident| $require:expr) => {
        impl LinkedChoiceFilter for $filter {
            fn link(&mut self) -> &mut Option<AbilityLinkId> {
                &mut self.source_chosen_quality
            }
            fn branches(&mut self) -> &mut Option<Vec<Self>> {
                &mut self.any_of
            }
            fn require(&mut self, $value: &LinkedChoiceValue) -> bool {
                let $this = self;
                $require
            }
        }
    };
}

fn require_creature_type(subtypes: &mut Vec<String>, value: &LinkedChoiceValue) -> bool {
    let LinkedChoiceValue::CreatureType(creature_type) = value else {
        return false;
    };
    subtypes.push(creature_type.clone());
    true
}

/// The registry rejects a chosen color beside a printed one, which this field could not hold.
fn require_color(is_color: &mut Option<Color>, value: &LinkedChoiceValue) -> bool {
    let (Some(color), None) = (value.color(), *is_color) else {
        return false;
    };
    *is_color = Some(color);
    true
}

linked_choice_filter!(ObjectFilter, |filter, value| require_color(
    &mut filter.is_color,
    value
) || require_creature_type(
    &mut filter.required_subtypes,
    value
));
linked_choice_filter!(SpellCastFilter, |filter, value| require_color(
    &mut filter.is_color,
    value
) || require_creature_type(
    &mut filter.required_subtypes,
    value
) || require_parity(
    &mut filter.mana_value_parity,
    value
));
linked_choice_filter!(PermanentEventFilter, |filter, value| {
    require_creature_type(&mut filter.required_subtypes, value)
});

impl TriggerSourceSnapshot {
    /// The choice `link` names for a printed ability of this source, as it was at event time.
    pub(super) fn linked_choice(
        &self,
        link: &AbilityLinkId,
        origin: &TriggerAbilityOrigin,
    ) -> Option<&LinkedChoiceValue> {
        let TriggerAbilityOrigin::Printed(reader) = origin else {
            return None;
        };
        self.linked_choices
            .iter()
            .find(|record| {
                record.key.link_id == *link
                    && record.key.producer.card_id == reader.card_id
                    && record.key.producer.face_id == reader.face_id
            })
            .map(|record| &record.value)
    }

    /// `trigger` with "of the chosen [quality]" narrowed to the event-time choice.
    pub(super) fn bind_linked_choice<'a>(
        &self,
        trigger: &'a TriggerCondition,
        origin: &TriggerAbilityOrigin,
    ) -> Cow<'a, TriggerCondition> {
        if !trigger.reads_linked_choice() {
            return Cow::Borrowed(trigger);
        }
        let lookup = |link: &AbilityLinkId| self.linked_choice(link, origin);
        let mut bound = trigger.clone();
        match &mut bound {
            TriggerCondition::WheneverPlayerCastsSpell { filter, .. } => filter.bind(&lookup),
            TriggerCondition::WheneverPermanentEntersBattlefield { filter, .. } => {
                filter.bind(&lookup);
            }
            _ => {}
        }
        Cow::Owned(bound)
    }
}

impl GameEngine {
    /// The exact occurrence of the one as-enters ability on `face` that owns `link`.
    pub(super) fn linked_choice_key(
        &self,
        source: ObjectId,
        face_index: usize,
        face: &CardFace,
        link: &AbilityLinkId,
    ) -> Option<LinkedChoiceKey> {
        let object = self.state.objects.get(&source)?;
        let producer = face.static_abilities.iter().find(|ability| {
            matches!(&ability.definition,
                StaticAbilityDef::AsEntersChoose { link_id, .. } if link_id == link)
        })?;
        Some(LinkedChoiceKey {
            source_object_id: source,
            source_zone_change: self
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            producer: self.ability_definition(
                source,
                face_index,
                vec![producer.ability_id.clone()],
            ),
            link_id: link.clone(),
            occurrence: linked_choice_occurrence(object),
        })
    }

    /// The recorded choice, whether or not the abilities that read it currently function: a
    /// static effect is stored while suppressed and evaluated later, and a mana ability is
    /// offered only while its source has it.
    pub(super) fn linked_choice_for(
        &self,
        source: ObjectId,
        link: &AbilityLinkId,
    ) -> Option<&LinkedChoiceValue> {
        let object = self.state.objects.get(&source)?;
        if object.zone != Zone::Battlefield {
            return None;
        }
        let face = self.effective_face(source)?;
        let key = self.linked_choice_key(source, object.face_up_index, &face, link)?;
        self.state
            .linked_choices
            .iter()
            .find(|record| record.key == key)
            .map(|record| &record.value)
    }

    /// A printed static scope with "of the chosen [quality]" narrowed to the recorded choice. The
    /// entry choice is recorded before statics are emitted and never changes for this occurrence;
    /// a copy or face change emits them again.
    pub(super) fn bind_linked_scope(
        &self,
        source: ObjectId,
        mut scope: CreatureScopeFilter,
    ) -> CreatureScopeFilter {
        scope
            .matching
            .bind(&|link: &AbilityLinkId| self.linked_choice_for(source, link));
        scope
    }

    /// Add the recorded creature type to a static "are the chosen type" type addition. Bound with
    /// the same timing as [`Self::bind_linked_scope`].
    pub(super) fn bind_linked_type_addition(
        &self,
        source: ObjectId,
        ability: &mut StaticAbilityDef,
    ) {
        let StaticAbilityDef::AddTypesToPermanents {
            addition,
            chosen_creature_type: Some(link),
            ..
        } = ability
        else {
            return;
        };
        if let Some(LinkedChoiceValue::CreatureType(chosen)) = self.linked_choice_for(source, link)
        {
            if !addition.creature_types.contains(chosen) {
                addition.creature_types.push(chosen.clone());
            }
        }
    }

    /// One public annotation for each choice the permanent's printed abilities made.
    pub(super) fn linked_choice_labels(&self, source: ObjectId) -> Vec<String> {
        // Most permanents choose nothing, and views ask this for every permanent.
        if !self
            .state
            .linked_choices
            .iter()
            .any(|record| record.key.source_object_id == source)
            || !self.printed_static_source_available(source)
        {
            return Vec::new();
        }
        let Some(face) = self.effective_face(source) else {
            return Vec::new();
        };
        face.static_abilities
            .iter()
            .filter_map(|ability| match &ability.definition {
                StaticAbilityDef::AsEntersChoose { link_id, .. } => {
                    self.linked_choice_for(source, link_id)
                }
                _ => None,
            })
            .map(LinkedChoiceValue::annotation)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tricerules_card_model::Color;

    /// CR 607.5a/707.2: an acquired copy of the same card is a different occurrence of the linked
    /// abilities, so it has no color; ending the copy restores the original choice.
    #[test]
    fn an_acquired_copy_has_no_color_until_it_ends() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            607_292,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let enter = |engine: &mut GameEngine, card: &str| {
            let oid = engine.state.players[0].hand[0];
            engine.state.objects.get_mut(&oid).unwrap().card_id = card.into();
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                oid,
                Zone::Battlefield,
                None,
            )
            .unwrap();
            oid
        };
        let banner = enter(&mut engine, "heraldic_banner");
        let bear = enter(&mut engine, "grizzly_bears");
        let face = engine.effective_face(banner).unwrap().into_owned();
        let link = face
            .static_abilities
            .iter()
            .find_map(|ability| match &ability.definition {
                StaticAbilityDef::AsEntersChoose { link_id, .. } => Some(link_id.clone()),
                _ => None,
            })
            .expect("the banner chooses a color");
        let key = engine.linked_choice_key(banner, 0, &face, &link).unwrap();
        engine.state.linked_choices.push(LinkedChoiceRecord {
            key,
            value: LinkedChoiceValue::Color(Color::Green),
        });
        engine.refresh_static_abilities(banner);
        let power = |engine: &GameEngine| engine.characteristics(bear).unwrap().power;
        assert_eq!(power(&engine), Some(3));

        let copy = engine.copiable_values_for(banner).unwrap();
        let set_copy = |engine: &mut GameEngine, copy, active: bool| {
            let object = engine.state.objects.get_mut(&banner).unwrap();
            object.copiable_values = copy;
            object.copy_revision += 1;
            object.active_copy_occurrence = active.then_some(object.copy_revision);
            engine.refresh_static_abilities(banner);
        };
        set_copy(&mut engine, Some(copy), true);
        assert_eq!(engine.linked_choice_for(banner, &link), None);
        assert!(engine.linked_choice_labels(banner).is_empty());
        assert_eq!(power(&engine), Some(2));

        set_copy(&mut engine, None, false);
        assert_eq!(
            engine.linked_choice_for(banner, &link),
            Some(&LinkedChoiceValue::Color(Color::Green))
        );
        assert_eq!(engine.linked_choice_labels(banner), ["Chosen color: green"]);
        assert_eq!(power(&engine), Some(3));
    }
}
