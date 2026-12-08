//! Culture lab model: pops as practice distributions, transmission biases, contamination by a foreign regime, and propaganda versus preference falsification.
//!
//! Prototypes `CultureAndReligion.md` §2.2, §4, §10, §12, §14 and `InterRegimeExchange.md` §4 in reduced form; one step is one year.

mod support;
#[cfg(test)]
mod tests;
mod transmission;

use crate::rng::{RngSplitMix, hash_signed};

/// Number of practice axes each pop carries.
pub const AXIS_COUNT: usize = 5;
/// Index of the elite pop whose practices carry prestige.
pub const ELITE: usize = 0;
/// Years between two contact/prestige summary log lines.
const WINDOW_YEARS: u32 = 5;
/// Maximum number of retained log entries.
const LOG_CAPACITY: usize = 300;
/// Years a survey cannot be repeated after it was commissioned.
const SURVEY_COOLDOWN: u32 = 3;

/// One practice dial axis (a reduced subset of the twelve dials of the design document).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// Kin obligation (dial K).
    Kin,
    /// Acceptance of market exchange (dial T, generalized trust).
    Market,
    /// Religious observance (dials P and S).
    Religion,
    /// Hierarchy acceptance (dial H).
    Hierarchy,
    /// Individualism (dial I).
    Individualism,
}

impl Axis {
    /// All axes in display order.
    pub const ALL: [Axis; AXIS_COUNT] = [
        Axis::Kin,
        Axis::Market,
        Axis::Religion,
        Axis::Hierarchy,
        Axis::Individualism,
    ];

    /// Position of the axis in dial arrays.
    pub fn index(self) -> usize {
        self as usize
    }

    /// English label.
    pub fn label_en(self) -> &'static str {
        ["Kin", "Market", "Religion", "Hierarchy", "Individualism"][self.index()]
    }

    /// Japanese label.
    pub fn label_ja(self) -> &'static str {
        ["親族義務", "市場受容", "宗教的実践", "階層受容", "個人主義"][self.index()]
    }
}

/// Coarse region; pops of the same region transmit to each other strongly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    /// The court city.
    Capital,
    /// Agrarian heartland.
    Core,
    /// Trading port, the contact zone with the foreign regime.
    Port,
    /// Frontier and highlands.
    Frontier,
}

/// A learned-norm distribution on one axis: a mean and a spread, not a point.
#[derive(Clone, Copy, Debug)]
pub struct Dial {
    /// Mean practice in [0, 1].
    pub mean: f64,
    /// Standard deviation of practice inside the pop.
    pub spread: f64,
}

/// A class/region stratum with practice distributions and support state.
#[derive(Clone, Debug)]
pub struct Pop {
    /// English name.
    pub name_en: &'static str,
    /// Japanese name.
    pub name_ja: &'static str,
    /// Region of the pop.
    pub region: Region,
    /// Population share (all pops sum to 1).
    pub size: f64,
    /// Innate openness to outside practice (dial O).
    pub openness: f64,
    /// How hard shocks hit the pop's welfare.
    pub vulnerability: f64,
    /// Welfare without trade or shock.
    pub base_welfare: f64,
    /// Practice distributions on every axis.
    pub dials: [Dial; AXIS_COUNT],
    /// Identity salience in [0, 1]: how sharp the in-group boundary is.
    pub salience: f64,
    /// Salience the pop relaxes to when not provoked.
    pub base_salience: f64,
    /// Current welfare in [0, 1].
    pub welfare: f64,
    /// Practice-regime fit in [0, 1].
    pub fit: f64,
    /// True support for the regime in [0, 1] (hidden from the player).
    pub true_support: f64,
    /// Support the pop reports in public.
    pub reported_support: f64,
    /// Whether the pop has dropped its falsification and speaks openly.
    pub revealed: bool,
    /// Smoothed recent contamination, drives nativist backlash.
    pub contamination_load: f64,
    backlash_cooldown: u32,
}

/// Additive change of a dial mean in one year, split by cause.
#[derive(Clone, Copy, Debug, Default)]
pub struct Contribution {
    /// Pull toward the local majority.
    pub conformist: f64,
    /// Pull toward the elite pop.
    pub prestige: f64,
    /// Pull toward intrinsically sticky variants.
    pub content: f64,
    /// Random drift.
    pub drift: f64,
    /// Pull toward the foreign regime (trade intensity x receptiveness, plus elite conversion).
    pub contact: f64,
}

impl Contribution {
    /// Sum of all causes.
    pub fn total(&self) -> f64 {
        self.conformist + self.prestige + self.content + self.drift + self.contact
    }
}

/// Factors of a pop's receptiveness chi to foreign practice.
#[derive(Clone, Copy, Debug, Default)]
pub struct Receptiveness {
    /// Innate openness.
    pub openness: f64,
    /// Factor from identity salience (1 = no barrier).
    pub salience_factor: f64,
    /// Factor from practice distance to the foreign regime (1 = identical).
    pub distance_factor: f64,
    /// Factor from the elite's alignment with the foreign regime.
    pub elite_factor: f64,
    /// Product, clamped to [0, 2].
    pub chi: f64,
}

/// Last-year breakdown of change for one pop.
#[derive(Clone, Copy, Debug, Default)]
pub struct PopFlow {
    /// Dial-mean contributions per axis.
    pub contributions: [Contribution; AXIS_COUNT],
    /// Receptiveness breakdown.
    pub receptiveness: Receptiveness,
}

/// Adjustable transmission parameters.
#[derive(Clone, Copy, Debug)]
pub struct Params {
    /// Strength of conformist bias.
    pub conformity: f64,
    /// Strength of prestige bias toward the elite.
    pub prestige: f64,
    /// Strength of content bias toward sticky variants.
    pub content: f64,
    /// Amplitude of random drift per year.
    pub drift: f64,
    /// Fraction of the distance to the foreign profile closed per year at chi = 1 and full trade.
    pub contact_rate: f64,
}

/// Which parameter a nudge changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamKind {
    /// [`Params::conformity`].
    Conformity,
    /// [`Params::prestige`].
    Prestige,
}

/// Player-controlled switches.
#[derive(Clone, Copy, Debug)]
pub struct Controls {
    /// Whether a propaganda campaign runs.
    pub propaganda: bool,
    /// Repression level 0..=5.
    pub repression: u8,
    /// Trade intensity 0..=10.
    pub trade: u8,
    /// Whether the elite imitates the foreign regime (prestige vector).
    pub elite_conversion: bool,
}

/// Result of a commissioned survey.
#[derive(Clone, Debug)]
pub struct Survey {
    /// Noisy estimate of true support per pop.
    pub estimates: Vec<f64>,
    /// Year the survey was taken.
    pub taken_at: u32,
    /// Share of respondents answering honestly given the fear at the time.
    pub honesty: f64,
}

/// Something that happened, with the numbers that explain why.
#[derive(Clone, Debug)]
pub enum Event {
    /// Largest foreign-contact shift of a pop over the last window.
    Contact {
        pop: usize,
        axis: Axis,
        delta: f64,
        intensity: f64,
        chi: f64,
    },
    /// Largest prestige-driven shift of a pop over the last window.
    PrestigeShift { pop: usize, axis: Axis, delta: f64 },
    /// A pop reacted to rapid contamination by sharpening its identity.
    Backlash { pop: usize, load: f64 },
    /// Propaganda switched.
    PropagandaSet(bool),
    /// Repression level changed.
    RepressionSet(u8),
    /// Trade intensity changed.
    TradeSet(u8),
    /// Elite conversion switched.
    EliteConversionSet(bool),
    /// An economic shock hit.
    Shock { level: f64 },
    /// Credibility fell below a threshold.
    CredibilityLow { credibility: f64 },
    /// A survey was taken.
    SurveyTaken {
        honesty: f64,
        mean_estimate: f64,
        mean_reported: f64,
    },
    /// Some pops dropped falsification but the hidden gap was small.
    Protest { count: usize, share: f64 },
    /// Preference-falsification cascade: many pops reveal at once.
    Cascade {
        rounds: u32,
        share: f64,
        reported_before: f64,
        reported_after: f64,
        true_mean: f64,
        fear: f64,
        debt: f64,
        shock: f64,
    },
    /// Open opposition reached a majority.
    Crisis,
}

/// A log line: the year and the event.
#[derive(Clone, Debug)]
pub struct LogEntry {
    /// Year of the event.
    pub year: u32,
    /// What happened.
    pub event: Event,
}

/// The whole culture lab state.
pub struct CultureLab {
    /// All pops; index [`ELITE`] is the elite.
    pub pops: Vec<Pop>,
    /// Transmission parameters.
    pub params: Params,
    /// Practice profile the home regime expects (basis of fit).
    pub regime_ideal: [f64; AXIS_COUNT],
    /// Practice profile of the foreign regime.
    pub foreign_profile: [f64; AXIS_COUNT],
    /// Player switches.
    pub controls: Controls,
    /// Propaganda credibility in [0, 1]; debt is `1 - credibility`.
    pub credibility: f64,
    /// Current economic shock level (decays).
    pub shock_level: f64,
    /// Last year's flows per pop.
    pub flows: Vec<PopFlow>,
    /// Latest survey, if any.
    pub survey: Option<Survey>,
    /// Years elapsed.
    pub year: u32,
    /// Event log, oldest first.
    pub log: Vec<LogEntry>,
    /// Whether open opposition has become a majority.
    pub crisis: bool,
    seed: u64,
    rng: RngSplitMix,
    survey_cooldown: u32,
    window_contact: Vec<[f64; AXIS_COUNT]>,
    window_prestige: Vec<[f64; AXIS_COUNT]>,
    warned_levels: u8,
}

/// Static pop table row: name (en, ja), region, size, openness, vulnerability, welfare, dials, salience.
type PopSpec = (
    (&'static str, &'static str),
    Region,
    f64,
    f64,
    f64,
    f64,
    [f64; AXIS_COUNT],
    f64,
);

#[rustfmt::skip]
const POP_SPECS: [PopSpec; 10] = [
    (("Court elite", "宮廷エリート"), Region::Capital, 0.04, 0.5, 0.3, 0.75, [0.55, 0.40, 0.55, 0.80, 0.35], 0.30),
    (("Temple clergy", "寺院聖職者"), Region::Capital, 0.04, 0.2, 0.3, 0.70, [0.60, 0.20, 0.90, 0.85, 0.15], 0.60),
    (("Capital artisans", "都の職人"), Region::Capital, 0.10, 0.5, 0.9, 0.55, [0.50, 0.55, 0.60, 0.65, 0.35], 0.35),
    (("Core farmers", "中核の農民"), Region::Core, 0.22, 0.3, 0.8, 0.50, [0.70, 0.25, 0.70, 0.70, 0.20], 0.45),
    (("Core villagers", "中核の村人"), Region::Core, 0.16, 0.3, 1.0, 0.48, [0.75, 0.20, 0.75, 0.65, 0.15], 0.50),
    (("Port merchants", "港の商人"), Region::Port, 0.07, 0.8, 0.8, 0.65, [0.40, 0.80, 0.45, 0.45, 0.55], 0.25),
    (("Port dockers", "港の荷役"), Region::Port, 0.08, 0.6, 1.1, 0.45, [0.55, 0.45, 0.55, 0.55, 0.30], 0.35),
    (("Frontier herders", "辺境の牧民"), Region::Frontier, 0.09, 0.4, 0.9, 0.46, [0.80, 0.30, 0.50, 0.45, 0.25], 0.65),
    (("Frontier settlers", "辺境の入植者"), Region::Frontier, 0.08, 0.5, 1.0, 0.47, [0.60, 0.40, 0.55, 0.55, 0.35], 0.45),
    (("Highland clans", "高地の氏族"), Region::Frontier, 0.12, 0.15, 0.8, 0.42, [0.90, 0.10, 0.65, 0.60, 0.10], 0.75),
];

impl CultureLab {
    /// Creates the lab with a deterministic initial state for `seed`.
    pub fn new(seed: u64) -> Self {
        let mut rng = RngSplitMix::new(seed);
        let pops: Vec<Pop> = POP_SPECS
            .iter()
            .map(|spec| Self::build_pop(spec, &mut rng))
            .collect();
        let count = pops.len();
        let mut lab = Self {
            pops,
            params: Params {
                conformity: 0.10,
                prestige: 0.06,
                content: 0.03,
                drift: 0.01,
                contact_rate: 0.08,
            },
            regime_ideal: [0.65, 0.30, 0.70, 0.75, 0.25],
            foreign_profile: [0.25, 0.85, 0.30, 0.30, 0.80],
            controls: Controls {
                propaganda: false,
                repression: 2,
                trade: 0,
                elite_conversion: false,
            },
            credibility: 1.0,
            shock_level: 0.0,
            flows: vec![PopFlow::default(); count],
            survey: None,
            year: 0,
            log: Vec::new(),
            crisis: false,
            seed,
            rng,
            survey_cooldown: 0,
            window_contact: vec![[0.0; AXIS_COUNT]; count],
            window_prestige: vec![[0.0; AXIS_COUNT]; count],
            warned_levels: 0,
        };
        lab.update_welfare();
        lab.update_support();
        lab.log.clear();
        lab
    }

    fn build_pop(spec: &PopSpec, rng: &mut RngSplitMix) -> Pop {
        let (name, region, size, openness, vulnerability, welfare, means, salience) = *spec;
        let mut dials = [Dial {
            mean: 0.0,
            spread: 0.1,
        }; AXIS_COUNT];
        for (dial, mean) in dials.iter_mut().zip(means) {
            dial.mean = (mean + (rng.next_f64() - 0.5) * 0.08).clamp(0.02, 0.98);
        }
        Pop {
            name_en: name.0,
            name_ja: name.1,
            region,
            size,
            openness,
            vulnerability,
            base_welfare: welfare + (rng.next_f64() - 0.5) * 0.06,
            dials,
            salience,
            base_salience: salience,
            welfare,
            fit: 0.0,
            true_support: 0.5,
            reported_support: 0.5,
            revealed: false,
            contamination_load: 0.0,
            backlash_cooldown: 0,
        }
    }

    /// Advances one year: transmission and contact, welfare, credibility, support and the falsification cascade.
    pub fn step(&mut self) {
        self.year += 1;
        self.survey_cooldown = self.survey_cooldown.saturating_sub(1);
        self.shock_level *= 0.85;
        self.transmit();
        self.update_backlash();
        self.update_welfare();
        self.update_credibility();
        self.update_support();
        self.flush_window();
    }

    /// Toggles the propaganda campaign.
    pub fn toggle_propaganda(&mut self) {
        self.controls.propaganda = !self.controls.propaganda;
        self.push(Event::PropagandaSet(self.controls.propaganda));
    }

    /// Changes the repression level by `delta`, within 0..=5.
    pub fn change_repression(&mut self, delta: i8) {
        self.controls.repression = shifted(self.controls.repression, delta, 5);
        self.push(Event::RepressionSet(self.controls.repression));
    }

    /// Changes the trade intensity by `delta`, within 0..=10.
    pub fn change_trade(&mut self, delta: i8) {
        self.controls.trade = shifted(self.controls.trade, delta, 10);
        self.push(Event::TradeSet(self.controls.trade));
    }

    /// Toggles elite conversion toward the foreign profile.
    pub fn toggle_elite_conversion(&mut self) {
        self.controls.elite_conversion = !self.controls.elite_conversion;
        self.push(Event::EliteConversionSet(self.controls.elite_conversion));
    }

    /// Triggers an economic shock that decays over the following years.
    pub fn trigger_shock(&mut self) {
        self.shock_level = (self.shock_level + 1.0).min(1.5);
        self.push(Event::Shock {
            level: self.shock_level,
        });
    }

    /// Nudges a transmission parameter by `direction` steps of 0.02.
    pub fn nudge_param(&mut self, kind: ParamKind, direction: i32) {
        let target = match kind {
            ParamKind::Conformity => &mut self.params.conformity,
            ParamKind::Prestige => &mut self.params.prestige,
        };
        *target = (*target + 0.02 * f64::from(direction)).clamp(0.0, 0.4);
    }

    /// Commissions a survey; returns false while it is on cooldown.
    pub fn commission_survey(&mut self) -> bool {
        if self.survey_cooldown > 0 {
            return false;
        }
        let honesty = 1.0 - 0.6 * self.fear();
        let estimates: Vec<f64> = self
            .pops
            .iter()
            .enumerate()
            .map(|(index, pop)| {
                let lie = (1.0 - honesty) * (pop.reported_support - pop.true_support);
                let key = self.seed ^ (u64::from(self.year) << 16) ^ index as u64;
                (pop.true_support + lie + 0.10 * hash_signed(key)).clamp(0.0, 1.0)
            })
            .collect();
        let mean_estimate = self.weighted(|index, _| estimates[index]);
        let mean_reported = self.mean_reported();
        self.survey = Some(Survey {
            estimates,
            taken_at: self.year,
            honesty,
        });
        self.survey_cooldown = SURVEY_COOLDOWN;
        self.push(Event::SurveyTaken {
            honesty,
            mean_estimate,
            mean_reported,
        });
        true
    }

    /// Normalized trade intensity in [0, 1].
    pub fn trade_intensity(&self) -> f64 {
        f64::from(self.controls.trade) / 10.0
    }

    /// Normalized fear of speaking out in [0, 1] (repression level / 5).
    pub fn fear(&self) -> f64 {
        f64::from(self.controls.repression) / 5.0
    }

    /// Credibility debt in [0, 1].
    pub fn debt(&self) -> f64 {
        1.0 - self.credibility
    }

    /// Population-weighted mean of `value(index, pop)`.
    pub fn weighted(&self, value: impl Fn(usize, &Pop) -> f64) -> f64 {
        self.pops
            .iter()
            .enumerate()
            .map(|(i, p)| p.size * value(i, p))
            .sum()
    }

    /// Weighted mean true support.
    pub fn mean_true(&self) -> f64 {
        self.weighted(|_, p| p.true_support)
    }

    /// Weighted mean reported support.
    pub fn mean_reported(&self) -> f64 {
        self.weighted(|_, p| p.reported_support)
    }

    /// Weighted share of pops that speak openly.
    pub fn revealed_share(&self) -> f64 {
        self.weighted(|_, p| if p.revealed { 1.0 } else { 0.0 })
    }

    /// Weighted mean absolute distance of all pops to the foreign profile.
    pub fn mean_foreign_distance(&self) -> f64 {
        self.weighted(|_, p| profile_distance(&p.dials, &self.foreign_profile))
    }

    /// What the player sees as support of a pop: the latest survey estimate (true), else the reported value (false).
    pub fn estimated_support(&self, index: usize) -> (f64, bool) {
        match &self.survey {
            Some(survey) => (survey.estimates[index], true),
            None => (self.pops[index].reported_support, false),
        }
    }

    /// Density of `axis` in `bins` bins over [0, 1], for one pop or weighted over all pops; sums to 1.
    pub fn histogram(&self, axis: Axis, bins: usize, pop: Option<usize>) -> Vec<f64> {
        let mut out = vec![0.0; bins];
        let mut total = 0.0;
        for (index, p) in self.pops.iter().enumerate() {
            if pop.is_some_and(|only| only != index) {
                continue;
            }
            let dial = p.dials[axis.index()];
            let weight = if pop.is_some() { 1.0 } else { p.size };
            for (bin, slot) in out.iter_mut().enumerate() {
                let (lo, hi) = (bin as f64 / bins as f64, (bin + 1) as f64 / bins as f64);
                let mass = weight * (normal_cdf(hi, dial) - normal_cdf(lo, dial));
                *slot += mass;
                total += mass;
            }
        }
        if total > 0.0 {
            out.iter_mut().for_each(|v| *v /= total);
        }
        out
    }

    fn push(&mut self, event: Event) {
        self.log.push(LogEntry {
            year: self.year,
            event,
        });
        if self.log.len() > LOG_CAPACITY {
            self.log.remove(0);
        }
    }

    fn flush_window(&mut self) {
        if !self.year.is_multiple_of(WINDOW_YEARS) {
            return;
        }
        if let Some((pop, axis, delta)) = largest_entry(&self.window_contact) {
            let chi = self.flows[pop].receptiveness.chi;
            let intensity = self.trade_intensity();
            self.push(Event::Contact {
                pop,
                axis,
                delta,
                intensity,
                chi,
            });
        }
        if let Some((pop, axis, delta)) = largest_entry(&self.window_prestige) {
            self.push(Event::PrestigeShift { pop, axis, delta });
        }
        self.window_contact
            .iter_mut()
            .for_each(|w| *w = [0.0; AXIS_COUNT]);
        self.window_prestige
            .iter_mut()
            .for_each(|w| *w = [0.0; AXIS_COUNT]);
    }
}

/// Mean absolute distance between a pop's dial means and a profile.
pub fn profile_distance(dials: &[Dial; AXIS_COUNT], profile: &[f64; AXIS_COUNT]) -> f64 {
    dials
        .iter()
        .zip(profile)
        .map(|(d, p)| (d.mean - p).abs())
        .sum::<f64>()
        / AXIS_COUNT as f64
}

fn shifted(value: u8, delta: i8, max: u8) -> u8 {
    (i16::from(value) + i16::from(delta)).clamp(0, i16::from(max)) as u8
}

/// Finds the pop/axis entry with the largest magnitude, if it is noteworthy.
fn largest_entry(window: &[[f64; AXIS_COUNT]]) -> Option<(usize, Axis, f64)> {
    let mut best: Option<(usize, Axis, f64)> = None;
    for (pop, row) in window.iter().enumerate() {
        for axis in Axis::ALL {
            let value = row[axis.index()];
            if best.is_none_or(|(_, _, b)| value.abs() > b.abs()) {
                best = Some((pop, axis, value));
            }
        }
    }
    best.filter(|(_, _, delta)| delta.abs() >= 0.01)
}

/// Normal CDF of a dial distribution at `x` (Abramowitz-Stegun erf approximation).
fn normal_cdf(x: f64, dial: Dial) -> f64 {
    let z = (x - dial.mean) / (dial.spread.max(1e-3) * std::f64::consts::SQRT_2);
    let t = 1.0 / (1.0 + 0.327_591_1 * z.abs());
    let poly = t
        * (0.254_829_592
            + t * (-0.284_496_736
                + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    let erf = 1.0 - poly * (-z * z).exp();
    0.5 * (1.0 + erf.copysign(z))
}
