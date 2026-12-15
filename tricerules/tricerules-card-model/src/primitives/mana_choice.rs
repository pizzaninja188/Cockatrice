//! The printed phrases a mana-output option list stands for (CR 106.1, 903.4).
//!
//! A mana ability's output is authored as mutually exclusive [`ManaAmount`] options, so a choice
//! of color is enumerated: "one mana of any color" is five single-color options. Printed symbols
//! and generated choices therefore share one shape, yet differ as rules characteristics: CR 903.4
//! counts only mana symbols, and "two mana of any one color" prints none. [`ManaChoice::read`] is
//! the single reading of that enumeration, shared by Commander color identity and fallback text.

use super::{Color, ManaAmount};

const COLORS: [Color; 5] = [
    Color::White,
    Color::Blue,
    Color::Black,
    Color::Red,
    Color::Green,
];

/// One printed alternative of a mana output, in the order its first option was authored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManaChoice {
    /// Printed mana symbols: `{C}{C}` (Sol Ring), `{R}{G}` (a Talisman's second option),
    /// `{R}{R}` (Dwarven Ruins). Their colors are part of color identity.
    Symbols(ManaAmount),
    /// "one mana of any color" (Birds of Paradise) or "N mana of any one color" (Gift of
    /// Paradise, Gilded Lotus): one option of `amount` mana for each color.
    AnyOneColor { amount: u32 },
    /// "N mana of different colors" (Interplanar Beacon): one option per set of `amount`
    /// distinct colors, for 2 through 4 colors.
    DifferentColors { amount: u32 },
    /// "N mana in any combination of colors" (Manamorphose): one option per multiset of
    /// `amount` colors.
    AnyCombination { amount: u32 },
}

impl ManaChoice {
    /// Partition `options` into printed alternatives. A generated choice is recognized only when
    /// every option it implies is present; options it does not claim remain printed symbols, so
    /// a partial color list such as a dual land's `{W}` or `{U}` keeps both colors.
    pub fn read(options: &[ManaAmount]) -> Vec<ManaChoice> {
        let mut claimed = vec![false; options.len()];
        let mut choices = Vec::new();
        for (index, option) in options.iter().enumerate() {
            if claimed[index] {
                continue;
            }
            let amount = colored_total(option);
            let generated = (option.c == 0 && amount > 0)
                .then(|| {
                    [
                        ManaChoice::AnyCombination { amount },
                        ManaChoice::DifferentColors { amount },
                        ManaChoice::AnyOneColor { amount },
                    ]
                    .into_iter()
                    .find_map(|choice| {
                        let members = choice.generated_options()?;
                        let positions = members
                            .iter()
                            .map(|member| {
                                (0..options.len()).find(|&position| {
                                    !claimed[position] && options[position] == *member
                                })
                            })
                            .collect::<Option<Vec<_>>>()?;
                        positions.contains(&index).then_some((choice, positions))
                    })
                })
                .flatten();
            match generated {
                Some((choice, positions)) => {
                    for position in positions {
                        claimed[position] = true;
                    }
                    choices.push(choice);
                }
                None => {
                    claimed[index] = true;
                    choices.push(ManaChoice::Symbols(*option));
                }
            }
        }
        choices
    }

    /// CR 903.4: colors of the mana symbols this alternative prints. A generated choice prints
    /// none.
    pub fn printed_colors(&self) -> Vec<Color> {
        match self {
            ManaChoice::Symbols(amount) => COLORS
                .into_iter()
                .filter(|color| color_count(amount, *color) > 0)
                .collect(),
            ManaChoice::AnyOneColor { .. }
            | ManaChoice::DifferentColors { .. }
            | ManaChoice::AnyCombination { .. } => Vec::new(),
        }
    }

    /// Oracle-style output phrase, such as `{C}` or "two mana of any one color". Display only.
    pub fn text(&self) -> String {
        match self {
            ManaChoice::Symbols(amount) => amount.symbol_text(),
            ManaChoice::AnyOneColor { amount: 1 } => "one mana of any color".into(),
            ManaChoice::AnyOneColor { amount } => {
                format!("{} mana of any one color", number_word(*amount))
            }
            ManaChoice::DifferentColors { amount } => {
                format!("{} mana of different colors", number_word(*amount))
            }
            ManaChoice::AnyCombination { amount } => {
                format!("{} mana in any combination of colors", number_word(*amount))
            }
        }
    }

    /// Every option this generated choice enumerates, or `None` for a size that would make the
    /// reading ambiguous with printed symbols. One color is "any one color", never a
    /// "combination", and five different colors is the single printed option `{W}{U}{B}{R}{G}`.
    fn generated_options(&self) -> Option<Vec<ManaAmount>> {
        match *self {
            ManaChoice::Symbols(_) => None,
            ManaChoice::AnyOneColor { amount } => Some(
                COLORS
                    .into_iter()
                    .map(|color| with_color(ManaAmount::default(), color, amount))
                    .collect(),
            ),
            ManaChoice::DifferentColors { amount } => (2..=4).contains(&amount).then(|| {
                color_multisets(amount)
                    .into_iter()
                    .filter(|option| COLORS.iter().all(|&c| color_count(option, c) <= 1))
                    .collect()
            }),
            ManaChoice::AnyCombination { amount } => (amount >= 2).then(|| color_multisets(amount)),
        }
    }
}

fn colored_total(amount: &ManaAmount) -> u32 {
    COLORS.iter().map(|&color| color_count(amount, color)).sum()
}

fn color_count(amount: &ManaAmount, color: Color) -> u32 {
    match color {
        Color::White => amount.w,
        Color::Blue => amount.u,
        Color::Black => amount.b,
        Color::Red => amount.r,
        Color::Green => amount.g,
    }
}

fn with_color(mut amount: ManaAmount, color: Color, count: u32) -> ManaAmount {
    match color {
        Color::White => amount.w += count,
        Color::Blue => amount.u += count,
        Color::Black => amount.b += count,
        Color::Red => amount.r += count,
        Color::Green => amount.g += count,
    }
    amount
}

/// Every multiset of `size` colors, `C(size + 4, 4)` options. Callers bound `size` to printed
/// amounts, so the enumeration stays small.
fn color_multisets(size: u32) -> Vec<ManaAmount> {
    fn extend(from: usize, left: u32, current: ManaAmount, out: &mut Vec<ManaAmount>) {
        if left == 0 {
            out.push(current);
            return;
        }
        for (index, &color) in COLORS.iter().enumerate().skip(from) {
            extend(index, left - 1, with_color(current, color, 1), out);
        }
    }
    let mut out = Vec::new();
    if size <= 8 {
        extend(0, size, ManaAmount::default(), &mut out);
    }
    out
}

fn number_word(count: u32) -> String {
    match count {
        1 => "one".into(),
        2 => "two".into(),
        3 => "three".into(),
        4 => "four".into(),
        5 => "five".into(),
        count => count.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaAmount {
        ManaAmount { w, u, b, r, g, c }
    }

    fn any_one(amount: u32) -> Vec<ManaAmount> {
        COLORS
            .into_iter()
            .map(|color| with_color(ManaAmount::default(), color, amount))
            .collect()
    }

    #[test]
    fn any_one_color_is_read_at_every_amount() {
        for amount in 1..=3 {
            assert_eq!(
                ManaChoice::read(&any_one(amount)),
                vec![ManaChoice::AnyOneColor { amount }]
            );
        }
        assert_eq!(
            ManaChoice::AnyOneColor { amount: 2 }.text(),
            "two mana of any one color"
        );
        assert_eq!(
            ManaChoice::AnyOneColor { amount: 1 }.text(),
            "one mana of any color"
        );
    }

    #[test]
    fn printed_symbols_beside_a_generated_choice_keep_their_order_and_colors() {
        let mut options = vec![mana(0, 0, 0, 0, 0, 1)];
        options.extend(any_one(1));
        options.push(mana(0, 0, 0, 2, 0, 0));
        let choices = ManaChoice::read(&options);
        assert_eq!(
            choices,
            vec![
                ManaChoice::Symbols(mana(0, 0, 0, 0, 0, 1)),
                ManaChoice::AnyOneColor { amount: 1 },
                ManaChoice::Symbols(mana(0, 0, 0, 2, 0, 0)),
            ]
        );
        let colors: Vec<_> = choices.iter().flat_map(|c| c.printed_colors()).collect();
        assert_eq!(colors, vec![Color::Red]);
    }

    #[test]
    fn partial_and_fixed_color_lists_remain_printed_symbols() {
        let dual = [mana(1, 0, 0, 0, 0, 0), mana(0, 1, 0, 0, 0, 0)];
        assert_eq!(
            ManaChoice::read(&dual),
            vec![ManaChoice::Symbols(dual[0]), ManaChoice::Symbols(dual[1])]
        );
        let four_of_five = &any_one(2)[..4];
        assert!(ManaChoice::read(four_of_five)
            .iter()
            .all(|choice| matches!(choice, ManaChoice::Symbols(_))));
        let wubrg = [mana(1, 1, 1, 1, 1, 0)];
        assert_eq!(
            ManaChoice::read(&wubrg),
            vec![ManaChoice::Symbols(wubrg[0])]
        );
    }

    #[test]
    fn different_colors_and_any_combination_are_distinguished() {
        let different: Vec<_> = color_multisets(2)
            .into_iter()
            .filter(|option| COLORS.iter().all(|&c| color_count(option, c) <= 1))
            .collect();
        assert_eq!(different.len(), 10);
        assert_eq!(
            ManaChoice::read(&different),
            vec![ManaChoice::DifferentColors { amount: 2 }]
        );
        let combination = color_multisets(2);
        assert_eq!(combination.len(), 15);
        assert_eq!(
            ManaChoice::read(&combination),
            vec![ManaChoice::AnyCombination { amount: 2 }]
        );
        assert_eq!(
            ManaChoice::AnyCombination { amount: 2 }.text(),
            "two mana in any combination of colors"
        );
        assert_eq!(
            ManaChoice::DifferentColors { amount: 2 }.text(),
            "two mana of different colors"
        );
    }
}
