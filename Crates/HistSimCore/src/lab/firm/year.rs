//! The yearly step of each host: production, ledger, political risks and stock drift.
//!
//! Constants are illustrative; each cites the design section or the literature it stands for.

use super::host::{Host, Stock};
use super::world::Shocks;
use super::{ATTENTION_REGAIN, EndCause, EventKind, Figure, FirmSim, Risk};

/// Price levels the liberal firm can set (relative to the base price).
pub(super) const PRICES: [f64; 4] = [0.9, 1.0, 1.1, 1.2];
/// Collection rates the tax farmer can set, as a share of provincial output (Malmendier 2009).
pub(super) const COLLECTION_RATES: [f64; 3] = [0.15, 0.25, 0.35];
/// Capacity of the rival(s) in the liberal market.
pub(super) const RIVAL_CAPACITY: f64 = 300.0;
/// Export target the ministry sets at the start (Amsden 1989).
pub(super) const START_EXPORT_TARGET: f64 = 46.0;
/// Plan target negotiated at the start (Berliner 1957).
pub(super) const START_PLAN_TARGET: f64 = 90.0;
/// Years a tax-farm lease runs (Roman publicani contracts ran for five years).
pub(super) const FARM_LEASE_YEARS: u32 = 6;
/// Annual rent paid to the court for the tax farm.
pub(super) const FARM_RENT_BASE: f64 = 50.0;
/// Provincial output the farmer collects from.
const PROVINCE_OUTPUT: f64 = 300.0;
/// Market size of the liberal cloth market at demand 1.
const MARKET_SIZE: f64 = 400.0;
/// Market share above which antitrust takes interest (illustrative).
const ANTITRUST_SHARE: f64 = 0.42;
/// Fraction of profit paid out to the house as dividend in the liberal host.
const LIBERAL_PAYOUT: f64 = 0.3;
/// Fraction of profit paid out to the house in the developmental host.
const DEVELOPMENTAL_PAYOUT: f64 = 0.2;
/// Plan padding adds this share to the reported output.
const PADDING: f64 = 0.08;

fn pct(value: f64) -> f64 {
    (value * 100.0).round()
}

impl FirmSim {
    /// Runs one year: draws the world's shocks, runs the host's dynamics and applies endings.
    pub fn end_year(&mut self) {
        if !self.alive {
            return;
        }
        let binding = self.binding().stock;
        self.binding_years[binding.index()] += 1;
        let shocks = self.world.next_year();
        self.figures.clear();
        self.risks.clear();
        self.push_world_figures(&shocks);
        let ended = match self.host {
            Host::Liberal => self.year_liberal(&shocks),
            Host::Developmental => self.year_developmental(&shocks),
            Host::Planning => self.year_planning(&shocks),
            Host::Tributary => self.year_tributary(&shocks),
            Host::Patronal => self.year_patronal(&shocks),
        };
        let cap = self.attention_cap();
        let slot = &mut self.stocks[Stock::Attention.index()];
        *slot = (*slot + ATTENTION_REGAIN).min(cap);
        for s in &mut self.stocks {
            *s = s.clamp(0.0, 1.0);
        }
        self.used.clear();
        if let Some(cause) = ended {
            self.end_entity(cause);
        }
        self.year += 1;
    }

    fn push_world_figures(&mut self, s: &Shocks) {
        self.figures.push((Figure::DemandPct, pct(s.demand)));
        match self.host {
            Host::Planning => self.figures.push((Figure::DeliveryPct, pct(s.delivery))),
            Host::Tributary => {
                self.figures.push((Figure::HarvestPct, pct(s.harvest)));
                self.figures.push((Figure::TreasuryPct, pct(s.treasury)));
            }
            Host::Patronal => self.figures.push((Figure::RivalPct, pct(s.rival_power))),
            _ => {}
        }
    }

    fn drift(&mut self, stock: Stock, delta: f64) {
        let slot = &mut self.stocks[stock.index()];
        *slot = (*slot + delta).clamp(0.0, 1.0);
    }

    fn level(&self, stock: Stock) -> f64 {
        self.stocks[stock.index()]
    }

    /// Effort moves halfway toward the level that wages justify (Akerlof 1982 gift exchange).
    fn drift_effort(&mut self, target: f64) {
        let e = self.level(Stock::Effort);
        self.drift(Stock::Effort, 0.5 * (target - e));
    }

    fn drift_reputation(&mut self, profitable: bool) {
        let delta = if self.cash < 0.0 {
            -0.1
        } else if profitable {
            0.04
        } else {
            -0.06
        };
        self.drift(Stock::Reputation, delta);
    }

    fn effective_capacity(&self) -> f64 {
        self.capacity * (0.7 + 0.45 * self.level(Stock::Effort)).min(1.0)
    }

    fn unit_cost(&self) -> f64 {
        (0.2 + 0.25 * self.wage) * (1.25 - 0.4 * self.level(Stock::Effort))
    }

    fn overhead(&self) -> f64 {
        24.0 + 0.08 * self.capacity
    }

    fn repay_from_surplus(&mut self) {
        if self.cash > 40.0 && self.debt > 0.0 {
            let repay = self.debt.min(self.cash - 40.0);
            self.debt -= repay;
            self.cash -= repay;
        }
    }

    fn record_ledger(&mut self, lines: &[(Figure, f64)]) {
        for (figure, value) in lines {
            self.figures.push((*figure, value.round()));
        }
    }

    fn year_liberal(&mut self, s: &Shocks) -> Option<EndCause> {
        let share = self.lib.share;
        let war_p = 0.15 + 0.4 * (share - 0.28).max(0.0);
        self.risks.push((Risk::PriceWar, war_p));
        let war = s.price_war_u < war_p;
        if war {
            self.note(EventKind::PriceWar);
        }
        let tariff = if self.lib.tariff_years > 0 { 1.12 } else { 1.0 };
        self.lib.tariff_years = self.lib.tariff_years.saturating_sub(1);
        let target = self.capacity / (self.capacity + self.lib.rival_cap);
        self.lib.share += 0.3 * (target - self.lib.share);
        let share_now = (self.lib.share - if war { 0.04 } else { 0.0 }).max(0.02);
        let price = PRICES[self.lib.price_idx];
        let demand_units = MARKET_SIZE * s.demand * tariff * share_now * (1.0 / price).powf(2.5);
        let mut strike = 1.0;
        if self.level(Stock::Effort) < 0.3 {
            strike = 0.7;
            self.drift(Stock::Reputation, -0.1);
            self.note(EventKind::Strike);
        }
        let sold = demand_units.min(self.effective_capacity() * strike);
        let revenue = sold * price;
        let opcost = sold * self.unit_cost();
        let overhead = self.overhead();
        let interest = self.debt * (0.06 + 0.10 * (1.0 - self.level(Stock::Reputation)));
        let profit = revenue - opcost - overhead - interest;
        let payout = LIBERAL_PAYOUT * profit.max(0.0);
        self.kept += payout;
        self.cash += profit - payout;
        self.repay_from_surplus();
        self.record_ledger(&[
            (Figure::Output, sold),
            (Figure::Sales, revenue),
            (Figure::OperatingCost, -opcost),
            (Figure::Overhead, -overhead),
            (Figure::Interest, -interest),
            (Figure::Payout, -payout),
            (Figure::Profit, profit),
            (Figure::SharePct, pct(self.lib.share)),
        ]);
        let antitrust_p = if self.lib.share > ANTITRUST_SHARE {
            0.3
        } else {
            0.0
        };
        self.risks.push((Risk::Antitrust, antitrust_p));
        if s.antitrust_u < antitrust_p {
            self.capacity *= 0.75;
            self.cash -= 15.0;
            self.lib.share *= 0.7;
            self.note(EventKind::Antitrust);
        }
        self.lib.share_price = 0.5 * self.lib.share_price + 0.5 * (profit / 100.0 * 4.0);
        let control = self.level(Stock::Control);
        let takeover_p = if self.lib.share_price < 0.6 {
            0.6 * (1.0 - control)
        } else {
            0.0
        };
        self.risks.push((Risk::Takeover, takeover_p));
        let loss_penalty = if profit < 0.0 { -0.1 } else { 0.0 };
        self.drift(Stock::Control, 0.08 * (0.7 - control) + loss_penalty);
        self.drift_reputation(profit > 0.0);
        let wage_target = (0.5 + (self.wage - 0.85)).clamp(0.1, 1.0);
        self.drift_effort(wage_target);
        self.wage = (self.wage + 0.05).min(1.0);
        let credit_limit = 20.0 + 80.0 * self.level(Stock::Reputation);
        if self.cash < -credit_limit {
            return Some(EndCause::Bankruptcy);
        }
        (s.takeover_u < takeover_p).then_some(EndCause::Takeover)
    }

    fn year_developmental(&mut self, s: &Shocks) -> Option<EndCause> {
        let output = self.effective_capacity();
        let exports = (0.6 * output * s.demand).min(output);
        let accepted = self.dev.accepted;
        let subsidy = if accepted { 0.05 } else { 0.0 };
        let control = self.level(Stock::Control);
        let revenue = exports * (0.95 + subsidy) + (output - exports) * 0.93;
        let opcost = output * self.unit_cost();
        let overhead = self.overhead();
        let interest = self.debt * (0.12 - 0.09 * control);
        let profit = revenue - opcost - overhead - interest;
        let payout = DEVELOPMENTAL_PAYOUT * profit.max(0.0);
        self.kept += payout;
        self.cash += profit - payout;
        self.repay_from_surplus();
        self.record_ledger(&[
            (Figure::Output, output),
            (Figure::Exports, exports),
            (
                Figure::ExportTarget,
                if accepted { self.dev.target } else { 0.0 },
            ),
            (Figure::Sales, revenue),
            (Figure::OperatingCost, -opcost),
            (Figure::Overhead, -overhead),
            (Figure::Interest, -interest),
            (Figure::Payout, -payout),
            (Figure::Profit, profit),
        ]);
        if accepted {
            let (exports_i, target_i) = (exports.round() as i32, self.dev.target.round() as i32);
            if exports >= self.dev.target {
                self.drift(Stock::Control, 0.1);
                self.dev.target *= 1.015;
                self.dev.misses = 0;
                self.note(EventKind::TargetMet {
                    exports: exports_i,
                    target: target_i,
                });
            } else {
                self.drift(Stock::Control, -0.25);
                self.dev.misses += 1;
                self.note(EventKind::TargetMissed {
                    exports: exports_i,
                    target: target_i,
                });
            }
        } else {
            self.drift(Stock::Control, -0.08);
        }
        self.dev.accepted = false;
        self.drift_reputation(profit > 0.0);
        self.drift_effort(0.65);
        let fail_p = if s.demand < 0.9 && self.debt > 70.0 {
            0.45
        } else {
            0.0
        };
        self.risks.push((Risk::MinistryLetsFail, fail_p));
        let credit_limit = 20.0 + 60.0 * self.level(Stock::Control);
        if self.dev.misses >= 2
            || self.level(Stock::Control) <= 0.05
            || self.cash < -credit_limit
            || s.ministry_u < fail_p
        {
            return Some(EndCause::Merged);
        }
        None
    }

    fn year_planning(&mut self, s: &Shocks) -> Option<EndCause> {
        let target = self.plan.target;
        let delivered = 1.2 * target * s.delivery;
        let shortage = (target - delivered - self.plan.expedited).max(0.0);
        let from_hoard = self.plan.hoard.min(shortage);
        self.plan.hoard = (self.plan.hoard - from_hoard) * 0.85;
        let inputs = delivered + self.plan.expedited + from_hoard;
        if s.delivery < 0.75 {
            self.note(EventKind::ShortDelivery {
                pct: pct(s.delivery) as i32,
            });
        }
        let effort = self.level(Stock::Effort);
        let mut output = inputs.min(self.capacity) * (0.85 + 0.3 * effort);
        let mut defects = 0.03;
        if self.plan.storm {
            output = (output * 1.12).min(self.capacity * 1.2);
            defects += 0.1;
        }
        let mut reported = output * (1.0 - defects);
        if self.plan.padding {
            reported *= 1.0 + PADDING;
        }
        let fulfilment = reported / target;
        self.record_ledger(&[
            (Figure::PlanTarget, target),
            (Figure::Inputs, inputs),
            (Figure::Output, output),
            (Figure::DefectPct, pct(defects)),
            (Figure::Reported, reported),
            (Figure::FulfilmentPct, pct(fulfilment)),
        ]);
        self.note(EventKind::PlanResult {
            fulfilment: pct(fulfilment) as i32,
            target: target.round() as i32,
        });
        self.finish_plan_year(fulfilment)
    }

    fn finish_plan_year(&mut self, fulfilment: f64) -> Option<EndCause> {
        let target = self.plan.target;
        if fulfilment >= 1.0 {
            self.drift(Stock::Control, 0.08);
            self.plan.target = target * (1.02 + 0.6 * (fulfilment - 1.0));
            self.kept += 4.0 + 20.0 * (fulfilment - 1.0);
            self.note(EventKind::Ratchet {
                from: target.round() as i32,
                to: self.plan.target.round() as i32,
            });
        } else if fulfilment < 0.95 {
            self.drift(Stock::Control, -0.08);
        }
        self.plan.below = if fulfilment < 0.95 {
            self.plan.below + 1
        } else {
            0
        };
        self.drift(
            Stock::Reputation,
            if fulfilment >= 0.95 { 0.03 } else { -0.05 },
        );
        self.drift_effort(0.65);
        self.cash = (self.cash + 12.0).min(60.0);
        let caught = self.plan.padding && {
            self.plan.pad_streak += 1;
            let p = 0.15 + 0.1 * (self.plan.pad_streak as f64 - 1.0);
            self.risks.push((Risk::Inspection, p));
            self.rng.next_f64() < p
        };
        if !self.plan.padding {
            self.plan.pad_streak = 0;
        }
        self.plan.storm = false;
        self.plan.expedited = 0.0;
        if caught {
            self.note(EventKind::PadCaught);
            return Some(EndCause::Dismissed);
        }
        (self.plan.below >= 2 || self.level(Stock::Control) <= 0.02).then_some(EndCause::Dismissed)
    }

    fn year_tributary(&mut self, s: &Shocks) -> Option<EndCause> {
        let input_factor = (0.5 + 0.55 * s.harvest).min(1.0);
        let output = self.effective_capacity() * input_factor;
        let revenue = output * 0.95;
        let opcost = output * self.unit_cost();
        let overhead = self.overhead();
        let (farm_yield, rent) = self.collect_farm(s);
        let profit = revenue - opcost - overhead + farm_yield - rent;
        self.cash += profit;
        self.record_ledger(&[
            (Figure::Output, output),
            (Figure::Sales, revenue),
            (Figure::OperatingCost, -opcost),
            (Figure::Overhead, -overhead),
            (Figure::FarmYield, farm_yield),
            (Figure::Levy, -rent),
            (Figure::Profit, profit),
        ]);
        if self.cash < 0.0 && rent > 0.0 {
            self.drift(Stock::Reputation, -0.2);
            self.drift(Stock::Control, -0.1);
            self.note(EventKind::Arrears);
        }
        self.drift_reputation(profit > 0.0);
        self.drift_effort(0.6);
        let control = self.level(Stock::Control);
        let fall_p = 0.15 * (1.0 - control);
        self.risks.push((Risk::FactionFalls, fall_p));
        let fell = s.faction_u < fall_p;
        if fell {
            self.stocks[Stock::Control.index()] = 0.05;
            self.note(EventKind::FactionFell);
        }
        let visible =
            self.capacity + self.cash.max(0.0) + if self.trib.farm_years > 0 { 30.0 } else { 0.0 };
        let confiscate_p = (0.01
            + 0.14 * (1.0 - s.treasury)
            + 0.08 * (visible / 200.0).min(1.0)
            + if fell { 0.2 } else { 0.0 }
            - 0.12 * self.level(Stock::Control))
        .clamp(0.0, 0.8);
        self.risks.push((Risk::Confiscation, confiscate_p));
        self.drift(Stock::Control, -0.03);
        if s.confiscate_u < confiscate_p {
            return Some(EndCause::Confiscated);
        }
        (self.cash < -40.0).then_some(EndCause::Bankruptcy)
    }

    /// Tax-farm yield and rent for the year; also updates compliance and complaints.
    fn collect_farm(&mut self, s: &Shocks) -> (f64, f64) {
        if self.trib.farm_years == 0 {
            return (0.0, 0.0);
        }
        let rate = COLLECTION_RATES[self.trib.rate_idx];
        let compliance = self.trib.compliance;
        let yield_ = rate * PROVINCE_OUTPUT * s.harvest * (0.5 + 0.5 * compliance);
        let delta = 0.05 - 0.9 * (rate - 0.15);
        self.trib.compliance = (compliance + delta).clamp(0.0, 1.0);
        let complaint_p =
            ((rate - 0.18) * 2.0 + (1.0 - self.trib.compliance) * 0.3).clamp(0.0, 0.9);
        self.risks.push((Risk::Complaint, complaint_p));
        if self.rng.next_f64() < complaint_p {
            self.drift(Stock::Control, -0.15);
            self.trib.compliance = (self.trib.compliance - 0.1).max(0.0);
            self.note(EventKind::Complaint);
        }
        self.trib.farm_years -= 1;
        if self.trib.farm_years == 0 {
            self.note(EventKind::FarmExpired);
        }
        (yield_, FARM_RENT_BASE)
    }

    fn year_patronal(&mut self, s: &Shocks) -> Option<EndCause> {
        let output = self.effective_capacity();
        let sold = output.min(105.0 * s.demand);
        let revenue = sold * 0.98;
        let opcost = sold * self.unit_cost();
        let overhead = self.overhead();
        let tribute = 0.10 * revenue;
        let insider_cut = self.pat.insider * (revenue - opcost - overhead - tribute).max(0.0);
        let profit = revenue - opcost - overhead - tribute - insider_cut;
        self.cash += profit;
        self.drift(Stock::Control, -0.03);
        self.drift_reputation(profit > 0.0);
        self.drift_effort(0.6);
        let fall_p = if s.election {
            0.05 + 0.3 * (1.0 - self.pat.strength)
        } else {
            0.04
        };
        self.risks.push((Risk::PatronFalls, fall_p));
        if s.patron_u < fall_p {
            self.pat.strength = 0.15;
            self.stocks[Stock::Control.index()] = 0.1;
            self.note(EventKind::PatronFell);
        }
        let protection = self.protection();
        let raid_p = (0.03 + 0.4 * (s.rival_power - protection).max(0.0)).clamp(0.0, 0.8);
        self.risks.push((Risk::Raid, raid_p));
        self.record_ledger(&[
            (Figure::Output, sold),
            (Figure::Sales, revenue),
            (Figure::OperatingCost, -opcost),
            (Figure::Overhead, -overhead),
            (Figure::Levy, -(tribute + insider_cut)),
            (Figure::Profit, profit),
            (Figure::ProtectionPct, pct(protection)),
        ]);
        if s.raid_u < raid_p {
            return Some(EndCause::Raided);
        }
        (self.cash < -40.0).then_some(EndCause::Bankruptcy)
    }
}
