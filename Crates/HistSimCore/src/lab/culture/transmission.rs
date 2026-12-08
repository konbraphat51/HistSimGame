//! Cultural transmission: conformist, prestige and content biases, drift, and contamination by the foreign regime.

use super::{AXIS_COUNT, CultureLab, ELITE, Event, PopFlow, Receptiveness, profile_distance};

/// Content-bias attractor per axis: some variants are intrinsically sticky.
const CONTENT_TARGET: [f64; AXIS_COUNT] = [0.65, 0.30, 0.70, 0.70, 0.25];
/// Content-bias weight per axis (ritual and kin terms persist most).
const CONTENT_WEIGHT: [f64; AXIS_COUNT] = [1.0, 0.1, 1.2, 0.5, 0.1];
/// Weight of pops from other regions when forming the local majority.
const CROSS_REGION_WEIGHT: f64 = 0.04;
/// Yearly fraction of the gap to the foreign profile a converting elite closes.
const ELITE_CONVERSION_RATE: f64 = 0.06;
/// Smoothed contamination above which a pop reacts with a nativist backlash.
const BACKLASH_TOLERANCE: f64 = 0.025;
/// Identity salience gained per backlash.
const BACKLASH_SALIENCE: f64 = 0.08;
/// Years between two backlashes of the same pop.
const BACKLASH_COOLDOWN: u32 = 6;

impl CultureLab {
    /// Applies one year of transmission and contact to every pop's dials.
    pub(super) fn transmit(&mut self) {
        let means: Vec<[f64; AXIS_COUNT]> = self
            .pops
            .iter()
            .map(|p| std::array::from_fn(|a| p.dials[a].mean))
            .collect();
        let flows: Vec<PopFlow> = (0..self.pops.len())
            .map(|index| self.compute_flow(index, &means))
            .collect();
        for (index, flow) in flows.iter().enumerate() {
            self.apply_flow(index, flow);
        }
        self.flows = flows;
    }

    fn compute_flow(&mut self, index: usize, means: &[[f64; AXIS_COUNT]]) -> PopFlow {
        let receptiveness = self.receptiveness(index);
        let pop = &self.pops[index];
        let params = self.params;
        let flow_strength = self.trade_intensity() * receptiveness.chi * params.contact_rate;
        let region_reach = if pop.region == self.pops[ELITE].region {
            1.0
        } else {
            0.6
        };
        let prestige_reach = region_reach * (1.0 - 0.5 * pop.salience);
        let mut flow = PopFlow {
            receptiveness,
            ..PopFlow::default()
        };
        for a in 0..AXIS_COUNT {
            let mu = means[index][a];
            let local = self.local_mean(index, a, means);
            let drift = params.drift * (self.rng.next_f64() * 2.0 - 1.0);
            let c = &mut flow.contributions[a];
            c.conformist = params.conformity * (local - mu)
                + 2.0 * params.conformity * local * (1.0 - local) * (2.0 * local - 1.0);
            if index != ELITE {
                c.prestige = params.prestige * prestige_reach * (means[ELITE][a] - mu);
            }
            c.content = params.content * CONTENT_WEIGHT[a] * (CONTENT_TARGET[a] - mu);
            c.drift = drift;
            c.contact = flow_strength * (self.foreign_profile[a] - mu);
            if index == ELITE && self.controls.elite_conversion {
                c.contact += ELITE_CONVERSION_RATE * (self.foreign_profile[a] - mu);
            }
        }
        flow
    }

    /// Size-weighted mean of axis `a` over the pop's neighbourhood (same region counts fully).
    fn local_mean(&self, index: usize, a: usize, means: &[[f64; AXIS_COUNT]]) -> f64 {
        let region = self.pops[index].region;
        let (mut sum, mut weight) = (0.0, 0.0);
        for (other, pop) in self.pops.iter().enumerate() {
            let reach = if pop.region == region {
                1.0
            } else {
                CROSS_REGION_WEIGHT
            };
            sum += pop.size * reach * means[other][a];
            weight += pop.size * reach;
        }
        sum / weight
    }

    fn receptiveness(&self, index: usize) -> Receptiveness {
        let pop = &self.pops[index];
        let distance = profile_distance(&pop.dials, &self.foreign_profile);
        let elite_alignment =
            1.0 - profile_distance(&self.pops[ELITE].dials, &self.foreign_profile);
        let elite_factor = if index == ELITE {
            1.0
        } else {
            0.7 + 0.6 * elite_alignment
        };
        let salience_factor = 1.0 - 0.8 * pop.salience;
        let distance_factor = 1.0 - distance;
        let chi =
            (pop.openness * elite_factor * salience_factor * distance_factor * 2.0).clamp(0.0, 2.0);
        Receptiveness {
            openness: pop.openness,
            salience_factor,
            distance_factor,
            elite_factor,
            chi,
        }
    }

    fn apply_flow(&mut self, index: usize, flow: &PopFlow) {
        let conformity = self.params.conformity;
        let mut contact_total = 0.0;
        for (a, c) in flow.contributions.iter().enumerate() {
            let dial = &mut self.pops[index].dials[a];
            dial.mean = (dial.mean + c.total()).clamp(0.0, 1.0);
            let growth = 0.4 * c.contact.abs() + 0.5 * c.drift.abs();
            dial.spread = (dial.spread * (1.0 - 0.3 * conformity) + growth).clamp(0.03, 0.30);
            contact_total += c.contact.abs();
            self.window_contact[index][a] += c.contact;
            self.window_prestige[index][a] += c.prestige;
        }
        let pop = &mut self.pops[index];
        pop.contamination_load = 0.7 * pop.contamination_load + 0.3 * contact_total;
    }

    /// Raises identity salience where contamination outpaces tolerance, and relaxes it otherwise.
    pub(super) fn update_backlash(&mut self) {
        let mut events = Vec::new();
        for (index, pop) in self.pops.iter_mut().enumerate() {
            pop.backlash_cooldown = pop.backlash_cooldown.saturating_sub(1);
            if pop.contamination_load > BACKLASH_TOLERANCE && pop.backlash_cooldown == 0 {
                pop.salience = (pop.salience + BACKLASH_SALIENCE).min(1.0);
                pop.backlash_cooldown = BACKLASH_COOLDOWN;
                events.push(Event::Backlash {
                    pop: index,
                    load: pop.contamination_load,
                });
            } else {
                pop.salience += (pop.base_salience - pop.salience) * 0.03;
            }
        }
        events.into_iter().for_each(|event| self.push(event));
    }
}
