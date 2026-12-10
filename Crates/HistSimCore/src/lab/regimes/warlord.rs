//! Warlord domain scenario: roving or stationary bandit (Olson 1993); plunder pays today, protection pays only over a long enough horizon.

use super::{ActionError, EventLog, LogLine, clamp01};
use crate::rng::RngSplitMix;

/// Districts the band controls at the start.
pub const DISTRICTS: usize = 5;
/// Officers whose pay is `S_f` and whose loyalty is `S_c`.
pub const OFFICERS: usize = 3;
/// Seasons in the scenario.
pub const SEASONS: u32 = 16;
/// Pay per officer per season, in wealth units.
pub const OFFICER_PAY: f64 = 2.5;
/// Loot of a plundered district in seasons of its output (movable wealth; Olson 1993, the roving bandit).
const LOOT_MULTIPLE: f64 = 2.0;
/// Output multiplier left after plunder (the district is ravaged).
const RAVAGED_OUTPUT: f64 = 0.25;
/// Share of the gap to capacity that a protected district regains per season.
const RECOVERY: f64 = 0.15;
/// Output growth of a protected district at zero tax, and its loss per unit of tax rate (Olson 1993: taxes discourage investment).
const GROWTH_BASE: f64 = 0.10;
const GROWTH_TAX_DRAG: f64 = 0.25;
/// Discount factor per season of a warlord who may be dead tomorrow.
const DISCOUNT: f64 = 0.9;
/// Loyalty lost by an unpaid officer and regained by a paid one.
const UNPAID_LOYALTY_LOSS: f64 = 0.3;
const PAID_LOYALTY_GAIN: f64 = 0.08;
/// An officer below this loyalty defects with a district.
const DEFECTION_LOYALTY: f64 = 0.2;
/// Hazard of losing control per season: base, per unit of rival threat, per unit of officers' disloyalty.
const HAZARD_BASE: f64 = 0.03;
const HAZARD_THREAT: f64 = 0.20;
const HAZARD_DISLOYALTY: f64 = 0.10;
/// Capacity (maximum output) of the five districts.
const CAPACITY: [f64; DISTRICTS] = [14.0, 12.0, 10.0, 9.0, 8.0];

/// What the band does with a district this season.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    /// Keep order and tax the output.
    Protect,
    /// Take the movable wealth now.
    Plunder,
}

/// One district under the band.
#[derive(Clone, Copy, Debug)]
pub struct District {
    /// Maximum output of the district.
    pub capacity: f64,
    /// Current output per season.
    pub output: f64,
    /// Policy for the coming season.
    pub policy: Policy,
    /// False once an officer defected with it.
    pub held: bool,
}

/// Why the scenario ended early.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fall {
    /// A rival or a coup removed the warlord.
    Overthrown,
}

/// State of the warlord-domain scenario.
pub struct WarlordSim {
    season: u32,
    treasury: f64,
    rate: f64,
    districts: [District; DISTRICTS],
    loyalty: Vec<f64>,
    threat: f64,
    fall: Option<Fall>,
    log: EventLog,
    rng: RngSplitMix,
}

/// Present value of protecting a district for an expected horizon: output grows or shrinks with the tax rate.
pub fn present_value_protect(output: f64, capacity: f64, rate: f64, horizon: f64) -> f64 {
    let survive = 1.0 - 1.0 / horizon.max(1.0);
    let weight = DISCOUNT * survive;
    let mut y = output;
    let mut total = 0.0;
    let mut factor = 1.0;
    for _ in 0..60 {
        total += factor * rate * y;
        y = next_protected_output(y, capacity, rate);
        factor *= weight;
    }
    total
}

/// Present value of plundering a district now.
pub fn present_value_plunder(output: f64) -> f64 {
    LOOT_MULTIPLE * output
}

/// Shortest expected horizon (seasons in control) at which protection beats plunder; `None` if never.
pub fn horizon_threshold(output: f64, capacity: f64, rate: f64) -> Option<u32> {
    (1..=60).find(|&h| {
        present_value_protect(output, capacity, rate, f64::from(h)) > present_value_plunder(output)
    })
}

fn next_protected_output(output: f64, capacity: f64, rate: f64) -> f64 {
    let grown =
        output * (1.0 + GROWTH_BASE - GROWTH_TAX_DRAG * rate) + RECOVERY * (capacity - output);
    grown.clamp(0.0, capacity * 1.2)
}

impl WarlordSim {
    /// Creates the scenario with five protected districts and a small treasury.
    pub fn new(seed: u64) -> Self {
        let districts = CAPACITY.map(|capacity| District {
            capacity,
            output: capacity * 0.8,
            policy: Policy::Protect,
            held: true,
        });
        let mut log = EventLog::default();
        log.push(
            "Your band holds five districts. Plunder now, or protect and tax?",
            "あなたの武装集団は5つの地区を押さえている。今略奪するか、守って課税するか。",
        );
        Self {
            season: 1,
            treasury: 12.0,
            rate: 0.30,
            districts,
            loyalty: vec![0.8; OFFICERS],
            threat: 0.2,
            fall: None,
            log,
            rng: RngSplitMix::new(seed ^ 0xA110),
        }
    }

    /// Current season, starting at 1.
    pub fn season(&self) -> u32 {
        self.season
    }
    /// Treasury, the band's `S_f`.
    pub fn treasury(&self) -> f64 {
        self.treasury
    }
    /// Tax rate on protected districts.
    pub fn rate(&self) -> f64 {
        self.rate
    }
    /// The districts.
    pub fn districts(&self) -> &[District; DISTRICTS] {
        &self.districts
    }
    /// Loyalty of each remaining officer, the band's `S_c`.
    pub fn loyalty(&self) -> &[f64] {
        &self.loyalty
    }
    /// Rival threat in [0, 1].
    pub fn threat(&self) -> f64 {
        self.threat
    }
    /// Why the warlord fell, if so.
    pub fn fall(&self) -> Option<Fall> {
        self.fall
    }
    /// Event log with causes.
    pub fn log(&self) -> &EventLog {
        &self.log
    }
    /// True when the scenario has ended.
    pub fn finished(&self) -> bool {
        self.fall.is_some() || self.season > SEASONS
    }
    /// Payroll due each season.
    pub fn payroll(&self) -> f64 {
        self.loyalty.len() as f64 * OFFICER_PAY
    }
    /// Mean officer loyalty (0 with no officers).
    pub fn mean_loyalty(&self) -> f64 {
        if self.loyalty.is_empty() {
            0.0
        } else {
            self.loyalty.iter().sum::<f64>() / self.loyalty.len() as f64
        }
    }

    /// Hazard of losing control this season, from rival threat and officers' disloyalty.
    pub fn hazard(&self) -> f64 {
        HAZARD_BASE + HAZARD_THREAT * self.threat + HAZARD_DISLOYALTY * (1.0 - self.mean_loyalty())
    }

    /// Expected seasons in control, the horizon of the bandit.
    pub fn horizon(&self) -> f64 {
        (1.0 / self.hazard()).min(40.0)
    }

    /// Present value of plundering district `index` now.
    pub fn plunder_value(&self, index: usize) -> f64 {
        present_value_plunder(self.districts[index].output)
    }

    /// Present value of protecting district `index` at the current rate and horizon.
    pub fn protect_value(&self, index: usize) -> f64 {
        let d = &self.districts[index];
        present_value_protect(d.output, d.capacity, self.rate, self.horizon())
    }

    /// Sets the policy of one held district.
    pub fn set_policy(&mut self, index: usize, policy: Policy) -> Result<(), ActionError> {
        if self.finished() {
            return Err(ActionError::Finished);
        }
        if !self.districts[index].held {
            return Err(ActionError::NotApplicable);
        }
        self.districts[index].policy = policy;
        Ok(())
    }

    /// Sets the policy of every held district.
    pub fn set_all(&mut self, policy: Policy) {
        for i in 0..DISTRICTS {
            let _ = self.set_policy(i, policy);
        }
    }

    /// Changes the tax rate by `delta`, within 5-50 %.
    pub fn adjust_rate(&mut self, delta: f64) {
        self.rate = ((self.rate + delta) * 100.0).round().clamp(5.0, 50.0) / 100.0;
    }

    /// Plays one season: income, pay, defections, rival events and the hazard of falling.
    pub fn step(&mut self) -> Result<(), ActionError> {
        if self.finished() {
            return Err(ActionError::Finished);
        }
        let season = self.season;
        let income = self.collect_income();
        self.treasury += income;
        self.pay_officers();
        self.handle_defections();
        self.roll_rival_event();
        self.log.push(
            format!("Season {season}: income {income:.1}, treasury {:.1}, hazard {:.0}% (horizon {:.0} seasons).", self.treasury, self.hazard() * 100.0, self.horizon()),
            format!("第{season}季: 収入{income:.1}、国庫{:.1}、失脚の危険{:.0}%(見込み{:.0}季)。", self.treasury, self.hazard() * 100.0, self.horizon()),
        );
        if self.rng.next_f64() < self.hazard() {
            self.fall = Some(Fall::Overthrown);
            self.log.push(
                "A rival's column and your own officers' silence end your rule.",
                "敵対勢力の攻勢と部下の沈黙により、あなたの支配は終わった。",
            );
        }
        self.season += 1;
        Ok(())
    }

    /// End-of-scenario summary lines.
    pub fn summary(&self) -> Vec<LogLine> {
        let held = self.districts.iter().filter(|d| d.held).count();
        let output: f64 = self
            .districts
            .iter()
            .filter(|d| d.held)
            .map(|d| d.output)
            .sum();
        let mut out = EventLog::default();
        let end = match self.fall {
            Some(Fall::Overthrown) => ("You were overthrown", "あなたは打倒された"),
            None => ("You still rule", "あなたはまだ支配している"),
        };
        out.push(
            format!("{}: season {}, {held} districts, output {output:.1}, treasury {:.1}, {} officers left.", end.0, self.season - 1, self.treasury, self.loyalty.len()),
            format!("{}: 第{}季、地区{held}、産出{output:.1}、国庫{:.1}、残る部下{}人。", end.1, self.season - 1, self.treasury, self.loyalty.len()),
        );
        out.push(
            "Plunder paid at once, but only protection compounds, and only while the horizon is long.",
            "略奪は即座に報われるが、複利で増えるのは保護だけであり、それも見込み期間が長い間に限られる。",
        );
        out.lines().to_vec()
    }

    fn collect_income(&mut self) -> f64 {
        let mut income = 0.0;
        for (i, d) in self.districts.iter_mut().enumerate() {
            if !d.held {
                continue;
            }
            match d.policy {
                Policy::Protect => {
                    income += self.rate * d.output;
                    d.output = next_protected_output(d.output, d.capacity, self.rate);
                }
                Policy::Plunder => {
                    let loot = LOOT_MULTIPLE * d.output;
                    income += loot;
                    d.output *= RAVAGED_OUTPUT;
                    self.log.push(
                        format!(
                            "District {} plundered: loot {loot:.1}, output falls to {:.1}.",
                            i + 1,
                            d.output
                        ),
                        format!(
                            "地区{}を略奪: 戦利品{loot:.1}、産出は{:.1}に落ちた。",
                            i + 1,
                            d.output
                        ),
                    );
                }
            }
        }
        income
    }

    fn pay_officers(&mut self) {
        let mut unpaid = 0;
        for loyalty in &mut self.loyalty {
            if self.treasury >= OFFICER_PAY {
                self.treasury -= OFFICER_PAY;
                *loyalty = clamp01(*loyalty + PAID_LOYALTY_GAIN);
            } else {
                *loyalty = clamp01(*loyalty - UNPAID_LOYALTY_LOSS);
                unpaid += 1;
            }
        }
        if unpaid > 0 {
            self.log.push(
                format!("{unpaid} officers went unpaid (treasury too low): their loyalty falls."),
                format!("国庫不足で部下{unpaid}人が無給となり、忠誠が下がった。"),
            );
        }
    }

    fn handle_defections(&mut self) {
        while let Some(index) = self.loyalty.iter().position(|l| *l < DEFECTION_LOYALTY) {
            self.loyalty.remove(index);
            self.threat = clamp01(self.threat + 0.15);
            let best = self
                .districts
                .iter_mut()
                .filter(|d| d.held)
                .max_by(|a, b| a.output.total_cmp(&b.output));
            let taken = best.map(|d| {
                d.held = false;
                d.output
            });
            self.log.push(
                format!("An unpaid officer defects with the richest district (output {:.1}) and joins the rivals.", taken.unwrap_or(0.0)),
                format!("無給の部下が最も豊かな地区(産出{:.1})を連れて敵側に寝返った。", taken.unwrap_or(0.0)),
            );
        }
    }

    fn roll_rival_event(&mut self) {
        self.threat *= 0.8;
        if self.rng.next_f64() < 0.12 + 0.15 * self.threat {
            self.threat = clamp01(self.threat + 0.35);
            self.log.push(
                "A rival warlord masses on the border: your expected time in control shortens.",
                "敵対する軍閥が国境に集結した。支配が続く見込み期間が短くなる。",
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protection_beats_plunder_only_above_a_horizon_threshold() {
        let threshold = horizon_threshold(10.0, 12.0, 0.3).expect("a threshold exists");
        assert!((3..40).contains(&threshold));
        let plunder = present_value_plunder(10.0);
        assert!(present_value_protect(10.0, 12.0, 0.3, f64::from(threshold - 1)) <= plunder);
        assert!(present_value_protect(10.0, 12.0, 0.3, f64::from(threshold)) > plunder);
        assert!(present_value_protect(10.0, 12.0, 0.3, 1.0) < plunder);
    }

    #[test]
    fn rival_threat_shortens_the_horizon() {
        let mut sim = WarlordSim::new(1);
        let calm = sim.horizon();
        sim.threat = 0.9;
        assert!(sim.horizon() < calm);
    }

    #[test]
    fn plunder_collapses_output_while_protection_grows_it() {
        let mut sim = WarlordSim::new(2);
        sim.set_policy(0, Policy::Plunder).unwrap();
        let (p0, q0) = (sim.districts()[0].output, sim.districts()[1].output);
        sim.step().unwrap();
        assert!(sim.districts()[0].output < p0 * 0.5);
        assert!(sim.districts()[1].output > q0);
    }

    #[test]
    fn unpaid_officers_lose_loyalty_and_defect() {
        let mut sim = WarlordSim::new(3);
        sim.treasury = 0.0;
        sim.rate = 0.05;
        for _ in 0..3 {
            sim.treasury = 0.0;
            let _ = sim.step();
        }
        assert!(sim.loyalty().len() < OFFICERS);
        assert!(sim.districts().iter().any(|d| !d.held));
    }

    #[test]
    fn deterministic_by_seed() {
        let run = |seed| {
            let mut sim = WarlordSim::new(seed);
            while sim.step().is_ok() {}
            (
                sim.treasury().to_bits(),
                sim.season(),
                sim.log().lines().len(),
            )
        };
        assert_eq!(run(5), run(5));
    }
}
