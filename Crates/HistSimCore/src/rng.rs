//! Deterministic pseudo-random helpers so that simulations are reproducible.

/// SplitMix64 pseudo-random generator.
#[derive(Debug, Clone)]
pub struct RngSplitMix {
    state: u64,
}

impl RngSplitMix {
    /// Creates a generator from a seed.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Returns the next raw 64-bit value.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix(self.state)
    }

    /// Returns a uniform value in [0, 1).
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Hashes a key into a uniform value in [-1, 1); stable across runs, used for display noise.
pub fn hash_signed(key: u64) -> f64 {
    let unit = (mix(key) >> 11) as f64 / (1u64 << 53) as f64;
    unit * 2.0 - 1.0
}

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
