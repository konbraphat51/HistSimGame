//! Fearon-style bargaining model of war: beliefs, bargaining range, the three failure mechanisms, signals and learning from battle.

use super::sample_normal;
use crate::rng::RngSplitMix;

/// Years over which power shifts are weighed (Powell-style commitment problem).
pub const HORIZON: usize = 10;
const CONTEST_EXPONENT: f64 = 2.0;
const BATTLE_OBSERVATION_SIGMA: f64 = 0.12;

/// Index of the player's polity.
pub const PLAYER: usize = 0;
/// Index of the opponent polity.
pub const RIVAL: usize = 1;

/// Fearon's three rationalist explanations of war.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mechanism {
    /// Private information with incentives to misrepresent: beliefs are inconsistent.
    PrivateInformation,
    /// Shifting power: the rising side cannot promise not to exploit later.
    CommitmentProblem,
    /// The stake cannot be split.
    Indivisibility,
}

/// Teaching scenarios, one per mechanism plus a control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScenarioKind {
    /// Both sides underestimate the other; divisible stake.
    PrivateInformation,
    /// Accurate beliefs, but the rival is rising fast.
    RisingRival,
    /// Accurate beliefs, static power, but the stake is a holy city.
    HolyCity,
    /// Accurate beliefs, divisible stake: peace is available.
    ConsistentDivisible,
}

impl ScenarioKind {
    /// All scenarios in cycling order.
    pub const ALL: [ScenarioKind; 4] = [
        ScenarioKind::PrivateInformation,
        ScenarioKind::RisingRival,
        ScenarioKind::HolyCity,
        ScenarioKind::ConsistentDivisible,
    ];

    /// The next scenario in the cycle.
    pub fn next(self) -> ScenarioKind {
        let index = ScenarioKind::ALL
            .iter()
            .position(|k| *k == self)
            .unwrap_or(0);
        ScenarioKind::ALL[(index + 1) % ScenarioKind::ALL.len()]
    }
}

/// A polity's real military capability and its trajectory.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Polity {
    /// Military capability (arbitrary units).
    pub capability: f64,
    /// Yearly relative growth of capability.
    pub growth: f64,
    /// Cost of war as a share of the stake.
    pub war_cost: f64,
}

/// A log-normal belief about the opponent's capability.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Belief {
    /// Mean of the log capability.
    pub mean_log: f64,
    /// Standard deviation of the log capability.
    pub sigma: f64,
}

impl Belief {
    /// Moves the mean toward `truth_log` by `pull` and multiplies the uncertainty.
    fn sharpen(&mut self, truth_log: f64, pull: f64, sigma_factor: f64) {
        self.mean_log += (truth_log - self.mean_log) * pull;
        self.sigma *= sigma_factor;
    }

    /// Bayesian update with a noisy observation of the log capability.
    fn observe(&mut self, observed_log: f64, noise_sigma: f64) {
        let prior = 1.0 / (self.sigma * self.sigma);
        let likelihood = 1.0 / (noise_sigma * noise_sigma);
        self.mean_log = (self.mean_log * prior + observed_log * likelihood) / (prior + likelihood);
        self.sigma = (1.0 / (prior + likelihood)).sqrt();
    }
}

/// Where the dispute stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    /// Talking.
    Negotiating,
    /// Fighting.
    War,
    /// Agreed at this share for the player.
    Settled(f64),
}

/// Entries of the bargaining log, localized by the UI.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BargainEvent {
    /// A year passed.
    YearPassed,
    /// War broke out with this leading mechanism.
    WarBroke(Mechanism),
    /// The player mobilized (costly signal).
    Mobilized,
    /// The player revealed information (cheap, partly credible).
    Revealed,
    /// The rival boasted about its strength.
    RivalBluffed,
    /// A battle: whether the player won and the new gap between estimates.
    Battle { player_won: bool, gap: f64 },
    /// Offer accepted.
    Accepted(f64),
    /// Offer rejected by this polity index.
    Rejected { share: f64, by: usize },
    /// A settlement range exists again.
    RangeOpened,
}

/// A timestamped log entry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BargainLogEntry {
    /// Year.
    pub year: u32,
    /// What happened.
    pub event: BargainEvent,
}

/// Result of analyzing why talks succeed or fail.
#[derive(Clone, Debug)]
pub struct Diagnosis {
    /// Each side's own estimate of the player's winning probability.
    pub estimates: [f64; 2],
    /// Estimate interval (+-1 sigma of the belief) per side.
    pub intervals: [(f64, f64); 2],
    /// Player's minimum acceptable share and the rival's maximum, given today's beliefs.
    pub thresholds: (f64, f64),
    /// Settlement range under all effects, if any.
    pub settlement: Option<(f64, f64)>,
    /// The player's true winning chance today (hidden from both).
    pub true_chance: f64,
    /// Range with true capabilities and today's power (hidden from both).
    pub true_range: (f64, f64),
    /// Optimism gap: the player's estimate minus the rival's estimate of the player's chance.
    pub optimism_gap: f64,
    /// Sum of both war costs.
    pub cost_total: f64,
    /// Largest swing of the player's winning chance within the horizon.
    pub power_shift: f64,
    /// The side that is declining, if the shift is non-trivial.
    pub declining: Option<usize>,
    /// Active failure mechanisms; empty when a settlement exists.
    pub mechanisms: Vec<Mechanism>,
}

/// The bargaining game between the player and a rival over one stake.
#[derive(Clone, Debug)]
pub struct Bargaining {
    /// Scenario.
    pub kind: ScenarioKind,
    /// True polities `[player, rival]`.
    pub polities: [Polity; 2],
    /// `beliefs[i]` is what polity i believes about the other's capability.
    pub beliefs: [Belief; 2],
    /// Whether the stake is indivisible.
    pub indivisible: bool,
    /// Where it stands.
    pub status: Status,
    /// Years elapsed.
    pub year: u32,
    /// Readiness of the player's mobilization (0-1, decays).
    pub readiness: f64,
    /// Total treasury burnt on mobilization.
    pub sunk_cost: f64,
    /// Battles fought.
    pub battles: u32,
    /// Offer slider: the player's share of the stake.
    pub offer: f64,
    /// Log, oldest first.
    pub log: Vec<BargainLogEntry>,
    bluff: f64,
    rng: RngSplitMix,
}

#[derive(Clone, Copy)]
enum Lens {
    Subjective,
    Objective,
}

impl Bargaining {
    /// Builds a scenario; the seed varies strengths, costs and the size of the misjudgements.
    pub fn new(kind: ScenarioKind, seed: u64) -> Self {
        let mut rng = RngSplitMix::new(seed ^ 0xBA46_A1D0);
        let (u0, u1, u2, u3) = (
            rng.next_f64(),
            rng.next_f64(),
            rng.next_f64(),
            rng.next_f64(),
        );
        let mut player = Polity {
            capability: 100.0,
            growth: 0.0,
            war_cost: 0.06,
        };
        let mut rival = player;
        rival.capability = 100.0 * (0.9 + 0.2 * u0);
        let accurate = Belief {
            mean_log: 0.0,
            sigma: 0.05,
        };
        let mut beliefs = [accurate, accurate];
        let mut indivisible = false;
        let mut bluff = 1.0;
        match kind {
            ScenarioKind::PrivateInformation => {
                player.war_cost = 0.05 + 0.03 * u1;
                rival.war_cost = 0.05 + 0.03 * u1;
                beliefs[PLAYER].mean_log = -(0.22 + 0.12 * u2);
                beliefs[RIVAL].mean_log = -(0.22 + 0.12 * u3);
                beliefs[PLAYER].sigma = 0.35;
                beliefs[RIVAL].sigma = 0.35;
                bluff = 1.3;
            }
            ScenarioKind::RisingRival => {
                player.war_cost = 0.05;
                rival.war_cost = 0.05;
                rival.capability = 100.0 * (0.85 + 0.1 * u0);
                rival.growth = 0.06 + 0.02 * u1;
            }
            ScenarioKind::HolyCity => indivisible = true,
            ScenarioKind::ConsistentDivisible => {}
        }
        beliefs[PLAYER].mean_log += rival.capability.ln();
        beliefs[RIVAL].mean_log += player.capability.ln();
        let mut game = Self {
            kind,
            polities: [player, rival],
            beliefs,
            indivisible,
            status: Status::Negotiating,
            year: 0,
            readiness: 0.0,
            sunk_cost: 0.0,
            battles: 0,
            offer: 0.5,
            log: Vec::new(),
            bluff,
            rng,
        };
        game.offer = game.diagnose().estimates[PLAYER].clamp(0.0, 1.0);
        game
    }

    fn effective_capability(&self, side: usize) -> f64 {
        let boost = if side == PLAYER {
            1.0 + 0.08 * self.readiness
        } else {
            1.0
        };
        self.polities[side].capability * boost
    }

    fn contest(player_cap: f64, rival_cap: f64) -> f64 {
        let a = player_cap.powf(CONTEST_EXPONENT);
        a / (a + rival_cap.powf(CONTEST_EXPONENT))
    }

    /// The player's winning chance in year `t` as seen by `viewer`, or objectively.
    fn win_chance(&self, viewer: usize, lens: Lens, t: usize) -> f64 {
        let years = t as i32;
        let grow = |side: usize| (1.0 + self.polities[side].growth).powi(years);
        let (cap_player, cap_rival) = match lens {
            Lens::Objective => (
                self.effective_capability(PLAYER),
                self.effective_capability(RIVAL),
            ),
            Lens::Subjective if viewer == PLAYER => (
                self.effective_capability(PLAYER),
                self.beliefs[PLAYER].mean_log.exp(),
            ),
            Lens::Subjective => (
                self.beliefs[RIVAL].mean_log.exp(),
                self.effective_capability(RIVAL),
            ),
        };
        Self::contest(cap_player * grow(PLAYER), cap_rival * grow(RIVAL))
    }

    /// Lowest share the player accepts: its war payoff in every year it expects.
    fn player_floor(&self, lens: Lens, trend: bool) -> f64 {
        let cost = self.polities[PLAYER].war_cost;
        (0..self.years(trend))
            .map(|t| self.win_chance(PLAYER, lens, t) - cost)
            .fold(f64::MIN, f64::max)
    }

    /// Highest share the rival concedes: the player's chance in its own eyes plus its war cost, in the worst year.
    fn rival_ceiling(&self, lens: Lens, trend: bool) -> f64 {
        let cost = self.polities[RIVAL].war_cost;
        (0..self.years(trend))
            .map(|t| self.win_chance(RIVAL, lens, t) + cost)
            .fold(f64::MAX, f64::min)
    }

    fn years(&self, trend: bool) -> usize {
        if trend { HORIZON } else { 1 }
    }

    fn accepts(&self, side: usize, x: f64, lens: Lens, trend: bool) -> bool {
        if side == PLAYER {
            x + 1e-9 >= self.player_floor(lens, trend)
        } else {
            x <= self.rival_ceiling(lens, trend) + 1e-9
        }
    }

    /// Shares that hold in every year for both sides; `lumpy` restricts to winner-takes-all outcomes.
    fn settlement_range(&self, lens: Lens, trend: bool, lumpy: bool) -> Option<(f64, f64)> {
        let lo = self.player_floor(lens, trend).max(0.0);
        let hi = self.rival_ceiling(lens, trend).min(1.0);
        if !lumpy {
            return (lo <= hi).then_some((lo, hi));
        }
        let ends: Vec<f64> = [0.0, 1.0]
            .into_iter()
            .filter(|x| {
                self.accepts(PLAYER, *x, lens, trend) && self.accepts(RIVAL, *x, lens, trend)
            })
            .collect();
        Some((*ends.first()?, *ends.last()?))
    }

    fn interval(&self, side: usize) -> (f64, f64) {
        let belief = self.beliefs[side];
        let at = |sigma_sign: f64| {
            let believed = (belief.mean_log + sigma_sign * belief.sigma).exp();
            if side == PLAYER {
                Self::contest(self.effective_capability(PLAYER), believed)
            } else {
                Self::contest(believed, self.effective_capability(RIVAL))
            }
        };
        let (a, b) = (at(-1.0), at(1.0));
        (a.min(b), a.max(b))
    }

    /// Analyzes today's bargaining situation and names the failure mechanisms.
    pub fn diagnose(&self) -> Diagnosis {
        let costs = [
            self.polities[PLAYER].war_cost,
            self.polities[RIVAL].war_cost,
        ];
        let estimates = [
            self.win_chance(PLAYER, Lens::Subjective, 0),
            self.win_chance(RIVAL, Lens::Subjective, 0),
        ];
        let true_p = self.win_chance(PLAYER, Lens::Objective, 0);
        let settlement = self.settlement_range(Lens::Subjective, true, self.indivisible);
        let mut mechanisms = Vec::new();
        if settlement.is_none() {
            if self
                .settlement_range(Lens::Subjective, false, false)
                .is_none()
            {
                mechanisms.push(Mechanism::PrivateInformation);
            }
            if self
                .settlement_range(Lens::Objective, true, false)
                .is_none()
            {
                mechanisms.push(Mechanism::CommitmentProblem);
            }
            if self.indivisible {
                mechanisms.push(Mechanism::Indivisibility);
            }
            if mechanisms.is_empty() {
                mechanisms.push(Mechanism::PrivateInformation);
            }
        }
        let (shift, declining) = self.power_shift();
        Diagnosis {
            estimates,
            intervals: [self.interval(PLAYER), self.interval(RIVAL)],
            thresholds: (
                estimates[PLAYER] - costs[PLAYER],
                estimates[RIVAL] + costs[RIVAL],
            ),
            settlement,
            true_chance: true_p,
            true_range: (true_p - costs[PLAYER], true_p + costs[RIVAL]),
            optimism_gap: estimates[PLAYER] - estimates[RIVAL],
            cost_total: costs[PLAYER] + costs[RIVAL],
            power_shift: shift,
            declining,
            mechanisms,
        }
    }

    /// Largest swing of the player's chance within the horizon and who declines.
    fn power_shift(&self) -> (f64, Option<usize>) {
        let now = self.win_chance(PLAYER, Lens::Objective, 0);
        let later: Vec<f64> = (0..HORIZON)
            .map(|t| self.win_chance(PLAYER, Lens::Objective, t))
            .collect();
        let fall = now - later.iter().copied().fold(f64::MAX, f64::min);
        let rise = later.iter().copied().fold(f64::MIN, f64::max) - now;
        if fall > 0.005 && fall >= rise {
            (fall, Some(PLAYER))
        } else if rise > 0.005 {
            (rise, Some(RIVAL))
        } else {
            (0.0, None)
        }
    }

    fn push(&mut self, event: BargainEvent) {
        self.log.push(BargainLogEntry {
            year: self.year,
            event,
        });
        if self.log.len() > 40 {
            self.log.remove(0);
        }
    }

    /// Moves the offer slider (clamped, snapped when the stake is indivisible).
    pub fn adjust_offer(&mut self, delta: f64) {
        self.offer = (self.offer + delta).clamp(0.0, 1.0);
    }

    /// The offer as it would be tabled: lumpy stakes force winner-takes-all.
    pub fn tabled_offer(&self) -> f64 {
        if self.indivisible {
            if self.offer >= 0.5 { 1.0 } else { 0.0 }
        } else {
            self.offer
        }
    }

    /// Tables the current offer; returns whether it was accepted.
    pub fn make_offer(&mut self) -> bool {
        if matches!(self.status, Status::Settled(_)) {
            return false;
        }
        let x = self.tabled_offer();
        let player_ok = self.accepts(PLAYER, x, Lens::Subjective, true);
        let rival_ok = self.accepts(RIVAL, x, Lens::Subjective, true);
        if player_ok && rival_ok {
            self.status = Status::Settled(x);
            self.push(BargainEvent::Accepted(x));
            return true;
        }
        let by = if rival_ok { PLAYER } else { RIVAL };
        self.push(BargainEvent::Rejected { share: x, by });
        false
    }

    /// Mobilizes: a costly signal that makes the player's strength credible.
    pub fn mobilize(&mut self) {
        if matches!(self.status, Status::Settled(_)) {
            return;
        }
        self.readiness = 1.0;
        self.sunk_cost += 0.03;
        let truth = self.effective_capability(PLAYER).ln();
        self.beliefs[RIVAL].sharpen(truth, 0.6, 0.5);
        self.push(BargainEvent::Mobilized);
        self.refresh_war_status();
    }

    /// Reveals information: cheap talk the rival only partly believes, and it leaks weaknesses.
    pub fn reveal(&mut self) {
        if matches!(self.status, Status::Settled(_)) {
            return;
        }
        let truth = self.effective_capability(PLAYER).ln();
        self.beliefs[RIVAL].sharpen(truth, 0.25, 0.8);
        self.polities[PLAYER].capability *= 0.98;
        self.push(BargainEvent::Revealed);
        self.refresh_war_status();
    }

    /// Fights a limited battle: both lose strength and both learn about the other.
    pub fn fight_battle(&mut self) {
        if matches!(self.status, Status::Settled(_)) {
            return;
        }
        self.status = Status::War;
        let chance = self.win_chance(PLAYER, Lens::Objective, 0);
        let player_won = self.rng.next_f64() < chance;
        for side in [PLAYER, RIVAL] {
            let loser = (side == PLAYER) != player_won;
            let loss = self.polities[side].war_cost * 0.5 + if loser { 0.04 } else { 0.0 };
            self.polities[side].capability *= 1.0 - loss;
        }
        for observer in [PLAYER, RIVAL] {
            let target = 1 - observer;
            let noise = BATTLE_OBSERVATION_SIGMA * sample_normal(&mut self.rng);
            let observed = self.effective_capability(target).ln() + noise;
            self.beliefs[observer].observe(observed, BATTLE_OBSERVATION_SIGMA);
        }
        self.battles += 1;
        let gap = self.diagnose().optimism_gap;
        self.push(BargainEvent::Battle { player_won, gap });
        self.refresh_war_status();
    }

    /// Advances one year: power shifts, readiness decays, the rival may bluff, talks may fail.
    pub fn advance_year(&mut self) {
        if matches!(self.status, Status::Settled(_)) {
            return;
        }
        self.year += 1;
        for polity in &mut self.polities {
            polity.capability *= 1.0 + polity.growth;
        }
        if self.readiness > 0.0 {
            self.sunk_cost += 0.03 * self.readiness;
        }
        self.readiness *= 0.6;
        self.push(BargainEvent::YearPassed);
        if self.bluff > 1.0 && self.status == Status::Negotiating {
            let claim = (self.polities[RIVAL].capability * self.bluff).ln();
            self.beliefs[PLAYER].sharpen(claim, 0.1, 1.0);
            self.push(BargainEvent::RivalBluffed);
        }
        self.refresh_war_status();
    }

    /// Starts war when no settlement exists; reports when a range opens during war.
    fn refresh_war_status(&mut self) {
        let diagnosis = self.diagnose();
        match (self.status, diagnosis.settlement) {
            (Status::Negotiating, None) => {
                self.status = Status::War;
                let lead = diagnosis
                    .mechanisms
                    .first()
                    .copied()
                    .unwrap_or(Mechanism::PrivateInformation);
                self.push(BargainEvent::WarBroke(lead));
            }
            (Status::War, Some(_)) => self.push(BargainEvent::RangeOpened),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consistent_beliefs_and_divisible_stake_allow_settlement() {
        for seed in 1..8 {
            let game = Bargaining::new(ScenarioKind::ConsistentDivisible, seed);
            let diagnosis = game.diagnose();
            assert!(diagnosis.settlement.is_some(), "seed {seed}");
            assert!(diagnosis.mechanisms.is_empty());
        }
    }

    #[test]
    fn peaceful_offer_inside_range_is_accepted() {
        let mut game = Bargaining::new(ScenarioKind::ConsistentDivisible, 3);
        let (lo, hi) = game.diagnose().settlement.unwrap();
        game.offer = (lo + hi) / 2.0;
        assert!(game.make_offer());
        assert!(matches!(game.status, Status::Settled(_)));
    }

    #[test]
    fn private_information_breaks_the_range_and_causes_war() {
        for seed in 1..8 {
            let mut game = Bargaining::new(ScenarioKind::PrivateInformation, seed);
            let diagnosis = game.diagnose();
            assert!(diagnosis.settlement.is_none(), "seed {seed}");
            assert!(diagnosis.optimism_gap > diagnosis.cost_total);
            assert_eq!(diagnosis.mechanisms, vec![Mechanism::PrivateInformation]);
            game.advance_year();
            assert_eq!(game.status, Status::War);
        }
    }

    #[test]
    fn battles_reveal_information_and_beliefs_converge() {
        for seed in 1..8 {
            let mut game = Bargaining::new(ScenarioKind::PrivateInformation, seed);
            let gap_before = game.diagnose().optimism_gap;
            let mut battles = 0;
            while game.diagnose().settlement.is_none() && battles < 8 {
                game.fight_battle();
                battles += 1;
            }
            let diagnosis = game.diagnose();
            assert!(
                diagnosis.settlement.is_some(),
                "seed {seed} after {battles}"
            );
            assert!(diagnosis.optimism_gap < gap_before);
            assert!(game.beliefs[PLAYER].sigma < 0.35);
        }
    }

    #[test]
    fn rising_rival_creates_a_commitment_problem() {
        for seed in 1..8 {
            let game = Bargaining::new(ScenarioKind::RisingRival, seed);
            assert!(
                game.settlement_range(Lens::Objective, false, false)
                    .is_some(),
                "static range exists, seed {seed}"
            );
            let diagnosis = game.diagnose();
            assert!(diagnosis.mechanisms.contains(&Mechanism::CommitmentProblem));
            assert!(diagnosis.power_shift > diagnosis.cost_total);
            assert_eq!(diagnosis.declining, Some(PLAYER));
        }
    }

    #[test]
    fn indivisible_stake_blocks_peace_despite_a_range() {
        let game = Bargaining::new(ScenarioKind::HolyCity, 4);
        let diagnosis = game.diagnose();
        assert!(diagnosis.thresholds.0 < diagnosis.thresholds.1);
        assert_eq!(diagnosis.mechanisms, vec![Mechanism::Indivisibility]);
    }

    #[test]
    fn mobilizing_makes_the_signal_credible() {
        let mut game = Bargaining::new(ScenarioKind::PrivateInformation, 2);
        let before = game.beliefs[RIVAL];
        game.mobilize();
        assert!(game.beliefs[RIVAL].sigma < before.sigma);
        assert!(game.sunk_cost > 0.0);
        assert!(game.readiness > 0.9);
    }

    #[test]
    fn bargaining_is_deterministic() {
        let run = |seed| {
            let mut game = Bargaining::new(ScenarioKind::PrivateInformation, seed);
            game.advance_year();
            game.fight_battle();
            game.fight_battle();
            (game.beliefs, game.polities, game.log.len())
        };
        assert_eq!(run(5), run(5));
    }
}
