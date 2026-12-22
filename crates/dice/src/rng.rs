//! Seeded random streams: one ChaCha8 stream per subsystem, so rolls in one never shift another.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};

/// The seed of a game: the same seed and the same decisions give the same game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Seed(pub u64);

/// A subsystem with its own random stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// The order is part of the save format: it picks the ChaCha stream and the `word_pos` index.
pub enum Stream {
    Rules = 0,
    Tactics = 1,
    Oracle = 2,
    World = 3,
}

impl Stream {
    pub const ALL: [Stream; 4] = [
        Stream::Rules,
        Stream::Tactics,
        Stream::Oracle,
        Stream::World,
    ];
}

/// The random number generator of a game, with one independent stream per [`Stream`].
#[derive(Clone, Debug)]
pub struct DiceRng {
    seed: Seed,
    streams: [ChaCha8Rng; 4],
}

impl DiceRng {
    pub fn new(seed: Seed) -> Self {
        let streams = Stream::ALL.map(|stream| {
            let mut rng = ChaCha8Rng::seed_from_u64(seed.0);
            rng.set_stream(stream as u64);
            rng
        });
        Self { seed, streams }
    }

    /// The random source of one subsystem.
    pub fn stream(&mut self, stream: Stream) -> &mut impl Rng {
        &mut self.streams[stream as usize]
    }

    /// Where every stream is, so a saved game can continue exactly where it stopped.
    pub fn state(&self) -> RngState {
        RngState {
            seed: self.seed,
            word_pos: self.streams.each_ref().map(ChaCha8Rng::get_word_pos),
        }
    }

    pub fn from_state(state: &RngState) -> Self {
        let mut rng = Self::new(state.seed);
        for (stream, &pos) in rng.streams.iter_mut().zip(&state.word_pos) {
            stream.set_word_pos(pos);
        }
        rng
    }
}

/// Serializable position of a [`DiceRng`]: the seed and the 32-bit word offset of each stream,
/// in [`Stream`] order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RngState {
    pub seed: Seed,
    pub word_pos: [u128; 4],
}

/// Rolls one die with `sides` faces, from 1 to `sides`, without modulo bias.
///
/// # Panics
///
/// If `sides` is 0.
pub fn roll_die(rng: &mut impl Rng, sides: u32) -> u32 {
    assert!(sides > 0, "a die needs at least one side");
    // Largest multiple of `sides` that fits in u32: values at or above it would bias `% sides`.
    let zone = (u32::MAX / sides) * sides;
    loop {
        let x = rng.next_u32();
        if x < zone {
            return x % sides + 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn take(rng: &mut DiceRng, stream: Stream, n: usize) -> Vec<u32> {
        (0..n).map(|_| rng.stream(stream).next_u32()).collect()
    }

    proptest! {
        #[test]
        fn same_seed_gives_same_sequence(seed: u64) {
            let mut a = DiceRng::new(Seed(seed));
            let mut b = DiceRng::new(Seed(seed));
            prop_assert_eq!(take(&mut a, Stream::Rules, 32), take(&mut b, Stream::Rules, 32));
        }

        #[test]
        fn streams_are_independent(seed: u64, k in 0usize..64) {
            let mut only_rules = DiceRng::new(Seed(seed));
            let mut mixed = DiceRng::new(Seed(seed));
            let expected = take(&mut only_rules, Stream::Rules, 16);
            let mut got = Vec::new();
            for _ in 0..16 {
                for other in [Stream::Tactics, Stream::Oracle, Stream::World] {
                    take(&mut mixed, other, k);
                }
                got.push(mixed.stream(Stream::Rules).next_u32());
            }
            prop_assert_eq!(got, expected);
        }

        #[test]
        fn state_round_trips_through_json(seed: u64, n in 0usize..200) {
            let mut rng = DiceRng::new(Seed(seed));
            take(&mut rng, Stream::Rules, n);
            let state = rng.state();
            let json = serde_json::to_string(&state).unwrap();
            let back: RngState = serde_json::from_str(&json).unwrap();
            prop_assert_eq!(back, state);
        }

        #[test]
        fn restored_state_continues_sequence(seed: u64, n in 0usize..200, m in 0usize..200) {
            let mut original = DiceRng::new(Seed(seed));
            take(&mut original, Stream::Rules, n);
            take(&mut original, Stream::World, m);
            let json = serde_json::to_string(&original.state()).unwrap();
            let mut restored = DiceRng::from_state(&serde_json::from_str(&json).unwrap());
            prop_assert_eq!(take(&mut restored, Stream::Rules, 32), take(&mut original, Stream::Rules, 32));
            prop_assert_eq!(take(&mut restored, Stream::World, 32), take(&mut original, Stream::World, 32));
        }
    }

    #[test]
    fn different_seeds_differ() {
        let mut a = DiceRng::new(Seed(1));
        let mut b = DiceRng::new(Seed(2));
        assert_ne!(
            take(&mut a, Stream::Rules, 8),
            take(&mut b, Stream::Rules, 8)
        );
    }

    #[test]
    fn streams_start_differently() {
        let mut rng = DiceRng::new(Seed(7));
        let mut firsts: Vec<u32> = Stream::ALL
            .iter()
            .map(|&s| rng.stream(s).next_u32())
            .collect();
        firsts.sort_unstable();
        firsts.dedup();
        assert_eq!(firsts.len(), 4);
    }

    /// Returns a fixed list of values and panics if asked for more.
    struct FakeRng(std::vec::IntoIter<u32>);

    impl rand_chacha::rand_core::TryRng for FakeRng {
        type Error = std::convert::Infallible;
        fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
            Ok(self.0.next().expect("fake rng ran out of values"))
        }
        fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
            unreachable!("roll_die only uses next_u32")
        }
        fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), Self::Error> {
            unreachable!("roll_die only uses next_u32")
        }
    }

    fn fake(values: Vec<u32>) -> FakeRng {
        FakeRng(values.into_iter())
    }

    proptest! {
        #[test]
        fn die_stays_in_range(seed: u64, sides in 1u32..=1000) {
            let mut rng = DiceRng::new(Seed(seed));
            for _ in 0..64 {
                let value = roll_die(rng.stream(Stream::Rules), sides);
                prop_assert!((1..=sides).contains(&value));
            }
        }
    }

    #[test]
    fn rejects_values_in_the_biased_zone() {
        // For a d6 the zone is 4_294_967_292: that value and above would favour 1 to 4.
        assert_eq!(roll_die(&mut fake(vec![4_294_967_292, 5]), 6), 6);
    }

    #[test]
    fn accepts_the_last_value_below_the_zone() {
        assert_eq!(
            roll_die(&mut fake(vec![4_294_967_291]), 6),
            4_294_967_291 % 6 + 1
        );
    }

    #[test]
    fn one_sided_die_is_always_one() {
        let mut rng = DiceRng::new(Seed(3));
        assert!((0..32).all(|_| roll_die(rng.stream(Stream::Rules), 1) == 1));
    }

    #[test]
    #[should_panic(expected = "a die needs at least one side")]
    fn zero_sides_panics() {
        roll_die(&mut fake(vec![1]), 0);
    }
}
