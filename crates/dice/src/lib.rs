//! Dice notation parsing and rolling, with injectable randomness for deterministic tests.

mod expr;
mod rng;
mod roll;

pub use expr::{DiceError, DiceExpr, Term};

pub use rand_chacha::rand_core::Rng;
pub use rng::{DiceRng, RngState, Seed, Stream, roll_die};
pub use roll::{Roll, RollMode};
