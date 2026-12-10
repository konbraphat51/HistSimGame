//! Structured outputs of the firm model (log events, figures, risks, errors); the UI turns them into text.

use super::host::{Absence, Stock, Verb};

/// Why a legal entity ended (PlayableFirms.md §4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndCause {
    /// Insolvent; creditors took the plant.
    Bankruptcy,
    /// A hostile bidder bought the shares.
    Takeover,
    /// The ministry merged the firm into a rival.
    Merged,
    /// The director was dismissed.
    Dismissed,
    /// The court confiscated the assets.
    Confiscated,
    /// A rival's patron seized the assets.
    Raided,
}

/// A last-year ledger or world figure (each number on screen has a name).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Figure {
    /// Demand multiplier as a percentage.
    DemandPct,
    /// Harvest multiplier as a percentage.
    HarvestPct,
    /// Share of allocated inputs that arrived, percent.
    DeliveryPct,
    /// Court treasury level, percent.
    TreasuryPct,
    /// Rival strength, percent.
    RivalPct,
    /// Units produced.
    Output,
    /// Sales revenue.
    Sales,
    /// Operating cost (materials and labour).
    OperatingCost,
    /// Fixed overhead.
    Overhead,
    /// Interest on debt.
    Interest,
    /// Dividend or bonus paid to the house.
    Payout,
    /// Tribute to the patron, rent to the court, or the insider's cut.
    Levy,
    /// Tax-farm yield.
    FarmYield,
    /// Operating profit after levies.
    Profit,
    /// Market share, percent.
    SharePct,
    /// Exports achieved.
    Exports,
    /// Export target.
    ExportTarget,
    /// Plan target.
    PlanTarget,
    /// Target set for the coming year.
    NextTarget,
    /// Inputs delivered, including hoard and expediter.
    Inputs,
    /// Output as reported to the ministry.
    Reported,
    /// Plan fulfilment, percent.
    FulfilmentPct,
    /// Defect rate, percent.
    DefectPct,
    /// Protection against raids, percent.
    ProtectionPct,
    /// Cash on hand.
    Cash,
    /// Debt outstanding.
    Debt,
    /// Plant capacity.
    Capacity,
    /// Wage level, percent of the base.
    WagePct,
    /// Price level, percent of the base.
    PricePct,
    /// Years of tariff protection left.
    TariffYears,
    /// Consecutive missed export targets.
    Misses,
    /// Inputs hoarded.
    Hoard,
    /// Whether reports are padded (1) or truthful (0).
    Padding,
    /// Consecutive years below 95 % fulfilment.
    BelowYears,
    /// Years left on the tax-farm lease.
    FarmYears,
    /// Collection rate, percent of provincial output.
    CollectionPct,
    /// Provincial compliance, percent.
    CompliancePct,
    /// The patron's strength, percent.
    PatronPct,
    /// The insider's share of profit, percent.
    InsiderPct,
    /// Years since the entity was founded.
    Tenure,
    /// Wealth out of the court's sight.
    SecuredWealth,
    /// Standing with the court faction, percent.
    FavourPct,
    /// Assets retained (inside and outside the entity).
    AssetsRetained,
}

/// A risk applied in the last year with its probability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Risk {
    /// Rival price war.
    PriceWar,
    /// Antitrust action.
    Antitrust,
    /// Hostile takeover.
    Takeover,
    /// The ministry lets an over-borrowed firm fail.
    MinistryLetsFail,
    /// Inspection catches padded reports.
    Inspection,
    /// Confiscation by the court.
    Confiscation,
    /// Complaint from the province.
    Complaint,
    /// Raid by a rival's patron.
    Raid,
    /// The patron falls.
    PatronFalls,
    /// A court faction falls.
    FactionFalls,
}

/// A log entry of the firm lab.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    /// Year of the entry.
    pub year: u32,
    /// What happened.
    pub kind: EventKind,
}

/// What happened (numbers are rounded for display).
#[derive(Clone, Debug, PartialEq)]
pub enum EventKind {
    /// The player performed a verb.
    Did(Verb),
    /// Lobbying succeeded.
    LobbyWon,
    /// Lobbying failed.
    LobbyLost,
    /// Lobbying was exposed as a scandal.
    LobbyExposed,
    /// A price war hit the firm.
    PriceWar,
    /// Antitrust broke the firm up.
    Antitrust,
    /// Workers struck.
    Strike,
    /// Export target met.
    TargetMet {
        /// Exports achieved.
        exports: i32,
        /// Target.
        target: i32,
    },
    /// Export target missed.
    TargetMissed {
        /// Exports achieved.
        exports: i32,
        /// Target.
        target: i32,
    },
    /// Diversification worked.
    DiversifyWon,
    /// Diversification failed.
    DiversifyFailed,
    /// Plan result of the year.
    PlanResult {
        /// Fulfilment percent.
        fulfilment: i32,
        /// Target.
        target: i32,
    },
    /// The next plan target rose after fulfilment.
    Ratchet {
        /// Old target.
        from: i32,
        /// New target.
        to: i32,
    },
    /// Allocated inputs arrived only in part.
    ShortDelivery {
        /// Percent that arrived.
        pct: i32,
    },
    /// Padded report caught.
    PadCaught,
    /// The province complained to the court.
    Complaint,
    /// A court faction fell.
    FactionFell,
    /// The tax farm was won.
    FarmWon,
    /// The tax farm lease ended.
    FarmExpired,
    /// The house could not pay its rent.
    Arrears,
    /// The patron fell.
    PatronFell,
    /// A new patron took over.
    PatronSwitched,
    /// The legal entity ended.
    Ended(EndCause),
    /// The house ended.
    HouseEnded,
    /// The house founded a new entity.
    Refounded {
        /// Capital invested.
        capital: i32,
    },
}

/// Why a verb cannot be performed now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Blocked {
    /// The legal entity has ended.
    Ended,
    /// The host does not offer this verb.
    Absent(Absence),
    /// Already performed this year.
    Already,
    /// A stock is too low.
    Short(Stock),
    /// A precondition of the situation fails.
    NotNow(NotNow),
}

/// Situational preconditions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotNow {
    /// The house already holds the tax farm.
    HoldsFarm,
    /// There is no tax farm to set a rate for.
    NoFarm,
    /// The rival is already as small as it can get.
    RivalGone,
    /// Wages cannot be cut further.
    WageFloor,
    /// The insider already holds the maximum share.
    InsiderCap,
}

/// Why the house cannot refound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefoundError {
    /// The entity is still alive.
    EntityAlive,
    /// The house has ended.
    HouseEnded,
}
