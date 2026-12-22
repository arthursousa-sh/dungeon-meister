//! Dice notation parsing and rolling, with injectable randomness for deterministic tests.

mod rng;

pub use rand_chacha::rand_core::Rng;
pub use rng::{DiceRng, RngState, Seed, Stream, roll_die};
