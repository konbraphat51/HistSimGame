//! Valuation of a basket: each side's gain in its own terms, the house's exact gain, and the domestic projection.

use super::spec::{Allocation, ScenarioId, Side};
use super::*;
use crate::rng::hash_signed;

/// Strategic terms S_i of one side (InterRegimeExchange §3), each already signed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Strategic {
    /// Cost of the dependency the deal would create.
    pub dependency: f64,
    /// Cost of the pull of the other regime on the side's allocation (contamination aversion).
    pub contamination: f64,
    /// Rank gained or given up (the vassal dress).
    pub prestige: f64,
    /// Cost of the sharing norm eroding under private debt (band).
    pub sharing: f64,
}

impl Strategic {
    /// Sum of all terms.
    pub fn total(&self) -> f64 {
        self.dependency + self.contamination + self.prestige + self.sharing
    }
}

/// Appraisal of one side.
#[derive(Clone, Copy, Debug)]
pub struct SideAppraisal {
    /// Gross value of everything moved, in the side's own units.
    pub gross: f64,
    /// True gain U(received) - U(given) in the side's own units.
    pub gain: f64,
    /// Strategic terms.
    pub strategic: Strategic,
    /// What the house believes the gain to be (true gain plus estimation error).
    pub estimate: f64,
    /// Standard deviation of that estimate.
    pub sigma: f64,
    /// True gain plus strategic terms is positive.
    pub accepts: bool,
}

/// The house's own books for the season; exact.
#[derive(Clone, Copy, Debug, Default)]
pub struct HouseAppraisal {
    /// Cut kept from every flow.
    pub margin: f64,
    /// Share of the black-market spread (plan x market).
    pub illicit: f64,
    /// Interest accrued on credit (band x company).
    pub interest: f64,
    /// Yearly cost of the licence, post or guild.
    pub licence: f64,
    /// margin + illicit + interest - licence.
    pub gain: f64,
    /// Chance that something goes wrong because of the basket (inspection).
    pub risk: f64,
}

/// Domestic consequences of carrying out the basket.
#[derive(Clone, Debug)]
pub struct Projection {
    /// V of each side: half of gross value in its own units.
    pub volume: [f64; 2],
    /// Dependency after this season.
    pub dependency: [f64; 2],
    /// Shift of each side's allocation simplex, kappa x V/V_dom x (a_partner - a_self) x (1 - q).
    pub allocation_delta: [Allocation; 2],
    /// Information leakage into each side this season.
    pub leakage_delta: [f64; 2],
    /// Debt of the band after this season's repayment, new credit and interest.
    pub debt_after: f64,
    /// Cohesion of the band after this season.
    pub cohesion_after: f64,
    /// Pelts that go to the old debt.
    pub repaid: f64,
}

/// Full appraisal of the current basket.
#[derive(Clone, Debug)]
pub struct Appraisal {
    /// Why it cannot be traded, if so.
    pub blocker: Option<Blocker>,
    /// Quantities that would actually move (after shortfalls and blockers).
    pub effective: Vec<f64>,
    /// Appraisal of the left and right side.
    pub sides: [SideAppraisal; 2],
    /// The house's books.
    pub house: HouseAppraisal,
    /// Domestic consequences.
    pub projection: Projection,
}

impl Appraisal {
    /// Both sides accept and nothing blocks the trade.
    pub fn accepted(&self) -> bool {
        self.blocker.is_none() && self.sides.iter().all(|s| s.accepts)
    }
}

/// Quantities handed over and received per line, after the house's cut.
pub(super) struct Flows {
    pub given: Vec<f64>,
    pub received: Vec<f64>,
}

impl GatewaySim {
    /// Unit value of a line to a side, in that side's own metric.
    pub fn unit_value(&self, line: usize, side: Side) -> f64 {
        let base = self.spec.lines[line].value[side.index()];
        match &self.extra {
            Extra::Plan(plan) if line == 1 && side == Side::Left => {
                base + TOOLS_SHORTAGE_SLOPE * plan.shortage
            }
            _ => base,
        }
    }

    /// Pelts the hunters can deliver this season (a function of the true stock, which they cannot see).
    pub fn deliverable_furs(&self) -> f64 {
        match &self.extra {
            Extra::Band(b) => FUR_CATCHABLE * b.fur_stock * (0.7 + 0.3 * b.cohesion),
            _ => f64::INFINITY,
        }
    }

    /// Quantity of a line that would move, ignoring blockers.
    pub fn deliverable_quantity(&self, line: usize) -> f64 {
        let wanted = self.basket[line] as f64;
        if self.spec.lines[line].item == Item::Furs {
            wanted.min(self.deliverable_furs())
        } else {
            wanted
        }
    }

    /// Reason the basket cannot be traded now, if any.
    pub fn blocker(&self) -> Option<Blocker> {
        if matches!(&self.extra, Extra::Plan(p) if p.suspended) {
            return Some(Blocker::LicenceSuspended);
        }
        if self.market_closed() {
            return Some(Blocker::MarketClosed);
        }
        if let Extra::Plan(plan) = &self.extra {
            let f = self.friction();
            let needed = self.basket[3] as f64;
            let have = plan.reserve + self.basket[2] as f64 * (1.0 - f);
            if needed > have + 1e-9 {
                return Some(Blocker::NoHardCurrency { needed, have });
            }
        }
        if self.basket.iter().all(|q| *q == 0) {
            return Some(Blocker::EmptyBasket);
        }
        None
    }

    pub(super) fn flows_of(&self, effective: &[f64]) -> Flows {
        let f = self.friction();
        let d = self.diversion();
        let received = self
            .spec
            .lines
            .iter()
            .zip(effective)
            .map(|(line, q)| {
                let diverted = if line.item == Item::MachineTools {
                    1.0 - d
                } else {
                    1.0
                };
                q * (1.0 - f) * diverted
            })
            .collect();
        Flows {
            given: effective.to_vec(),
            received,
        }
    }

    fn gain_of(&self, flows: &Flows, side: Side) -> (f64, f64) {
        let mut gain = 0.0;
        let mut gross = 0.0;
        for (i, line) in self.spec.lines.iter().enumerate() {
            let v = self.unit_value(i, side);
            if line.dir.giver() == side {
                gain -= flows.given[i] * v;
                gross += flows.given[i] * v;
            } else {
                gain += flows.received[i] * v;
                gross += flows.received[i] * v;
            }
        }
        (gain, gross)
    }

    pub(super) fn project(&self, flows: &Flows, gross: [f64; 2]) -> Projection {
        let q = self.quarantine();
        let mut volume = [0.0; 2];
        let mut dependency = [0.0; 2];
        let mut allocation_delta = [[0.0; 3]; 2];
        let mut leakage_delta = [0.0; 2];
        for side in Side::BOTH {
            let i = side.index();
            volume[i] = gross[i] / 2.0;
            let critical: f64 = self
                .spec
                .lines
                .iter()
                .enumerate()
                .filter(|(_, l)| l.critical && l.dir.giver() != side)
                .map(|(n, _)| flows.received[n])
                .sum();
            let target = (critical / self.spec.need_quantity[i]).min(1.0);
            dependency[i] = self.dependency[i] + DEPENDENCY_RATE * (target - self.dependency[i]);
            let relative = (volume[i] / self.spec.domestic_volume[i]).min(VOLUME_CAP);
            let partner = self.allocation[side.other().index()];
            for k in 0..3 {
                allocation_delta[i][k] =
                    self.spec.kappa * relative * (partner[k] - self.allocation[i][k]) * (1.0 - q);
            }
            leakage_delta[i] = LEAK_RATE * relative * (1.0 - q);
        }
        let (debt_after, cohesion_after, repaid) = self.project_band(flows);
        Projection {
            volume,
            dependency,
            allocation_delta,
            leakage_delta,
            debt_after,
            cohesion_after,
            repaid,
        }
    }

    fn project_band(&self, flows: &Flows) -> (f64, f64, f64) {
        let Extra::Band(band) = &self.extra else {
            return (0.0, 1.0, 0.0);
        };
        let repaid = band.debt.min(REPAYMENT_SHARE * flows.given[0]);
        let credit: f64 = self
            .spec
            .lines
            .iter()
            .enumerate()
            .filter(|(_, l)| l.credit)
            .map(|(i, _)| flows.given[i] * KETTLE_PELTS)
            .sum();
        let debt_after = (band.debt - repaid + credit) * (1.0 + INTEREST);
        let cohesion_after =
            band.cohesion + 0.5 * (season::cohesion_target(debt_after) - band.cohesion);
        (debt_after, cohesion_after, repaid)
    }

    fn strategic_of(&self, side: Side, projection: &Projection, traded: bool) -> Strategic {
        let i = side.index();
        let spec = self.spec;
        let rise = (projection.dependency[i] - self.dependency[i]).max(0.0);
        let shift: f64 = projection.allocation_delta[i].iter().map(|d| d.abs()).sum();
        let mut strategic = Strategic {
            dependency: -DEPENDENCY_SCALE * spec.dependency_weight[i] * rise,
            contamination: -CONTAMINATION_SCALE * spec.contamination_weight[i] * shift,
            ..Strategic::default()
        };
        if traded && self.dress_on() {
            strategic.prestige = if side == Side::Right {
                DRESS_COURT_PRESTIGE
            } else {
                -DRESS_KHAN_COST
            };
        }
        if let (Extra::Band(band), Side::Left) = (&self.extra, side) {
            strategic.sharing = SHARING_WEIGHT * (projection.cohesion_after - band.cohesion);
        }
        strategic
    }

    fn estimate_of(&self, side: Side, gain: f64, gross: f64) -> (f64, f64) {
        let sigma = self.sigma_relative(side) * gross;
        let key = self.seed
            ^ ((self.year as u64 + 1) << 24)
            ^ ((side.index() as u64 + 1) << 12)
            ^ self.spec.id.index() as u64;
        // A uniform error in [-1.73 sigma, 1.73 sigma] has standard deviation sigma.
        (gain + hash_signed(key) * 1.732 * sigma, sigma)
    }

    fn house_of(&self, effective: &[f64], projection: &Projection) -> HouseAppraisal {
        let f = self.friction();
        let margin: f64 = self
            .spec
            .lines
            .iter()
            .zip(effective)
            .map(|(l, q)| f * q * l.house_price)
            .sum();
        let mut house = HouseAppraisal {
            margin,
            licence: self.spec.licence_cost,
            ..HouseAppraisal::default()
        };
        if matches!(self.extra, Extra::Plan(_)) {
            let diverted = effective[1] * (1.0 - f) * self.diversion();
            house.illicit =
                diverted * (BLACK_PRICE - self.spec.lines[1].house_price) * BLACK_HOUSE_SHARE;
            house.risk = season::inspection_chance(diverted > 0.0, self.diversion());
        }
        if let Extra::Band(_) = &self.extra {
            let debt_before_interest = projection.debt_after / (1.0 + INTEREST);
            house.interest = INTEREST * debt_before_interest * self.spec.lines[0].house_price;
        }
        house.gain = house.margin + house.illicit + house.interest - house.licence;
        house
    }

    /// Appraises the current basket: both sides' gains, the house's books and the domestic projection.
    pub fn appraise(&self) -> Appraisal {
        let blocker = self.blocker();
        let tradable = blocker.is_none();
        let effective: Vec<f64> = (0..self.basket.len())
            .map(|l| {
                if tradable {
                    self.deliverable_quantity(l)
                } else {
                    0.0
                }
            })
            .collect();
        let flows = self.flows_of(&effective);
        let (gain_l, gross_l) = self.gain_of(&flows, Side::Left);
        let (gain_r, gross_r) = self.gain_of(&flows, Side::Right);
        let projection = self.project(&flows, [gross_l, gross_r]);
        let side = |s: Side, gain: f64, gross: f64| {
            let strategic = self.strategic_of(s, &projection, tradable);
            let (estimate, sigma) = self.estimate_of(s, gain, gross);
            SideAppraisal {
                gross,
                gain,
                strategic,
                estimate,
                sigma,
                accepts: tradable && gain + strategic.total() > 0.0,
            }
        };
        let sides = [
            side(Side::Left, gain_l, gross_l),
            side(Side::Right, gain_r, gross_r),
        ];
        let house = self.house_of(&effective, &projection);
        Appraisal {
            blocker,
            effective,
            sides,
            house,
            projection,
        }
    }

    /// Shares of a side's gains that go to its three domestic actors (gains capture, InterRegimeExchange §8).
    pub fn capture_shares(&self, side: Side) -> [f64; 3] {
        match (&self.extra, side) {
            (Extra::Plan(_), Side::Left) => {
                let managers = (0.05 + 0.9 * self.diversion()).min(0.5);
                [0.75 - managers, 0.25, managers]
            }
            (Extra::Plan(_), Side::Right) => {
                let tools = self.basket[1] as f64 * self.spec.lines[1].house_price;
                let timber = self.basket[0] as f64 * self.spec.lines[0].house_price;
                let t = if tools + timber > 0.0 {
                    tools / (tools + timber)
                } else {
                    0.5
                };
                [0.15 + 0.6 * t, 0.85 - 0.6 * t - 0.15, 0.15]
            }
            (Extra::Band(b), Side::Left) => {
                let x = b.debt / (b.debt + DEBT_HALF);
                [0.1 + 0.6 * x, 0.8 - 0.6 * x, 0.1]
            }
            (Extra::Band(_), Side::Right) => [0.5, 0.3, 0.2],
            (Extra::Steppe(_), Side::Left) => {
                let d = if self.dress_on() { 1.0 } else { 0.0 };
                [0.35 + 0.25 * d, 0.4 - 0.1 * d, 0.25 - 0.15 * d]
            }
            (Extra::Steppe(_), Side::Right) => {
                let d = if self.dress_on() { 1.0 } else { 0.0 };
                [0.3 + 0.2 * d, 0.4, 0.3 - 0.2 * d]
            }
        }
    }

    /// Whether the given side's line is an outflow for it (used by the UI to word the basket).
    pub fn gives(&self, line: usize, side: Side) -> bool {
        self.spec.lines[line].dir.giver() == side
    }

    /// The scenario is the band x company encounter.
    pub fn is_band(&self) -> bool {
        self.spec.id == ScenarioId::BandCompany
    }
}
