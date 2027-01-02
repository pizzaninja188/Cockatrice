//! Card definitions — the rules-side identity of a card and its faces.
//!
//! There are two shapes here on purpose:
//!
//! * [`RawCardDefinition`] is the *authoring* schema — exactly what a `data/**/*.ron` file
//!   contains. A single-face card is authored flat (`mana_cost`, `types`, `power`, … at the top
//!   level); a multi-face card authors a `faces: [...]` list instead. 35k generated files must
//!   never be forced into a `faces:` wrapper, so this shape stays.
//! * [`CardDefinition`] is the *runtime* shape the engine reads: whole-card identity plus a
//!   non-empty `faces` vec. Registry load converts raw → runtime once, normalizing the flat
//!   single-face authoring into `faces[0]`.
//!
//! The payoff is that a new per-card characteristic is declared once, on [`CardFace`], instead of
//! three times (flat field + face field + borrowed mirror).

use crate::mana::ManaCost;
use crate::primitives::{
    AbilityCost, ActivatedAbilityDef, AdditionalCost, Amount, CardTypeFilter, CastCostGroupDef,
    CastCostOptionDef, CastCostOptionRef, CastCostReceiptCondition, Color, CountExpression,
    CounterKind, EffectContext, EntersWithCountersAffected, Evasion, GameCondition, Keyword,
    PermanentTypeFilter, ProtectionQuality, SpellCostModifier, SpellEffectKind, StaticAbilityDef,
    TargetingDef, TriggeredAbilityDef, ZoneCardFilter,
};
use crate::{AbilityId, AbilityPresentation, CardFaceId, CardProgram, IdentifiedAbility, ModeId};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// One printed mode of a modal spell. Its effects resolve in authored order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModeDef {
    /// Stable authored identity. Positional mode indices remain command-batch coordinates only.
    pub mode_id: ModeId,
    /// External Oracle-line mapping, or an explicit decision to use the deterministic fallback.
    pub presentation: AbilityPresentation,
    /// Additional cost inseparably linked to choosing this mode (CR 700.2h / Spree). Stable
    /// authored identities are resolved to per-command coordinates only when legal actions are
    /// published.
    #[serde(default)]
    pub linked_cast_cost: Option<CastCostOptionRef>,
    /// How much of the owning [`ModalDef::mode_budget`] each choice of this mode uses: the number
    /// of {P} symbols printed before it. Not a cost (CR 700.2i); zero without a budget.
    #[serde(default, skip_serializing_if = "budget_cost_is_unused")]
    pub budget_cost: u32,
    /// Data-driven effects for this mode, resolved from this mode's own target group.
    #[serde(default)]
    pub effects: Vec<SpellEffectKind>,
    /// Authored result-bearing resolution body for this exact mode. Mutually exclusive with
    /// `effects`. If any sibling mode in the owning modal set has a program, every sibling must
    /// have an authored program; mixed authored/legacy mode sets are rejected at registry load.
    /// All-legacy mode sets continue through ordinary effect-list dispatch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<CardProgram>,
    #[serde(default)]
    pub targeting: Option<TargetingDef>,
}

fn budget_cost_is_unused(cost: &u32) -> bool {
    *cost == 0
}

/// How long "choose one that hasn't been chosen" remembers the modes one ability has had chosen.
///
/// The memory belongs to that ability of that object (CR 400.7), whoever chose the mode: a new
/// object starts with none, and a change of control keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModeMemory {
    /// "that hasn't been chosen this turn": Monument to Endurance, The Vision.
    ThisTurn,
    /// "that hasn't been chosen": Demonic Pact, Three Bowls of Porridge.
    ThisObject,
}

/// The choose-N definition of a modal ability (CR 700.2).
///
/// `min_modes` and `max_modes` are the printed bounds. `mode_limit` lowers the maximum from game
/// state, and `mode_budget` caps the total of the chosen modes' `budget_cost`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModalDef {
    pub min_modes: u32,
    pub max_modes: u32,
    /// A maximum read from game state as the modes are chosen, never above `max_modes`: while a
    /// spell is cast (CR 601.2b) or as a triggered ability is put on the stack (CR 603.3c). A
    /// threshold is `Conditional` ("Choose one. If there are eight or more permanent cards in your
    /// graveyard as you cast this spell, choose one or more instead": Wail of the Forgotten), and
    /// "choose up to X" is `Count` (Bumi, King of Three Trials).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode_limit: Option<Amount>,
    /// "Choose up to five {P} worth of modes" (the Season cycle): the most the chosen modes'
    /// `budget_cost` may total. Modal spells only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode_budget: Option<u32>,
    /// "You may choose the same mode more than once" (CR 700.2d): the Season cycle, Mystic
    /// Confluence. Each choice has its own targets. Modal spells only.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub repeatable_modes: bool,
    #[serde(default)]
    pub all_modes_cast_cost: Option<CastCostOptionRef>,
    /// "Choose one that hasn't been chosen": a mode this ability already had chosen can't be chosen
    /// again. Triggered and activated abilities that choose exactly one mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unchosen_modes: Option<ModeMemory>,
    /// Modes in printed order. Without `repeatable_modes` each may be chosen at most once.
    #[serde(default)]
    pub modes: Vec<ModeDef>,
}

impl ModalDef {
    pub fn mode_by_id(&self, mode_id: &ModeId) -> Option<&ModeDef> {
        self.modes.iter().find(|mode| mode.mode_id == *mode_id)
    }

    pub fn mode_index(&self, mode_id: &ModeId) -> Option<usize> {
        self.modes.iter().position(|mode| mode.mode_id == *mode_id)
    }

    pub(crate) fn validate(&self, context: EffectContext) -> Result<(), String> {
        self.validate_inner(context, false)
    }

    /// Only the activated-ability validator may call this after its owner shape gates pass.
    pub(crate) fn validate_for_activated_modal_owner(&self) -> Result<(), String> {
        self.validate_inner(EffectContext::Ability, true)
    }

    fn validate_allowance(&self, context: EffectContext) -> Result<(), String> {
        if context != EffectContext::Spell && (self.mode_budget.is_some() || self.repeatable_modes)
        {
            return Err("mode budgets and repeatable modes are valid only on modal spells".into());
        }
        if self.repeatable_modes
            && (self.all_modes_cast_cost.is_some()
                || self
                    .modes
                    .iter()
                    .any(|mode| mode.linked_cast_cost.is_some()))
        {
            return Err("repeatable modes cannot be linked to cast costs".into());
        }
        match self.mode_budget {
            None if self.modes.iter().any(|mode| mode.budget_cost != 0) => {
                return Err("a mode's budget_cost requires the modal's mode_budget".into());
            }
            Some(budget) => {
                if self
                    .modes
                    .iter()
                    .any(|mode| mode.budget_cost == 0 || mode.budget_cost > budget)
                {
                    return Err(
                        "with a mode_budget, every mode needs a budget_cost from 1 to the budget"
                            .into(),
                    );
                }
                // The cheapest choice a player can make within the budget.
                let mut costs = self
                    .modes
                    .iter()
                    .map(|mode| mode.budget_cost)
                    .collect::<Vec<_>>();
                costs.sort_unstable();
                let cheapest = if self.repeatable_modes {
                    costs[0].saturating_mul(self.max_modes)
                } else {
                    costs.iter().take(self.max_modes as usize).sum()
                };
                if cheapest > budget {
                    return Err("max_modes can never be reached within the mode_budget".into());
                }
            }
            None => {}
        }
        if let Some(limit) = &self.mode_limit {
            // The limit is read before targets, costs or results exist, like an activation
            // restriction: from the source and public game state only.
            match limit {
                Amount::Conditional { condition, .. } => condition.validate_unbound(),
                Amount::Count(count) => GameCondition::Quantity {
                    count: count.clone(),
                    min: Some(1),
                    max: None,
                }
                .validate_unbound(),
                _ => Err("it must be a Conditional or Count amount".into()),
            }
            .map_err(|reason| format!("mode_limit: {reason}"))?;
        }
        Ok(())
    }

    fn validate_inner(
        &self,
        context: EffectContext,
        allow_activated_modal_mode_effect: bool,
    ) -> Result<(), String> {
        if self.max_modes == 0
            || self.max_modes < self.min_modes
            || self.modes.is_empty()
            || (!self.repeatable_modes && self.max_modes as usize > self.modes.len())
        {
            return Err(format!(
                "modal definition requires min_modes <= max_modes, 1 <= max_modes and, unless modes are repeatable, max_modes <= mode count (got {}..={} with {} modes)",
                self.min_modes,
                self.max_modes,
                self.modes.len()
            ));
        }
        self.validate_allowance(context)?;
        if self.unchosen_modes.is_some() {
            if context != EffectContext::Ability {
                return Err("unchosen_modes is valid only on an ability".into());
            }
            if self.min_modes != 1 || self.max_modes != 1 || self.mode_limit.is_some() {
                return Err("unchosen_modes requires choosing exactly one mode".into());
            }
        }
        let mut mode_ids = HashSet::new();
        for mode in &self.modes {
            mode.mode_id.validate()?;
            mode.presentation.validate()?;
            if !mode_ids.insert(&mode.mode_id) {
                return Err(format!("duplicate mode id '{}'", mode.mode_id));
            }
            if mode.effects.is_empty() == mode.program.is_none() {
                return Err(format!(
                    "modal mode '{}' requires exactly one of effects or program",
                    mode.mode_id
                ));
            }
            for effect in &mode.effects {
                effect.validate_capability_frame("modal ability or spell modes")?;
            }
            if mode.program.is_none() {
                for effect in &mode.effects {
                    if allow_activated_modal_mode_effect {
                        effect.validate_activated_modal_mode_effect()?;
                    } else if context == EffectContext::Spell {
                        effect.validate_direct_spell_effect()?;
                    } else {
                        effect.validate(context)?;
                    }
                }
                SpellEffectKind::validate_distribution_owner(
                    &mode.effects,
                    mode.targeting.as_ref(),
                    context == EffectContext::Spell,
                )?;
                SpellEffectKind::validate_list(&mode.effects)?;
                TargetingDef::validate_optional(mode.targeting.as_ref(), &mode.effects)?;
            }
        }
        Ok(())
    }
}

/// Physical card layout (CR 709/710/712/716/721/723). Drives how many faces a card has and how each
/// face becomes castable. `Normal` is the overwhelming majority — one face, authored flat.
/// The multi-face variants author [`RawCardDefinition::faces`] explicitly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Layout {
    /// One face, authored with the flat [`RawCardDefinition`] fields.
    #[default]
    Normal,
    /// CR 709: two halves printed side by side, each independently castable (Fire // Ice).
    Split,
    /// CR 709.5: two doors printed side by side. Either door may be cast; on the battlefield
    /// only unlocked doors contribute their characteristics and abilities.
    Room,
    /// CR 712 modal DFC: either face castable from hand; the back is a real card.
    ModalDfc,
    /// CR 712 transforming DFC: front cast, transforms in place to the back (werewolves, Delver).
    Transform,
    /// CR 716: cast the adventure (spell) half, then later the creature half from exile.
    Adventure,
    /// CR 721: cast either the normal permanent characteristics or the inset instant/sorcery
    /// characteristics; a resolving Omen is shuffled into its owner's library.
    Omen,
    /// CR 723: only the base face is castable; preparing creates an inset-face copy in exile.
    Preparation,
    /// CR 710: one card, two states stacked on one face (older Kamigawa flip cards).
    Flip,
}

/// Static abilities whose effects define an object's characteristics in every zone (CR 604.3).
/// Keep these separate from ordinary battlefield static abilities: copy and face selection copy
/// the authored value, while the characteristics evaluator applies its effect in the appropriate
/// layer. Chitinous Graspling and Firdoch Core exercise Changeling on creature and noncreature
/// Kindred faces respectively.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CharacteristicDefiningAbility {
    /// CR 702.73: this object is every creature type in every zone.
    Changeling,
    /// CR 702.114: this object is colorless in every zone. Its colored mana symbols still
    /// contribute to color identity under CR 903.4.
    Devoid,
    /// CR 604.3 / 903.4: the object is defined as one or more colors in every zone. Transguild
    /// Courier uses this CDA; Sphinx of the Guildpact instead uses a color indicator. This
    /// contributes defined colors to the object's layer-5 characteristics and Commander identity.
    DefinesColors { colors: Vec<Color> },
    /// CR 208.2a / 604.3 / 613.4a: define one or both P/T components from a live public count in
    /// every zone. Battlefield counts use pre-layer-7 derived characteristics, current keywords
    /// included (Dauthi Warlord); graveyard card counts read derived graveyard characteristics,
    /// but never graveyard power or toughness, which a CDA could define in terms of itself.
    /// Lumbering Worldwagon defines only power; Zendikar Incarnate defines both power and
    /// toughness.
    CountScaledPowerToughness {
        count: CountExpression,
        power_per_match: i32,
        toughness_per_match: i32,
    },
}

impl CharacteristicDefiningAbility {
    pub(crate) fn validate(&self) -> Result<(), String> {
        match self {
            Self::Changeling => Ok(()),
            Self::Devoid => Ok(()),
            Self::DefinesColors { colors } => {
                if colors.is_empty() {
                    return Err("color-defining ability must define at least one color".into());
                }
                let mut unique = Vec::new();
                for color in colors {
                    if unique.contains(color) {
                        return Err("color-defining ability cannot repeat a color".into());
                    }
                    unique.push(*color);
                }
                Ok(())
            }
            Self::CountScaledPowerToughness {
                count,
                power_per_match,
                toughness_per_match,
            } => {
                if *power_per_match == 0 && *toughness_per_match == 0 {
                    return Err(
                        "count-defined P/T requires a nonzero power or toughness multiplier".into(),
                    );
                }
                count.validate_static_count(
                    crate::primitives::StaticReadConsumer::CharacteristicDefining,
                )
            }
        }
    }
}

/// A static ability with its stable identity, presentation, and optional "as long as" condition.
///
/// CR 604.1 / 611.3a: the condition gates whether the static ability's effect applies and is
/// reevaluated continuously. Only layer-free statics take it (see
/// [`StaticAbilityDef::accepts_ability_condition`]); layer-dependent conditions stay on their
/// variants so the layer pipeline evaluates them in CR 613.8 dependency order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentifiedStaticAbility {
    pub ability_id: AbilityId,
    pub presentation: AbilityPresentation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<GameCondition>,
    pub definition: StaticAbilityDef,
}

impl IdentifiedStaticAbility {
    pub fn fallback(
        ability_id: impl Into<String>,
        definition: StaticAbilityDef,
    ) -> Result<Self, String> {
        Ok(Self {
            ability_id: AbilityId::new(ability_id)?,
            presentation: AbilityPresentation::Fallback,
            condition: None,
            definition,
        })
    }

    pub(crate) fn validate_metadata(&self) -> Result<(), String> {
        self.ability_id.validate()?;
        self.presentation.validate()
    }
}

impl PartialEq<StaticAbilityDef> for IdentifiedStaticAbility {
    fn eq(&self, other: &StaticAbilityDef) -> bool {
        self.definition == *other
    }
}

pub type IdentifiedCharacteristicDefiningAbility = IdentifiedAbility<CharacteristicDefiningAbility>;

/// One printed Class level bar and the ability section it unlocks (CR 716.2).
///
/// The level-up ability is an ordinary activated ability whose resolution changes the source's
/// Class-level designation. The remaining abilities become active while that same permanent is
/// at this level or higher. These are copiable printed text; the permanent's current level is
/// stored separately in game state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassLevelBar {
    pub level: u32,
    pub level_ability: ActivatedAbilityDef,
    #[serde(default)]
    pub activated_abilities: Vec<ActivatedAbilityDef>,
    #[serde(default)]
    pub triggered_abilities: Vec<TriggeredAbilityDef>,
    #[serde(default)]
    pub static_abilities: Vec<IdentifiedStaticAbility>,
}

/// Current CR 205.3m creature-type vocabulary. Changeling queries this shared rules vocabulary
/// instead of expanding every card definition into a hundreds-entry subtype snapshot.
pub const CREATURE_TYPES: &[&str] = &[
    "Advisor",
    "Aetherborn",
    "Alien",
    "Ally",
    "Angel",
    "Antelope",
    "Ape",
    "Archer",
    "Archon",
    "Armadillo",
    "Army",
    "Artificer",
    "Assassin",
    "Assembly-Worker",
    "Astartes",
    "Atog",
    "Aurochs",
    "Avatar",
    "Azra",
    "Badger",
    "Balloon",
    "Barbarian",
    "Bard",
    "Basilisk",
    "Bat",
    "Bear",
    "Beast",
    "Beaver",
    "Beeble",
    "Beholder",
    "Berserker",
    "Bird",
    "Bison",
    "Blinkmoth",
    "Boar",
    "Bringer",
    "Brushwagg",
    "Camarid",
    "Camel",
    "Capybara",
    "Caribou",
    "Carrier",
    "Cat",
    "Centaur",
    "Child",
    "Chimera",
    "Citizen",
    "Cleric",
    "Clown",
    "Cockatrice",
    "Construct",
    "Coward",
    "Coyote",
    "Crab",
    "Crocodile",
    "C’tan",
    "Custodes",
    "Cyberman",
    "Cyclops",
    "Dalek",
    "Dauthi",
    "Demigod",
    "Demon",
    "Deserter",
    "Detective",
    "Devil",
    "Dinosaur",
    "Djinn",
    "Doctor",
    "Dog",
    "Dragon",
    "Drake",
    "Dreadnought",
    "Drix",
    "Drone",
    "Druid",
    "Dryad",
    "Dwarf",
    "Echidna",
    "Efreet",
    "Egg",
    "Elder",
    "Eldrazi",
    "Elemental",
    "Elephant",
    "Elf",
    "Elk",
    "Employee",
    "Eternal",
    "Eye",
    "Faerie",
    "Ferret",
    "Fish",
    "Flagbearer",
    "Fox",
    "Fractal",
    "Frog",
    "Fungus",
    "Gamer",
    "Gamma",
    "Gargoyle",
    "Germ",
    "Giant",
    "Giraffe",
    "Gith",
    "Glimmer",
    "Gnoll",
    "Gnome",
    "Goat",
    "Goblin",
    "God",
    "Golem",
    "Gorgon",
    "Graveborn",
    "Gremlin",
    "Griffin",
    "Guest",
    "Hag",
    "Halfling",
    "Hamster",
    "Harpy",
    "Hedgehog",
    "Hellion",
    "Hero",
    "Hippo",
    "Hippogriff",
    "Homarid",
    "Homunculus",
    "Horror",
    "Horse",
    "Human",
    "Hydra",
    "Hyena",
    "Illusion",
    "Imp",
    "Incarnation",
    "Inhuman",
    "Inkling",
    "Inquisitor",
    "Insect",
    "Jackal",
    "Jellyfish",
    "Juggernaut",
    "Kangaroo",
    "Kavu",
    "Kirin",
    "Kithkin",
    "Knight",
    "Kobold",
    "Kor",
    "Kraken",
    "Kree",
    "Lamia",
    "Lammasu",
    "Leech",
    "Lemur",
    "Leviathan",
    "Lhurgoyf",
    "Licid",
    "Lizard",
    "Llama",
    "Lobster",
    "Manticore",
    "Masticore",
    "Mercenary",
    "Merfolk",
    "Metathran",
    "Minion",
    "Minotaur",
    "Mite",
    "Mole",
    "Monger",
    "Mongoose",
    "Monk",
    "Monkey",
    "Moogle",
    "Moonfolk",
    "Mount",
    "Mouse",
    "Mutant",
    "Myr",
    "Mystic",
    "Nautilus",
    "Necron",
    "Nephilim",
    "Nightmare",
    "Nightstalker",
    "Ninja",
    "Noble",
    "Noggle",
    "Nomad",
    "Nymph",
    "Octopus",
    "Ogre",
    "Ooze",
    "Orb",
    "Orc",
    "Orgg",
    "Otter",
    "Ouphe",
    "Ox",
    "Oyster",
    "Pangolin",
    "Peasant",
    "Pegasus",
    "Pentavite",
    "Performer",
    "Pest",
    "Phelddagrif",
    "Phoenix",
    "Phyrexian",
    "Pilot",
    "Pincher",
    "Pirate",
    "Plant",
    "Platypus",
    "Porcupine",
    "Possum",
    "Praetor",
    "Primarch",
    "Prism",
    "Processor",
    "Qu",
    "Rabbit",
    "Raccoon",
    "Ranger",
    "Rat",
    "Rebel",
    "Reflection",
    "Rhino",
    "Rigger",
    "Robot",
    "Rogue",
    "Sable",
    "Salamander",
    "Samurai",
    "Sand",
    "Saproling",
    "Satyr",
    "Scarecrow",
    "Scientist",
    "Scion",
    "Scorpion",
    "Scout",
    "Sculpture",
    "Seal",
    "Serf",
    "Serpent",
    "Servo",
    "Shade",
    "Shaman",
    "Shapeshifter",
    "Shark",
    "Sheep",
    "Shi’ar",
    "Siren",
    "Skeleton",
    "Skrull",
    "Skunk",
    "Slith",
    "Sliver",
    "Sloth",
    "Slug",
    "Snail",
    "Snake",
    "Soldier",
    "Soltari",
    "Sorcerer",
    "Spawn",
    "Specter",
    "Spellshaper",
    "Sphinx",
    "Spider",
    "Spike",
    "Spirit",
    "Splinter",
    "Sponge",
    "Spy",
    "Squid",
    "Squirrel",
    "Starfish",
    "Surrakar",
    "Survivor",
    "Symbiote",
    "Synth",
    "Tentacle",
    "Tetravite",
    "Thalakos",
    "Thopter",
    "Thrull",
    "Tiefling",
    "Time Lord",
    "Toy",
    "Treefolk",
    "Trilobite",
    "Triskelavite",
    "Troll",
    "Turtle",
    "Tyranid",
    "Unicorn",
    "Utrom",
    "Vampire",
    "Varmint",
    "Vedalken",
    "Villain",
    "Volver",
    "Wall",
    "Walrus",
    "Warlock",
    "Warrior",
    "Weasel",
    "Weird",
    "Werewolf",
    "Whale",
    "Wizard",
    "Wolf",
    "Wolverine",
    "Wombat",
    "Worm",
    "Wraith",
    "Wurm",
    "Yeti",
    "Zombie",
    "Zubera",
];

/// Whether `subtype` is one of the current CR 205.3m creature types.
pub fn is_creature_type(subtype: &str) -> bool {
    CREATURE_TYPES.contains(&subtype)
}

/// An activated ability a copy keeps from the permanent that became it, under the identity it was
/// printed with. Likeness Looter keeps its copy ability.
#[derive(Debug, Clone, Serialize)]
pub struct RetainedActivatedAbility {
    pub definition: crate::AbilityDefinitionId,
    pub ability: ActivatedAbilityDef,
}

/// A triggered ability a copy effect added to a copy (CR 707.9a), under the identity of the card
/// face whose effect added it. Choreographed Sparks adds an end-step sacrifice.
#[derive(Debug, Clone, Serialize)]
pub struct AddedTriggeredAbility {
    pub definition: crate::AbilityDefinitionId,
    pub ability: TriggeredAbilityDef,
}

/// One face of a card (CR 712.4: a card has the characteristics of its current face only) — the
/// single home for every per-card characteristic. The whole-card fields (`id`, `name`, and
/// `layout`) live on [`CardDefinition`].
///
/// A `Normal` card has exactly one of these, built at registry load from the flat authoring
/// fields; multi-face layouts author theirs directly.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardFace {
    pub face_id: CardFaceId,
    pub name: String,
    /// Scryfall brace syntax, copied verbatim from this face's `card_faces[i].mana_cost`.
    #[serde(default)]
    pub mana_cost: ManaCost,
    /// CR 702.160 / 718.2a: the secondary cost and power/toughness used when this face is cast
    /// as a prototyped spell. Types, abilities, and all other face characteristics remain shared.
    #[serde(default)]
    pub prototype: Option<PrototypeCharacteristics>,
    /// CR 702.34: optional cost to cast this face from its owner's graveyard.
    #[serde(default)]
    pub flashback_cost: Option<ManaCost>,
    /// CR 702.180: alternative cost to cast this face from its owner's graveyard.
    #[serde(default)]
    pub harmonize_cost: Option<ManaCost>,
    /// CR 702.187b: alternative cost to cast this face from its owner's graveyard during the turn
    /// that player discarded it (Electro's Bolt, Spider-Islanders).
    #[serde(default)]
    pub mayhem_cost: Option<ManaCost>,
    /// CR 702.185: hand-only alternative cost (Knight Luminary, Weftblade Enhancer).
    #[serde(default)]
    pub warp_cost: Option<ManaCost>,
    /// CR 702.190: hand-only alternative cost during the controller's declare-blockers step.
    #[serde(default)]
    pub sneak_cost: Option<ManaCost>,
    /// CR 118.9: "you may [pay this] rather than pay this spell's mana cost" printed on the card
    /// itself: Fury of the Horde, and freerunning (CR 702.173; Overpowering Attack).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative_cost: Option<crate::primitives::PrintedAlternativeCost>,
    /// CR 702.81a: the card may be cast from its owner's graveyard by discarding a land card as an
    /// additional cost (Waves of Aggression).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retrace: bool,
    /// CR 702.168: the cost to turn this permanent face up while it is face down. The same
    /// keyword lets the card be cast face down for {3} as a 2/2 creature with ward {2}
    /// (CR 702.168a-b). Dog Walker and Branch of Vitu-Ghazi (a land) both carry one.
    #[serde(default)]
    pub disguise_cost: Option<ManaCost>,
    /// "Disguise {5}{R}. This cost is reduced by {1} for each ..." (Fugitive Codebreaker): generic
    /// mana taken off the disguise cost only, counted as the permanent is turned face up. The
    /// {3} paid to cast the card face down is a different cost and is not reduced.
    #[serde(default)]
    pub disguise_cost_reduction: Option<crate::primitives::Amount>,
    /// CR 702.170a: the cost of the Plot special action, which exiles this card from its
    /// owner's hand as a plotted card (Djinn of Fool's Fall, Stagecoach Security).
    #[serde(default)]
    pub plot_cost: Option<ManaCost>,
    /// Mandatory nonmana costs paid in addition to this face's mana cost (CR 118.8).
    #[serde(default)]
    pub additional_costs: Vec<AdditionalCost>,
    /// Announced optional/alternative cast-time payments such as kicker and behold.
    #[serde(default)]
    pub cast_cost_groups: Vec<CastCostGroupDef>,
    /// Public conditions frozen at successful cast completion (CR 601.2i, 608.2i).
    /// Faerie Fencing and Steer Clear share this automatic, nonpayment vocabulary.
    #[serde(default)]
    pub cast_conditions: Vec<GameCondition>,
    /// CR 601.3c: this normally sorcery-speed face may be announced at instant timing only when the
    /// named cast-cost option is selected: paying {2} more (Harbinger of the Tides) or beholding a
    /// Dragon (Molten Exhale). At sorcery timing the option stays optional.
    #[serde(default)]
    pub instant_speed_cast_cost: Option<CastCostReceiptCondition>,
    /// CR 601.3: "Cast this spell only [when]". Checked as the player begins to cast it, by every
    /// kind of cast, on top of its ordinary timing (Illusionist's Gambit).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast_only_if: Option<GameCondition>,
    /// Face-authored adjustments used to determine this spell's total cost (CR 601.2f).
    #[serde(default)]
    pub cost_modifiers: Vec<SpellCostModifier>,
    /// Card types followed by subtypes (e.g. `["Creature", "Bear"]`). Single source of truth for
    /// the type flags below — see [`CardFace::derive_type_flags`].
    #[serde(default)]
    pub types: Vec<String>,
    /// Supertypes (e.g. `["Legendary"]`). Source of truth for [`Self::is_legendary`].
    #[serde(default)]
    pub supertypes: Vec<String>,
    /// Printed power/toughness (CR 208.1). Signed because a few cards print a negative value
    /// (Char-Rumbler -1/3, Spinal Parasite -1/-1); layer 7 carries the signed base (CR 613.4).
    #[serde(default)]
    pub power: Option<i32>,
    #[serde(default)]
    pub toughness: Option<i32>,
    /// Printed starting loyalty for a planeswalker face (CR 306.5b).
    #[serde(default)]
    pub loyalty: Option<u32>,
    /// Printed defense for a battle face (CR 310.4b).
    #[serde(default)]
    pub defense: Option<u32>,
    /// Data-driven spell effects resolved in order from the same target list
    /// (see [`SpellEffectKind`]). RON: `spell_effect: [DamageTarget(...), Draw(count: 1)]`.
    #[serde(default)]
    pub spell_effect: Vec<SpellEffectKind>,
    /// Typed ordered resolution program for effects that need explicit suspension-safe result
    /// bindings. Mutually exclusive with the other spell resolution owners at registry load.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spell_program: Option<crate::CardProgram>,
    #[serde(default)]
    pub targeting: Option<TargetingDef>,
    /// Modal data-driven spell effects. Mutually exclusive with `spell_effect`; selected modes
    /// resolve in printed order. Legacy `custom_effect` values are rejected during registry load.
    #[serde(default)]
    pub modal_spell: Option<ModalDef>,
    /// Legacy custom-resolution marker retained so imported card data remains detectable and the
    /// registry can report its key. The registry rejects every `Some(key)` before admission; new
    /// card behavior belongs in `spell_program`, `modal_spell`, or typed `spell_effect` primitives.
    #[serde(default)]
    pub custom_effect: Option<String>,
    /// Static keyword abilities (Flying, Reach, Intimidate, …). Omit for keywordless faces.
    #[serde(default)]
    pub keywords: Vec<Keyword>,
    /// Stack-active keyword abilities such as storm. These are not permanent characteristics and
    /// are evaluated when a cast commits.
    #[serde(default)]
    pub spell_keywords: Vec<crate::SpellKeyword>,
    /// Parameterized protection abilities printed on this face.
    #[serde(default)]
    pub protections: Vec<ProtectionQuality>,
    /// Parameterized landwalk abilities. Other combat restrictions use SelfCombatRestriction.
    #[serde(default)]
    pub evasions: Vec<Evasion>,
    /// Activated abilities (cost + effect pairs). Omit or leave empty for faces with none.
    #[serde(default)]
    pub activated_abilities: Vec<ActivatedAbilityDef>,
    /// Activated abilities a copy effect gave this face beside the copied ones: "except it has
    /// this ability" (CR 707.9a). Copiable like the rest of the face; never authored in card RON.
    #[serde(skip_deserializing, skip_serializing_if = "Vec::is_empty")]
    pub retained_activated_abilities: Vec<RetainedActivatedAbility>,
    /// Triggered abilities (trigger condition + effect pairs). Omit or leave empty for faces
    /// with none.
    #[serde(default)]
    pub triggered_abilities: Vec<TriggeredAbilityDef>,
    /// Triggered abilities a copy effect gave this face beside the copied ones (CR 707.9a).
    /// Copiable like the rest of the face; never authored in card RON.
    #[serde(skip_deserializing, skip_serializing_if = "Vec::is_empty")]
    pub added_triggered_abilities: Vec<AddedTriggeredAbility>,
    /// Static abilities (CR 604): anthems and lords (Glorious Anthem, Crusade, Bad Moon). Omit or
    /// leave empty for faces with none. Emitted as a continuous effect on ETB, drained at LTB.
    #[serde(default)]
    pub static_abilities: Vec<IdentifiedStaticAbility>,
    /// CR 716: Class level-up bars and their newly active ability sections. The bars are printed
    /// copiable text; current Class level is a separate noncopiable permanent designation.
    #[serde(default)]
    pub class_level_bars: Vec<ClassLevelBar>,
    /// Characteristic-defining abilities operate in every zone and feed their own CR 613 layer.
    #[serde(default)]
    pub characteristic_defining_abilities: Vec<IdentifiedCharacteristicDefiningAbility>,
    /// CR 105.2: an authored color indicator printed to the left of the type line.
    #[serde(default)]
    pub color_indicator: Option<Vec<Color>>,
    /// Explicit colors for a face synthesized from a
    /// [`TokenDefinition`](crate::token_def::TokenDefinition) (CR 111.4: a token's color comes from
    /// the creating effect, not a mana cost). `None` for printed faces, whose colors derive from
    /// `mana_cost` — see [`Self::colors`]. Never authored in card RON.
    #[serde(skip)]
    pub colors_override: Option<Vec<Color>>,
    // Type/supertype flags: derived from `types`/`supertypes` at registry load
    // ([`Self::derive_type_flags`]), never authored in RON (`#[serde(skip)]`). They are
    // a denormalized convenience the engine reads directly; the strings are authoritative.
    #[serde(skip)]
    pub is_land: bool,
    #[serde(skip)]
    pub is_creature: bool,
    #[serde(skip)]
    pub is_instant: bool,
    #[serde(skip)]
    pub is_sorcery: bool,
    #[serde(skip)]
    pub is_artifact: bool,
    #[serde(skip)]
    pub is_enchantment: bool,
    #[serde(skip)]
    pub is_legendary: bool,
    /// CR 303.4: true when "Aura" appears in the subtype list. Auras must enchant a permanent when
    /// they enter the battlefield; they die if their enchanted permanent leaves (SBA CR 704.5m).
    #[serde(skip)]
    pub is_aura: bool,
}

/// The inset characteristics printed beneath a prototype card's rules text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrototypeCharacteristics {
    pub mana_cost: ManaCost,
    pub power: i32,
    pub toughness: i32,
}

impl CardFace {
    /// CR 702.192a: Paradigm is two spell abilities that follow the spell's other instructions, so
    /// they resolve as two more entries of its effect list.
    fn append_paradigm_instructions(&mut self) -> Result<(), String> {
        if !self.spell_keywords.contains(&crate::SpellKeyword::Paradigm) {
            return Ok(());
        }
        if self.spell_effect.is_empty()
            || self.spell_program.is_some()
            || self.modal_spell.is_some()
            || self
                .spell_effect
                .contains(&SpellEffectKind::ExileResolvingSpell)
        {
            return Err(
                "Paradigm requires a plain spell_effect list and exiles the spell itself".into(),
            );
        }
        self.spell_effect.extend([
            SpellEffectKind::EstablishParadigm,
            SpellEffectKind::ExileResolvingSpell,
        ]);
        Ok(())
    }

    /// Populate the `#[serde(skip)]` type/supertype flags from `types`/`supertypes`, the single
    /// source of truth. Called once per face at registry load. Idempotent.
    pub fn derive_type_flags(&mut self) {
        fn has(list: &[String], t: &str) -> bool {
            list.iter().any(|x| x == t)
        }
        self.is_creature = has(&self.types, "Creature");
        self.is_instant = has(&self.types, "Instant");
        self.is_sorcery = has(&self.types, "Sorcery");
        self.is_artifact = has(&self.types, "Artifact");
        self.is_enchantment = has(&self.types, "Enchantment");
        self.is_land = has(&self.types, "Land");
        self.is_legendary = has(&self.supertypes, "Legendary");
        self.is_aura = has(&self.types, "Aura");

        // Printed loyalty, defense, and ordinary Saga lore are intrinsic entry replacements. Materializing them in
        // the shared static-ability vocabulary makes copy effects and replacement ordering use
        // the same pipeline as every authored enters-with-counters ability (CR 122.6/614.12).
        let saga_lore =
            (has(&self.types, "Saga") && !self.keywords.contains(&Keyword::ReadAhead)).then_some(1);
        for (counter, amount) in [
            (CounterKind::Loyalty, self.loyalty),
            (CounterKind::Defense, self.defense),
            (CounterKind::Lore, saga_lore),
        ] {
            let Some(amount) = amount else {
                continue;
            };
            let already_materialized = self.static_abilities.iter().any(|ability| {
                matches!(
                    &ability.definition,
                    StaticAbilityDef::EntersWithCounters {
                        affected: EntersWithCountersAffected::Self_,
                        counter: existing,
                        amount: Amount::Fixed(existing_amount),
                        cast_cost_condition: None,
                        ..
                    } if *existing == counter && *existing_amount == amount
                )
            });
            if !already_materialized {
                self.static_abilities.push(IdentifiedStaticAbility {
                    ability_id: AbilityId::new(match counter {
                        CounterKind::Loyalty => "intrinsic_loyalty",
                        CounterKind::Defense => "intrinsic_defense",
                        CounterKind::Lore => "intrinsic_saga_lore",
                        _ => unreachable!("only printed entry counters are materialized here"),
                    })
                    .expect("intrinsic identity is canonical"),
                    presentation: AbilityPresentation::Fallback,
                    condition: None,
                    definition: StaticAbilityDef::EntersWithCounters {
                        affected: EntersWithCountersAffected::Self_,
                        counter,
                        amount: Amount::Fixed(amount),
                        also: Vec::new(),
                        cast_cost_condition: None,
                    },
                });
            }
        }
    }

    /// True for permanent faces (CR 110.4): resolves to the battlefield, not the graveyard.
    /// With validated data this is exactly "not instant, not sorcery" (land/creature/artifact/
    /// enchantment are the only other types in the schema).
    pub fn is_permanent(&self) -> bool {
        !self.is_instant && !self.is_sorcery
    }

    /// This face's colors, derived from its mana cost (CR 202.2a), or the explicit
    /// [`colors_override`](Self::colors_override) for token faces (CR 111.4). A face is colorless
    /// when its mana cost carries no color symbols (lands, `{0}`, generic-only costs), or when it
    /// has Devoid (CR 702.114).
    pub fn colors(&self) -> Vec<Color> {
        if let Some(colors) = self
            .characteristic_defining_abilities
            .iter()
            .find_map(|ability| match &ability.definition {
                CharacteristicDefiningAbility::Devoid => Some(Vec::new()),
                CharacteristicDefiningAbility::DefinesColors { colors } => Some(colors.clone()),
                _ => None,
            })
        {
            return colors;
        }
        match &self.colors_override {
            Some(colors) => colors.clone(),
            None => self
                .color_indicator
                .clone()
                .unwrap_or_else(|| self.mana_cost.colors()),
        }
    }

    /// CR 702.160 / 718.2a: return this face's Prototype characteristics while preserving its
    /// types, abilities, and rules text. A prototyped face's color follows its inset mana cost.
    pub fn prototyped_face(&self) -> Option<Self> {
        let prototype = self.prototype.as_ref()?;
        let mut face = self.clone();
        face.mana_cost = prototype.mana_cost.clone();
        face.power = Some(prototype.power);
        face.toughness = Some(prototype.toughness);
        face.color_indicator = None;
        face.colors_override = None;
        Some(face)
    }

    /// CR 903.4: collect every colored mana symbol in this face's printed costs and supported
    /// rules-text costs, plus its color indicator and colors defined by a CDA. This is a separate
    /// query from `colors()`: a color indicator sets the face's colors, while color identity also
    /// retains colored symbols in the mana cost and rules text.
    pub fn color_identity(&self) -> Vec<Color> {
        let mut collected = Vec::new();
        push_mana_cost_colors(&mut collected, &self.mana_cost);
        if let Some(prototype) = &self.prototype {
            push_mana_cost_colors(&mut collected, &prototype.mana_cost);
        }
        for cost in [
            &self.flashback_cost,
            &self.harmonize_cost,
            &self.mayhem_cost,
            &self.warp_cost,
            &self.sneak_cost,
            &self.disguise_cost,
            &self.plot_cost,
        ]
        .into_iter()
        .flatten()
        {
            push_mana_cost_colors(&mut collected, cost);
        }
        if let Some(alternative) = &self.alternative_cost {
            push_mana_cost_colors(&mut collected, &alternative.mana_cost);
        }
        if let Some(indicator) = &self.color_indicator {
            collected.extend(indicator.iter().copied());
        }
        // CR 305.6: a land with a basic land type has "{T}: Add [symbol]" whether or not its
        // text box prints it. Breeding Pool authors that ability and Hedge Maze leaves it to the
        // engine's derivation; identity must not depend on which (pinned Scryfall agrees).
        if self.types.iter().any(|card_type| card_type == "Land") {
            for land_type in crate::BasicLandType::ALL {
                if self.types.iter().any(|value| value == land_type.as_str()) {
                    push_mana_output_colors(&mut collected, &[land_type.mana()]);
                }
            }
        }
        for cda in &self.characteristic_defining_abilities {
            if let CharacteristicDefiningAbility::DefinesColors { colors } = &cda.definition {
                collected.extend(colors.iter().copied());
            }
        }
        for group in &self.cast_cost_groups {
            for option in &group.options {
                if let CastCostOptionDef::Mana { cost, .. }
                | CastCostOptionDef::Waterbend { cost, .. } = option
                {
                    push_mana_cost_colors(&mut collected, cost);
                }
            }
        }
        for ability in &self.activated_abilities {
            push_activated_ability_mana_colors(&mut collected, ability);
        }
        for ability in &self.triggered_abilities {
            push_triggered_ability_mana_colors(&mut collected, ability);
        }
        for ability in &self.static_abilities {
            match &ability.definition {
                StaticAbilityDef::Madness { cost }
                | StaticAbilityDef::ControllerSpellAlternativeCost { cost, .. }
                | StaticAbilityDef::SpellManaReduction { mana: cost, .. } => {
                    push_mana_cost_colors(&mut collected, cost);
                }
                definition => {
                    let (activated, triggered) = definition.granted_abilities();
                    for nested in activated {
                        push_activated_ability_mana_colors(&mut collected, nested);
                    }
                    for nested in triggered {
                        push_triggered_ability_mana_colors(&mut collected, nested);
                    }
                }
            }
        }
        push_resolution_mana_colors(
            &mut collected,
            &self.spell_effect,
            self.spell_program.as_ref(),
            self.modal_spell.as_ref(),
        );

        // Keep a canonical order so equivalent identities hash and serialize identically.
        [
            Color::White,
            Color::Blue,
            Color::Black,
            Color::Red,
            Color::Green,
        ]
        .into_iter()
        .filter(|color| collected.contains(color))
        .collect()
    }

    /// True if this face's types satisfy a [`PermanentTypeFilter`] (ETB-watcher triggers like
    /// Soul Warden / landfall / constellation). Reads the derived type flags.
    pub fn is_permanent_type(&self, filter: PermanentTypeFilter) -> bool {
        match filter {
            PermanentTypeFilter::Creature => self.is_creature,
            PermanentTypeFilter::Artifact => self.is_artifact,
            PermanentTypeFilter::Enchantment => self.is_enchantment,
            PermanentTypeFilter::Land => self.is_land,
            PermanentTypeFilter::Planeswalker => {
                self.types.iter().any(|value| value == "Planeswalker")
            }
            PermanentTypeFilter::Battle => self.types.iter().any(|value| value == "Battle"),
        }
    }

    /// Whether this face has the card type selected by `filter`. Stack objects use the face that
    /// was cast; cards in other zones first select their applicable face set through
    /// [`CardDefinition::matches_card_type_outside_stack`].
    pub fn matches_card_type(&self, filter: CardTypeFilter) -> bool {
        match filter {
            CardTypeFilter::BasicLand => {
                self.is_land && self.supertypes.iter().any(|value| value == "Basic")
            }
            CardTypeFilter::Land => self.is_land,
            CardTypeFilter::Enchantment => self.is_enchantment,
            CardTypeFilter::Instant => self.is_instant,
            CardTypeFilter::Sorcery => self.is_sorcery,
            CardTypeFilter::InstantOrSorcery => self.is_instant || self.is_sorcery,
            CardTypeFilter::Creature => self.is_creature,
            CardTypeFilter::Artifact => self.is_artifact,
            CardTypeFilter::Planeswalker => self.types.iter().any(|value| value == "Planeswalker"),
            CardTypeFilter::Battle => self.types.iter().any(|value| value == "Battle"),
            CardTypeFilter::Nonland => !self.is_land,
            CardTypeFilter::NonlandPermanent => !self.is_land && self.is_permanent(),
            CardTypeFilter::Noncreature => !self.is_creature,
        }
    }

    /// Whether this face has `subtype`, including Changeling's every-creature-type CDA.
    pub fn has_subtype(&self, subtype: &str) -> bool {
        self.types.iter().any(|value| value == subtype)
            || (is_creature_type(subtype)
                && self
                    .characteristic_defining_abilities
                    .iter()
                    .any(|ability| {
                        matches!(
                            &ability.definition,
                            CharacteristicDefiningAbility::Changeling
                        )
                    }))
    }
}

/// The card types a card or permanent can have (CR 300.1).
pub const CARD_TYPES: [&str; 9] = [
    "Artifact",
    "Battle",
    "Creature",
    "Enchantment",
    "Instant",
    "Kindred",
    "Land",
    "Planeswalker",
    "Sorcery",
];

/// A physical card's printed characteristics outside the battlefield and stack, for
/// registry-level matching where no game object exists. In-game cards use the engine's derived
/// characteristics instead, which also apply characteristic-defining abilities (CR 604.3).
pub struct PrintedOutsideStack<'a>(pub &'a CardDefinition);

impl crate::primitives::ZoneCardCharacteristics for PrintedOutsideStack<'_> {
    fn has_name(&self, name: &str) -> bool {
        self.0.has_name_outside_stack(name)
    }

    fn matches_card_type(&self, filter: CardTypeFilter) -> bool {
        self.0.matches_card_type_outside_stack(filter)
    }

    fn colors(&self) -> Vec<Color> {
        self.0.colors_outside_stack()
    }

    fn mana_value(&self) -> u32 {
        self.0.mana_value_outside_stack()
    }

    fn has_subtype(&self, subtype: &str) -> bool {
        self.0.has_subtype_outside_stack(subtype)
    }

    fn has_supertype(&self, supertype: &str) -> bool {
        self.0.has_supertype_outside_stack(supertype)
    }
}

/// A read-only view of one face. Kept as a named alias because the engine reads faces constantly
/// ("the face that is up") and the name documents that intent at call sites.
pub type FaceRef<'a> = &'a CardFace;

/// The authored RON shape of a card, deserialized as-is and immediately converted to a
/// [`CardDefinition`] by [`Self::into_definition`]. Only registry load and the read-only
/// authoring tools see it.
///
/// Single-face cards are authored flat (no `faces:` wrapper) — this is the schema the ~870
/// hand-authored and generated files use, and it is deliberately unchanged.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawCardDefinition {
    pub id: String,
    /// The whole-card Oracle name. For multi-face cards this is the `//` name
    /// (e.g. `"Fire // Ice"`) that `cards.xml` stores and decks reference; the slug invariant
    /// (`id == slugify(name)`) keys off it. Per-face names live in [`CardFace::name`].
    pub name: String,
    /// External Oracle identity pin, required only where [`Self::name`] alone does not select
    /// one external game record. See [`crate::OracleId`].
    #[serde(default)]
    pub oracle_id: Option<crate::OracleId>,
    /// Stable identity for the flat face of a normal-layout card.
    #[serde(default)]
    pub face_id: CardFaceId,
    /// Physical layout (CR 709/710/712/715). `Normal` (default) is authored flat; every other
    /// layout authors [`Self::faces`].
    #[serde(default)]
    pub layout: Layout,
    /// The card's faces, authored only for multi-face layouts (`faces.len() == 2` for split/MDFC/
    /// transform/adventure/flip). Empty for `Normal`, whose lone face is the flat fields below.
    #[serde(default)]
    pub faces: Vec<CardFace>,
    // ---- Flat single-face authoring fields; mirror [`CardFace`] one-for-one. ----
    /// Scryfall brace syntax, copied verbatim (e.g. `"{1}{R}"`, `""` for lands). See [`ManaCost`].
    #[serde(default)]
    pub mana_cost: ManaCost,
    #[serde(default)]
    pub prototype: Option<PrototypeCharacteristics>,
    /// CR 702.34: optional cost to cast this face from its owner's graveyard.
    #[serde(default)]
    pub flashback_cost: Option<ManaCost>,
    /// CR 702.180: alternative cost to cast this face from its owner's graveyard.
    #[serde(default)]
    pub harmonize_cost: Option<ManaCost>,
    /// CR 702.187: alternative cost to cast this face the turn its owner discarded it.
    #[serde(default)]
    pub mayhem_cost: Option<ManaCost>,
    #[serde(default)]
    pub warp_cost: Option<ManaCost>,
    #[serde(default)]
    pub sneak_cost: Option<ManaCost>,
    #[serde(default)]
    pub alternative_cost: Option<crate::primitives::PrintedAlternativeCost>,
    #[serde(default)]
    pub retrace: bool,
    #[serde(default)]
    pub disguise_cost: Option<ManaCost>,
    #[serde(default)]
    pub disguise_cost_reduction: Option<crate::primitives::Amount>,
    #[serde(default)]
    pub plot_cost: Option<ManaCost>,
    #[serde(default)]
    pub additional_costs: Vec<AdditionalCost>,
    #[serde(default)]
    pub cast_cost_groups: Vec<CastCostGroupDef>,
    #[serde(default)]
    pub cast_conditions: Vec<GameCondition>,
    #[serde(default)]
    pub instant_speed_cast_cost: Option<CastCostReceiptCondition>,
    #[serde(default)]
    pub cost_modifiers: Vec<SpellCostModifier>,
    #[serde(default)]
    pub types: Vec<String>,
    #[serde(default)]
    pub supertypes: Vec<String>,
    #[serde(default)]
    pub power: Option<i32>,
    #[serde(default)]
    pub toughness: Option<i32>,
    #[serde(default)]
    pub loyalty: Option<u32>,
    #[serde(default)]
    pub defense: Option<u32>,
    #[serde(default)]
    pub spell_effect: Vec<SpellEffectKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spell_program: Option<crate::CardProgram>,
    #[serde(default)]
    pub targeting: Option<TargetingDef>,
    #[serde(default)]
    pub cast_only_if: Option<GameCondition>,
    #[serde(default)]
    pub modal_spell: Option<ModalDef>,
    #[serde(default)]
    pub custom_effect: Option<String>,
    #[serde(default)]
    pub keywords: Vec<Keyword>,
    #[serde(default)]
    pub spell_keywords: Vec<crate::SpellKeyword>,
    #[serde(default)]
    pub protections: Vec<ProtectionQuality>,
    #[serde(default)]
    pub evasions: Vec<Evasion>,
    #[serde(default)]
    pub activated_abilities: Vec<ActivatedAbilityDef>,
    #[serde(default)]
    pub triggered_abilities: Vec<TriggeredAbilityDef>,
    #[serde(default)]
    pub static_abilities: Vec<IdentifiedStaticAbility>,
    #[serde(default)]
    pub class_level_bars: Vec<ClassLevelBar>,
    #[serde(default)]
    pub characteristic_defining_abilities: Vec<IdentifiedCharacteristicDefiningAbility>,
    #[serde(default)]
    pub color_indicator: Option<Vec<Color>>,
    /// The engine has only the characteristics needed to declare this card as a Commander;
    /// rules behavior is intentionally unavailable until its card implementation is complete.
    #[serde(default)]
    pub commander_setup_only: bool,
}

impl RawCardDefinition {
    /// Normalize authored RON into the runtime shape: a `Normal` card's flat fields become
    /// `faces[0]`, a multi-face card keeps its authored faces. Returns the reason string for an
    /// authoring mistake the schema itself cannot express (registry load turns it into
    /// `RegistryError::InvalidCard`).
    pub fn into_definition(self) -> Result<CardDefinition, String> {
        if let Some(oracle_id) = &self.oracle_id {
            oracle_id.validate()?;
        }
        let multiface_layout = self.layout != Layout::Normal;
        if multiface_layout && self.faces.is_empty() {
            return Err(format!(
                "layout {:?} requires an authored `faces` list",
                self.layout
            ));
        }
        if !multiface_layout && !self.faces.is_empty() {
            return Err("`faces` authored on a Normal-layout card (set an explicit layout)".into());
        }
        if self.layout == Layout::Room {
            if self.faces.len() != 2 {
                return Err("Room layout requires exactly two doors".into());
            }
            if self.faces[0].types != self.faces[1].types
                || self.faces[0].supertypes != self.faces[1].supertypes
            {
                return Err("Room doors must have a shared type line".into());
            }
        }
        let mut faces = if self.faces.is_empty() {
            vec![CardFace {
                face_id: self.face_id,
                name: self.name.clone(),
                mana_cost: self.mana_cost,
                prototype: self.prototype,
                flashback_cost: self.flashback_cost,
                harmonize_cost: self.harmonize_cost,
                mayhem_cost: self.mayhem_cost,
                warp_cost: self.warp_cost,
                sneak_cost: self.sneak_cost,
                alternative_cost: self.alternative_cost,
                retrace: self.retrace,
                cast_only_if: self.cast_only_if,
                disguise_cost: self.disguise_cost,
                disguise_cost_reduction: self.disguise_cost_reduction,
                plot_cost: self.plot_cost,
                additional_costs: self.additional_costs,
                cast_cost_groups: self.cast_cost_groups,
                cast_conditions: self.cast_conditions,
                instant_speed_cast_cost: self.instant_speed_cast_cost,
                cost_modifiers: self.cost_modifiers,
                types: self.types,
                supertypes: self.supertypes,
                power: self.power,
                toughness: self.toughness,
                loyalty: self.loyalty,
                defense: self.defense,
                spell_effect: self.spell_effect,
                spell_program: self.spell_program,
                targeting: self.targeting,
                modal_spell: self.modal_spell,
                custom_effect: self.custom_effect,
                keywords: self.keywords,
                spell_keywords: self.spell_keywords,
                protections: self.protections,
                evasions: self.evasions,
                activated_abilities: self.activated_abilities,
                triggered_abilities: self.triggered_abilities,
                static_abilities: self.static_abilities,
                class_level_bars: self.class_level_bars,
                characteristic_defining_abilities: self.characteristic_defining_abilities,
                color_indicator: self.color_indicator,
                ..Default::default()
            }]
        } else {
            self.faces
        };
        for face in &mut faces {
            face.append_paradigm_instructions()?;
        }
        Ok(CardDefinition {
            id: self.id,
            name: self.name,
            oracle_id: self.oracle_id,
            layout: self.layout,
            faces,
            commander_setup_only: self.commander_setup_only,
        })
    }
}

/// The runtime rules identity of a card: whole-card fields plus its faces (CR 712.4). Every
/// characteristic — cost, types, P/T, effects, abilities — is read from a face, never from here.
#[derive(Debug, Clone, Default)]
pub struct CardDefinition {
    pub id: String,
    /// The whole-card Oracle name. For multi-face cards this is the `//` name
    /// (e.g. `"Fire // Ice"`) that `cards.xml` stores and decks reference; the slug invariant
    /// (`id == slugify(name)`) keys off it. Per-face names live in [`CardFace::name`].
    pub name: String,
    /// The pinned external Oracle identity, when the name is shared by another game record.
    pub oracle_id: Option<crate::OracleId>,
    /// Physical layout (CR 709/710/712/715).
    pub layout: Layout,
    /// Only usable as a declared Commander for identity/setup. Reject from mainboards until the
    /// card has a complete rules implementation.
    pub commander_setup_only: bool,
    /// The card's faces in printed order, always non-empty: one for `Normal`, two for
    /// split/MDFC/transform/adventure/flip.
    pub faces: Vec<CardFace>,
}

impl CardDefinition {
    /// CR 903.4: color identity uses every face of the physical card, not just its current face.
    /// The returned colors come only from engine-owned card data, never a client declaration.
    pub fn color_identity(&self) -> Vec<Color> {
        let mut collected = Vec::new();
        for face in &self.faces {
            collected.extend(face.color_identity());
        }
        [
            Color::White,
            Color::Blue,
            Color::Black,
            Color::Red,
            Color::Green,
        ]
        .into_iter()
        .filter(|color| collected.contains(color))
        .collect()
    }

    /// Accepted physical-card names for deck input and display-database coverage. A preparation
    /// inset remains available as a rules name, but is not an alias for the physical card:
    /// Infirmary Healer's inset shares its name with the independently printed Stream of Life.
    pub fn deck_input_names(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.name.as_str()).chain(
            self.faces
                .iter()
                .enumerate()
                .filter(|(index, face)| {
                    face.name != self.name && (self.layout != Layout::Preparation || *index == 0)
                })
                .map(|(_, face)| face.name.as_str()),
        )
    }

    /// Display-database identity for `face_index`. Cockatrice stores transform, flip, and MDFC
    /// faces as separate entries, while split, Adventure, and Omen cards retain the whole-card entry.
    pub fn face_display_name(&self, face_index: usize) -> Option<&str> {
        let face = self.face(face_index)?;
        Some(match self.layout {
            Layout::Transform | Layout::Flip | Layout::ModalDfc => face.name.as_str(),
            Layout::Normal
            | Layout::Split
            | Layout::Room
            | Layout::Adventure
            | Layout::Omen
            | Layout::Preparation => self.name.as_str(),
        })
    }

    /// Populate every face's derived type/supertype flags. Called once per card at registry
    /// load; the flags are never authored in RON. Idempotent.
    pub(crate) fn derive_type_flags(&mut self) {
        for face in &mut self.faces {
            face.derive_type_flags();
        }
    }

    /// Number of faces (CR 712.4). `1` for a `Normal` card.
    pub fn face_count(&self) -> usize {
        self.faces.len()
    }

    /// A view of face `index`, or `None` if out of range. The engine casts and reads
    /// characteristics through this so split/MDFC/transform need no per-call-site branching.
    pub fn face(&self, index: usize) -> Option<FaceRef<'_>> {
        self.faces.get(index)
    }

    /// The primary face (front face / face 0). Always present — every card has at least one face.
    pub fn primary_face(&self) -> FaceRef<'_> {
        self.faces.first().expect("every card has a face 0")
    }

    /// Iterate every face in printed order (length [`Self::face_count`]).
    pub fn faces_iter(&self) -> impl Iterator<Item = FaceRef<'_>> {
        self.faces.iter()
    }

    /// CR 709.5: synthesize the battlefield characteristics of a Room from its unlocked
    /// designations. The shared type line remains even with no unlocked doors; every other
    /// characteristic and ability is contributed only by an unlocked door. This is deliberately
    /// an owned, on-demand view so runtime state never caches derived Oracle characteristics.
    pub fn room_permanent_face(&self, unlocked: &[usize]) -> Option<CardFace> {
        if self.layout != Layout::Room {
            return None;
        }
        Self::synthesize_room_permanent_face(&self.faces, unlocked)
    }

    /// The copy-layer form of [`Self::room_permanent_face`]. A copied Room retains its two
    /// copiable door definitions even though its physical registry card has another layout.
    pub fn synthesize_room_permanent_face(
        faces: &[CardFace],
        unlocked: &[usize],
    ) -> Option<CardFace> {
        if faces.len() != 2 {
            return None;
        }

        let mut result = CardFace {
            types: faces[0].types.clone(),
            supertypes: faces[0].supertypes.clone(),
            ..CardFace::default()
        };
        let mut names = Vec::new();
        for index in unlocked.iter().copied() {
            let door = faces.get(index)?;
            names.push(door.name.clone());
            result.mana_cost.pips.extend(door.mana_cost.pips.clone());
            result
                .additional_costs
                .extend(door.additional_costs.clone());
            result
                .cast_cost_groups
                .extend(door.cast_cost_groups.clone());
            result.instant_speed_cast_cost = result
                .instant_speed_cast_cost
                .or_else(|| door.instant_speed_cast_cost.clone());
            result.cost_modifiers.extend(door.cost_modifiers.clone());
            result.spell_effect.extend(door.spell_effect.clone());
            result.keywords.extend(door.keywords.clone());
            result.protections.extend(door.protections.clone());
            result.evasions.extend(door.evasions.clone());
            result
                .activated_abilities
                .extend(door.activated_abilities.clone());
            result
                .triggered_abilities
                .extend(door.triggered_abilities.clone());
            result
                .static_abilities
                .extend(door.static_abilities.clone());
            for ability in &door.characteristic_defining_abilities {
                if !result
                    .characteristic_defining_abilities
                    .iter()
                    .any(|existing| existing.ability_id == ability.ability_id)
                {
                    result
                        .characteristic_defining_abilities
                        .push(ability.clone());
                }
            }
            if let Some(indicator) = &door.color_indicator {
                let combined = result.color_indicator.get_or_insert_with(Vec::new);
                for color in indicator {
                    if !combined.contains(color) {
                        combined.push(*color);
                    }
                }
            }
        }
        result.name = names.join(" // ");
        result.derive_type_flags();
        Some(result)
    }

    /// True if this card has more than one face (any non-`Normal` layout).
    pub fn is_multiface(&self) -> bool {
        self.faces.len() > 1
    }

    /// Printed predicates shared by library searches, hand-reveal costs, and graveyard targets.
    /// Callers own zone membership, targetability, and object identity. This deliberately does
    /// not evaluate battlefield/stack characteristics or an object's last visible face.
    pub fn matches_zone_card_filter(&self, filter: &ZoneCardFilter) -> bool {
        filter.matches_card(&PrintedOutsideStack(self), self)
    }

    /// Match a proposed cast/play face against a printed nonbattlefield-zone filter. Unlike
    /// [`Self::matches_zone_card_filter`], this does not combine or front-face-collapse a
    /// multiface card: library permission is checked against the face the player chose.
    pub fn matches_zone_card_filter_for_face(
        &self,
        face_index: usize,
        filter: &ZoneCardFilter,
    ) -> bool {
        if let Some(branches) = &filter.any_of {
            return branches
                .iter()
                .any(|branch| self.matches_zone_card_filter_for_face(face_index, branch));
        }
        let Some(face) = self.face(face_index) else {
            return false;
        };
        filter
            .exact_name
            .as_deref()
            .is_none_or(|name| face.name == name)
            && filter
                .card_type
                .is_none_or(|kind| face.matches_card_type(kind))
            && !filter
                .excluded_card_types
                .iter()
                .any(|kind| face.matches_card_type(*kind))
            && filter.color_leaves_match(&face.colors())
            && filter
                .min_mana_value
                .is_none_or(|min| face.mana_cost.mana_value() >= min)
            && filter
                .max_mana_value
                .is_none_or(|max| face.mana_cost.mana_value() <= max)
            && filter
                .required_subtypes
                .iter()
                .all(|subtype| face.has_subtype(subtype))
            && !filter
                .excluded_subtypes
                .iter()
                .any(|subtype| face.has_subtype(subtype))
            && filter
                .required_supertypes
                .iter()
                .all(|supertype| face.supertypes.iter().any(|value| value == supertype))
            && filter
                .has_adventure
                .is_none_or(|required| (self.layout == Layout::Adventure) == required)
            && (!filter.has_warp || face.warp_cost.is_some())
            && filter.printed_power.is_none_or(|comparison| {
                face.power
                    .is_some_and(|power| comparison.matches_signed(i64::from(power)))
            })
    }

    /// Whether this physical card matches `filter` in a zone other than the battlefield or stack.
    /// Split cards combine both halves (CR 709.4). Flip, double-faced, and adventurer cards use
    /// only their normal/front characteristics there (CR 710.2, 712.8a, 715.4).
    pub fn matches_card_type_outside_stack(&self, filter: CardTypeFilter) -> bool {
        if !matches!(self.layout, Layout::Split | Layout::Room) {
            return self.primary_face().matches_card_type(filter);
        }

        match filter {
            CardTypeFilter::Nonland => self.faces_iter().all(|face| !face.is_land),
            CardTypeFilter::NonlandPermanent => {
                self.faces_iter().all(|face| !face.is_land)
                    && self.faces_iter().any(|face| face.is_permanent())
            }
            CardTypeFilter::Noncreature => self.faces_iter().all(|face| !face.is_creature),
            _ => self.faces_iter().any(|face| face.matches_card_type(filter)),
        }
    }

    /// The card types this physical card has outside the battlefield and stack. Split cards
    /// combine both halves; other multiface layouts use only their normal/front face.
    pub fn card_types_outside_stack(&self) -> Vec<&str> {
        CARD_TYPES
            .into_iter()
            .filter(|card_type| {
                if matches!(self.layout, Layout::Split | Layout::Room) {
                    self.faces_iter()
                        .any(|face| face.types.iter().any(|value| value == card_type))
                } else {
                    self.primary_face()
                        .types
                        .iter()
                        .any(|value| value == card_type)
                }
            })
            .collect()
    }

    /// The physical card's mana value outside the stack. Split cards and Rooms use the sum of
    /// both halves/doors (CR 202.3d); other multiface layouts use only their front face.
    pub fn mana_value_outside_stack(&self) -> u32 {
        if matches!(self.layout, Layout::Split | Layout::Room) {
            self.faces_iter()
                .map(|face| face.mana_cost.mana_value())
                .sum()
        } else {
            self.primary_face().mana_cost.mana_value()
        }
    }

    /// The physical card's mana cost outside the stack: both halves of a split card or Room
    /// combined (CR 709.4b), otherwise the front face's.
    pub fn mana_cost_outside_stack(&self) -> ManaCost {
        let mut cost = self.primary_face().mana_cost.clone();
        if matches!(self.layout, Layout::Split | Layout::Room) {
            for face in self.faces_iter().skip(1) {
                cost.pips.extend(face.mana_cost.pips.iter().cloned());
            }
        }
        cost
    }

    /// Whether this physical card has `name` in a zone other than the battlefield or stack.
    /// Split cards have both half names there (CR 709.4); flip, double-faced, and adventurer cards
    /// use only their normal/front face (CR 710.2, 712.8a, 715.4).
    pub fn has_name_outside_stack(&self, name: &str) -> bool {
        if matches!(self.layout, Layout::Split | Layout::Room) {
            self.faces_iter().any(|face| face.name == name)
        } else {
            self.primary_face().name == name
        }
    }

    /// Names an object has in zones other than the battlefield or stack. Split cards and Rooms
    /// use both face names (CR 709.4, 709.5); transform, MDFC, Adventure, and other layouts use
    /// only their front/normal face (CR 710.2, 712.8a, 715.4). Consumers that compare multiple
    /// cards, such as Eerie Ultimatum and Gifts Ungiven, need the complete per-card name set.
    pub fn names_outside_stack(&self) -> Vec<&str> {
        if matches!(self.layout, Layout::Split | Layout::Room) {
            self.faces.iter().map(|face| face.name.as_str()).collect()
        } else {
            vec![self.primary_face().name.as_str()]
        }
    }

    /// Whether this physical card has `subtype` outside the battlefield and stack. Split cards
    /// combine both halves; other multiface layouts use only their normal/front face.
    pub fn has_subtype_outside_stack(&self, subtype: &str) -> bool {
        if matches!(self.layout, Layout::Split | Layout::Room) {
            self.faces_iter().any(|face| face.has_subtype(subtype))
        } else {
            self.primary_face().has_subtype(subtype)
        }
    }

    /// Whether this physical card has warp (CR 702.185a) outside the battlefield and stack. Split
    /// cards combine both halves; other multiface layouts use only their normal/front face.
    pub fn has_warp_outside_stack(&self) -> bool {
        if matches!(self.layout, Layout::Split | Layout::Room) {
            self.faces_iter().any(|face| face.warp_cost.is_some())
        } else {
            self.primary_face().warp_cost.is_some()
        }
    }

    /// The physical card's colors outside the stack. Split cards and Rooms combine both
    /// halves (CR 709.4); other multiface layouts use their front or normal face.
    pub fn colors_outside_stack(&self) -> Vec<Color> {
        if matches!(self.layout, Layout::Split | Layout::Room) {
            let mut colors = Vec::new();
            for color in self.faces_iter().flat_map(CardFace::colors) {
                if !colors.contains(&color) {
                    colors.push(color);
                }
            }
            colors
        } else {
            self.primary_face().colors()
        }
    }

    /// Whether this physical card has `supertype` outside the battlefield and stack. Split and
    /// Room cards combine both halves there; other multiface layouts use their normal face.
    pub fn has_supertype_outside_stack(&self, supertype: &str) -> bool {
        if matches!(self.layout, Layout::Split | Layout::Room) {
            self.faces_iter()
                .any(|face| face.supertypes.iter().any(|value| value == supertype))
        } else {
            self.primary_face()
                .supertypes
                .iter()
                .any(|value| value == supertype)
        }
    }

    /// Whether `face_index` is a face the player may choose while playing this card from hand.
    /// Split cards, modal DFCs, Adventures, and Omens expose both authored spell/land choices there;
    /// transforming DFCs and flip cards expose only their front/top face. This is a layout rule,
    /// independent of timing, costs, targets, and whether the chosen face is a spell or land.
    pub fn face_available_from_hand(&self, face_index: usize) -> bool {
        match self.layout {
            Layout::Normal | Layout::Transform | Layout::Flip | Layout::Preparation => {
                face_index == 0
            }
            Layout::Split | Layout::Room | Layout::ModalDfc | Layout::Adventure | Layout::Omen => {
                face_index < self.face_count()
            }
        }
    }
}

fn push_mana_cost_colors(collected: &mut Vec<Color>, cost: &ManaCost) {
    collected.extend(cost.colors());
}

fn push_activated_ability_mana_colors(collected: &mut Vec<Color>, ability: &ActivatedAbilityDef) {
    for cost in &ability.costs {
        if let AbilityCost::Mana(cost) | AbilityCost::Waterbend(cost) = cost {
            push_mana_cost_colors(collected, cost);
        }
    }
    push_resolution_mana_colors(
        collected,
        &ability.effect,
        ability.program.as_ref(),
        ability.modal.as_ref(),
    );
}

fn push_triggered_ability_mana_colors(collected: &mut Vec<Color>, ability: &TriggeredAbilityDef) {
    push_resolution_mana_colors(
        collected,
        &ability.effect,
        ability.program.as_ref(),
        ability.modal.as_ref(),
    );
}

/// Every resolution body an ability or spell can author: the legacy effect list, an authored
/// program, and modal modes. Each is mutually exclusive in practice; visiting all of them keeps
/// identity independent of which authoring path a card uses.
fn push_resolution_mana_colors(
    collected: &mut Vec<Color>,
    effects: &[SpellEffectKind],
    program: Option<&CardProgram>,
    modal: Option<&ModalDef>,
) {
    for effect in effects {
        push_effect_mana_colors(collected, effect);
    }
    if let Some(program) = program {
        push_program_block_mana_colors(collected, &program.body);
    }
    for mode in modal.iter().flat_map(|modal| &modal.modes) {
        for effect in &mode.effects {
            push_effect_mana_colors(collected, effect);
        }
    }
}

/// Program instructions perform ordinary effects, and a resolution choice may carry a printed
/// payment such as Koya, Death from Above's "you may pay {3}{B}".
fn push_program_block_mana_colors(
    collected: &mut Vec<Color>,
    block: &crate::primitives::AuthoredBlock,
) {
    use crate::primitives::InstructionKind;
    for instruction in &block.steps {
        match &instruction.kind {
            InstructionKind::Perform(effect) => push_effect_mana_colors(collected, effect),
            InstructionKind::If { yes, no, .. } | InstructionKind::IfResult { yes, no, .. } => {
                push_program_block_mana_colors(collected, yes);
                push_program_block_mana_colors(collected, no);
            }
            InstructionKind::Choose {
                branches,
                otherwise,
                ..
            } => {
                for branch in branches {
                    push_resolution_cost_colors(collected, &branch.cost);
                    push_program_block_mana_colors(collected, &branch.body);
                }
                push_program_block_mana_colors(collected, otherwise);
            }
            InstructionKind::ImportCastPayment
            | InstructionKind::DrawCountChoice { .. }
            | InstructionKind::Endure { .. } => {}
        }
    }
}

fn push_resolution_cost_colors(
    collected: &mut Vec<Color>,
    cost: &crate::primitives::ResolutionCost,
) {
    use crate::primitives::ResolutionCost;
    if let ResolutionCost::Mana(cost) | ResolutionCost::Waterbend(cost) = cost {
        push_mana_cost_colors(collected, cost);
    }
}

/// CR 903.4: only printed mana symbols count. [`crate::ManaChoice`] separates them from the
/// enumerated options of a generated color choice ("two mana of any one color"), which print none.
fn push_mana_output_colors(collected: &mut Vec<Color>, options: &[crate::ManaAmount]) {
    for choice in crate::ManaChoice::read(options) {
        collected.extend(choice.printed_colors());
    }
}

/// Visit the mana costs represented by the typed Oracle-text tree. Presentation strings are
/// deliberately excluded: color identity is a rules characteristic, not a display parse.
fn push_effect_mana_colors(collected: &mut Vec<Color>, effect: &SpellEffectKind) {
    match effect {
        SpellEffectKind::ProduceMana {
            options,
            conditional,
            ..
        } => {
            push_mana_output_colors(collected, options);
            if let Some(conditional) = conditional {
                push_mana_output_colors(collected, &conditional.options);
            }
        }
        SpellEffectKind::ProduceManaForEach { options, .. } => {
            push_mana_output_colors(collected, options);
        }
        SpellEffectKind::ProduceSplitManaFromRemovedStorageCounters {
            first_color,
            second_color,
        } => {
            collected.extend([*first_color, *second_color]);
        }
        SpellEffectKind::AddMana { amount, .. } => {
            push_mana_output_colors(collected, std::slice::from_ref(amount));
        }
        SpellEffectKind::AddChosenMana { options, .. } => {
            push_mana_output_colors(collected, options);
        }
        // CR 702.189a / 903.4c: firebending's `{R}` is reminder text, not a printed symbol.
        SpellEffectKind::Firebending { .. } => {}
        SpellEffectKind::Conditional { effect, .. }
        | SpellEffectKind::ConditionalCastCost { effect, .. } => {
            push_effect_mana_colors(collected, effect);
        }
        SpellEffectKind::MayBehold { if_beheld, .. } => {
            for effect in if_beheld {
                push_effect_mana_colors(collected, effect);
            }
        }
        SpellEffectKind::CreateReflexiveTrigger { ability, .. } => {
            for effect in &ability.effect {
                push_effect_mana_colors(collected, effect);
            }
        }
        SpellEffectKind::GrantTriggeredAbility { ability, .. }
        | SpellEffectKind::CreateTriggeredEmblem { ability, .. }
        | SpellEffectKind::CreateDelayedTrigger { ability, .. }
        | SpellEffectKind::CreateRepeatingDelayedTrigger { ability, .. }
        | SpellEffectKind::CreateWatchedCombatDamageDrawUntilNextTurn { ability, .. } => {
            push_triggered_ability_mana_colors(collected, ability);
        }
        SpellEffectKind::ApplyPermanentModifier {
            modifier: crate::primitives::ResolvingPermanentModifier::GrantActivatedAbility(ability),
            ..
        } => push_activated_ability_mana_colors(collected, ability),
        SpellEffectKind::CounterTriggeringStackObjectUnlessPays { cost } => {
            push_resolution_cost_colors(collected, cost);
        }
        SpellEffectKind::ExileWithOwnerCastPermission {
            alternative_cost, ..
        } => push_mana_cost_colors(collected, alternative_cost),
        SpellEffectKind::CastMadness { cost } => push_mana_cost_colors(collected, cost),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::{Cohort, CohortAggregate};
    use crate::AbilitySourceZone;
    use crate::PowerComparison;

    fn face(types: &[&str]) -> CardFace {
        let mut face = CardFace {
            types: types.iter().map(|value| (*value).to_owned()).collect(),
            ..CardFace::default()
        };
        face.derive_type_flags();
        face
    }

    fn definition(layout: Layout, faces: Vec<CardFace>) -> CardDefinition {
        CardDefinition {
            id: "test_card".to_owned(),
            name: "Test Card".to_owned(),
            oracle_id: None,
            layout,
            faces,
            commander_setup_only: false,
        }
    }

    #[test]
    fn devoid_sets_colorless_without_erasing_mana_cost_color_identity() {
        let devoid: CharacteristicDefiningAbility =
            ron::from_str("Devoid").expect("Devoid is a characteristic-defining ability");
        let mut face = face(&["Creature"]);
        face.mana_cost = ManaCost::parse("{U}").unwrap();
        face.characteristic_defining_abilities =
            vec![IdentifiedAbility::fallback("devoid", devoid).unwrap()];

        assert!(face.colors().is_empty());
        assert_eq!(face.color_identity(), vec![Color::Blue]);
    }

    #[test]
    fn commander_color_identity_uses_all_faces_symbols_indicators_and_color_cdas() {
        let mut front = face(&["Legendary", "Creature"]);
        front.mana_cost = ManaCost::parse("{G}").unwrap();
        front.color_indicator = Some(vec![Color::Red]);
        front.characteristic_defining_abilities = vec![IdentifiedAbility {
            ability_id: AbilityId::new("defines_colors").unwrap(),
            presentation: AbilityPresentation::Fallback,
            definition: CharacteristicDefiningAbility::DefinesColors {
                colors: vec![Color::Blue],
            },
        }];
        front.activated_abilities = vec![ActivatedAbilityDef {
            keyword: None,
            intrinsic_land_mana: false,
            ability_id: AbilityId::new("black_mana_cost").unwrap(),
            presentation: AbilityPresentation::Fallback,
            source_zone: AbilitySourceZone::Battlefield,
            costs: vec![crate::AbilityCost::Mana(ManaCost::parse("{B}").unwrap())],
            cost_modifiers: Vec::new(),
            effect: vec![SpellEffectKind::None],
            program: None,
            modal: None,
            targeting: None,
            timing: Default::default(),
            conditions: Vec::new(),
            activation_limit: None,
        }];
        let mut back = face(&["Creature"]);
        back.mana_cost = ManaCost::parse("{W}").unwrap();

        let card = definition(Layout::Transform, vec![front, back]);
        assert_eq!(
            card.color_identity(),
            vec![
                Color::White,
                Color::Blue,
                Color::Black,
                Color::Red,
                Color::Green
            ]
        );
    }

    #[test]
    fn negative_printed_power_and_toughness_parse_as_signed_values() {
        // CR 208.1: Char-Rumbler prints -1/3 and Spinal Parasite -1/-1.
        let raw: RawCardDefinition = ron::from_str(
            r#"(id: "spinal_fixture", name: "Spinal Fixture", mana_cost: "{1}", types: ["Artifact", "Creature"], power: Some(-1), toughness: Some(-1))"#,
        )
        .expect("a negative printed body parses");
        let definition = raw.into_definition().expect("normal card definition");
        let face = definition.primary_face();
        assert_eq!((face.power, face.toughness), (Some(-1), Some(-1)));
    }

    #[test]
    fn printed_power_filters_compare_the_signed_printed_value() {
        assert!(!PowerComparison::AtLeast(0).matches_signed(-1));
        assert!(PowerComparison::AtMost(0).matches_signed(-1));
        assert!(PowerComparison::AtLeast(0).matches_signed(0));
    }

    #[test]
    fn prototype_inset_is_authored_on_the_face_and_contributes_to_color_identity() {
        let raw: RawCardDefinition = ron::from_str(
            r#"(id: "skitterbeam_battalion", name: "Skitterbeam Battalion", mana_cost: "{9}", types: ["Artifact", "Creature", "Construct"], power: Some(4), toughness: Some(4), prototype: Some((mana_cost: "{3}{R}{R}", power: 2, toughness: 2)))"#,
        )
        .expect("prototype card data should parse");
        let definition = raw.into_definition().expect("normal card definition");
        let prototype = definition
            .primary_face()
            .prototype
            .as_ref()
            .expect("prototype inset");

        assert_eq!(prototype.mana_cost, ManaCost::parse("{3}{R}{R}").unwrap());
        assert_eq!((prototype.power, prototype.toughness), (2, 2));
        assert_eq!(definition.color_identity(), vec![Color::Red]);
    }

    #[test]
    fn commander_color_identity_finds_colored_costs_nested_in_rules_effects() {
        let mut only_blue_text = face(&["Instant"]);
        only_blue_text.mana_cost = ManaCost::parse("{2}").unwrap();
        only_blue_text.spell_effect = vec![SpellEffectKind::Conditional {
            condition: GameCondition::Void,
            effect: Box::new(SpellEffectKind::CastMadness {
                cost: ManaCost::parse("{G/U}").unwrap(),
            }),
        }];

        assert_eq!(
            definition(Layout::Normal, vec![only_blue_text]).color_identity(),
            vec![Color::Blue, Color::Green]
        );
    }

    #[test]
    fn commander_color_identity_visits_abilities_nested_in_static_modifiers() {
        let mut face = face(&["Enchantment"]);
        face.mana_cost = ManaCost::parse("{3}").unwrap();
        let nested_ability = ActivatedAbilityDef {
            keyword: None,
            intrinsic_land_mana: false,
            ability_id: AbilityId::new("nested_ability").unwrap(),
            presentation: AbilityPresentation::Fallback,
            source_zone: AbilitySourceZone::Battlefield,
            costs: vec![AbilityCost::Mana(ManaCost::parse("{B}").unwrap())],
            cost_modifiers: Vec::new(),
            effect: vec![SpellEffectKind::None],
            program: None,
            modal: None,
            targeting: None,
            timing: Default::default(),
            conditions: Vec::new(),
            activation_limit: None,
        };
        face.static_abilities = vec![IdentifiedStaticAbility {
            ability_id: AbilityId::new("conditional_static").unwrap(),
            presentation: AbilityPresentation::Fallback,
            condition: None,
            definition: StaticAbilityDef::ConditionalSelfModifier {
                condition: GameCondition::Void,
                remove_creature: false,
                set_types: None,
                add_types: Default::default(),
                base_power: None,
                base_toughness: None,
                delta_power: 0,
                delta_toughness: 0,
                keywords: Vec::new(),
                activated_abilities: vec![nested_ability],
                triggered_abilities: Vec::new(),
                can_attack_as_though_without_defender: false,
            },
        }];

        assert_eq!(
            definition(Layout::Normal, vec![face]).color_identity(),
            vec![Color::Black]
        );
    }

    #[test]
    fn preparation_only_base_characteristics_are_available_on_the_card() {
        let layout: Layout = ron::from_str("Preparation").expect("preparation layout");
        let mut base = face(&["Creature"]);
        base.name = "Infirmary Healer".into();
        base.mana_cost = ManaCost::parse("{1}{G}").unwrap();
        let mut inset = face(&["Sorcery"]);
        inset.name = "Stream of Life".into();
        inset.mana_cost = ManaCost::parse("{X}{G}").unwrap();
        let card = definition(layout, vec![base, inset]);
        assert!(card.face_available_from_hand(0));
        assert!(!card.face_available_from_hand(1));
        assert!(card.matches_card_type_outside_stack(CardTypeFilter::Creature));
        assert!(!card.matches_card_type_outside_stack(CardTypeFilter::Sorcery));
        assert_eq!(card.mana_value_outside_stack(), 2);
        assert!(card.has_name_outside_stack("Infirmary Healer"));
        assert!(!card.has_name_outside_stack("Stream of Life"));
        assert_eq!(card.face_display_name(1), Some("Test Card"));
    }

    #[test]
    fn nonstack_card_types_follow_multiface_layout_rules() {
        let split = definition(Layout::Split, vec![face(&["Instant"]), face(&["Creature"])]);
        assert!(split.matches_card_type_outside_stack(CardTypeFilter::Instant));
        assert!(split.matches_card_type_outside_stack(CardTypeFilter::Creature));
        assert!(!split.matches_card_type_outside_stack(CardTypeFilter::Noncreature));
        assert_eq!(
            split.card_types_outside_stack(),
            vec!["Creature", "Instant"]
        );

        for layout in [
            Layout::Adventure,
            Layout::Omen,
            Layout::Flip,
            Layout::Transform,
            Layout::ModalDfc,
        ] {
            let card = definition(layout, vec![face(&["Creature"]), face(&["Instant"])]);
            assert!(card.matches_card_type_outside_stack(CardTypeFilter::Creature));
            assert!(!card.matches_card_type_outside_stack(CardTypeFilter::Instant));
            assert!(!card.matches_card_type_outside_stack(CardTypeFilter::InstantOrSorcery));
            assert_eq!(card.card_types_outside_stack(), vec!["Creature"]);
        }
    }

    #[test]
    fn nonstack_card_names_follow_multiface_layout_rules() {
        let mut left = face(&["Instant"]);
        left.name = "Fire".into();
        let mut right = face(&["Instant"]);
        right.name = "Ice".into();
        let split = definition(Layout::Split, vec![left, right]);
        assert!(split.has_name_outside_stack("Fire"));
        assert!(split.has_name_outside_stack("Ice"));
        assert_eq!(split.names_outside_stack(), vec!["Fire", "Ice"]);

        let mut front = face(&["Creature"]);
        front.name = "Bonecrusher Giant".into();
        let mut back = face(&["Instant"]);
        back.name = "Stomp".into();
        let adventure = definition(Layout::Adventure, vec![front, back]);
        assert!(adventure.has_name_outside_stack("Bonecrusher Giant"));
        assert!(!adventure.has_name_outside_stack("Stomp"));
        assert_eq!(adventure.names_outside_stack(), vec!["Bonecrusher Giant"]);

        let mut normal = face(&["Creature", "Dragon"]);
        normal.name = "Sagu Wildling".into();
        let mut omen = face(&["Sorcery", "Omen"]);
        omen.name = "Roost Seek".into();
        let omen_card = definition(Layout::Omen, vec![normal, omen]);
        assert!(omen_card.has_name_outside_stack("Sagu Wildling"));
        assert!(!omen_card.has_name_outside_stack("Roost Seek"));
        assert_eq!(omen_card.names_outside_stack(), vec!["Sagu Wildling"]);

        for layout in [Layout::Transform, Layout::Flip, Layout::ModalDfc] {
            let mut front = face(&["Creature"]);
            front.name = "Front Name".into();
            let mut back = face(&["Creature"]);
            back.name = "Back Name".into();
            let card = definition(layout, vec![front, back]);
            assert_eq!(card.names_outside_stack(), vec!["Front Name"]);
        }
    }

    #[test]
    fn zone_card_filter_matches_required_supertypes_across_layouts() {
        let mut legendary = face(&["Creature"]);
        legendary.supertypes = vec!["Legendary".into()];
        let mut ordinary = face(&["Creature"]);
        ordinary.supertypes = Vec::new();

        let filter = ZoneCardFilter {
            card_type: Some(CardTypeFilter::Creature),
            required_supertypes: vec!["Legendary".into()],
            ..ZoneCardFilter::default()
        };
        assert!(
            definition(Layout::Normal, vec![legendary.clone()]).matches_zone_card_filter(&filter)
        );
        assert!(
            !definition(Layout::Normal, vec![ordinary.clone()]).matches_zone_card_filter(&filter)
        );

        let mut right = face(&["Instant"]);
        right.supertypes = vec!["Legendary".into()];
        assert!(
            definition(Layout::Split, vec![ordinary, right]).matches_zone_card_filter(
                &ZoneCardFilter {
                    required_supertypes: vec!["Legendary".into()],
                    ..ZoneCardFilter::default()
                }
            )
        );
    }

    #[test]
    fn room_has_combined_characteristics_outside_battlefield_and_stack() {
        let mut left = face(&["Enchantment", "Room"]);
        left.name = "Ticket Booth".into();
        left.mana_cost = ManaCost::parse("{2}{R}").unwrap();
        let mut right = face(&["Enchantment", "Room"]);
        right.name = "Tunnel of Hate".into();
        right.mana_cost = ManaCost::parse("{4}{R}{R}").unwrap();
        let room = definition(Layout::Room, vec![left, right]);
        assert_eq!(
            room.names_outside_stack(),
            vec!["Ticket Booth", "Tunnel of Hate"]
        );

        assert!(room.matches_card_type_outside_stack(CardTypeFilter::Enchantment));
        assert_eq!(room.card_types_outside_stack(), vec!["Enchantment"]);
        assert!(room.has_name_outside_stack("Ticket Booth"));
        assert!(room.has_name_outside_stack("Tunnel of Hate"));
        assert!(room.has_subtype_outside_stack("Room"));
        assert_eq!(room.mana_value_outside_stack(), 9);
    }

    #[test]
    fn room_permanent_face_contains_only_unlocked_door_abilities() {
        let mut left = face(&["Enchantment", "Room"]);
        left.name = "Left".into();
        left.keywords = vec![Keyword::Flying];
        let mut right = face(&["Enchantment", "Room"]);
        right.name = "Right".into();
        right.keywords = vec![Keyword::Vigilance];
        let room = definition(Layout::Room, vec![left, right]);

        let locked = room.room_permanent_face(&[]).unwrap();
        assert_eq!(locked.types, vec!["Enchantment", "Room"]);
        assert!(locked.name.is_empty());
        assert!(locked.keywords.is_empty());

        let both = room.room_permanent_face(&[0, 1]).unwrap();
        assert_eq!(both.name, "Left // Right");
        assert_eq!(both.keywords, vec![Keyword::Flying, Keyword::Vigilance]);
    }

    #[test]
    fn changeling_matches_only_canonical_creature_types() {
        assert!(is_creature_type("Elf"));
        assert!(is_creature_type("Time Lord"));
        for non_creature_subtype in ["Aura", "Equipment", "Forest", "Lesson"] {
            assert!(!is_creature_type(non_creature_subtype));
        }

        let mut changeling = face(&["Kindred", "Artifact", "Shapeshifter"]);
        changeling.characteristic_defining_abilities = vec![IdentifiedAbility {
            ability_id: AbilityId::new("characteristic_01").unwrap(),
            presentation: AbilityPresentation::Fallback,
            definition: CharacteristicDefiningAbility::Changeling,
        }];
        assert!(changeling.has_subtype("Elf"));
        assert!(changeling.has_subtype("Time Lord"));
        assert!(!changeling.has_subtype("Forest"));
        assert!(!changeling.matches_card_type(CardTypeFilter::Creature));
    }

    #[test]
    fn nonstack_layout_queries_preserve_changeling() {
        let mut front = face(&["Creature", "Shapeshifter"]);
        front.characteristic_defining_abilities = vec![IdentifiedAbility {
            ability_id: AbilityId::new("characteristic_01").unwrap(),
            presentation: AbilityPresentation::Fallback,
            definition: CharacteristicDefiningAbility::Changeling,
        }];
        let mut back = face(&["Instant", "Omen"]);
        back.name = "Back".into();
        let card = definition(Layout::Omen, vec![front, back]);

        assert!(card.has_subtype_outside_stack("Goblin"));
        assert!(!card.has_subtype_outside_stack("Island"));
    }

    #[test]
    fn count_defined_pt_requires_a_supported_count_and_nonzero_axis() {
        let lands = CountExpression::Cohort {
            cohort: Cohort::Battlefield(crate::primitives::BattlefieldPermanentFilter {
                any_of: None,
                controllers: crate::primitives::RelativePlayerSet::Controller,
                exclude_source: false,
                matching: Box::new(crate::primitives::ObjectFilter {
                    kind: crate::primitives::TargetKind::AnyPermanent,
                    permanent_types: vec![crate::primitives::PermanentTypeFilter::Land],
                    ..crate::primitives::ObjectFilter::default()
                }),
            }),
            aggregate: CohortAggregate::Count,
        };
        assert!(CharacteristicDefiningAbility::CountScaledPowerToughness {
            count: lands.clone(),
            power_per_match: 1,
            toughness_per_match: 0,
        }
        .validate()
        .is_ok());
        assert!(CharacteristicDefiningAbility::CountScaledPowerToughness {
            count: lands,
            power_per_match: 0,
            toughness_per_match: 0,
        }
        .validate()
        .is_err());
        assert!(CharacteristicDefiningAbility::CountScaledPowerToughness {
            count: CountExpression::ObjectCharacteristic {
                object: crate::primitives::ConditionObjectRef::Source,
                characteristic: crate::primitives::ObjectCharacteristic::Power
            },
            power_per_match: 1,
            toughness_per_match: 1,
        }
        .validate()
        .is_err());
    }
}
