//! CR 614.12 / 607.2d: "As this permanent enters, choose a [quality]" and what reads the choice.
//!
//! One static ability records a choice of any [`LinkedChoiceQuality`]. Printed abilities of the
//! same face read it through the `source_chosen_quality` field of the shared object, spell-cast
//! and permanent-event filters, or through an output or trigger that names the link itself.

use serde::{Deserialize, Serialize};

use super::{
    ActivatedAbilityDef, ObjectFilter, PermanentEventFilter, SpellCastFilter, StaticAbilityDef,
    TriggerCondition,
};
use crate::AbilityLinkId;

/// What an as-enters linked choice picks. The engine owns the options of each quality.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkedChoiceQuality {
    /// Black Vise and The Rack.
    Opponent,
    /// CR 205.3m: Molten Echoes and Patchwork Banner.
    CreatureType,
    /// CR 105.4, one of the five colors: Uncharted Haven and Diamond Mare.
    Color,
    /// Odd or even, as a quality of a mana value: Gollum, Riddle Master.
    ManaValueParity,
}

/// Whether a number is odd or even. Zero is even.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Parity {
    Odd,
    Even,
}

impl Parity {
    pub const ALL: [Self; 2] = [Self::Odd, Self::Even];

    pub fn matches(self, number: u32) -> bool {
        (number % 2 == 1) == (self == Self::Odd)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Odd => "odd",
            Self::Even => "even",
        }
    }
}

/// One place an ability reads a linked choice, and the qualities it has a meaning for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LinkedChoiceReader<'a> {
    pub link_id: &'a AbilityLinkId,
    pub readable: &'static [LinkedChoiceQuality],
}

const COLOR_OR_CREATURE_TYPE: &[LinkedChoiceQuality] = &[
    LinkedChoiceQuality::Color,
    LinkedChoiceQuality::CreatureType,
];
const ANY_SPELL_QUALITY: &[LinkedChoiceQuality] = &[
    LinkedChoiceQuality::Color,
    LinkedChoiceQuality::CreatureType,
    LinkedChoiceQuality::ManaValueParity,
];
const CREATURE_TYPE_OR_PARITY: &[LinkedChoiceQuality] = &[
    LinkedChoiceQuality::CreatureType,
    LinkedChoiceQuality::ManaValueParity,
];
const CREATURE_TYPE: &[LinkedChoiceQuality] = &[LinkedChoiceQuality::CreatureType];
const COLOR: &[LinkedChoiceQuality] = &[LinkedChoiceQuality::Color];
const OPPONENT: &[LinkedChoiceQuality] = &[LinkedChoiceQuality::Opponent];

/// A filter that already names a color cannot also stand for a chosen one.
fn characteristic_reader(link_id: &AbilityLinkId, names_color: bool) -> LinkedChoiceReader<'_> {
    LinkedChoiceReader {
        link_id,
        readable: if names_color {
            CREATURE_TYPE
        } else {
            COLOR_OR_CREATURE_TYPE
        },
    }
}

impl ObjectFilter {
    fn collect_linked_choices<'a>(&'a self, readers: &mut Vec<LinkedChoiceReader<'a>>) {
        readers.extend(
            self.source_chosen_quality
                .iter()
                .map(|link| characteristic_reader(link, self.is_color.is_some())),
        );
        for branch in self.any_of.iter().flatten() {
            branch.collect_linked_choices(readers);
        }
    }
}

impl SpellCastFilter {
    fn collect_linked_choices<'a>(&'a self, readers: &mut Vec<LinkedChoiceReader<'a>>) {
        // Like a printed color, a printed parity leaves no room for a chosen one.
        let readable = match (self.is_color, self.mana_value_parity) {
            (None, None) => ANY_SPELL_QUALITY,
            (Some(_), None) => CREATURE_TYPE_OR_PARITY,
            (None, Some(_)) => COLOR_OR_CREATURE_TYPE,
            (Some(_), Some(_)) => CREATURE_TYPE,
        };
        readers.extend(
            self.source_chosen_quality
                .iter()
                .map(|link_id| LinkedChoiceReader { link_id, readable }),
        );
        for branch in self.any_of.iter().flatten() {
            branch.collect_linked_choices(readers);
        }
    }
}

impl PermanentEventFilter {
    fn collect_linked_choices<'a>(&'a self, readers: &mut Vec<LinkedChoiceReader<'a>>) {
        // Permanent event facts carry types but no colors.
        readers.extend(
            self.source_chosen_quality
                .iter()
                .map(|link_id| LinkedChoiceReader {
                    link_id,
                    readable: CREATURE_TYPE,
                }),
        );
        for branch in self.any_of.iter().flatten() {
            branch.collect_linked_choices(readers);
        }
    }
}

impl TriggerCondition {
    pub(crate) fn linked_choice_readers(&self) -> Vec<LinkedChoiceReader<'_>> {
        let mut readers = Vec::new();
        match self {
            Self::AtBeginningOfChosenPlayerUpkeep { link_id } => readers.push(LinkedChoiceReader {
                link_id,
                readable: OPPONENT,
            }),
            Self::WheneverPlayerCastsSpell { filter, .. } => {
                filter.collect_linked_choices(&mut readers);
            }
            Self::WheneverPermanentEntersBattlefield { filter, .. } => {
                filter.collect_linked_choices(&mut readers);
            }
            _ => {}
        }
        readers
    }

    /// Whether matching this condition needs its source's recorded choice.
    pub fn reads_linked_choice(&self) -> bool {
        !self.linked_choice_readers().is_empty()
    }
}

impl ActivatedAbilityDef {
    pub(crate) fn linked_choice_readers(&self) -> Vec<LinkedChoiceReader<'_>> {
        self.chosen_color_mana_output()
            .map(|(link_id, _)| LinkedChoiceReader {
                link_id,
                readable: COLOR,
            })
            .into_iter()
            .collect()
    }
}

impl StaticAbilityDef {
    pub(crate) fn linked_choice_readers(&self) -> Vec<LinkedChoiceReader<'_>> {
        let mut readers = Vec::new();
        if let Self::AnthemPt { filter, .. } | Self::AnthemKeyword { filter, .. } = self {
            filter.matching.collect_linked_choices(&mut readers);
        }
        if let Self::AddTypesToPermanents {
            chosen_creature_type: Some(link_id),
            ..
        } = self
        {
            readers.push(LinkedChoiceReader {
                link_id,
                readable: CREATURE_TYPE,
            });
        }
        readers
    }
}
