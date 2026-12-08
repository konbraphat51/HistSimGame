//! Monte Carlo over seeds: which region reaches each milestone first, and who leads at the end (design doc §9).

use super::regions::REGION_COUNT;
use super::sim::{Milestone, Sim, argmax};

/// A statistic whose per-region winner distribution is collected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    /// Region that first reached the milestone.
    First(Milestone),
    /// Region with the highest complexity at the end of the run.
    LeaderAtEnd,
    /// Region that led the complexity ranking for the most steps.
    LeaderMostSteps,
}

impl Metric {
    /// Every metric in display order.
    pub const ALL: [Metric; 8] = [
        Metric::First(Milestone::Farming),
        Metric::First(Milestone::Herding),
        Metric::First(Milestone::Cities),
        Metric::First(Milestone::State),
        Metric::First(Milestone::Writing),
        Metric::First(Milestone::Metallurgy),
        Metric::LeaderAtEnd,
        Metric::LeaderMostSteps,
    ];

    /// Position in `ALL`.
    pub fn index(self) -> usize {
        match self {
            Metric::First(milestone) => milestone.index(),
            Metric::LeaderAtEnd => 6,
            Metric::LeaderMostSteps => 7,
        }
    }
}

impl Sim {
    /// Winning region of a metric in this world, or `None` if nobody reached it.
    pub fn outcome(&self, metric: Metric) -> Option<usize> {
        match metric {
            Metric::First(milestone) => self.first_mover(milestone),
            Metric::LeaderAtEnd => Some(self.leader()),
            Metric::LeaderMostSteps => {
                let steps = self.lead_steps();
                (steps.iter().sum::<u32>() > 0).then(|| argmax(steps.iter().map(|&n| f64::from(n))))
            }
        }
    }
}

/// Winner histograms over many seeds.
#[derive(Debug, Clone)]
pub struct MonteCarloReport {
    /// Number of runs.
    pub runs: usize,
    /// Base seed; run `k` used `base_seed + k`.
    pub base_seed: u64,
    counts: Vec<[u32; REGION_COUNT]>,
    never: [u32; 8],
}

/// Runs `runs` complete worlds with seeds `base_seed ..` and tallies the winners of every metric.
pub fn run_monte_carlo(base_seed: u64, runs: usize) -> MonteCarloReport {
    let mut report = MonteCarloReport {
        runs,
        base_seed,
        counts: vec![[0; REGION_COUNT]; Metric::ALL.len()],
        never: [0; 8],
    };
    for k in 0..runs {
        let mut sim = Sim::new(base_seed.wrapping_add(k as u64), false);
        sim.run_to_end();
        report.add(&sim);
    }
    report
}

impl MonteCarloReport {
    /// Adds the outcomes of one finished world.
    pub fn add(&mut self, sim: &Sim) {
        for metric in Metric::ALL {
            match sim.outcome(metric) {
                Some(region) => self.counts[metric.index()][region] += 1,
                None => self.never[metric.index()] += 1,
            }
        }
    }

    /// Runs in which `region` won `metric`.
    pub fn count(&self, metric: Metric, region: usize) -> u32 {
        self.counts[metric.index()][region]
    }

    /// Share of runs in which `region` won `metric`.
    pub fn share(&self, metric: Metric, region: usize) -> f64 {
        f64::from(self.count(metric, region)) / self.runs.max(1) as f64
    }

    /// Share of runs in which nobody reached the metric.
    pub fn never_share(&self, metric: Metric) -> f64 {
        f64::from(self.never[metric.index()]) / self.runs.max(1) as f64
    }

    /// Regions with at least one win, sorted by descending share.
    pub fn ranked(&self, metric: Metric) -> Vec<(usize, f64)> {
        let mut ranked: Vec<(usize, f64)> = (0..REGION_COUNT)
            .filter(|&r| self.count(metric, r) > 0)
            .map(|r| (r, self.share(metric, r)))
            .collect();
        ranked.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.0.cmp(&b.0))
        });
        ranked
    }

    /// Shannon entropy of the winner distribution in bits.
    pub fn entropy_bits(&self, metric: Metric) -> f64 {
        self.ranked(metric)
            .iter()
            .map(|&(_, p)| -p * p.log2())
            .sum()
    }

    /// Largest single-region share of a metric.
    pub fn top_share(&self, metric: Metric) -> f64 {
        self.ranked(metric).first().map_or(0.0, |&(_, p)| p)
    }

    /// Share of all first-mover and leader outcomes won by `region`, across every metric.
    pub fn overall_share(&self, region: usize) -> f64 {
        let wins: u32 = Metric::ALL.iter().map(|&m| self.count(m, region)).sum();
        f64::from(wins) / (self.runs.max(1) * Metric::ALL.len()) as f64
    }
}
