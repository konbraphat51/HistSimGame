//! The stepwise development simulation: population, domestication, diffusion, innovation and shocks per region.

use super::formulas::{
    RegionEnv, capacity, complexity, connectivity_factor, farmable, forager_density,
    internal_contact, population_factor,
};
use super::regions::{REGION_COUNT, REGIONS, Topology};
use crate::rng::RngSplitMix;

/// First simulated year (about 12,000 BP, before the first farming).
pub const START_YEAR: i32 = -10_000;
/// Years per simulation step.
pub const STEP_YEARS: i32 = 100;
/// Number of steps until about AD 1500.
pub const TOTAL_STEPS: u32 = 115;

/// A development milestone whose first-mover region is recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Milestone {
    /// Cultivation of local or imported crops begins.
    Farming,
    /// Herding of domesticated large mammals begins.
    Herding,
    /// Farming-based population concentration large enough for cities.
    Cities,
    /// Organizational complexity reaches the state threshold.
    State,
    /// Writing for administration appears or is adopted.
    Writing,
    /// Metallurgy appears or is adopted.
    Metallurgy,
}

impl Milestone {
    /// Every milestone in display order.
    pub const ALL: [Milestone; 6] = [
        Milestone::Farming,
        Milestone::Herding,
        Milestone::Cities,
        Milestone::State,
        Milestone::Writing,
        Milestone::Metallurgy,
    ];

    /// Position in `ALL`.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// How a region got a milestone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Origin {
    /// Independent local invention or domestication.
    Local,
    /// Adopted from a neighbouring region.
    Diffused {
        /// Region the trait came from.
        from: usize,
    },
    /// A threshold on a continuous quantity was crossed.
    Threshold,
}

/// Record that a region reached a milestone.
#[derive(Debug, Clone, Copy)]
pub struct Reach {
    /// Step at whose end the milestone was reached.
    pub step: u32,
    /// Complexity at that time, used to order ties within one step.
    pub tiebreak: f64,
    /// Local invention, diffusion or threshold.
    pub origin: Origin,
    /// Shocks the region suffered before reaching it.
    pub shocks: ShockTally,
}

/// Counts of shocks a region has suffered.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ShockTally {
    /// Climate shocks (droughts, volcanic winters).
    pub climate: u32,
    /// Epidemics.
    pub epidemic: u32,
    /// Organizational collapses.
    pub collapse: u32,
    /// Population fraction-years lost, summed fractions.
    pub population_lost: f64,
}

/// Mutable development state of one region.
#[derive(Debug, Clone)]
pub struct RegionState {
    /// Population (people).
    pub pop: f64,
    /// Farming level 0..1.
    pub agri: f64,
    /// Herding level 0..1.
    pub herd: f64,
    /// Knowledge stock, 1 at the start.
    pub tech: f64,
    /// Organizational (state-scale) complexity.
    pub org: f64,
    /// Persistent stochastic political fortune (successions, wars, leaders) as a log-multiplier.
    pub fortune: f64,
}

impl RegionState {
    /// Lead metric of the region.
    pub fn complexity(&self) -> f64 {
        complexity(self.tech, self.org)
    }
}

/// Hazard bookkeeping for one region and milestone while it is pending, used by the "why" panel.
#[derive(Debug, Clone)]
pub struct Ledger {
    /// Sum of local hazards (or local growth for State) over the waiting steps.
    pub local: f64,
    /// Sum of diffusion inflow hazards (or imitation inflow for State).
    pub inflow: f64,
    /// Steps spent waiting.
    pub steps: u32,
    /// Sum of the species/appropriability factor.
    pub species: f64,
    /// Sum of the population factor.
    pub population: f64,
    /// Sum of the connectivity factor.
    pub connectivity: f64,
    /// Sum of the environment (pressure, water) factor.
    pub environment: f64,
    /// Inflow hazard attributed to each source region.
    pub sources: Vec<f64>,
}

impl Ledger {
    fn new() -> Self {
        Self {
            local: 0.0,
            inflow: 0.0,
            steps: 0,
            species: 0.0,
            population: 0.0,
            connectivity: 0.0,
            environment: 0.0,
            sources: vec![0.0; REGION_COUNT],
        }
    }
}

/// What happened in an event-log entry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EventKind {
    /// A region reached a milestone.
    Reached {
        /// Which milestone.
        milestone: Milestone,
        /// How it was reached.
        origin: Origin,
        /// Whether no region had reached it before.
        first: bool,
    },
    /// A climate shock with a severity 0..1.
    Climate(f64),
    /// An epidemic with a severity 0..1.
    Epidemic(f64),
    /// An organizational collapse.
    Collapse,
    /// Skill loss in a small isolated population.
    SkillLoss,
}

/// One event-log entry.
#[derive(Debug, Clone, Copy)]
pub struct Event {
    /// Step at whose end the event happened.
    pub step: u32,
    /// Affected region.
    pub region: usize,
    /// What happened.
    pub kind: EventKind,
}

/// Candidate for a hazard with its decomposition.
struct Hazard {
    local: f64,
    inflow: f64,
    species: f64,
    population: f64,
    connectivity: f64,
    environment: f64,
    sources: Vec<(usize, f64)>,
}

const TRAITS: [Milestone; 4] = [
    Milestone::Farming,
    Milestone::Herding,
    Milestone::Writing,
    Milestone::Metallurgy,
];

/// One simulated world (one seed).
pub struct Sim {
    seed: u64,
    rng: RngSplitMix,
    topology: &'static Topology,
    env: Vec<RegionEnv>,
    step: u32,
    states: Vec<RegionState>,
    reached: Vec<[Option<Reach>; 6]>,
    ledgers: Vec<Vec<Ledger>>,
    shocks: Vec<ShockTally>,
    last_epidemic: Vec<bool>,
    lead_steps: Vec<u32>,
    events: Vec<Event>,
    record_events: bool,
}

impl Sim {
    /// Creates a world from a seed; `record_events` is off for bulk Monte Carlo runs.
    pub fn new(seed: u64, record_events: bool) -> Self {
        let mut rng = RngSplitMix::new(seed);
        let env: Vec<RegionEnv> = REGIONS
            .iter()
            .map(|region| RegionEnv::draw(region, &mut rng))
            .collect();
        let states = REGIONS
            .iter()
            .zip(&env)
            .map(|(region, env)| RegionState {
                pop: 0.5
                    * forager_density(region, env)
                    * region.area
                    * 1e6
                    * (0.8 + 0.4 * rng.next_f64()),
                agri: 0.0,
                herd: 0.0,
                tech: 1.0,
                org: 0.0,
                fortune: 0.0,
            })
            .collect();
        Self {
            seed,
            rng,
            topology: Topology::shared(),
            env,
            step: 0,
            states,
            reached: vec![[None; 6]; REGION_COUNT],
            ledgers: (0..REGION_COUNT)
                .map(|_| (0..6).map(|_| Ledger::new()).collect())
                .collect(),
            shocks: vec![ShockTally::default(); REGION_COUNT],
            last_epidemic: vec![false; REGION_COUNT],
            lead_steps: vec![0; REGION_COUNT],
            events: Vec::new(),
            record_events,
        }
    }

    /// Seed this world was created from.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Number of steps already simulated.
    pub fn step_index(&self) -> u32 {
        self.step
    }

    /// Calendar year at the current step (negative = BC).
    pub fn year(&self) -> i32 {
        START_YEAR + STEP_YEARS * self.step as i32
    }

    /// Whether the simulation reached its end (about AD 1500).
    pub fn is_finished(&self) -> bool {
        self.step >= TOTAL_STEPS
    }

    /// Current state of a region.
    pub fn state(&self, region: usize) -> &RegionState {
        &self.states[region]
    }

    /// This seed's realization of a region's uncertain inputs.
    pub fn env(&self, region: usize) -> &RegionEnv {
        &self.env[region]
    }

    /// When and how a region reached a milestone, if it did.
    pub fn reach(&self, region: usize, milestone: Milestone) -> Option<Reach> {
        self.reached[region][milestone.index()]
    }

    /// Hazard ledger of a region and milestone.
    pub fn ledger(&self, region: usize, milestone: Milestone) -> &Ledger {
        &self.ledgers[region][milestone.index()]
    }

    /// Shocks a region has suffered so far.
    pub fn shocks(&self, region: usize) -> ShockTally {
        self.shocks[region]
    }

    /// Steps each region spent as the complexity leader.
    pub fn lead_steps(&self) -> &[u32] {
        &self.lead_steps
    }

    /// Event log in chronological order (empty when recording is off).
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// Region with the highest complexity now.
    pub fn leader(&self) -> usize {
        argmax((0..REGION_COUNT).map(|i| self.states[i].complexity()))
    }

    /// Region that reached the milestone first (ties broken by complexity), if any.
    pub fn first_mover(&self, milestone: Milestone) -> Option<usize> {
        (0..REGION_COUNT)
            .filter_map(|i| self.reach(i, milestone).map(|reach| (i, reach)))
            .min_by(|(_, a), (_, b)| {
                a.step.cmp(&b.step).then(
                    b.tiebreak
                        .partial_cmp(&a.tiebreak)
                        .unwrap_or(std::cmp::Ordering::Equal),
                )
            })
            .map(|(i, _)| i)
    }

    /// Runs every remaining step.
    pub fn run_to_end(&mut self) {
        while self.step() {}
    }

    /// Advances one 100-year step; returns false when already finished.
    pub fn step(&mut self) -> bool {
        if self.is_finished() {
            return false;
        }
        self.step += 1;
        let prev = self.states.clone();
        let has: Vec<[bool; 6]> = self
            .reached
            .iter()
            .map(|row| row.map(|r| r.is_some()))
            .collect();
        let prev_epidemic = self.last_epidemic.clone();
        let mut epidemic_now = vec![false; REGION_COUNT];
        let mut next = prev.clone();
        for i in 0..REGION_COUNT {
            let mut state = prev[i].clone();
            self.apply_shocks(i, &mut state, &prev_epidemic, &mut epidemic_now);
            self.acquire_traits(i, &mut state, &prev, &has);
            self.grow(i, &mut state, &prev);
            next[i] = state;
        }
        self.states = next;
        self.last_epidemic = epidemic_now;
        self.check_thresholds();
        let leader = self.leader();
        self.lead_steps[leader] += 1;
        true
    }

    fn log(&mut self, region: usize, kind: EventKind) {
        if self.record_events {
            self.events.push(Event {
                step: self.step,
                region,
                kind,
            });
        }
    }

    fn apply_shocks(
        &mut self,
        i: usize,
        s: &mut RegionState,
        prev_epidemic: &[bool],
        epidemic_now: &mut [bool],
    ) {
        let region = &REGIONS[i];
        let density = s.pop / (region.area * 1e6);
        let dense_load = (density / 4.0).min(1.5);
        let climate_p = 0.05 + 0.07 * region.aridity;
        if self.rng.next_f64() < climate_p {
            let severity = 0.08 + 0.2 * self.rng.next_f64();
            let loss = (severity * (0.5 + dense_load + 0.2 * s.org)).min(0.6);
            s.pop *= 1.0 - loss;
            s.org *= 1.0 - 0.3 * severity;
            self.shocks[i].climate += 1;
            self.shocks[i].population_lost += loss;
            self.log(i, EventKind::Climate(severity));
        }
        let imported: f64 = self
            .topology
            .neighbors(i)
            .iter()
            .filter(|&&j| prev_epidemic[j])
            .map(|&j| 0.4 * self.topology.weight(i, j))
            .sum();
        let epidemic_p = ((0.01 + 0.03 * density * (0.3 + s.herd + 0.5 * s.agri))
            * (0.7 + 0.6 * region.disease))
            .min(0.35)
            + imported;
        if self.rng.next_f64() < epidemic_p {
            let severity = 0.1 + 0.25 * self.rng.next_f64();
            let loss = (severity * (0.7 + dense_load)).min(0.6);
            s.pop *= 1.0 - loss;
            epidemic_now[i] = true;
            self.shocks[i].epidemic += 1;
            self.shocks[i].population_lost += loss;
            self.log(i, EventKind::Epidemic(severity));
        }
        if s.org >= 1.0 {
            let k = capacity(region, &self.env[i], s.agri, s.herd, s.tech);
            let overextended = s.pop > 0.85 * k;
            let collapse_p = 0.02 + 0.05 * (s.org - 1.0) + if overextended { 0.06 } else { 0.0 };
            if self.rng.next_f64() < collapse_p {
                s.org *= 0.4;
                s.pop *= 0.8;
                s.tech *= 0.97;
                self.shocks[i].collapse += 1;
                self.shocks[i].population_lost += 0.2;
                self.log(i, EventKind::Collapse);
            }
        }
    }

    fn acquire_traits(
        &mut self,
        i: usize,
        s: &mut RegionState,
        prev: &[RegionState],
        has: &[[bool; 6]],
    ) {
        let neff = self.effective_population(i, prev);
        for milestone in TRAITS {
            if has[i][milestone.index()] {
                continue;
            }
            let hazard = self.hazard(i, milestone, s, prev, has, neff);
            self.accumulate(i, milestone, &hazard);
            let total = hazard.local + hazard.inflow;
            if total <= 0.0 || self.rng.next_f64() >= 1.0 - (-total).exp() {
                continue;
            }
            let origin = self.pick_origin(&hazard);
            match milestone {
                Milestone::Farming => s.agri = s.agri.max(0.08),
                Milestone::Herding => s.herd = s.herd.max(0.08),
                _ => {}
            }
            self.record_reach(i, milestone, origin, s);
        }
    }

    fn pick_origin(&mut self, hazard: &Hazard) -> Origin {
        let total = hazard.local + hazard.inflow;
        let mut draw = self.rng.next_f64() * total;
        if draw < hazard.local {
            return Origin::Local;
        }
        draw -= hazard.local;
        for &(from, amount) in &hazard.sources {
            if draw < amount {
                return Origin::Diffused { from };
            }
            draw -= amount;
        }
        match hazard.sources.last() {
            Some(&(from, _)) => Origin::Diffused { from },
            None => Origin::Local,
        }
    }

    fn record_reach(&mut self, i: usize, milestone: Milestone, origin: Origin, s: &RegionState) {
        let first = self
            .reached
            .iter()
            .all(|row| row[milestone.index()].is_none());
        self.reached[i][milestone.index()] = Some(Reach {
            step: self.step,
            tiebreak: s.complexity(),
            origin,
            shocks: self.shocks[i],
        });
        self.log(
            i,
            EventKind::Reached {
                milestone,
                origin,
                first,
            },
        );
    }

    fn accumulate(&mut self, i: usize, milestone: Milestone, hazard: &Hazard) {
        let ledger = &mut self.ledgers[i][milestone.index()];
        ledger.local += hazard.local;
        ledger.inflow += hazard.inflow;
        ledger.steps += 1;
        ledger.species += hazard.species;
        ledger.population += hazard.population;
        ledger.connectivity += hazard.connectivity;
        ledger.environment += hazard.environment;
        for &(from, amount) in &hazard.sources {
            ledger.sources[from] += amount;
        }
    }

    /// Own population plus contact-weighted neighbour populations (Kremer-style N_eff).
    fn effective_population(&self, i: usize, prev: &[RegionState]) -> f64 {
        let reachable: f64 = self
            .topology
            .neighbors(i)
            .iter()
            .map(|&j| 0.6 * self.topology.weight(i, j) * prev[j].pop)
            .sum();
        prev[i].pop * internal_contact(REGIONS[i].area) + reachable
    }

    fn hazard(
        &self,
        i: usize,
        milestone: Milestone,
        s: &RegionState,
        prev: &[RegionState],
        has: &[[bool; 6]],
        neff: f64,
    ) -> Hazard {
        let region = &REGIONS[i];
        let env = &self.env[i];
        let k_forage = capacity(region, env, 0.0, 0.0, s.tech).max(1.0);
        let pressure = (s.pop / k_forage).clamp(0.2, 1.2);
        let connectivity = connectivity_factor(neff, s.pop);
        let source_signal =
            |signal: &dyn Fn(usize) -> f64, strength: f64, gate: f64| -> Vec<(usize, f64)> {
                self.topology
                    .neighbors(i)
                    .iter()
                    .map(|&j| (j, strength * self.topology.weight(i, j) * signal(j) * gate))
                    .filter(|&(_, amount)| amount > 0.0)
                    .collect()
            };
        let (local, species, population, environment, sources) = match milestone {
            Milestone::Farming => {
                let farm_gate = (farmable(region) / 0.2).min(1.0);
                let species = env.crop_score();
                let popf = population_factor(s.pop, 50_000.0);
                let local = 0.02 * species * pressure * farm_gate * popf * connectivity;
                let sources =
                    source_signal(&|j| prev[j].agri, 0.25, (farmable(region) / 0.15).min(1.0));
                (local, species, popf, pressure * farm_gate, sources)
            }
            Milestone::Herding => {
                let range_gate = 1.0 - 0.5 * region.aridity;
                let popf = population_factor(s.pop, 50_000.0);
                let local = 0.025 * env.mammals * pressure * range_gate * popf * connectivity;
                let sources = source_signal(&|j| prev[j].herd, 0.25, range_gate);
                (local, env.mammals, popf, pressure * range_gate, sources)
            }
            Milestone::Writing => {
                let popf = population_factor(s.pop, 300_000.0);
                let appropriability = env.appropriability();
                let local = if s.org >= 0.6 {
                    0.05 * s.org * popf * connectivity * (0.5 + 0.5 * appropriability)
                } else {
                    0.0
                };
                let gate = if s.org >= 0.3 { 1.0 } else { 0.0 };
                let sources = source_signal(
                    &|j| f64::from(has[j][Milestone::Writing.index()] as u8),
                    0.25,
                    gate,
                );
                (local, appropriability, popf, s.org, sources)
            }
            _ => {
                let popf = population_factor(s.pop, 200_000.0);
                let farm_gate = (s.agri / 0.3).min(1.0) * ((s.tech - 1.0) / 0.5).clamp(0.0, 1.0);
                let local = 0.03 * region.ores * farm_gate * popf * connectivity;
                let gate = farm_gate * (0.3 + 0.7 * region.ores);
                let sources = source_signal(
                    &|j| f64::from(has[j][Milestone::Metallurgy.index()] as u8),
                    0.25,
                    gate,
                );
                (local, region.ores, popf, farm_gate, sources)
            }
        };
        let inflow = sources.iter().map(|&(_, amount)| amount).sum();
        Hazard {
            local,
            inflow,
            species,
            population,
            connectivity,
            environment,
            sources,
        }
    }

    fn grow(&mut self, i: usize, s: &mut RegionState, prev: &[RegionState]) {
        let region = &REGIONS[i];
        let env = self.env[i];
        let farm_speed = 0.1_f64.max(0.25 * (0.4 + 0.6 * (farmable(region) / 0.3).min(1.0)));
        if s.agri > 0.0 {
            s.agri = (s.agri + farm_speed * s.agri * (1.0 - s.agri)).min(1.0);
        }
        if s.herd > 0.0 {
            s.herd = (s.herd + 0.25 * s.herd * (1.0 - s.herd)).min(1.0);
        }
        s.fortune = 0.85 * s.fortune
            + 0.4 * (self.rng.next_f64() + self.rng.next_f64() + self.rng.next_f64() - 1.5);
        self.grow_organization(i, s, prev);
        self.grow_technology(i, s, prev);
        let k = capacity(region, &env, s.agri, s.herd, s.tech).max(1.0);
        s.pop = (s.pop + 0.15 * s.pop * (1.0 - s.pop / k)).max(2_000.0);
    }

    fn grow_organization(&mut self, i: usize, s: &mut RegionState, prev: &[RegionState]) {
        if s.agri < 0.1 {
            return;
        }
        let region = &REGIONS[i];
        let appropriability = self.env[i].appropriability();
        let scale = (s.pop * internal_contact(region.area) / 100_000.0).sqrt();
        let water = (0.4 + 0.6 * region.water) * (1.0 + 0.8 * region.aridity * region.water);
        let cereal = 0.5 + 0.5 * appropriability;
        let noise = (0.5 + self.rng.next_f64()) * s.fortune.exp();
        let gain = 0.012 * s.agri * scale * water * cereal * noise * (1.0 - s.org / 3.0).max(0.0);
        let imitation: f64 = if s.agri >= 0.3 {
            self.topology
                .neighbors(i)
                .iter()
                .map(|&j| 0.03 * self.topology.weight(i, j) * (prev[j].org - s.org).max(0.0))
                .sum()
        } else {
            0.0
        };
        s.org += gain + imitation;
        if self.reached[i][Milestone::State.index()].is_none() {
            let ledger = &mut self.ledgers[i][Milestone::State.index()];
            ledger.local += gain;
            ledger.inflow += imitation;
            ledger.steps += 1;
            ledger.species += appropriability;
            ledger.population += scale;
            ledger.connectivity += s.agri;
            ledger.environment += water;
        }
    }

    fn grow_technology(&mut self, i: usize, s: &mut RegionState, prev: &[RegionState]) {
        let neff = self.effective_population(i, prev);
        let luck = 0.4 + 0.6 * (-self.rng.next_f64().max(1e-6).ln()).min(4.0);
        let invention =
            0.006 * (neff / 100_000.0).sqrt() * s.tech.powf(0.3) * luck * s.fortune.exp();
        let imitation: f64 = self
            .topology
            .neighbors(i)
            .iter()
            .map(|&j| 0.08 * self.topology.weight(i, j) * (prev[j].tech - s.tech).max(0.0))
            .sum();
        s.tech += invention + imitation;
        if neff < 30_000.0 {
            s.tech = (s.tech * 0.98).max(1.0);
            self.log(i, EventKind::SkillLoss);
        }
    }

    fn check_thresholds(&mut self) {
        for i in 0..REGION_COUNT {
            let s = self.states[i].clone();
            if self.reached[i][Milestone::Cities.index()].is_none()
                && s.agri >= 0.6
                && s.tech >= 2.0
                && s.pop >= 500_000.0
            {
                self.record_reach(i, Milestone::Cities, Origin::Threshold, &s);
            }
            if self.reached[i][Milestone::State.index()].is_none() && s.org >= 1.0 {
                self.record_reach(i, Milestone::State, Origin::Threshold, &s);
            }
        }
    }
}

/// Index of the maximum value; the lowest index wins ties.
pub fn argmax(values: impl Iterator<Item = f64>) -> usize {
    let mut best = 0;
    let mut best_value = f64::NEG_INFINITY;
    for (index, value) in values.enumerate() {
        if value > best_value {
            best = index;
            best_value = value;
        }
    }
    best
}
