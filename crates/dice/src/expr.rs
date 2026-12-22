//! Dice expressions such as `2d6+3`: a sum of `NdM` dice terms and whole-number constants.

use std::fmt;
use std::str::FromStr;

use serde::{Serialize, Serializer};

const MAX_DICE: u32 = 100;
const MAX_SIDES: u32 = 1000;
const MAX_CONSTANT: u32 = 1000;
const MAX_TERMS: usize = 20;

/// One term of a [`DiceExpr`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Term {
    Dice { count: u32, sides: u32 },
    Constant(i32),
}

/// A parsed dice expression. Build one with [`str::parse`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiceExpr {
    terms: Vec<Term>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DiceError {
    #[error("empty dice expression")]
    Empty,
    #[error("invalid term {0:?}: expected NdM or a whole number")]
    InvalidTerm(String),
    #[error("cannot subtract dice term {0:?}")]
    SubtractedDice(String),
    #[error(
        "term {0:?} out of range: 1 to {MAX_DICE} dice, 1 to {MAX_SIDES} sides, constants up to {MAX_CONSTANT}"
    )]
    OutOfRange(String),
    #[error("more than {MAX_DICE} dice in total")]
    TooManyDice,
    #[error("more than {MAX_TERMS} terms")]
    TooManyTerms,
    #[error("advantage and disadvantage need exactly one d20")]
    ModeNeedsOneD20,
}

impl DiceExpr {
    pub fn terms(&self) -> &[Term] {
        &self.terms
    }

    /// The average result, rounded down as in the SRD: `1d6+2` averages 5.
    pub fn average(&self) -> i32 {
        // Twice the average is a whole number, so the sum stays in integers until the floor.
        let doubled: i32 = self
            .terms
            .iter()
            .map(|term| match *term {
                Term::Dice { count, sides } => (count * (sides + 1)) as i32,
                Term::Constant(value) => 2 * value,
            })
            .sum();
        doubled.div_euclid(2)
    }
}

impl FromStr for DiceExpr {
    type Err = DiceError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.trim();
        if input.is_empty() {
            return Err(DiceError::Empty);
        }
        let mut pieces = Vec::new();
        let (mut start, mut negative) = (0, false);
        for (i, c) in input.char_indices() {
            if c == '+' || c == '-' {
                pieces.push((negative, &input[start..i]));
                (start, negative) = (i + 1, c == '-');
            }
        }
        pieces.push((negative, &input[start..]));

        let terms = pieces
            .into_iter()
            .map(|(negative, piece)| parse_term(input, piece.trim(), negative))
            .collect::<Result<Vec<_>, _>>()?;
        if terms.len() > MAX_TERMS {
            return Err(DiceError::TooManyTerms);
        }
        let dice: u32 = terms
            .iter()
            .map(|term| match term {
                Term::Dice { count, .. } => *count,
                Term::Constant(_) => 0,
            })
            .sum();
        if dice > MAX_DICE {
            return Err(DiceError::TooManyDice);
        }
        Ok(Self { terms })
    }
}

fn parse_term(input: &str, piece: &str, negative: bool) -> Result<Term, DiceError> {
    if piece.is_empty() {
        return Err(DiceError::InvalidTerm(input.into()));
    }
    let invalid = || DiceError::InvalidTerm(piece.into());
    let out_of_range = || DiceError::OutOfRange(piece.into());
    let is_number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    // Digits only, so a parse error can only be an overflow.
    let number = |s: &str, max: u32| match s.parse::<u32>() {
        Ok(n) if (1..=max).contains(&n) => Ok(n),
        _ => Err(out_of_range()),
    };

    if let Some((count, sides)) = piece.split_once(['d', 'D']) {
        if !(count.is_empty() || is_number(count)) || !is_number(sides) {
            return Err(invalid());
        }
        let count = if count.is_empty() {
            1
        } else {
            number(count, MAX_DICE)?
        };
        let sides = number(sides, MAX_SIDES)?;
        if negative {
            return Err(DiceError::SubtractedDice(piece.into()));
        }
        return Ok(Term::Dice { count, sides });
    }
    if !is_number(piece) {
        return Err(invalid());
    }
    let value = match piece.parse::<u32>() {
        Ok(n) if n <= MAX_CONSTANT => n as i32,
        _ => return Err(out_of_range()),
    };
    Ok(Term::Constant(if negative { -value } else { value }))
}

impl fmt::Display for DiceExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, term) in self.terms.iter().enumerate() {
            let plus = if i > 0 { "+" } else { "" };
            match *term {
                Term::Dice { count, sides } => write!(f, "{plus}{count}d{sides}")?,
                Term::Constant(value) if value < 0 => write!(f, "{value}")?,
                Term::Constant(value) => write!(f, "{plus}{value}")?,
            }
        }
        Ok(())
    }
}

/// Serialized as its normalized text, such as `"2d6+3"`.
impl Serialize for DiceExpr {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Term::{Constant, Dice};

    fn terms(input: &str) -> Vec<Term> {
        input.parse::<DiceExpr>().unwrap().terms().to_vec()
    }

    fn err(input: &str) -> DiceError {
        input.parse::<DiceExpr>().unwrap_err()
    }

    #[test]
    fn parses_ticket_examples() {
        assert_eq!(terms("1d6+2"), [Dice { count: 1, sides: 6 }, Constant(2)]);
        assert_eq!(terms("2d6 + 4"), [Dice { count: 2, sides: 6 }, Constant(4)]);
        assert_eq!(terms("3d4 + 3"), [Dice { count: 3, sides: 4 }, Constant(3)]);
        assert_eq!(
            terms("1d20-1"),
            [
                Dice {
                    count: 1,
                    sides: 20
                },
                Constant(-1)
            ]
        );
    }

    #[test]
    fn accepts_shorthand_case_and_spaces() {
        assert_eq!(
            terms("d20"),
            [Dice {
                count: 1,
                sides: 20
            }]
        );
        assert_eq!(terms("1D8"), [Dice { count: 1, sides: 8 }]);
        assert_eq!(terms("5"), [Constant(5)]);
        assert_eq!(
            terms(" 2d6 +4 "),
            [Dice { count: 2, sides: 6 }, Constant(4)]
        );
    }

    #[test]
    fn display_is_normalized() {
        for (input, shown) in [
            ("2d6 + 4", "2d6+4"),
            ("d20", "1d20"),
            ("1d20 - 1", "1d20-1"),
            ("3-5", "3-5"),
        ] {
            assert_eq!(input.parse::<DiceExpr>().unwrap().to_string(), shown);
        }
    }

    #[test]
    fn serializes_as_string() {
        let expr: DiceExpr = "2d6 + 3".parse().unwrap();
        assert_eq!(serde_json::to_string(&expr).unwrap(), "\"2d6+3\"");
    }

    #[test]
    fn rejects_empty() {
        assert_eq!(err(""), DiceError::Empty);
        assert_eq!(err("  "), DiceError::Empty);
    }

    #[test]
    fn rejects_malformed_terms() {
        for (input, piece) in [("1d", "1d"), ("d", "d"), ("2d6 x", "2d6 x"), ("1 0", "1 0")] {
            assert_eq!(err(input), DiceError::InvalidTerm(piece.into()), "{input}");
        }
        for input in ["1d6+", "+1d6", "-1", "1d6++2"] {
            assert_eq!(err(input), DiceError::InvalidTerm(input.into()), "{input}");
        }
    }

    #[test]
    fn rejects_subtracted_dice() {
        assert_eq!(err("1d6-1d4"), DiceError::SubtractedDice("1d4".into()));
    }

    #[test]
    fn rejects_out_of_range_terms() {
        for (input, piece) in [
            ("0d6", "0d6"),
            ("101d6", "101d6"),
            ("1d0", "1d0"),
            ("1d1001", "1d1001"),
            ("1d6+1001", "1001"),
            ("99999999999d6", "99999999999d6"),
            ("4294967295d6+2d6", "4294967295d6"),
        ] {
            assert_eq!(err(input), DiceError::OutOfRange(piece.into()), "{input}");
        }
    }

    #[test]
    fn rejects_too_many_dice_and_terms() {
        assert_eq!(err("60d6+50d6"), DiceError::TooManyDice);
        assert_eq!(err(&["1"; 21].join("+")), DiceError::TooManyTerms);
        for input in ["100d6", "1d1000", "1d6+1000", "1d6-1000"] {
            assert!(input.parse::<DiceExpr>().is_ok(), "{input}");
        }
        assert!(["1"; 20].join("+").parse::<DiceExpr>().is_ok());
    }

    #[test]
    fn average_rounds_down() {
        for (input, average) in [
            ("2d6", 7),
            ("1d6+2", 5),
            ("2d8+4", 13),
            ("1d20-1", 9),
            ("1d4-3", -1),
        ] {
            assert_eq!(
                input.parse::<DiceExpr>().unwrap().average(),
                average,
                "{input}"
            );
        }
    }
}
