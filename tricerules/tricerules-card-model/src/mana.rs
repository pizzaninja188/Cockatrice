//! Structured mana costs in Scryfall brace syntax (`{4}{G}{G}`).
//!
//! Replaces the old per-character string where `"15"` parsed as six generic and
//! X/hybrid/Phyrexian were unrepresentable. Hand-authoring and Phase 6 codegen copy
//! `mana_cost` verbatim from Scryfall; the type serializes back to a plain RON string.

use crate::primitives::Color;
use serde::{Deserialize, Serialize};
use std::fmt;

/// One of the five colored mana symbols (W U B R G). Used inside flexible pips (hybrid,
/// mono-hybrid, Phyrexian) so a pip can name its color(s) without nesting `ManaSymbol`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ColorPip {
    W,
    U,
    B,
    R,
    G,
}

impl ColorPip {
    fn parse(token: &str) -> Option<ColorPip> {
        Some(match token {
            "W" => ColorPip::W,
            "U" => ColorPip::U,
            "B" => ColorPip::B,
            "R" => ColorPip::R,
            "G" => ColorPip::G,
            _ => return None,
        })
    }

    /// The game color this pip contributes to a card's color identity (CR 202.2).
    pub fn color(self) -> Color {
        match self {
            ColorPip::W => Color::White,
            ColorPip::U => Color::Blue,
            ColorPip::B => Color::Black,
            ColorPip::R => Color::Red,
            ColorPip::G => Color::Green,
        }
    }

    fn letter(self) -> char {
        match self {
            ColorPip::W => 'W',
            ColorPip::U => 'U',
            ColorPip::B => 'B',
            ColorPip::R => 'R',
            ColorPip::G => 'G',
        }
    }
}

/// A single mana symbol in a cost (CR 107.4). Hybrid/mono-hybrid/Phyrexian pips
/// (CR 107.4d–f) are paid as a constrained choice — see `tricerules-core` `pay_mana`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum ManaSymbol {
    W,
    U,
    B,
    R,
    G,
    /// Colorless mana (`{C}`) — must be paid with colorless mana specifically, unlike generic.
    C,
    /// Generic mana of a fixed amount (`{4}`); a multi-digit value is one pip (fixes `"15"`).
    Generic(u32),
    /// Variable generic (`{X}`); CR 107.3. Representable but not castable yet.
    X,
    /// Hybrid (`{G/U}`, CR 107.4d): payable with one mana of either color. The card is both colors.
    Hybrid(ColorPip, ColorPip),
    /// Monocolored hybrid / "twobrid" (`{2/W}`, CR 107.4e): pay the generic amount OR one of the color.
    MonoHybrid(u32, ColorPip),
    /// Phyrexian (`{B/P}`, CR 107.4f): pay one mana of the color OR 2 life.
    Phyrexian(ColorPip),
    /// Hybrid Phyrexian (`{G/W/P}`, CR 107.4f): either component color OR 2 life.
    HybridPhyrexian(ColorPip, ColorPip),
    /// Snow (`{S}`, CR 107.4h): one mana of any type produced by a snow source. Snow is neither
    /// a color nor a type of mana, and generic-mana reductions do not affect it.
    S,
}

/// An ordered list of mana symbols (CR 107.4). Serializes as the canonical brace string so
/// RON files keep a plain `mana_cost: "{1}{R}"` field.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ManaCost {
    pub pips: Vec<ManaSymbol>,
}

fn parse_symbol(token: &str) -> Result<ManaSymbol, String> {
    // Hybrid Phyrexian has three alternatives but remains one indexed mana symbol.
    let parts: Vec<_> = token.split('/').collect();
    if parts.len() == 3 {
        let err = || format!("unsupported mana symbol {{{token}}}");
        let a = ColorPip::parse(parts[0]).ok_or_else(err)?;
        let b = ColorPip::parse(parts[1]).ok_or_else(err)?;
        if parts[2] != "P" || a == b {
            return Err(err());
        }
        return Ok(ManaSymbol::HybridPhyrexian(a, b));
    }
    if let Some((a, b)) = token.split_once('/') {
        let err = || format!("unsupported mana symbol {{{token}}}");
        if b == "P" {
            return Ok(ManaSymbol::Phyrexian(ColorPip::parse(a).ok_or_else(err)?));
        }
        let right = ColorPip::parse(b).ok_or_else(err)?;
        if let Ok(n) = a.parse::<u32>() {
            return Ok(ManaSymbol::MonoHybrid(n, right));
        }
        return Ok(ManaSymbol::Hybrid(
            ColorPip::parse(a).ok_or_else(err)?,
            right,
        ));
    }
    match token {
        "W" => Ok(ManaSymbol::W),
        "U" => Ok(ManaSymbol::U),
        "B" => Ok(ManaSymbol::B),
        "R" => Ok(ManaSymbol::R),
        "G" => Ok(ManaSymbol::G),
        "C" => Ok(ManaSymbol::C),
        "X" => Ok(ManaSymbol::X),
        "S" => Ok(ManaSymbol::S),
        _ => token
            .parse::<u32>()
            .map(ManaSymbol::Generic)
            .map_err(|_| format!("unsupported mana symbol {{{token}}}")),
    }
}

impl ManaCost {
    /// Strict parse of Scryfall brace syntax. The whole string must be `{...}` groups; an
    /// empty string is a free/no cost (lands). Unsupported symbols error by name.
    pub fn parse(s: &str) -> Result<Self, String> {
        let s = s.trim();
        if s.is_empty() {
            return Ok(ManaCost::default());
        }
        let mut pips = Vec::new();
        let mut rest = s;
        while !rest.is_empty() {
            let open = rest.strip_prefix('{').ok_or_else(|| {
                format!("mana cost must be brace groups like \"{{4}}{{G}}\", got {s:?}")
            })?;
            let end = open
                .find('}')
                .ok_or_else(|| format!("unterminated mana symbol in {s:?}"))?;
            pips.push(parse_symbol(&open[..end])?);
            rest = &open[end + 1..];
        }
        Ok(ManaCost { pips })
    }

    /// Mana value / converted mana cost (CR 202.3). `{X}` counts as 0 while not on the stack
    /// (CR 107.3).
    pub fn mana_value(&self) -> u32 {
        self.pips
            .iter()
            .map(|p| match p {
                ManaSymbol::Generic(n) => *n,
                ManaSymbol::X => 0,
                // CR 202.3f: a hybrid pip counts as the largest mana value among its alternatives,
                // so {2/W} is 2; {G/U} and {B/P} are 1 (life is not mana).
                ManaSymbol::MonoHybrid(n, _) => *n,
                _ => 1,
            })
            .sum()
    }

    /// Mana value while this cost is on the stack (CR 202.3e). Every `{X}` symbol contributes
    /// the value announced for X, so `{X}{X}{R}` with X=3 has mana value 7.
    pub fn mana_value_on_stack(&self, chosen_x: u32) -> u32 {
        self.mana_value().saturating_add(
            (self
                .pips
                .iter()
                .filter(|pip| matches!(pip, ManaSymbol::X))
                .count() as u32)
                .saturating_mul(chosen_x),
        )
    }

    /// Colors implied by the cost's colored pips (CR 202.2). Colorless/generic/X contribute none.
    /// A hybrid pip contributes *both* of its colors regardless of how it is paid (CR 202.2d);
    /// mono-hybrid and Phyrexian pips contribute their single color (CR 202.2c).
    pub fn colors(&self) -> Vec<Color> {
        let mut out = Vec::new();
        let mut push = |c: Color| {
            if !out.contains(&c) {
                out.push(c);
            }
        };
        for p in &self.pips {
            match p {
                ManaSymbol::W => push(Color::White),
                ManaSymbol::U => push(Color::Blue),
                ManaSymbol::B => push(Color::Black),
                ManaSymbol::R => push(Color::Red),
                ManaSymbol::G => push(Color::Green),
                ManaSymbol::Hybrid(a, b) | ManaSymbol::HybridPhyrexian(a, b) => {
                    push(a.color());
                    push(b.color());
                }
                ManaSymbol::MonoHybrid(_, c) | ManaSymbol::Phyrexian(c) => push(c.color()),
                ManaSymbol::C | ManaSymbol::Generic(_) | ManaSymbol::X | ManaSymbol::S => {}
            }
        }
        out
    }

    /// No mana symbols at all (lands, "free" spells).
    pub fn is_empty(&self) -> bool {
        self.pips.is_empty()
    }

    /// True if the cost contains an `{X}` pip (cast not yet supported by the engine).
    pub fn has_x(&self) -> bool {
        self.pips.iter().any(|p| matches!(p, ManaSymbol::X))
    }

    /// This cost with every `{X}` replaced by its announced value. Pip positions are unchanged, so
    /// flexible-pip choices keep naming the same symbols.
    pub fn with_x(&self, x_value: u32) -> ManaCost {
        ManaCost {
            pips: self
                .pips
                .iter()
                .map(|pip| match pip {
                    ManaSymbol::X => ManaSymbol::Generic(x_value),
                    pip => pip.clone(),
                })
                .collect(),
        }
    }

    /// Fold a cost made only of fixed-type symbols (`{W}`..`{G}`, `{C}` and generic numbers)
    /// into counts. `None` when a symbol is variable or offers a payment choice (`{X}`, hybrid,
    /// Phyrexian, `{S}`), or a count overflows.
    pub fn fixed_mana(&self) -> Option<FixedMana> {
        self.pips
            .iter()
            .try_fold(FixedMana::default(), |mut fixed, pip| {
                let slot = match pip {
                    ManaSymbol::W => 0,
                    ManaSymbol::U => 1,
                    ManaSymbol::B => 2,
                    ManaSymbol::R => 3,
                    ManaSymbol::G => 4,
                    ManaSymbol::C => 5,
                    ManaSymbol::Generic(amount) => {
                        fixed.generic = fixed.generic.checked_add(*amount)?;
                        return Some(fixed);
                    }
                    ManaSymbol::X
                    | ManaSymbol::S
                    | ManaSymbol::Hybrid(_, _)
                    | ManaSymbol::MonoHybrid(_, _)
                    | ManaSymbol::Phyrexian(_)
                    | ManaSymbol::HybridPhyrexian(_, _) => return None,
                };
                fixed.typed[slot] = fixed.typed[slot].checked_add(1)?;
                Some(fixed)
            })
    }
}

/// Fixed-type mana held as counts instead of listed symbols: one count per type in W, U, B, R,
/// G, C order plus a generic amount (CR 107.4). A cost contribution that a player multiplies by
/// an announced count, such as Multikicker's fee (CR 702.33, Skitter of Lizards and Everflowing
/// Chalice) or a generic cost increase (Thalia, Guardian of Thraben), folds here so payment never
/// allocates one symbol per repetition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FixedMana {
    /// W, U, B, R, G and C counts, the payment planner's pool order.
    pub typed: [u32; 6],
    pub generic: u32,
}

impl From<u32> for FixedMana {
    fn from(generic: u32) -> Self {
        Self::generic(generic)
    }
}

impl FixedMana {
    /// Only generic mana, such as a cost increase.
    pub const fn generic(amount: u32) -> Self {
        Self {
            typed: [0; 6],
            generic: amount,
        }
    }

    /// Total mana of every type, widened so even maximal counts cannot overflow.
    pub fn total(&self) -> u64 {
        self.typed
            .iter()
            .map(|amount| u64::from(*amount))
            .sum::<u64>()
            + u64::from(self.generic)
    }

    pub fn is_empty(&self) -> bool {
        self.total() == 0
    }

    pub fn checked_add(self, other: Self) -> Option<Self> {
        let mut typed = [0; 6];
        for (slot, amount) in typed.iter_mut().enumerate() {
            *amount = self.typed[slot].checked_add(other.typed[slot])?;
        }
        Some(Self {
            typed,
            generic: self.generic.checked_add(other.generic)?,
        })
    }

    /// Adds amounts such as cost reductions, where a clamped total has the same effect.
    pub fn saturating_add(self, other: Self) -> Self {
        Self {
            typed: std::array::from_fn(|slot| self.typed[slot].saturating_add(other.typed[slot])),
            generic: self.generic.saturating_add(other.generic),
        }
    }

    pub fn has_typed(&self) -> bool {
        self.typed != [0; 6]
    }

    /// This amount paid `count` times.
    pub fn checked_mul(self, count: u32) -> Option<Self> {
        let mut typed = [0; 6];
        for (slot, amount) in typed.iter_mut().enumerate() {
            *amount = self.typed[slot].checked_mul(count)?;
        }
        Some(Self {
            typed,
            generic: self.generic.checked_mul(count)?,
        })
    }
}

impl fmt::Display for ManaSymbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ManaSymbol::W => f.write_str("{W}"),
            ManaSymbol::U => f.write_str("{U}"),
            ManaSymbol::B => f.write_str("{B}"),
            ManaSymbol::R => f.write_str("{R}"),
            ManaSymbol::G => f.write_str("{G}"),
            ManaSymbol::C => f.write_str("{C}"),
            ManaSymbol::Generic(n) => write!(f, "{{{n}}}"),
            ManaSymbol::X => f.write_str("{X}"),
            ManaSymbol::S => f.write_str("{S}"),
            ManaSymbol::Hybrid(a, b) => write!(f, "{{{}/{}}}", a.letter(), b.letter()),
            ManaSymbol::MonoHybrid(n, c) => write!(f, "{{{n}/{}}}", c.letter()),
            ManaSymbol::Phyrexian(c) => write!(f, "{{{}/P}}", c.letter()),
            ManaSymbol::HybridPhyrexian(a, b) => write!(f, "{{{}/{}/P}}", a.letter(), b.letter()),
        }
    }
}

impl fmt::Display for ManaCost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for p in &self.pips {
            write!(f, "{p}")?;
        }
        Ok(())
    }
}

impl TryFrom<String> for ManaCost {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        ManaCost::parse(&s)
    }
}

impl From<ManaCost> for String {
    fn from(c: ManaCost) -> String {
        c.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cost(s: &str) -> ManaCost {
        ManaCost::parse(s).unwrap()
    }

    #[test]
    fn fixed_mana_folds_only_fixed_type_symbols() {
        assert_eq!(
            cost("{1}{R}{2}{R}{C}").fixed_mana(),
            Some(FixedMana {
                typed: [0, 0, 0, 2, 0, 1],
                generic: 3,
            })
        );
        assert_eq!(cost("").fixed_mana(), Some(FixedMana::default()));
        for flexible in ["{X}", "{S}", "{G/U}", "{2/W}", "{B/P}", "{G/W/P}"] {
            assert_eq!(cost(flexible).fixed_mana(), None, "{flexible}");
        }
        assert_eq!(cost("{4294967295}{1}").fixed_mana(), None);
        let unit = cost("{1}{R}").fixed_mana().unwrap();
        assert_eq!(
            unit.checked_mul(3),
            Some(FixedMana {
                typed: [0, 0, 0, 3, 0, 0],
                generic: 3,
            })
        );
        assert_eq!(unit.checked_mul(3).unwrap().total(), 6);
        assert_eq!(
            cost("{2}{R}")
                .fixed_mana()
                .unwrap()
                .checked_mul(u32::MAX / 2 + 1),
            None
        );
        assert_eq!(
            cost("{R}{R}")
                .fixed_mana()
                .unwrap()
                .checked_mul(u32::MAX / 2 + 1),
            None
        );
        assert_eq!(
            unit.checked_add(FixedMana::generic(2)).unwrap(),
            cost("{3}{R}").fixed_mana().unwrap()
        );
        assert!(FixedMana::generic(0).is_empty());
    }

    #[test]
    fn empty_is_free() {
        assert!(cost("").is_empty());
        assert_eq!(cost("").mana_value(), 0);
    }

    #[test]
    fn parses_colored_and_generic() {
        assert_eq!(
            cost("{4}{G}{G}").pips,
            vec![ManaSymbol::Generic(4), ManaSymbol::G, ManaSymbol::G]
        );
    }

    #[test]
    fn multi_digit_generic_is_one_pip() {
        // The bug the brace syntax fixes: "15" used to read as 1+5=6.
        let c = cost("{15}");
        assert_eq!(c.pips, vec![ManaSymbol::Generic(15)]);
        assert_eq!(c.mana_value(), 15);
    }

    #[test]
    fn x_uses_announced_value_only_on_the_stack() {
        let c = cost("{X}{R}");
        assert!(c.has_x());
        assert_eq!(c.mana_value(), 1); // X = 0 off the stack, {R} = 1
        assert_eq!(c.mana_value_on_stack(4), 5);
        assert_eq!(cost("{X}{X}{R}").mana_value_on_stack(3), 7);
    }

    #[test]
    fn colorless_distinct_from_generic() {
        assert_eq!(cost("{C}").pips, vec![ManaSymbol::C]);
        assert!(cost("{C}").colors().is_empty());
    }

    #[test]
    fn colors_dedup_in_cost_order() {
        assert_eq!(cost("{1}{R}{R}").colors(), vec![Color::Red]);
        assert_eq!(cost("{W}{U}").colors(), vec![Color::White, Color::Blue]);
    }

    #[test]
    fn ajani_and_tamiyo_hybrid_phyrexian_costs_roundtrip_with_both_colors_and_printed_mana_value() {
        for (text, mana_value, colors) in [
            ("{1}{G}{G/W/P}{W}", 4, vec![Color::Green, Color::White]),
            ("{2}{G}{G/U/P}{U}", 5, vec![Color::Green, Color::Blue]),
        ] {
            let parsed = ManaCost::parse(text).expect("hybrid Phyrexian is a three-way symbol");
            assert_eq!(parsed.to_string(), text);
            assert_eq!(parsed.mana_value(), mana_value);
            assert_eq!(parsed.colors(), colors);
            let wire = ron::to_string(&parsed).unwrap();
            assert_eq!(ron::from_str::<ManaCost>(&wire).unwrap(), parsed);
        }
    }

    #[test]
    fn snow_symbol_roundtrips_as_one_colorless_mana_value() {
        // CR 107.4h: {S} is paid with mana from a snow source; snow is neither a color nor a
        // type of mana. CR 202.3: it counts one toward mana value.
        let parsed = cost("{S}");
        assert_eq!(parsed.pips, vec![ManaSymbol::S]);
        assert_eq!(parsed.to_string(), "{S}");
        assert_eq!(parsed.mana_value(), 1);
        assert!(parsed.colors().is_empty());
        assert_eq!(cost("{1}{S}{S}{B}").mana_value(), 4);
        let wire = ron::to_string(&parsed).unwrap();
        assert_eq!(ron::from_str::<ManaCost>(&wire).unwrap(), parsed);
    }

    #[test]
    fn unsupported_symbol_errors_by_name() {
        // Malformed or noncolored hybrid Phyrexian forms remain unsupported.
        let err = ManaCost::parse("{Q}").unwrap_err();
        assert!(err.contains("unsupported mana symbol"), "{err}");
        for invalid in ["{G/U/P/P}", "{G/G/P}", "{C/W/P}", "{2/W/P}", "{G/W/X}"] {
            assert!(ManaCost::parse(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn parses_hybrid_pips() {
        assert_eq!(
            cost("{G/U}").pips,
            vec![ManaSymbol::Hybrid(ColorPip::G, ColorPip::U)]
        );
        assert_eq!(
            cost("{2/W}").pips,
            vec![ManaSymbol::MonoHybrid(2, ColorPip::W)]
        );
        assert_eq!(cost("{B/P}").pips, vec![ManaSymbol::Phyrexian(ColorPip::B)]);
    }

    #[test]
    fn hybrid_mana_values_use_larger_alternative() {
        assert_eq!(cost("{G/U}").mana_value(), 1);
        assert_eq!(cost("{2/W}").mana_value(), 2);
        assert_eq!(cost("{B/P}").mana_value(), 1);
        assert_eq!(cost("{2/W}{2/W}").mana_value(), 4);
    }

    #[test]
    fn hybrid_colors_include_both_halves() {
        assert_eq!(cost("{G/U}").colors(), vec![Color::Green, Color::Blue]);
        assert_eq!(cost("{2/W}").colors(), vec![Color::White]);
        assert_eq!(cost("{B/P}").colors(), vec![Color::Black]);
    }

    #[test]
    fn hybrid_display_roundtrips() {
        for s in ["{G/U}", "{2/W}", "{B/P}", "{1}{G/U}{B/P}"] {
            assert_eq!(cost(s).to_string(), s);
        }
    }

    #[test]
    fn non_brace_input_errors() {
        assert!(ManaCost::parse("3B").is_err());
    }

    #[test]
    fn display_is_canonical_braces() {
        assert_eq!(cost("{4}{G}{G}").to_string(), "{4}{G}{G}");
        assert_eq!(cost("{0}").to_string(), "{0}");
    }

    #[test]
    fn serde_roundtrips_through_string() {
        let c = cost("{2}{U}{U}");
        let serialized = ron::to_string(&c).unwrap();
        assert_eq!(serialized, "\"{2}{U}{U}\"");
        let back: ManaCost = ron::from_str(&serialized).unwrap();
        assert_eq!(back, c);
    }
}
