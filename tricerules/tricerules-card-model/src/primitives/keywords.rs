//! Colors, parameterless keywords, and parameterized evasion abilities used by card
//! characteristics.

use serde::{Deserialize, Serialize};

/// The five MTG colors. Used for characteristic-based blocking checks (Intimidate, Fear, Protection)
/// and derived from a card's mana cost at query time — not stored as a separate RON field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Color {
    White,
    Blue,
    Black,
    Red,
    Green,
}

impl Color {
    /// The five colors in printed (WUBRG) order (CR 105.1).
    pub const ALL: [Self; 5] = [Self::White, Self::Blue, Self::Black, Self::Red, Self::Green];

    pub fn label(self) -> &'static str {
        match self {
            Self::White => "white",
            Self::Blue => "blue",
            Self::Black => "black",
            Self::Red => "red",
            Self::Green => "green",
        }
    }
}

/// A parameterized evasion ability, kept separate from [`Keyword`] so one data-tier value can
/// represent every matching land subtype rather than adding a keyword variant per subtype.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Evasion {
    /// CR 702.14c: this creature can't be blocked while the defending player controls a land
    /// with `land_subtype` (River Boa's Islandwalk, Shanodin Dryads' Forestwalk).
    Landwalk { land_subtype: String },
}

/// Exact card types currently represented by the ordinary ruled-game card model. This is kept
/// separate from `CardTypeFilter`: protection names a characteristic value, not a predicate such
/// as "noncreature" or "instant or sorcery" (CR 702.16a).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProtectionCardType {
    Artifact,
    Creature,
    Enchantment,
    Instant,
    Kindred,
    Land,
    Planeswalker,
    Sorcery,
}

impl ProtectionCardType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Artifact => "Artifact",
            Self::Creature => "Creature",
            Self::Enchantment => "Enchantment",
            Self::Instant => "Instant",
            Self::Kindred => "Kindred",
            Self::Land => "Land",
            Self::Planeswalker => "Planeswalker",
            Self::Sorcery => "Sorcery",
        }
    }

    fn protection_label(self) -> &'static str {
        match self {
            Self::Artifact => "artifacts",
            Self::Creature => "creatures",
            Self::Enchantment => "enchantments",
            Self::Instant => "instants",
            Self::Kindred => "Kindred",
            Self::Land => "lands",
            Self::Planeswalker => "planeswalkers",
            Self::Sorcery => "sorceries",
        }
    }
}

/// CR 205.3k spell types, the instant and sorcery subtypes a protection quality can name.
const SPELL_TYPES: [&str; 5] = ["Adventure", "Arcane", "Lesson", "Omen", "Trap"];

/// Creature types whose printed plural is the singular word (Kavu, Elk) or irregular (Elves),
/// as in "protection from [subtype]" text. Every other subtype adds "s" or "es".
const UNCHANGED_PLURAL_SUBTYPES: [&str; 13] = [
    "Djinn", "Elk", "Fish", "Kavu", "Kithkin", "Kor", "Merfolk", "Moonfolk", "Samurai", "Sheep",
    "Treefolk", "Vedalken", "Viashino",
];
const IRREGULAR_PLURAL_SUBTYPES: [(&str, &str); 6] = [
    ("Dwarf", "Dwarves"),
    ("Elf", "Elves"),
    ("Mouse", "Mice"),
    ("Ox", "Oxen"),
    ("Werewolf", "Werewolves"),
    ("Wolf", "Wolves"),
];

/// A subtype named by "protection from [subtype]" (CR 702.16a): a creature type (CR 205.3m)
/// such as Goblin, or a spell type (CR 205.3k) such as Arcane. Written in its singular form,
/// as it appears in a type line; deserialization rejects other words so a typo cannot load as
/// protection from nothing.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ProtectionSubtype(String);

impl TryFrom<String> for ProtectionSubtype {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<ProtectionSubtype> for String {
    fn from(value: ProtectionSubtype) -> Self {
        value.0
    }
}

impl ProtectionSubtype {
    pub fn new(value: impl Into<String>) -> Result<Self, String> {
        let value = value.into();
        if crate::is_creature_type(&value) || SPELL_TYPES.contains(&value.as_str()) {
            Ok(Self(value))
        } else {
            Err(format!(
                "protection subtype {value:?} is not a creature type (CR 205.3m) or spell type \
                 (CR 205.3k)"
            ))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn is_creature_type(&self) -> bool {
        crate::is_creature_type(&self.0)
    }

    /// The printed plural: "Goblins", "Elves", "Kavu"; spell types stay singular ("Arcane").
    fn plural(&self) -> String {
        let word = self.0.as_str();
        if !self.is_creature_type() || UNCHANGED_PLURAL_SUBTYPES.contains(&word) {
            return word.to_string();
        }
        if let Some((_, plural)) = IRREGULAR_PLURAL_SUBTYPES
            .iter()
            .find(|(singular, _)| *singular == word)
        {
            return (*plural).to_string();
        }
        if ["s", "x", "ch", "sh"].iter().any(|end| word.ends_with(end)) {
            format!("{word}es")
        } else {
            format!("{word}s")
        }
    }
}

/// CR 105.2a-b color-count categories. Colorless objects are neither (CR 105.2c).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ColorCountQuality {
    /// Exactly one color (Guardian of the Guildpact).
    Monocolored,
    /// Two or more colors (Enemy of the Guildpact, Argentum Masticore).
    Multicolored,
}

impl ColorCountQuality {
    fn matches(self, colors: &[Color]) -> bool {
        let mut distinct = Vec::with_capacity(colors.len());
        for color in colors {
            if !distinct.contains(color) {
                distinct.push(*color);
            }
        }
        match self {
            Self::Monocolored => distinct.len() == 1,
            Self::Multicolored => distinct.len() >= 2,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Monocolored => "monocolored",
            Self::Multicolored => "multicolored",
        }
    }
}

/// The characteristic values of a source that a protection quality is compared with
/// (CR 702.16a): its colors, its card types and subtypes, and whether a characteristic-defining
/// ability such as Changeling makes it every creature type (CR 702.73a). Every protection
/// consumer (targeting, attachment, damage and blocking) builds one of these from its own
/// snapshot and asks [`ProtectionQuality::matches`].
#[derive(Debug, Clone, Copy)]
pub struct ProtectionSubject<'a> {
    pub colors: &'a [Color],
    /// Card types and subtypes, as a type line lists them.
    pub types: &'a [String],
    pub all_creature_types: bool,
}

/// The quality named by one instance of protection.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProtectionQuality {
    Color(Color),
    CardType(ProtectionCardType),
    /// "Protection from Goblins", "protection from Arcane".
    Subtype(ProtectionSubtype),
    /// "Protection from monocolored", "protection from multicolored".
    ColorCount(ColorCountQuality),
}

impl ProtectionQuality {
    pub fn label(&self) -> String {
        format!("Protection from {}", self.quality_label())
    }

    pub fn choice_label(&self) -> String {
        match self {
            Self::Color(color) => match color {
                Color::White => "White",
                Color::Blue => "Blue",
                Color::Black => "Black",
                Color::Red => "Red",
                Color::Green => "Green",
            }
            .to_string(),
            Self::CardType(_) | Self::Subtype(_) | Self::ColorCount(_) => self.quality_label(),
        }
    }

    fn quality_label(&self) -> String {
        match self {
            Self::Color(Color::White) => "white".into(),
            Self::Color(Color::Blue) => "blue".into(),
            Self::Color(Color::Black) => "black".into(),
            Self::Color(Color::Red) => "red".into(),
            Self::Color(Color::Green) => "green".into(),
            Self::CardType(card_type) => card_type.protection_label().into(),
            Self::Subtype(subtype) => subtype.plural(),
            Self::ColorCount(count) => count.label().into(),
        }
    }

    /// Whether a source with these characteristic values has this quality (CR 702.16a).
    pub fn matches(&self, subject: ProtectionSubject<'_>) -> bool {
        match self {
            Self::Color(color) => subject.colors.contains(color),
            Self::CardType(card_type) => subject
                .types
                .iter()
                .any(|value| value == card_type.as_str()),
            Self::Subtype(subtype) => {
                subject.types.iter().any(|value| value == subtype.as_str())
                    || (subject.all_creature_types && subtype.is_creature_type())
            }
            Self::ColorCount(count) => count.matches(subject.colors),
        }
    }
}

/// Static keyword abilities that affect game rules (blocking restrictions, attack rules, damage
/// modifiers, etc.). Parameterless only; parameterized values live in dedicated data-tier types
/// such as [`Evasion`].
///
/// Append new variants at the end: keyword-counter choice IDs are derived from the declaration
/// order, so inserting a variant would renumber every later keyword's published option.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Keyword {
    /// Sickle Ripper / Barbed Bloodletter: creature damage produces -1/-1 counters.
    Wither,
    /// CR 702.51: Unexpected Assistance and Merrow Skyswimmer.
    Convoke,
    /// CR 702.9: this creature can only be blocked by creatures with flying or reach.
    Flying,
    /// CR 702.17: this creature can block creatures with flying.
    Reach,
    /// CR 702.13: this creature can only be blocked by artifact creatures and/or
    /// creatures that share a color with it.
    Intimidate,
    /// CR 702.20: this creature doesn't tap when it attacks.
    Vigilance,
    /// CR 702.15: damage dealt by this permanent also causes its controller to gain that much life.
    Lifelink,
    /// CR 702.10: this creature is unaffected by summoning sickness — it can attack and use
    /// activated abilities that include {T} or {Q} even on the turn it entered the battlefield.
    Haste,
    /// CR 702.2: any amount of damage this creature deals to another creature is enough to
    /// destroy it (as a state-based action; CR 704.5h).
    Deathtouch,
    /// CR 702.111: this creature can't be blocked except by two or more creatures.
    Menace,
    /// CR 702.19: if this creature is blocked, excess combat damage (above lethal for all blockers)
    /// is assigned to the defending player rather than being lost.
    Trample,
    /// CR 702.7: this creature assigns its combat damage in the first combat damage step
    /// (CR 510.4); creatures without first strike or double strike wait until the regular step.
    FirstStrike,
    /// CR 702.4: this creature assigns combat damage in both combat damage steps (CR 510.4):
    /// the first-strike step (like first strike) and the regular step (like a vanilla creature).
    DoubleStrike,
    /// CR 702.12: this permanent can't be destroyed by lethal damage or "destroy" effects.
    /// It still dies if its toughness drops to 0 (CR 704.5f).
    Indestructible,
    /// CR 702.18: this permanent can't be the target of spells or abilities your opponents control.
    Hexproof,
    /// CR 702.16: this permanent can't be the target of any spells or abilities (including yours).
    Shroud,
    /// CR 702.3: this creature can't attack. (Walls and other defensive creatures.)
    Defender,
    /// CR 702.8: this card may be cast any time its controller could cast an instant
    /// (CR 601 + 702.8b), overriding the normal sorcery-speed restriction on permanents.
    Flash,
    /// CR 702.155: as this Saga enters, its controller chooses its starting chapter.
    ReadAhead,
    /// CR 702.124: Partner is a pregame Commander deck-construction ability, not an in-game action.
    Partner,
    /// CR 702.124k: Choose a Background is pregame Commander deck-construction text, not an in-game action.
    ChooseABackground,
    /// CR 702.36b: this creature can't be blocked except by artifact creatures and/or black
    /// creatures. Multiple instances are redundant (CR 702.36c).
    Fear,
    /// CR 702.28b: this creature can't be blocked by creatures without shadow, and it can't block
    /// creatures without shadow. Multiple instances are redundant (CR 702.28c).
    Shadow,
    /// CR 702.179a: a player with no speed who controls this permanent has their speed become 1,
    /// as a state-based action (CR 704.5aa). It has no other effect and never resets a speed.
    StartYourEngines,
    /// CR 702.22: attackers may form a band that is blocked as a group, and the player this
    /// creature belongs to divides the damage of creatures it blocks or is blocked by.
    /// Multiple instances are redundant (CR 702.22m).
    Banding,
}

impl Keyword {
    /// Whether this keyword may be represented by a keyword counter under CR 122.1b.
    ///
    /// Keep this list narrower than the engine's general keyword vocabulary: defender, flash,
    /// intimidate, fear and shroud are rules keywords, but they are not keyword-counter kinds.
    pub fn can_be_keyword_counter(self) -> bool {
        matches!(
            self,
            Keyword::Flying
                | Keyword::Reach
                | Keyword::Vigilance
                | Keyword::Lifelink
                | Keyword::Haste
                | Keyword::Deathtouch
                | Keyword::Menace
                | Keyword::Trample
                | Keyword::FirstStrike
                | Keyword::DoubleStrike
                | Keyword::Indestructible
                | Keyword::Hexproof
                | Keyword::Shadow
        )
    }

    /// Canonical MTG keyword text (e.g. `Keyword::FirstStrike` → `"First strike"`). Used for the
    /// token identity feed and any place a keyword must render as printed Oracle text.
    pub fn as_str(self) -> &'static str {
        match self {
            Keyword::Flying => "Flying",
            Keyword::Wither => "Wither",
            Keyword::Reach => "Reach",
            Keyword::Intimidate => "Intimidate",
            Keyword::Vigilance => "Vigilance",
            Keyword::Lifelink => "Lifelink",
            Keyword::Haste => "Haste",
            Keyword::Deathtouch => "Deathtouch",
            Keyword::Menace => "Menace",
            Keyword::Trample => "Trample",
            Keyword::FirstStrike => "First strike",
            Keyword::DoubleStrike => "Double strike",
            Keyword::Indestructible => "Indestructible",
            Keyword::Hexproof => "Hexproof",
            Keyword::Shroud => "Shroud",
            Keyword::Defender => "Defender",
            Keyword::Flash => "Flash",
            Keyword::Convoke => "Convoke",
            Keyword::ReadAhead => "Read ahead",
            Keyword::Partner => "Partner",
            Keyword::ChooseABackground => "Choose a Background",
            Keyword::Fear => "Fear",
            Keyword::Shadow => "Shadow",
            Keyword::StartYourEngines => "Start your engines!",
            Keyword::Banding => "Banding",
        }
    }

    /// Position of this keyword in a battlefield permanent's published keyword list, or `None`
    /// when the identity feed does not publish it. Exhaustive so every new keyword decides
    /// whether the client sees it, rather than being dropped by a hand-kept list.
    pub fn permanent_presentation_rank(self) -> Option<u8> {
        match self {
            Keyword::Flying => Some(0),
            Keyword::Reach => Some(1),
            Keyword::Intimidate => Some(2),
            Keyword::Fear => Some(3),
            Keyword::Shadow => Some(4),
            Keyword::Vigilance => Some(5),
            Keyword::Lifelink => Some(6),
            Keyword::Haste => Some(7),
            Keyword::Deathtouch => Some(8),
            Keyword::Menace => Some(9),
            Keyword::Trample => Some(10),
            Keyword::FirstStrike => Some(11),
            Keyword::DoubleStrike => Some(12),
            Keyword::Indestructible => Some(13),
            Keyword::Hexproof => Some(14),
            Keyword::Shroud => Some(15),
            Keyword::Defender => Some(16),
            Keyword::Flash => Some(17),
            Keyword::Banding => Some(18),
            Keyword::Wither
            | Keyword::Convoke
            | Keyword::ReadAhead
            | Keyword::StartYourEngines
            | Keyword::Partner
            | Keyword::ChooseABackground => None,
        }
    }
}

/// Keyword abilities that belong to spells rather than battlefield permanents. Keeping these
/// separate prevents stack-only rules from leaking into layer-6 permanent characteristics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SpellKeyword {
    /// CR 702.40: when this spell is cast, copy it for each earlier spell cast that turn.
    Storm,
    /// CR 702.85: when this spell is cast, exile through the first nonland with lower mana value;
    /// the resulting spell must also be lower mana value, and all uncast cards go to library bottom.
    Cascade,
    /// CR 702.88: a hand-cast instant or sorcery that resolves is exiled for a possible cast on its
    /// controller's next upkeep. Multiple instances are redundant. Printed on Artful Maneuver and
    /// Taigam's Strike.
    Rebound,
    /// CR 702.192: two spell abilities printed after the spell's other instructions. The first
    /// resolution of a spell with this name under a player's control gives that player a trigger
    /// at the beginning of each of their first main phases that casts a copy for free, and every
    /// resolution exiles the spell. Loading a card appends both instructions to its effects.
    Paradigm,
}
