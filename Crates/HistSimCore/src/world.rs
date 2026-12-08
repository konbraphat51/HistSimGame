//! World state and the monthly simulation tick (economy, regime drift, crises).

use crate::exchange::{Channel, Protocol, TradePolicy};
use crate::goods::{Good, GoodArray};
use crate::lens::Lens;
use crate::regime::{Archetype, MARKET, RECIPROCITY, REDISTRIBUTION, RegimeState, RegimeVector};
use crate::rng::RngSplitMix;

/// Index of a polity in [`World::polities`].
pub type PolityId = usize;

/// A province on the real map.
#[derive(Debug, Clone)]
pub struct Region {
    /// Display name.
    pub name: String,
    /// Latitude in degrees.
    pub lat: f64,
    /// Longitude in degrees.
    pub lon: f64,
    /// Owning polity.
    pub owner: PolityId,
    /// Population in millions.
    pub population: f64,
    /// Resource yield multiplier per good.
    pub yields: GoodArray,
    /// Population the land fed comfortably at scenario start (Malthusian reference).
    pub carrying_population: f64,
}

/// The de jure legal code (simplified to two laws).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Laws {
    /// Economic order: sets the de jure regime target.
    pub economic_order: Archetype,
    /// Trade policy: gateway that gates exchange protocols.
    pub trade_policy: TradePolicy,
}

/// A polity led by the player or the AI.
#[derive(Debug, Clone)]
pub struct Polity {
    /// Display name.
    pub name: String,
    /// RGB color on the map.
    pub color: (u8, u8, u8),
    /// De facto regime and active archetype.
    pub regime: RegimeState,
    /// De jure laws.
    pub laws: Laws,
    /// Stockpiles per good.
    pub stocks: GoodArray,
    /// Hard currency (specie) reserve.
    pub specie: f64,
    /// Internal market prices per good.
    pub prices: GoodArray,
    /// Labor share per good.
    pub labor: GoodArray,
    /// Plan / quota targets per good used by the redistribution component.
    pub plan_targets: GoodArray,
    /// Last month's production per good.
    pub production: GoodArray,
    /// Last month's satisfaction (consumed / needed) per good.
    pub satisfaction: GoodArray,
    /// Stability (0..1).
    pub stability: f64,
    /// Technology level.
    pub tech: f64,
    /// Legibility / information capacity of the state (0..1).
    pub info_capacity: f64,
    /// Agency currency of the active lens.
    pub agency: f64,
    /// Consecutive months of very low stability (revolution pressure).
    pub crisis_months: u32,
    /// Accumulated boom that may end in a financial panic.
    pub boom: f64,
}

impl Polity {
    /// Active governance lens.
    pub fn lens(&self) -> Lens {
        Lens::of(self.regime.active)
    }

    /// De jure regime target derived from laws.
    pub fn de_jure(&self) -> RegimeVector {
        self.laws.economic_order.prototype()
    }

    /// Legitimacy tension: gap between de jure laws and de facto practice.
    pub fn tension(&self) -> f64 {
        self.regime.vector.distance(&self.de_jure())
    }
}

/// A dated log entry.
#[derive(Debug, Clone)]
pub struct LogEntry {
    /// In-game year.
    pub year: i32,
    /// In-game month (1..=12).
    pub month: u32,
    /// Polity concerned, if any.
    pub polity: Option<PolityId>,
    /// Message text.
    pub text: String,
}

/// The whole simulated world.
#[derive(Debug, Clone)]
pub struct World {
    /// Current year.
    pub year: i32,
    /// Current month (1..=12).
    pub month: u32,
    /// Last year of the scenario.
    pub end_year: i32,
    /// All regions.
    pub regions: Vec<Region>,
    /// All polities.
    pub polities: Vec<Polity>,
    /// Active exchange channels.
    pub channels: Vec<Channel>,
    /// Polity controlled by the player.
    pub player: PolityId,
    /// Event log, oldest first.
    pub log: Vec<LogEntry>,
    /// Simulation randomness.
    pub rng: RngSplitMix,
    /// Next channel id.
    pub next_channel_id: u64,
}

/// Monthly consumption need per million people (grain, manufactures, luxury).
const BASE_NEED: GoodArray = [1.0, 0.25, 0.08];

impl World {
    /// Whether the scenario has ended.
    pub fn is_over(&self) -> bool {
        self.year > self.end_year
    }

    /// Total population of a polity in millions.
    pub fn population(&self, polity: PolityId) -> f64 {
        self.regions
            .iter()
            .filter(|r| r.owner == polity)
            .map(|r| r.population)
            .sum()
    }

    /// Monthly need per good of a polity.
    pub fn needs(&self, polity: PolityId) -> GoodArray {
        let pop = self.population(polity);
        let tech = self.polities[polity].tech;
        [
            BASE_NEED[0] * pop,
            BASE_NEED[1] * pop * (1.0 + 0.3 * tech),
            BASE_NEED[2] * pop,
        ]
    }

    /// Appends a log entry.
    pub fn push_log(&mut self, polity: Option<PolityId>, text: impl Into<String>) {
        self.log.push(LogEntry {
            year: self.year,
            month: self.month,
            polity,
            text: text.into(),
        });
    }

    /// Advances the world by one month.
    pub fn tick(&mut self) {
        if self.is_over() {
            return;
        }
        for id in 0..self.polities.len() {
            self.update_labor(id);
            self.produce_and_consume(id);
        }
        crate::exchange::run_channels(self);
        for id in 0..self.polities.len() {
            self.update_demography(id);
            self.update_politics(id);
            self.roll_crises(id);
        }
        crate::ai::run(self);
        self.month += 1;
        if self.month > 12 {
            self.month = 1;
            self.year += 1;
        }
    }

    fn update_labor(&mut self, id: PolityId) {
        let p = &mut self.polities[id];
        let alloc = p.regime.vector.alloc;
        let reciprocity_target = [0.8, 0.12, 0.08];
        let base = [0.55, 0.3, 0.15];
        let mut market_target = [0.0; 3];
        for i in 0..3 {
            market_target[i] = base[i] * p.prices[i];
        }
        normalize(&mut market_target);
        let mut plan = p.plan_targets;
        normalize(&mut plan);
        let mut target = [0.0; 3];
        for i in 0..3 {
            target[i] = alloc[RECIPROCITY] * reciprocity_target[i]
                + alloc[REDISTRIBUTION] * plan[i]
                + alloc[MARKET] * market_target[i];
        }
        for i in 0..3 {
            p.labor[i] += (target[i] - p.labor[i]) * 0.2;
        }
        normalize(&mut p.labor);
    }

    fn produce_and_consume(&mut self, id: PolityId) {
        let needs = self.needs(id);
        let pop = self.population(id);
        let p = &self.polities[id];
        let alloc = p.regime.vector.alloc;
        // Each allocation mode has its own efficiency: planning depends on information, reciprocity on scale.
        let efficiency = alloc[MARKET] * 1.0
            + alloc[REDISTRIBUTION] * (0.8 + 0.2 * p.info_capacity)
            + alloc[RECIPROCITY] * (1.0 - 0.3 * (pop / 10.0).min(1.0));
        let tech_bonus = [1.0 + 0.2 * p.tech, 1.0 + 0.5 * p.tech, 1.0 + 0.1 * p.tech];
        let scale = [1.6, 1.0, 1.0];
        let mut production = [0.0; 3];
        for region in self.regions.iter().filter(|r| r.owner == id) {
            // Diminishing returns to land make population pressure bite (Malthusian regime).
            let land = (region.carrying_population / region.population).powf(0.4);
            for g in 0..3 {
                let land_factor = if g == 0 { land } else { 1.0 };
                production[g] += region.population
                    * p.labor[g]
                    * region.yields[g]
                    * tech_bonus[g]
                    * scale[g]
                    * efficiency
                    * land_factor;
            }
        }
        let p = &mut self.polities[id];
        for g in 0..3 {
            p.stocks[g] += production[g];
            let consumed = p.stocks[g].min(needs[g]);
            p.stocks[g] -= consumed;
            p.satisfaction[g] = if needs[g] > 0.0 {
                consumed / needs[g]
            } else {
                1.0
            };
            // Spoilage keeps stockpiles bounded.
            p.stocks[g] *= 0.95;
            let excess = (needs[g] - production[g]) / needs[g].max(1e-9);
            p.prices[g] = (p.prices[g] * (1.0 + 0.05 * excess.clamp(-1.0, 1.0))).clamp(0.2, 5.0);
        }
        p.production = production;
    }

    fn update_demography(&mut self, id: PolityId) {
        let p = &self.polities[id];
        let grain = p.satisfaction[Good::Grain.index()];
        let transition = if p.tech > 4.0 {
            0.004 * (p.tech - 4.0).min(2.0)
        } else {
            0.0
        };
        let annual = 0.004 + 0.03 * (grain - 0.95) - transition;
        let monthly = annual.clamp(-0.05, 0.03) / 12.0;
        for region in self.regions.iter_mut().filter(|r| r.owner == id) {
            region.population = (region.population * (1.0 + monthly)).max(0.05);
        }
        let p = &mut self.polities[id];
        let alloc = p.regime.vector.alloc;
        let research =
            0.02 + 0.03 * alloc[MARKET] + 0.025 * alloc[REDISTRIBUTION] * p.info_capacity;
        p.tech += research / 12.0;
        p.info_capacity = (p.info_capacity + 0.0004 * p.tech / 12.0).min(1.0);
    }

    fn update_politics(&mut self, id: PolityId) {
        let target_vector = self.polities[id].de_jure();
        let p = &mut self.polities[id];
        let enforcement = 0.005 + 0.02 * p.info_capacity;
        p.regime.vector.approach(&target_vector, enforcement);
        let s = p.satisfaction;
        let tension = p.tension();
        let target = (0.5 * s[0] + 0.2 * s[1] + 0.1 * s[2] + 0.2 * (1.0 - 3.0 * tension)
            - fitness_penalty(p))
        .clamp(0.0, 1.0);
        p.stability += (target - p.stability) * 0.1;
        p.agency = (p.agency + 1.0 + 2.0 * p.stability).min(200.0);
        let archetype_before = p.regime.active;
        if let Some(new_archetype) = p.regime.classify() {
            let name = p.name.clone();
            self.push_log(
                Some(id),
                format!(
                    "{name}: the regime has become {} (was {}). A new lens is active.",
                    new_archetype.name(),
                    archetype_before.name()
                ),
            );
        }
        let p = &mut self.polities[id];
        if p.stability < 0.25 {
            p.crisis_months += 1;
        } else {
            p.crisis_months = 0;
        }
        if p.crisis_months >= 12 {
            self.revolution(id);
        }
    }

    /// Overthrows the regime: the new order follows the strongest foreign model among trade partners.
    fn revolution(&mut self, id: PolityId) {
        let mut weight = [0.0; 5];
        for channel in &self.channels {
            let partner = if channel.a == id {
                channel.b
            } else if channel.b == id {
                channel.a
            } else {
                continue;
            };
            let archetype = self.polities[partner].regime.active;
            let index = Archetype::ALL
                .iter()
                .position(|a| *a == archetype)
                .unwrap_or(0);
            weight[index] += channel.monthly_volume();
        }
        let current = self.polities[id].laws.economic_order;
        let p = &self.polities[id];
        let fallback = if p.regime.vector.society > 0.5 {
            Archetype::LiberalCapitalism
        } else {
            Archetype::CentralPlanning
        };
        let mut new_order = fallback;
        let mut best = 0.0;
        for (i, w) in weight.iter().enumerate() {
            if *w > best && Archetype::ALL[i] != current && Archetype::ALL[i] != Archetype::Band {
                best = *w;
                new_order = Archetype::ALL[i];
            }
        }
        if new_order == current {
            new_order = if current == Archetype::CentralPlanning {
                Archetype::LiberalCapitalism
            } else {
                Archetype::CentralPlanning
            };
        }
        let p = &mut self.polities[id];
        p.laws.economic_order = new_order;
        p.regime.vector = new_order.prototype();
        if new_order == Archetype::CentralPlanning {
            // Planning regimes monopolize foreign trade.
            p.laws.trade_policy = TradePolicy::PortOfTradeOnly;
        }
        // A revolution installs the new lens at once instead of waiting for hysteresis.
        p.regime.active = new_order;
        p.regime.challenger = None;
        p.stability = 0.45;
        p.crisis_months = 0;
        p.agency = 30.0;
        let name = p.name.clone();
        self.push_log(
            Some(id),
            format!(
                "REVOLUTION in {name}! The new order proclaims {}.",
                new_order.name()
            ),
        );
    }

    fn roll_crises(&mut self, id: PolityId) {
        let roll = self.rng.next_f64();
        let archetype = self.polities[id].regime.active;
        let name = self.polities[id].name.clone();
        match archetype {
            Archetype::Tributary => {
                // Secular-cycle pressure: hungry peasants flee to non-state hills.
                let p = &self.polities[id];
                if p.satisfaction[0] < 0.9 && p.stability < 0.5 && roll < 0.05 {
                    if let Some(refuge) = (0..self.polities.len())
                        .find(|&o| self.polities[o].regime.active == Archetype::Band)
                    {
                        self.move_population(id, refuge, 0.01);
                        let refuge_name = self.polities[refuge].name.clone();
                        self.push_log(
                            Some(id),
                            format!("{name}: peasants flee taxes into the hills of {refuge_name}."),
                        );
                    }
                }
            }
            Archetype::LiberalCapitalism => {
                let p = &mut self.polities[id];
                p.boom += 0.01 * p.satisfaction[1];
                if roll < p.boom * 0.02 {
                    p.stocks[1] *= 0.6;
                    p.stability -= 0.12;
                    p.boom = 0.0;
                    self.push_log(
                        Some(id),
                        format!("{name}: financial panic! Credit collapses and factories idle."),
                    );
                }
            }
            Archetype::CentralPlanning => {
                // Shortages breed internal black markets that pull practice toward the market.
                let p = &mut self.polities[id];
                if p.satisfaction[1] < 0.7 && roll < 0.1 {
                    p.regime.vector.shift_alloc(MARKET, 0.01);
                    self.push_log(Some(id), format!("{name}: shortages feed a black market."));
                }
            }
            Archetype::Feudal => {
                let p = &mut self.polities[id];
                if p.stability < 0.4 && roll < 0.04 {
                    p.agency = (p.agency - 20.0).max(0.0);
                    p.regime.vector.despotic -= 0.02;
                    p.regime.vector.normalize();
                    self.push_log(
                        Some(id),
                        format!("{name}: a great vassal revolts and withholds levies."),
                    );
                }
            }
            Archetype::Band => {
                let p = &mut self.polities[id];
                if p.satisfaction[0] < 0.8 && roll < 0.05 {
                    p.stability -= 0.05;
                    self.push_log(
                        Some(id),
                        format!("{name}: a lean season; quarrels split some camps."),
                    );
                }
            }
        }
    }

    /// Moves a fraction of population from one polity's regions to another's first region.
    pub fn move_population(&mut self, from: PolityId, to: PolityId, fraction: f64) {
        let mut moved = 0.0;
        for region in self.regions.iter_mut().filter(|r| r.owner == from) {
            let amount = region.population * fraction;
            region.population -= amount;
            moved += amount;
        }
        if let Some(region) = self.regions.iter_mut().find(|r| r.owner == to) {
            region.population += moved;
        }
    }

    /// Protocols that two polities can both speak, given their lenses and trade policies.
    pub fn shared_protocols(&self, a: PolityId, b: PolityId) -> Vec<Protocol> {
        Protocol::ALL
            .into_iter()
            .filter(|protocol| {
                protocol.can_speak(&self.polities[a]).is_ok()
                    && protocol.can_speak(&self.polities[b]).is_ok()
            })
            .collect()
    }
}

/// Situational fitness: each regime loses legitimacy in circumstances it handles badly.
pub fn fitness_penalty(p: &Polity) -> f64 {
    match p.regime.active {
        // Agrarian orders erode under industrial modernization.
        Archetype::Tributary | Archetype::Feudal => 0.1 * (p.tech - 2.5).max(0.0),
        Archetype::Band => 0.05 * (p.tech - 2.0).max(0.0),
        // Booms accumulate inequality until a panic or reform releases it.
        Archetype::LiberalCapitalism => 0.4 * p.boom,
        // A complex economy outgrows the planners' information capacity (knowledge problem).
        Archetype::CentralPlanning => 0.4 * (0.12 * p.tech - p.info_capacity).max(0.0),
    }
}

fn normalize(values: &mut GoodArray) {
    let total: f64 = values.iter().sum();
    if total > 0.0 {
        for v in values.iter_mut() {
            *v /= total;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::scenario;

    #[test]
    fn full_scenario_runs_without_nan() {
        let mut world = scenario::build_1840(0, 42);
        while !world.is_over() {
            world.tick();
        }
        for p in &world.polities {
            assert!(p.stability.is_finite() && p.tech.is_finite());
            assert!(p.stocks.iter().all(|s| s.is_finite() && *s >= 0.0));
        }
        assert!(
            world
                .regions
                .iter()
                .all(|r| r.population > 0.0 && r.population.is_finite())
        );
    }
}
