//! CR 607.2d/607.5a: linked designations belong to one ability occurrence and incarnation.
use super::*;
use crate::state::{LinkedChoiceKey, LinkedChoiceOccurrence};

impl GameEngine {
    /// The exact occurrence of the one as-enters ability on `face` that owns `link`.
    fn linked_choice_key(
        &self,
        source: ObjectId,
        face_index: usize,
        face: &CardFace,
        link: &tricerules_card_model::AbilityLinkId,
        produced_link: impl Fn(&StaticAbilityDef) -> Option<&tricerules_card_model::AbilityLinkId>,
    ) -> Option<LinkedChoiceKey> {
        let object = self.state.objects.get(&source)?;
        let mut producers = face
            .static_abilities
            .iter()
            .filter(|ability| produced_link(&ability.definition) == Some(link));
        let producer = producers.next()?;
        if producers.next().is_some() {
            return None;
        }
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
            occurrence: if object.copiable_values.is_some() {
                LinkedChoiceOccurrence::AcquiredCopy(
                    object
                        .active_copy_occurrence
                        .unwrap_or(object.copy_revision),
                )
            } else {
                LinkedChoiceOccurrence::NativeOrTokenBase
            },
        })
    }

    pub(super) fn chosen_opponent_key(
        &self,
        source: ObjectId,
        face_index: usize,
        face: &CardFace,
        link: &tricerules_card_model::AbilityLinkId,
    ) -> Option<LinkedChoiceKey> {
        self.linked_choice_key(
            source,
            face_index,
            face,
            link,
            |definition| match definition {
                StaticAbilityDef::AsEntersChooseOpponent { link_id } => Some(link_id),
                _ => None,
            },
        )
    }

    pub(super) fn chosen_opponent_for(
        &self,
        source: ObjectId,
        link: &tricerules_card_model::AbilityLinkId,
    ) -> Option<PlayerId> {
        let object = self.state.objects.get(&source)?;
        if object.zone != Zone::Battlefield || !self.printed_static_source_available(source) {
            return None;
        }
        let face = self.effective_face(source)?;
        let key = self.chosen_opponent_key(source, object.face_up_index, &face, link)?;
        self.state
            .chosen_opponents
            .iter()
            .find(|record| record.key == key)
            .map(|record| record.player)
    }

    pub(super) fn chosen_opponent_labels(&self, source: ObjectId) -> Vec<String> {
        self.effective_face(source)
            .into_iter()
            .flat_map(|face| {
                face.static_abilities
                    .iter()
                    .filter_map(|ability| match &ability.definition {
                        StaticAbilityDef::AsEntersChooseOpponent { link_id } => self
                            .chosen_opponent_for(source, link_id)
                            .map(|player| format!("Chosen opponent: P{player}")),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    pub(super) fn chosen_creature_type_key(
        &self,
        source: ObjectId,
        face_index: usize,
        face: &CardFace,
        link: &tricerules_card_model::AbilityLinkId,
    ) -> Option<LinkedChoiceKey> {
        self.linked_choice_key(
            source,
            face_index,
            face,
            link,
            |definition| match definition {
                StaticAbilityDef::AsEntersChooseCreatureType { link_id } => Some(link_id),
                _ => None,
            },
        )
    }

    pub(super) fn chosen_creature_type_for(
        &self,
        source: ObjectId,
        link: &tricerules_card_model::AbilityLinkId,
    ) -> Option<String> {
        let object = self.state.objects.get(&source)?;
        if object.zone != Zone::Battlefield || !self.printed_static_source_available(source) {
            return None;
        }
        let face = self.effective_face(source)?;
        let key = self.chosen_creature_type_key(source, object.face_up_index, &face, link)?;
        self.state
            .chosen_creature_types
            .iter()
            .find(|record| record.key == key)
            .map(|record| record.creature_type.clone())
    }

    pub(super) fn chosen_creature_type_labels(&self, source: ObjectId) -> Vec<String> {
        self.effective_face(source)
            .into_iter()
            .flat_map(|face| {
                face.static_abilities
                    .iter()
                    .filter_map(|ability| match &ability.definition {
                        StaticAbilityDef::AsEntersChooseCreatureType { link_id } => self
                            .chosen_creature_type_for(source, link_id)
                            .map(|creature_type| format!("Chosen creature type: {creature_type}")),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    pub(super) fn chosen_color_key(
        &self,
        source: ObjectId,
        face_index: usize,
        face: &CardFace,
        link: &tricerules_card_model::AbilityLinkId,
    ) -> Option<LinkedChoiceKey> {
        self.linked_choice_key(
            source,
            face_index,
            face,
            link,
            |definition| match definition {
                StaticAbilityDef::AsEntersChooseColor { link_id } => Some(link_id),
                _ => None,
            },
        )
    }

    /// The recorded color, whether or not the abilities that read it currently function: a static
    /// effect is stored while suppressed and evaluated later, and a mana ability is offered only
    /// while its source has it.
    pub(super) fn chosen_color_for(
        &self,
        source: ObjectId,
        link: &tricerules_card_model::AbilityLinkId,
    ) -> Option<tricerules_card_model::Color> {
        let object = self.state.objects.get(&source)?;
        if object.zone != Zone::Battlefield {
            return None;
        }
        let face = self.effective_face(source)?;
        let key = self.chosen_color_key(source, object.face_up_index, &face, link)?;
        self.state
            .chosen_colors
            .iter()
            .find(|record| record.key == key)
            .map(|record| record.color)
    }

    pub(super) fn chosen_color_labels(&self, source: ObjectId) -> Vec<String> {
        if !self.printed_static_source_available(source) {
            return Vec::new();
        }
        self.effective_face(source)
            .into_iter()
            .flat_map(|face| {
                face.static_abilities
                    .iter()
                    .filter_map(|ability| match &ability.definition {
                        StaticAbilityDef::AsEntersChooseColor { link_id } => self
                            .chosen_color_for(source, link_id)
                            .map(|color| format!("Chosen color: {}", color.label())),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ChosenColorRecord;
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
                StaticAbilityDef::AsEntersChooseColor { link_id } => Some(link_id.clone()),
                _ => None,
            })
            .expect("the banner chooses a color");
        let key = engine.chosen_color_key(banner, 0, &face, &link).unwrap();
        engine.state.chosen_colors.push(ChosenColorRecord {
            key,
            color: Color::Green,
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
        assert_eq!(engine.chosen_color_for(banner, &link), None);
        assert!(engine.chosen_color_labels(banner).is_empty());
        assert_eq!(power(&engine), Some(2));

        set_copy(&mut engine, None, false);
        assert_eq!(engine.chosen_color_for(banner, &link), Some(Color::Green));
        assert_eq!(engine.chosen_color_labels(banner), ["Chosen color: green"]);
        assert_eq!(power(&engine), Some(3));
    }
}
