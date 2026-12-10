//! Season resolution: proposing a basket, moving the goods, and the yearly dynamics of each scenario.

use super::appraisal::{Appraisal, Flows};
use super::spec::{ScenarioId, Side};
use super::*;
use crate::rng::RngSplitMix;

/// Cohesion the band's hunters keep at a given debt (hunters stop sharing as private debts grow).
pub(super) fn cohesion_target(debt: f64) -> f64 {
    1.0 - COHESION_LOSS_MAX * debt / (debt + DEBT_HALF)
}

/// Yearly chance of inspection given whether anything was diverted and the diversion share.
pub(super) fn inspection_chance(diverted: bool, share: f64) -> f64 {
    if diverted {
        INSPECTION_BASE + INSPECTION_SLOPE * share
    } else {
        0.0
    }
}

/// Raid chance at a loyalty level and market status (Barfield 1989: raids follow stopped gifts).
pub(super) fn raid_chance(loyalty: f64, closed: bool) -> f64 {
    let unmet = 1.0 - loyalty;
    RAID_BASE + RAID_UNMET * unmet * unmet + if closed { RAID_CLOSED } else { 0.0 }
}

/// Generates a pronounceable name from syllables.
fn generate_name(rng: &mut RngSplitMix) -> String {
    const ONSETS: [&str; 10] = ["k", "t", "m", "n", "v", "s", "r", "l", "d", "h"];
    const VOWELS: [&str; 5] = ["a", "e", "i", "o", "u"];
    let syllables = 2 + (rng.next_u64() % 2) as usize;
    let mut name = String::new();
    for _ in 0..syllables {
        name.push_str(ONSETS[(rng.next_u64() % 10) as usize]);
        name.push_str(VOWELS[(rng.next_u64() % 5) as usize]);
    }
    let mut chars = name.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

pub(super) fn initial_extra(scenario: ScenarioId, namer: &mut RngSplitMix) -> Extra {
    match scenario {
        ScenarioId::PlanMarket => Extra::Plan(PlanState {
            reserve: RESERVE_START,
            shortage: TOOLS_SHORTAGE_START,
            imbalance: 0.0,
            suspended: false,
            diverted_total: 0.0,
            diverted_last: 0.0,
            reliability: 0.95,
        }),
        ScenarioId::BandCompany => Extra::Band(BandState {
            trader: generate_name(namer),
            unit: generate_name(namer),
            fur_stock: FUR_START,
            last_catch: 0.0,
            debt: 0.0,
            cohesion: 1.0,
        }),
        ScenarioId::ConfederationEmpire => Extra::Steppe(SteppeState {
            clans: [
                generate_name(namer),
                generate_name(namer),
                generate_name(namer),
            ],
            market_open: true,
            edict_years: 0,
            loyalty: LOYALTY_START,
            last_value: CLAN_NEED_VALUE,
            raids: 0,
            frontier_damage: 0.0,
        }),
    }
}

/// A first basket that both sides accept, so the player starts from a working deal.
pub(super) fn starter_basket(scenario: ScenarioId) -> Vec<u32> {
    match scenario {
        ScenarioId::PlanMarket => vec![40, 12, 0, 0],
        ScenarioId::BandCompany => vec![10, 6, 4, 0],
        ScenarioId::ConfederationEmpire => vec![30, 25, 30],
    }
}

impl GatewaySim {
    /// Proposes the current basket to both sides; one season passes unless the basket cannot be carried out.
    pub fn propose(&mut self) -> Outcome {
        let appraisal = self.appraise();
        let year = self.year;
        match appraisal.blocker {
            Some(blocker @ Blocker::NoHardCurrency { .. }) => return Outcome::Infeasible(blocker),
            Some(Blocker::EmptyBasket) => {
                self.log.push(Event {
                    year,
                    kind: EventKind::Passed,
                });
                self.run_season(&appraisal, false);
                return Outcome::Passed;
            }
            Some(blocker) => {
                self.log.push(Event {
                    year,
                    kind: EventKind::Blocked(blocker),
                });
                self.run_season(&appraisal, false);
                return Outcome::Blocked(blocker);
            }
            None => {}
        }
        if appraisal.accepted() {
            self.log_shortfall();
            self.log.push(Event {
                year,
                kind: EventKind::Deal {
                    house_gain: appraisal.house.gain,
                },
            });
            self.run_season(&appraisal, true);
            return Outcome::Done;
        }
        let mut refusers = Vec::new();
        for side in Side::BOTH {
            let s = &appraisal.sides[side.index()];
            if !s.accepts {
                refusers.push(side);
                self.log.push(Event {
                    year,
                    kind: EventKind::Refused {
                        side,
                        gain: s.gain,
                        strategic: s.strategic.total(),
                    },
                });
            }
        }
        self.run_season(&appraisal, false);
        Outcome::Refused(refusers)
    }

    /// Lets a season pass with nothing proposed.
    pub fn pass_season(&mut self) {
        let saved = std::mem::replace(&mut self.basket, vec![0; self.spec.lines.len()]);
        self.propose();
        self.basket = saved;
    }

    fn log_shortfall(&mut self) {
        let Extra::Band(_) = &self.extra else { return };
        let wanted = self.basket[0];
        let delivered = self.deliverable_quantity(0);
        if delivered + 1e-9 < wanted as f64 {
            self.log.push(Event {
                year: self.year,
                kind: EventKind::FursShort { wanted, delivered },
            });
        }
    }

    fn run_season(&mut self, appraisal: &Appraisal, traded: bool) {
        let zero = vec![0.0; self.spec.lines.len()];
        let effective = if traded { &appraisal.effective } else { &zero };
        let flows = self.flows_of(effective);
        let projection = if traded {
            appraisal.projection.clone()
        } else {
            self.project(&flows, [0.0; 2])
        };
        let mut house_gain = -self.spec.licence_cost;
        if traded {
            house_gain += appraisal.house.margin + appraisal.house.illicit;
            for side in Side::BOTH {
                let gain = appraisal.sides[side.index()].gain;
                if gain > 0.0 {
                    let shares = self.capture_shares(side);
                    for (k, share) in shares.iter().enumerate() {
                        self.capture[side.index()][k] += gain * share;
                    }
                }
            }
        }
        self.apply_extra_flows(&flows, appraisal, traded);
        for i in 0..2 {
            for k in 0..3 {
                self.allocation[i][k] += projection.allocation_delta[i][k];
            }
            self.last_delta[i] = projection.allocation_delta[i];
            self.dependency[i] = projection.dependency[i];
            self.leakage[i] += projection.leakage_delta[i];
            let growth = KNOWLEDGE_GROWTH + if traded { KNOWLEDGE_DEAL_BONUS } else { 0.0 };
            self.knowledge[i] += growth * (1.0 - self.knowledge[i]);
        }
        self.last_given = flows.given.clone();
        self.last_received = flows.received.clone();
        house_gain += self.year_end(traded);
        self.house.wealth += house_gain;
        self.house.last_gain = house_gain;
        self.year += 1;
    }

    /// Applies the goods of the season to the scenario-specific state.
    fn apply_extra_flows(&mut self, flows: &Flows, appraisal: &Appraisal, traded: bool) {
        let f = self.friction();
        let d = self.diversion();
        let lines = self.spec.lines;
        match &mut self.extra {
            Extra::Plan(plan) => {
                plan.reserve = (plan.reserve + flows.received[2] - flows.given[3]).max(0.0);
                plan.shortage = (plan.shortage - SHORTAGE_RELIEF * flows.received[1]).max(0.0);
                let mut imbalance = 0.0;
                for (i, line) in lines.iter().enumerate() {
                    let ledger = flows.given[i] * line.house_price;
                    if line.dir.giver() == Side::Left {
                        imbalance += ledger;
                    } else {
                        imbalance -= ledger * (1.0 - f);
                    }
                }
                plan.imbalance += imbalance;
                plan.diverted_last = flows.given[1] * (1.0 - f) * d;
                plan.diverted_total += plan.diverted_last;
            }
            Extra::Band(band) => {
                let repaid = appraisal.projection.repaid;
                let credit: f64 = lines
                    .iter()
                    .enumerate()
                    .filter(|(_, l)| l.credit)
                    .map(|(i, _)| flows.given[i] * KETTLE_PELTS)
                    .sum();
                band.debt = (band.debt - repaid + credit).max(0.0);
                band.last_catch = flows.given[0];
            }
            Extra::Steppe(steppe) => {
                steppe.last_value = if traded {
                    lines
                        .iter()
                        .enumerate()
                        .filter(|(_, l)| l.dir.giver() == Side::Right)
                        .map(|(i, l)| flows.received[i] * l.value[0])
                        .sum()
                } else {
                    0.0
                };
            }
        }
    }

    /// Runs the yearly dynamics and returns the house's end-of-year result (costs and interest).
    fn year_end(&mut self, traded: bool) -> f64 {
        let year = self.year;
        let u_raid = self.rng.next_f64();
        let u_edict = self.rng.next_f64();
        let u_inspect = self.rng.next_f64();
        let wealth = self.house.wealth;
        let share = self.diversion();
        let mut delta = 0.0;
        let mut events = Vec::new();
        let mut reset_policy = false;
        match &mut self.extra {
            Extra::Plan(plan) => {
                plan.suspended = false;
                plan.shortage = (plan.shortage + SHORTAGE_RECOVERY).min(1.0);
                if plan.imbalance.abs() > CLEARING_LIMIT {
                    delta -= CLEARING_LOSS * plan.imbalance.abs();
                    events.push(EventKind::Clearing {
                        imbalance: plan.imbalance,
                    });
                    plan.imbalance = 0.0;
                }
                let chance = inspection_chance(plan.diverted_last > 0.0, share);
                if traded && plan.diverted_last > 0.0 && u_inspect < chance {
                    let illicit = plan.diverted_last * (BLACK_PRICE - 2.5) * BLACK_HOUSE_SHARE;
                    let fine = FINE_BASE + FINE_MULTIPLE * illicit;
                    delta -= fine;
                    plan.suspended = true;
                    events.push(EventKind::Caught { fine });
                }
                let strain = (plan.imbalance.abs() / CLEARING_LIMIT).min(1.0);
                let crisis = if delta < 0.0 && plan.imbalance == 0.0 {
                    0.3
                } else {
                    0.0
                };
                plan.reliability =
                    (0.95 - 0.4 * strain - crisis - if plan.suspended { 0.3 } else { 0.0 })
                        .max(0.1);
                reset_policy = plan.suspended;
            }
            Extra::Band(band) => {
                let before_interest = band.debt;
                delta += INTEREST * before_interest * lines_price_furs(self.spec);
                band.debt *= 1.0 + INTEREST;
                let growth = FUR_GROWTH * band.fur_stock * (1.0 - band.fur_stock / FUR_CAPACITY);
                band.fur_stock = (band.fur_stock + growth - band.last_catch).max(0.0);
                let old = band.cohesion;
                band.cohesion += 0.5 * (cohesion_target(band.debt) - band.cohesion);
                if old - band.cohesion > 0.03 {
                    events.push(EventKind::Sharing {
                        cohesion: band.cohesion,
                    });
                }
                if band.fur_stock < DEFAULT_STOCK && band.debt > DEFAULT_DEBT {
                    let written = DEFAULT_SHARE * band.debt;
                    band.debt -= written;
                    let loss = written * lines_price_furs(self.spec);
                    delta -= loss;
                    events.push(EventKind::Default { written_off: loss });
                }
            }
            Extra::Steppe(steppe) => {
                let closed = !steppe.market_open || steppe.edict_years > 0;
                let target = (steppe.last_value / CLAN_NEED_VALUE).min(1.0);
                steppe.loyalty += LOYALTY_RATE * (target - steppe.loyalty);
                if steppe.edict_years > 0 {
                    steppe.edict_years -= 1;
                } else if steppe.market_open && u_edict < EDICT_CHANCE {
                    steppe.edict_years = 1;
                    events.push(EventKind::Edict);
                }
                let chance = raid_chance(steppe.loyalty, closed);
                if u_raid < chance {
                    steppe.raids += 1;
                    steppe.frontier_damage += 1.0;
                    steppe.loyalty = (steppe.loyalty + RAID_PLUNDER_LOYALTY).min(1.0);
                    steppe.edict_years = steppe.edict_years.max(1);
                    delta -= RAID_HOUSE_LOSS * wealth.max(10.0);
                    events.push(EventKind::Raid {
                        probability: chance,
                        loyalty: steppe.loyalty,
                    });
                }
            }
        }
        if reset_policy {
            self.policy = 0;
        }
        for kind in events {
            self.log.push(Event { year, kind });
        }
        delta
    }
}

/// House price of one pelt, the unit in which the band's debt is booked.
fn lines_price_furs(spec: &super::spec::ScenarioSpec) -> f64 {
    spec.lines[0].house_price
}
