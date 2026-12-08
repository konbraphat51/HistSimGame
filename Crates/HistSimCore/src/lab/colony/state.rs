//! True state of one colony and its yearly dynamics: economy, identity divergence, autonomy drift and local events.

use crate::rng::RngSplitMix;

use super::charter::{Charter, EmergencyPowers, LegislativeAutonomy, MAX_REMITTANCE_PERCENT};
use super::types::{EventKind, EventRecord, KnownState, Order, Resolution, Site, Status};

/// Weight of light-lag in the autonomy target.
const LAG_WEIGHT: f64 = 0.30;
/// Weight of identity divergence in the autonomy target.
const IDENTITY_WEIGHT: f64 = 0.25;
/// Weight of the remittance burden in the autonomy target.
const REMITTANCE_WEIGHT: f64 = 0.25;
/// Weight of charter rigidity in the autonomy target.
const RIGIDITY_WEIGHT: f64 = 0.30;
/// Lag scale (years round trip) at which the lag term reaches half its weight.
const LAG_HALF_YEARS: f64 = 5.0;
/// Share of the gap between demand and target closed each year.
const DEMAND_INERTIA: f64 = 0.2;
/// Waiting time (years) a governor will tolerate before acting beyond a narrow charter.
const PATIENCE_YEARS: f64 = 0.25;

/// Contributions to the autonomy target, each already weighted (the "why" of drift).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct DriftBreakdown {
    /// From light-lag (delegated discretion).
    pub lag: f64,
    /// From local identity divergence.
    pub identity: f64,
    /// From the remittance burden.
    pub remittance: f64,
    /// From charter rigidity.
    pub rigidity: f64,
    /// From the trade protocol's grievances.
    pub trade: f64,
    /// From transient factions and precedents.
    pub factions: f64,
    /// Sum, clamped to [0, 1]: the level demand is moving towards.
    pub target: f64,
}

/// True (god-view) state of a colony site plus what home knows of it.
#[derive(Clone, Debug)]
pub struct Colony {
    /// The site.
    pub site: Site,
    /// Lifecycle status.
    pub status: Status,
    /// Charter as written at founding.
    pub original_charter: Charter,
    /// Charter in force (after accepted amendments).
    pub charter: Charter,
    /// Speed of the founding ship as a fraction of c.
    pub ship_beta: f64,
    /// Population in thousands.
    pub population_k: f64,
    /// Output per capita index (1.0 = reference).
    pub economy: f64,
    /// Local identity divergence in [0, 1].
    pub identity: f64,
    /// Autonomy demand in [0, 1]: how strongly the colony wants self-rule.
    pub autonomy_demand: f64,
    /// Transient pressure from factions and precedents.
    pub faction_pressure: f64,
    /// Decaying bonus from discoveries.
    pub economy_boost: f64,
    /// Consecutive years demand stayed above the secession threshold.
    pub years_over_threshold: u32,
    /// Latest drift breakdown.
    pub drift: DriftBreakdown,
    /// Remittance credit earned in total.
    pub credit_total: f64,
    /// Directives sent to this colony.
    pub orders: Vec<Order>,
    /// True history of local events.
    pub events: Vec<EventRecord>,
    /// What home knows.
    pub known: KnownState,
}

impl Colony {
    /// Creates an unfounded site.
    pub fn unfounded(site: Site) -> Self {
        Self {
            site,
            status: Status::Unfounded,
            original_charter: Charter::default(),
            charter: Charter::default(),
            ship_beta: 0.3,
            population_k: 0.0,
            economy: 1.0,
            identity: 0.0,
            autonomy_demand: 0.0,
            faction_pressure: 0.0,
            economy_boost: 0.0,
            years_over_threshold: 0,
            drift: DriftBreakdown::default(),
            credit_total: 0.0,
            orders: Vec::new(),
            events: Vec::new(),
            known: KnownState::default(),
        }
    }

    /// One-way light lag to home in years.
    pub fn lag_years(&self) -> f64 {
        super::physics::light_lag_years(self.site.distance_ly)
    }

    /// Whether the colony is under home's authority and running.
    pub fn is_active(&self) -> bool {
        self.status == Status::Active
    }

    /// Sets the starting state when the ship lands.
    pub fn land(&mut self, population_k: f64, economy: f64) {
        self.status = Status::Active;
        self.population_k = population_k;
        self.economy = economy;
        self.autonomy_demand = 0.1;
        self.drift = self.compute_drift();
    }

    /// Annual remittance share of output.
    pub fn remittance_fraction(&self) -> f64 {
        f64::from(self.charter.remittance_percent) / 100.0
    }

    /// Remittance credit the colony generates this year.
    pub fn credit_per_year(&self) -> f64 {
        self.population_k * self.economy * self.remittance_fraction() * 0.01
    }

    /// Unrest as the governor reports it; appointed governors understate it.
    pub fn reported_unrest(&self) -> f64 {
        let understatement = match self.charter.governor {
            super::charter::GovernorSelection::HomeAppointed => 0.75,
            _ => 1.0,
        };
        self.autonomy_demand * understatement
    }

    /// Computes the autonomy target with a breakdown of its causes.
    pub fn compute_drift(&self) -> DriftBreakdown {
        let rho = 2.0 * self.lag_years() / LAG_HALF_YEARS;
        let mut drift = DriftBreakdown {
            lag: LAG_WEIGHT * rho / (1.0 + rho),
            identity: IDENTITY_WEIGHT * self.identity,
            remittance: REMITTANCE_WEIGHT * f64::from(self.charter.remittance_percent)
                / f64::from(MAX_REMITTANCE_PERCENT),
            rigidity: RIGIDITY_WEIGHT * self.charter.rigidity(),
            trade: self.charter.trade.grievance(),
            factions: self.faction_pressure,
            target: 0.0,
        };
        drift.target = (drift.lag
            + drift.identity
            + drift.remittance
            + drift.rigidity
            + drift.trade
            + drift.factions)
            .clamp(0.0, 1.0);
        drift
    }

    /// Advances the colony one year and returns the local events that happened (already resolved).
    pub fn step_year(&mut self, year: f64, rng: &mut RngSplitMix) -> Vec<EventRecord> {
        let draws = [
            rng.next_f64(),
            rng.next_f64(),
            rng.next_f64(),
            rng.next_f64(),
            rng.next_f64(),
            rng.next_f64(),
        ];
        self.step_economy();
        self.step_identity();
        let mut happened = Vec::new();
        if draws[0] < 0.06 {
            happened.push(self.resolve_crisis(year, draws[3]));
        }
        if draws[1] < 0.04 {
            happened.push(self.resolve_discovery(year, draws[4]));
        }
        if draws[2] < 0.04 + 0.08 * self.identity {
            happened.push(self.resolve_faction(year, draws[5]));
        }
        self.faction_pressure *= 0.85;
        self.economy_boost *= 0.8;
        self.drift = self.compute_drift();
        self.autonomy_demand += (self.drift.target - self.autonomy_demand) * DEMAND_INERTIA;
        self.autonomy_demand = self.autonomy_demand.clamp(0.0, 1.0);
        let credit = self.credit_per_year();
        self.credit_total += credit;
        self.events.extend(happened.iter().copied());
        happened
    }

    fn step_economy(&mut self) {
        let trade_gain = 0.2 * self.charter.trade.openness() / (1.0 + self.lag_years() / 5.0);
        let target = 1.0 + trade_gain - 0.6 * self.remittance_fraction() + self.economy_boost;
        self.economy += (target - self.economy) * 0.15;
        let capacity_k = 1000.0 * self.economy;
        self.population_k += self.population_k * 0.025 * (1.0 - self.population_k / capacity_k);
    }

    fn step_identity(&mut self) {
        let pressure = 0.008 * (1.0 + self.lag_years().min(12.0) / 4.0);
        let convergence = 0.006 * self.charter.trade.openness() / (1.0 + self.lag_years() / 3.0);
        let rate = (pressure - convergence).max(0.0);
        self.identity = (self.identity + rate * (1.0 - self.identity)).clamp(0.0, 1.0);
    }

    fn resolve_crisis(&mut self, year: f64, roll: f64) -> EventRecord {
        let severity = 0.1 + 0.3 * roll;
        let wait_years = 2.0 * self.lag_years();
        let (damage_factor, resolution) = match self.charter.emergency {
            EmergencyPowers::Broad => {
                self.faction_pressure += 0.02;
                (0.5, Resolution::ActedBroadPowers)
            }
            EmergencyPowers::Standard => (0.6, Resolution::ActedWithinCharter),
            EmergencyPowers::Narrow if wait_years <= PATIENCE_YEARS => (
                0.5 + wait_years * 2.0,
                Resolution::WaitedForHome { wait_years },
            ),
            EmergencyPowers::Narrow => {
                self.faction_pressure += 0.06;
                self.identity = (self.identity + 0.02).min(1.0);
                (0.5, Resolution::ActedBeyondCharter { wait_years })
            }
        };
        let damage = severity * damage_factor;
        self.economy = (self.economy - damage).max(0.2);
        self.population_k *= 1.0 - damage * 0.1;
        EventRecord {
            year,
            kind: EventKind::Crisis,
            resolution,
            magnitude: severity,
        }
    }

    fn resolve_discovery(&mut self, year: f64, roll: f64) -> EventRecord {
        let size = 0.1 + 0.2 * roll;
        self.economy_boost += size;
        let burdened = self.charter.remittance_percent >= 20
            || self.charter.trade == super::charter::TradeProtocol::HomeMonopoly;
        let resolution = if burdened {
            self.faction_pressure += 0.05;
            self.identity = (self.identity + 0.01).min(1.0);
            Resolution::PartlyRetained
        } else {
            Resolution::Shared
        };
        EventRecord {
            year,
            kind: EventKind::Discovery,
            resolution,
            magnitude: size,
        }
    }

    fn resolve_faction(&mut self, year: f64, roll: f64) -> EventRecord {
        let separatist = roll < 0.3 + 0.6 * self.autonomy_demand;
        let (kind, resolution, magnitude) = if !separatist {
            self.faction_pressure -= 0.08;
            (EventKind::LoyalistFaction, Resolution::Welcomed, 0.08)
        } else if self.charter.legislature >= LegislativeAutonomy::Assembly {
            self.faction_pressure += 0.04;
            (
                EventKind::SeparatistFaction,
                Resolution::CoOptedIntoAssembly,
                0.04,
            )
        } else {
            self.faction_pressure += 0.12;
            (EventKind::SeparatistFaction, Resolution::Unchecked, 0.12)
        };
        EventRecord {
            year,
            kind,
            resolution,
            magnitude,
        }
    }
}
