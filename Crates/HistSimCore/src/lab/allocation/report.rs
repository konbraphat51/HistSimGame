//! Read-only outputs of the allocation lab: per-tick report, cause breakdown and event log.

use super::data::{GOOD_COUNT, GROUP_COUNT, Good, SOLVER_COUNT};

/// How the price of a good is formed where plan and market meet (Economy.md §5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriceRegime {
    /// The administered price follows the market price; no wedge.
    Unified,
    /// Quota at the plan price, surplus at the market price (China 1980s).
    DualTrack,
    /// The plan price is enforced on the whole flow; excess demand queues.
    Controlled,
}

impl PriceRegime {
    /// The next regime in the cycle Unified -> DualTrack -> Controlled.
    pub fn next(self) -> PriceRegime {
        match self {
            PriceRegime::Unified => PriceRegime::DualTrack,
            PriceRegime::DualTrack => PriceRegime::Controlled,
            PriceRegime::Controlled => PriceRegime::Unified,
        }
    }
}

/// Per-good outcome of the last tick.
#[derive(Clone, Debug, Default)]
pub struct GoodReport {
    /// Total output.
    pub supply: f64,
    /// Total demand (wanted from the plan plus market demand).
    pub demand: f64,
    /// Unfilled demand in plan and market queues.
    pub queue: f64,
    /// `queue / demand`.
    pub unfilled_share: f64,
    /// Blend weights (reciprocity, redistribution, market).
    pub weights: [f64; SOLVER_COUNT],
    /// Price at which the market channel traded.
    pub trade_price: f64,
    /// Price implied by the queue on the black market (equals the trade price when no queue).
    pub shadow_price: f64,
    /// Planned collection target.
    pub plan_target: f64,
    /// Delivery the center believes it received.
    pub plan_reported: f64,
    /// Delivery that truly arrived at the center.
    pub plan_true: f64,
    /// Planned goods resold on the market or black market by connected groups.
    pub diverted: f64,
    /// Mean capacity under-reporting of the producers.
    pub underreport: f64,
}

/// Per-group outcome of the last tick.
#[derive(Clone, Debug, Default)]
pub struct GroupReport {
    /// Weighted share of needs met (0..1).
    pub welfare: f64,
    /// Share of the need of each good that was met.
    pub met: [f64; GOOD_COUNT],
    /// Income per capita.
    pub income: f64,
    /// Wealth per capita.
    pub wealth: f64,
    /// Consumption value per capita at reference prices.
    pub consumption: f64,
    /// Income per capita from reselling planned goods.
    pub arbitrage: f64,
}

/// Where the economy lost value this tick, at reference prices.
#[derive(Clone, Debug, Default)]
pub struct Losses {
    /// Reciprocity: free-riding and monitoring cost.
    pub free_riding: f64,
    /// Redistribution: theft and corruption.
    pub leakage: f64,
    /// Redistribution: goods allocated beyond true need because of planner error.
    pub mismatch: f64,
    /// Market: subsistence demand that income could not pay.
    pub unaffordable: f64,
    /// Market and plan: goods unobtainable in queues.
    pub queued: f64,
    /// Planned goods diverted to resale.
    pub diverted: f64,
}

/// Outcome of the last tick.
#[derive(Clone, Debug, Default)]
pub struct Report {
    /// Per-good outcome.
    pub goods: [GoodReport; GOOD_COUNT],
    /// Per-group outcome.
    pub groups: [GroupReport; GROUP_COUNT],
    /// Population-weighted mean welfare.
    pub welfare_mean: f64,
    /// Lowest group welfare.
    pub welfare_min: f64,
    /// Gini coefficient of per-capita consumption value.
    pub gini_consumption: f64,
    /// Gini coefficient of per-capita wealth.
    pub gini_wealth: f64,
    /// Value-weighted unfilled demand share (Kornai shortage).
    pub shortage_index: f64,
    /// Basket price index relative to the reference prices.
    pub price_index: f64,
    /// Plan fulfilment as reported to the center; `None` if nothing is planned.
    pub fulfilment_reported: Option<f64>,
    /// Plan fulfilment that truly occurred.
    pub fulfilment_true: Option<f64>,
    /// Cause breakdown of losses.
    pub losses: Losses,
    /// Free-rider loss `tau` of each kin community under the current monitoring.
    pub community_loss: Vec<f64>,
    /// Planner knowledge error (standard deviation).
    pub knowledge_sigma: f64,
    /// Number of goods the center plans.
    pub planned_goods: usize,
    /// Share of the player's attention spent on audits.
    pub attention_used: f64,
}

/// Something that happened, recorded for the event log; the UI turns it into text.
#[derive(Clone, Debug, PartialEq)]
pub enum EventKind {
    /// A harvest shock hit grain.
    HarvestShock,
    /// The allocation mix changed to (reciprocity, redistribution, market).
    MixChanged([f64; SOLVER_COUNT]),
    /// A quota rate changed.
    QuotaChanged(Good, f64),
    /// A plan price changed.
    PlanPriceChanged(Good, f64),
    /// A price regime changed.
    RegimeChanged(Good, PriceRegime),
    /// The monitoring level changed.
    MonitoringChanged(u8),
    /// A group's plan priority tier changed.
    PriorityChanged(usize, u8),
    /// Connected groups started to resell planned goods.
    ArbitrageStarted(Good),
    /// Resale of planned goods ended.
    ArbitrageEnded(Good),
    /// A queue formed for a good.
    QueueFormed(Good),
    /// The queue for a good dissolved.
    QueueCleared(Good),
    /// Producers hide capacity from the planner.
    UnderreportingGrew(Good),
    /// Reported plan fulfilment exceeds the true one.
    ReportGap(Good),
    /// A kin community outgrew its monitoring capacity.
    FreeRidingRose(usize),
}

/// A log entry.
#[derive(Clone, Debug, PartialEq)]
pub struct LogEvent {
    /// Tick at which it happened.
    pub tick: u32,
    /// What happened.
    pub kind: EventKind,
}
