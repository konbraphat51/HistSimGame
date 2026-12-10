//! World-side random shocks, drawn from a stream seeded only by the seed so every host faces the same world.

use crate::rng::RngSplitMix;

/// Period of the business cycle in years (illustrative; Juglar-like cycles of 7-11 years).
const CYCLE_YEARS: f64 = 9.0;
/// Period of the court's fiscal swings in years (illustrative).
const COURT_YEARS: f64 = 7.0;
/// Years between elections or succession events in a patronal regime (illustrative).
pub const ELECTION_PERIOD: u32 = 4;

/// One year of exogenous conditions, identical under every host.
#[derive(Clone, Debug, PartialEq)]
pub struct Shocks {
    /// Demand multiplier around 1 (business cycle plus noise).
    pub demand: f64,
    /// Harvest multiplier (cotton, wool, provincial output).
    pub harvest: f64,
    /// Fraction of allocated inputs that actually arrive.
    pub delivery: f64,
    /// Court treasury level in [0, 1]; low means the court needs money.
    pub treasury: f64,
    /// Strength of rival patrons or rival firms in [0, 1].
    pub rival_power: f64,
    /// True in election or succession years.
    pub election: bool,
    /// Uniform draw for a rival price war.
    pub price_war_u: f64,
    /// Uniform draw for an antitrust case.
    pub antitrust_u: f64,
    /// Uniform draw for a hostile takeover bid.
    pub takeover_u: f64,
    /// Uniform draw for the ministry letting a borrower fail.
    pub ministry_u: f64,
    /// Uniform draw for the fall of a court faction.
    pub faction_u: f64,
    /// Uniform draw for a confiscation.
    pub confiscate_u: f64,
    /// Uniform draw for the patron falling.
    pub patron_u: f64,
    /// Uniform draw for a raid by a rival's patron.
    pub raid_u: f64,
}

/// The world stream: yields the same [`Shocks`] sequence for a given seed.
#[derive(Clone, Debug)]
pub struct World {
    rng: RngSplitMix,
    phase: f64,
    court_phase: f64,
    year: u32,
}

impl World {
    /// Creates the world stream for a seed.
    pub fn new(seed: u64) -> Self {
        let mut rng = RngSplitMix::new(seed ^ 0x57_0AD1);
        let phase = rng.next_f64() * std::f64::consts::TAU;
        let court_phase = rng.next_f64() * std::f64::consts::TAU;
        Self {
            rng,
            phase,
            court_phase,
            year: 0,
        }
    }

    /// Draws the next year's shocks; always consumes the same number of random values.
    pub fn next_year(&mut self) -> Shocks {
        self.year += 1;
        let t = self.year as f64;
        let demand_noise = self.rng.next_f64() * 2.0 - 1.0;
        let harvest_u = self.rng.next_f64();
        let delivery_u = self.rng.next_f64();
        let treasury_noise = self.rng.next_f64() - 0.5;
        let rival_u = self.rng.next_f64();
        let mut draws = [0.0; 8];
        for draw in &mut draws {
            *draw = self.rng.next_f64();
        }
        let cycle = (std::f64::consts::TAU * t / CYCLE_YEARS + self.phase).sin();
        let court = (std::f64::consts::TAU * t / COURT_YEARS + self.court_phase).sin();
        Shocks {
            demand: 1.0 + 0.22 * cycle + 0.08 * demand_noise,
            harvest: 0.78 + 0.4 * harvest_u,
            delivery: 0.6 + 0.4 * delivery_u,
            treasury: (0.5 + 0.35 * court + 0.3 * treasury_noise).clamp(0.0, 1.0),
            rival_power: (0.15 + 0.7 * rival_u * rival_u).clamp(0.0, 1.0),
            election: self.year.is_multiple_of(ELECTION_PERIOD),
            price_war_u: draws[0],
            antitrust_u: draws[1],
            takeover_u: draws[2],
            ministry_u: draws[3],
            faction_u: draws[4],
            confiscate_u: draws[5],
            patron_u: draws[6],
            raid_u: draws[7],
        }
    }
}
