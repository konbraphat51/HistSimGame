//! Host regimes, firm stocks and the verb catalogue of the firm lab (PlayableFirms.md §4, §5).

/// The regime a firm operates in; its class decides which verbs exist (PlayableFirms.md §5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Host {
    /// Market, liberal: a corporation.
    Liberal,
    /// Market, developmental: a national champion.
    Developmental,
    /// Agrarian-class industrial planning: an enterprise director.
    Planning,
    /// Agrarian tributary empire: a licensed monopolist and tax farmer.
    Tributary,
    /// Patronal regime: a client.
    Patronal,
}

impl Host {
    /// Every host in key order (`1`..`5`).
    pub const ALL: [Host; 5] = [
        Host::Liberal,
        Host::Developmental,
        Host::Planning,
        Host::Tributary,
        Host::Patronal,
    ];

    /// Position in [`Host::ALL`].
    pub fn index(self) -> usize {
        Host::ALL.iter().position(|h| *h == self).unwrap_or(0)
    }

    /// Salt that separates the host-side random stream of each host.
    pub(crate) fn salt(self) -> u64 {
        0xF1A0_0000 + self.index() as u64 * 0x9E37
    }
}

/// The five firm stocks, reinterpreted from the polity stocks (PlayableFirms.md §4 table).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stock {
    /// `S_c` Control: votes or consent behind the current management.
    Control,
    /// `S_a` Managerial attention.
    Attention,
    /// `S_k` Reputation and credit.
    Reputation,
    /// `S_f` Liquidity: cash and unused credit.
    Liquidity,
    /// `S_l` Workforce effort.
    Effort,
}

impl Stock {
    /// All stocks in display order.
    pub const ALL: [Stock; 5] = [
        Stock::Control,
        Stock::Attention,
        Stock::Reputation,
        Stock::Liquidity,
        Stock::Effort,
    ];

    /// Position in [`Stock::ALL`].
    pub fn index(self) -> usize {
        Stock::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }
}

/// Everything a firm can do, across hosts (PlayableFirms.md §5 "Verbs gained / lost").
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verb {
    /// Liberal: raise the price one step (wraps around).
    SetPrice,
    /// Liberal: add capacity on credit.
    InvestCapacity,
    /// Liberal: cut wages and lay off.
    CutWages,
    /// Liberal: lobby for a tariff.
    LobbyTariff,
    /// Liberal: acquire the rival's plant.
    AcquireRival,
    /// Developmental: accept the ministry's export target.
    AcceptTarget,
    /// Developmental: request a policy loan.
    PolicyLoan,
    /// Developmental: diversify into the named sector.
    Diversify,
    /// Developmental: lobby the ministry.
    LobbyMinistry,
    /// Planning: bargain the plan target down.
    BargainPlan,
    /// Planning: hoard inputs.
    HoardInputs,
    /// Planning: send an expediter for off-plan inputs.
    SendExpediter,
    /// Planning: storm at period end.
    StormPeriodEnd,
    /// Planning: toggle between truthful and padded reports.
    PadReport,
    /// Tributary: bid for the tax farm.
    BidTaxFarm,
    /// Tributary: change the collection rate.
    SetCollectionRate,
    /// Tributary: gift a court faction.
    GiftFaction,
    /// Tributary: hide wealth.
    HideWealth,
    /// Patronal: pay the patron.
    PayPatron,
    /// Patronal: switch patron.
    SwitchPatron,
    /// Patronal: partner with an insider.
    PartnerInsider,
    /// Patronal: move assets offshore.
    MoveOffshore,
    /// Lost in most hosts: sue in a court.
    FileLawsuit,
}

/// Why a verb is missing from a host (the "lost" half of PlayableFirms.md §5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Absence {
    /// Prices are fixed by a committee.
    PricesFixed,
    /// The wage fund and staffing are fixed by the plan.
    StaffingFixed,
    /// Investment is allocated by the ministry.
    InvestmentAllocated,
    /// There is no ministry that hands out policy loans.
    NoMinistry,
    /// Mergers are decided by the ministry.
    MergersByMinistry,
    /// Prices are guided by the ministry.
    PricesGuided,
    /// The court fixes the monopoly price.
    CourtPrice,
    /// Capacity is fixed by the licence; there is no free entry.
    LicensedCapacity,
    /// Courts are not reliable.
    NoReliableCourts,
    /// The verb does not belong to this host.
    NotInHost,
}

/// A requirement of a verb on one stock: the stock must be at least `need`, and `spend` is consumed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Requirement {
    /// The stock concerned.
    pub stock: Stock,
    /// Minimum level needed (Liquidity is cash / 100).
    pub need: f64,
    /// Amount consumed when the verb is performed.
    pub spend: f64,
}

/// Builds a [`Requirement`] literal (a macro so that slices of them are promoted to statics).
macro_rules! req {
    ($stock:expr, $need:expr, $spend:expr) => {
        Requirement {
            stock: $stock,
            need: $need,
            spend: $spend,
        }
    };
}

impl Verb {
    /// The stocks this verb needs and spends (illustrative values; shortage is what blocks verbs).
    pub fn requirements(self) -> &'static [Requirement] {
        use Stock::*;
        match self {
            Verb::SetPrice => &[req!(Attention, 0.05, 0.05)],
            Verb::InvestCapacity => &[req!(Attention, 0.35, 0.35), req!(Reputation, 0.25, 0.0)],
            Verb::CutWages => &[req!(Attention, 0.1, 0.1)],
            Verb::LobbyTariff => &[
                req!(Attention, 0.15, 0.15),
                req!(Liquidity, 0.08, 0.08),
                req!(Reputation, 0.3, 0.0),
            ],
            Verb::AcquireRival => &[
                req!(Attention, 0.5, 0.5),
                req!(Liquidity, 0.6, 0.6),
                req!(Control, 0.4, 0.0),
            ],
            Verb::AcceptTarget => &[req!(Attention, 0.1, 0.1)],
            Verb::PolicyLoan => &[req!(Attention, 0.15, 0.15), req!(Control, 0.5, 0.0)],
            Verb::Diversify => &[
                req!(Attention, 0.4, 0.4),
                req!(Liquidity, 0.3, 0.3),
                req!(Control, 0.4, 0.0),
            ],
            Verb::LobbyMinistry => &[req!(Attention, 0.15, 0.15), req!(Liquidity, 0.06, 0.06)],
            Verb::BargainPlan => &[req!(Attention, 0.15, 0.15), req!(Control, 0.25, 0.1)],
            Verb::HoardInputs => &[req!(Attention, 0.1, 0.1), req!(Liquidity, 0.05, 0.05)],
            Verb::SendExpediter => &[
                req!(Attention, 0.1, 0.1),
                req!(Liquidity, 0.08, 0.08),
                req!(Reputation, 0.15, 0.1),
            ],
            Verb::StormPeriodEnd => &[req!(Attention, 0.1, 0.1), req!(Effort, 0.3, 0.15)],
            Verb::PadReport => &[req!(Attention, 0.05, 0.05)],
            Verb::BidTaxFarm => &[
                req!(Attention, 0.3, 0.3),
                req!(Liquidity, 0.6, 0.6),
                req!(Reputation, 0.3, 0.0),
            ],
            Verb::SetCollectionRate => &[req!(Attention, 0.1, 0.1)],
            Verb::GiftFaction => &[req!(Attention, 0.15, 0.15), req!(Liquidity, 0.15, 0.15)],
            Verb::HideWealth => &[req!(Attention, 0.1, 0.1), req!(Liquidity, 0.3, 0.3)],
            Verb::PayPatron => &[req!(Attention, 0.1, 0.1), req!(Liquidity, 0.1, 0.1)],
            Verb::SwitchPatron => &[req!(Attention, 0.3, 0.3), req!(Reputation, 0.2, 0.15)],
            Verb::PartnerInsider => &[req!(Attention, 0.2, 0.2), req!(Liquidity, 0.2, 0.2)],
            Verb::MoveOffshore => &[req!(Attention, 0.1, 0.1), req!(Liquidity, 0.25, 0.25)],
            Verb::FileLawsuit => &[req!(Attention, 0.2, 0.2)],
        }
    }
}

/// The verbs a host offers, in display order.
pub fn verbs_of(host: Host) -> &'static [Verb] {
    match host {
        Host::Liberal => &[
            Verb::SetPrice,
            Verb::InvestCapacity,
            Verb::CutWages,
            Verb::LobbyTariff,
            Verb::AcquireRival,
        ],
        Host::Developmental => &[
            Verb::AcceptTarget,
            Verb::PolicyLoan,
            Verb::Diversify,
            Verb::LobbyMinistry,
        ],
        Host::Planning => &[
            Verb::BargainPlan,
            Verb::HoardInputs,
            Verb::SendExpediter,
            Verb::StormPeriodEnd,
            Verb::PadReport,
        ],
        Host::Tributary => &[
            Verb::BidTaxFarm,
            Verb::SetCollectionRate,
            Verb::GiftFaction,
            Verb::HideWealth,
        ],
        Host::Patronal => &[
            Verb::PayPatron,
            Verb::SwitchPatron,
            Verb::PartnerInsider,
            Verb::MoveOffshore,
        ],
    }
}

/// Verbs a host removes from the familiar set, with the reason.
pub fn absent_of(host: Host) -> &'static [(Verb, Absence)] {
    match host {
        Host::Liberal => &[(Verb::PolicyLoan, Absence::NoMinistry)],
        Host::Developmental => &[
            (Verb::SetPrice, Absence::PricesGuided),
            (Verb::AcquireRival, Absence::MergersByMinistry),
        ],
        Host::Planning => &[
            (Verb::SetPrice, Absence::PricesFixed),
            (Verb::CutWages, Absence::StaffingFixed),
            (Verb::InvestCapacity, Absence::InvestmentAllocated),
        ],
        Host::Tributary => &[
            (Verb::SetPrice, Absence::CourtPrice),
            (Verb::InvestCapacity, Absence::LicensedCapacity),
        ],
        Host::Patronal => &[(Verb::FileLawsuit, Absence::NoReliableCourts)],
    }
}
