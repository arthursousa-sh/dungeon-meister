//! Rolling a [`DiceExpr`], keeping every die so the result can be shown and replayed.

use std::cmp::Ordering;
use std::fmt;

use rand_chacha::rand_core::Rng;
use serde::Serialize;

use crate::expr::{DiceError, DiceExpr, Term};
use crate::rng::roll_die;

/// How the d20 of a roll is rolled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum RollMode {
    Normal,
    /// Roll a second d20 and keep the higher.
    Advantage,
    /// Roll a second d20 and keep the lower.
    Disadvantage,
}

/// The full record of one roll.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Roll {
    pub expr: DiceExpr,
    pub mode: RollMode,
    /// The kept dice, in expression order.
    pub dice: Vec<u32>,
    /// The other d20 under advantage or disadvantage.
    pub dropped: Option<u32>,
    /// The sum of the constants.
    pub modifier: i32,
    pub total: i32,
}

impl DiceExpr {
    /// Rolls every die of the expression. Advantage and disadvantage need an expression with
    /// exactly one die, a d20; the check runs before the generator is touched.
    pub fn roll(&self, rng: &mut impl Rng, mode: RollMode) -> Result<Roll, DiceError> {
        let mut dice_terms = self
            .terms()
            .iter()
            .filter(|term| matches!(term, Term::Dice { .. }));
        let one_d20 = matches!(
            (dice_terms.next(), dice_terms.next()),
            (
                Some(Term::Dice {
                    count: 1,
                    sides: 20
                }),
                None
            )
        );
        if mode != RollMode::Normal && !one_d20 {
            return Err(DiceError::ModeNeedsOneD20);
        }

        let mut dice = Vec::new();
        let mut modifier = 0;
        for term in self.terms() {
            match *term {
                Term::Dice { count, sides } => {
                    dice.extend((0..count).map(|_| roll_die(rng, sides)));
                }
                Term::Constant(value) => modifier += value,
            }
        }
        let dropped = match mode {
            RollMode::Normal => None,
            RollMode::Advantage | RollMode::Disadvantage => {
                let (first, second) = (dice[0], roll_die(rng, 20));
                let keep_second = (mode == RollMode::Advantage) == (second > first);
                dice[0] = if keep_second { second } else { first };
                Some(if keep_second { first } else { second })
            }
        };
        let total = dice.iter().sum::<u32>() as i32 + modifier;
        Ok(Roll {
            expr: self.clone(),
            mode,
            dice,
            dropped,
            modifier,
            total,
        })
    }
}

/// For example `1d20+5 with advantage: [17] (dropped 4) + 5 = 22`.
impl fmt::Display for Roll {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mode = match self.mode {
            RollMode::Normal => "",
            RollMode::Advantage => " with advantage",
            RollMode::Disadvantage => " with disadvantage",
        };
        let dice: Vec<String> = self.dice.iter().map(u32::to_string).collect();
        write!(f, "{}{mode}: [{}]", self.expr, dice.join(", "))?;
        if let Some(dropped) = self.dropped {
            write!(f, " (dropped {dropped})")?;
        }
        match self.modifier.cmp(&0) {
            Ordering::Greater => write!(f, " + {}", self.modifier)?,
            Ordering::Less => write!(f, " - {}", -self.modifier)?,
            Ordering::Equal => {}
        }
        write!(f, " = {}", self.total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DiceRng, Seed, Stream, roll_die};
    use proptest::prelude::*;

    fn expr(input: &str) -> DiceExpr {
        input.parse().unwrap()
    }

    fn roll(seed: u64, input: &str, mode: RollMode) -> Roll {
        let mut rng = DiceRng::new(Seed(seed));
        expr(input).roll(rng.stream(Stream::Rules), mode).unwrap()
    }

    proptest! {
        #[test]
        fn total_within_bounds(seed: u64, count in 1u32..=10, sides in 1u32..=100, k in -50i32..=50) {
            let r = roll(seed, &format!("{count}d{sides}{k:+}"), RollMode::Normal);
            prop_assert_eq!(r.dice.len(), count as usize);
            prop_assert!(r.dice.iter().all(|d| (1..=sides).contains(d)));
            prop_assert_eq!(r.modifier, k);
            prop_assert_eq!(r.total, r.dice.iter().sum::<u32>() as i32 + k);
            let (count, sides) = (count as i32, sides as i32);
            prop_assert!((count + k..=count * sides + k).contains(&r.total));
        }

        #[test]
        fn advantage_keeps_higher_and_records_both(seed: u64) {
            let adv = roll(seed, "1d20+5", RollMode::Advantage);
            let dropped = adv.dropped.unwrap();
            prop_assert!(adv.dice[0] >= dropped && (1..=20).contains(&dropped));
            prop_assert!((1..=20).contains(&adv.dice[0]));
            prop_assert_eq!(adv.total, adv.dice[0] as i32 + 5);

            let dis = roll(seed, "1d20+5", RollMode::Disadvantage);
            let dropped = dis.dropped.unwrap();
            prop_assert!(dis.dice[0] <= dropped && (1..=20).contains(&dis.dice[0]));
            prop_assert_eq!(dis.total, dis.dice[0] as i32 + 5);
        }
    }

    #[test]
    fn normal_roll_has_no_dropped_die() {
        let r = roll(1, "2d6+3", RollMode::Normal);
        assert_eq!(r.dropped, None);
        assert_eq!(r.modifier, 3);
    }

    #[test]
    fn mode_needs_one_d20() {
        for (input, mode) in [
            ("2d6", RollMode::Advantage),
            ("1d20+1d4", RollMode::Advantage),
            ("2d20", RollMode::Advantage),
            ("1d8", RollMode::Disadvantage),
        ] {
            let mut rng = DiceRng::new(Seed(9));
            let result = expr(input).roll(rng.stream(Stream::Rules), mode);
            assert_eq!(result, Err(DiceError::ModeNeedsOneD20), "{input}");
            let fresh = DiceRng::new(Seed(9)).stream(Stream::Rules).next_u32();
            assert_eq!(
                rng.stream(Stream::Rules).next_u32(),
                fresh,
                "{input} consumed the rng"
            );
        }
    }

    #[test]
    fn display_formats() {
        let make = |input: &str, mode, dice: &[u32], dropped| {
            let expr = expr(input);
            let modifier = expr
                .terms()
                .iter()
                .map(|t| match t {
                    Term::Constant(v) => *v,
                    Term::Dice { .. } => 0,
                })
                .sum::<i32>();
            let total = dice.iter().sum::<u32>() as i32 + modifier;
            Roll {
                expr,
                mode,
                dice: dice.to_vec(),
                dropped,
                modifier,
                total,
            }
        };
        let cases = [
            (
                make("2d6+3", RollMode::Normal, &[4, 2], None),
                "2d6+3: [4, 2] + 3 = 9",
            ),
            (
                make("2d6", RollMode::Normal, &[3, 4], None),
                "2d6: [3, 4] = 7",
            ),
            (
                make("1d8-1", RollMode::Normal, &[5], None),
                "1d8-1: [5] - 1 = 4",
            ),
            (
                make("1d20+5", RollMode::Advantage, &[17], Some(4)),
                "1d20+5 with advantage: [17] (dropped 4) + 5 = 22",
            ),
            (
                make("1d20", RollMode::Disadvantage, &[3], Some(15)),
                "1d20 with disadvantage: [3] (dropped 15) = 3",
            ),
        ];
        for (roll, shown) in cases {
            assert_eq!(roll.to_string(), shown);
        }
    }

    #[test]
    fn fixed_sequence_snapshot() {
        let mut rng = DiceRng::new(Seed(42));
        let rules = rng.stream(Stream::Rules);
        let rolls: Vec<Roll> = [
            ("1d20+5", RollMode::Normal),
            ("1d20+5", RollMode::Advantage),
            ("1d20+5", RollMode::Disadvantage),
            ("2d6+3", RollMode::Normal),
            ("3d4+3", RollMode::Normal),
            ("1d8-1", RollMode::Normal),
            ("4d6", RollMode::Normal),
        ]
        .into_iter()
        .map(|(input, mode)| expr(input).roll(rules, mode).unwrap())
        .collect();
        insta::assert_json_snapshot!(rolls);
    }

    /// Chi-square of `n` rolls of a die against the uniform distribution.
    fn chi_square(sides: u32, n: u32) -> f64 {
        let mut rng = DiceRng::new(Seed(2026));
        let mut counts = vec![0u32; sides as usize];
        for _ in 0..n {
            counts[roll_die(rng.stream(Stream::Rules), sides) as usize - 1] += 1;
        }
        let expected = f64::from(n) / f64::from(sides);
        counts
            .iter()
            .map(|&c| (f64::from(c) - expected).powi(2) / expected)
            .sum()
    }

    #[test]
    #[ignore = "statistical: run with --ignored"]
    fn dice_are_uniform() {
        // Critical values at p = 0.001 for 5 and 19 degrees of freedom.
        assert!(chi_square(6, 1_200_000) < 20.52);
        assert!(chi_square(20, 1_200_000) < 43.82);
    }
}
