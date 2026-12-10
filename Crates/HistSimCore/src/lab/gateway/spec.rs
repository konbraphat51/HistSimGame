//! Static data of the three gateway scenarios: lines of the basket, valuations and protocol constants.

/// Index of reciprocity in an allocation simplex.
pub const RECIPROCITY: usize = 0;
/// Index of redistribution in an allocation simplex.
pub const REDISTRIBUTION: usize = 1;
/// Index of market exchange in an allocation simplex.
pub const MARKET: usize = 2;

/// A side's allocation mix: reciprocity, redistribution, market (sums to 1).
pub type Allocation = [f64; 3];

/// Which of the three encounters is played.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScenarioId {
    /// Planned economy x market economy (StagesAndSystems §8.4 no. 3).
    PlanMarket,
    /// Foraging band x chartered company (§8.4 no. 1).
    BandCompany,
    /// Nomadic confederation x tributary empire (§8.4 no. 2).
    ConfederationEmpire,
}

impl ScenarioId {
    /// All scenarios in key order.
    pub const ALL: [ScenarioId; 3] = [
        ScenarioId::PlanMarket,
        ScenarioId::BandCompany,
        ScenarioId::ConfederationEmpire,
    ];

    /// Position in [`ScenarioId::ALL`].
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }
}

/// One of the two systems the house sits between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The first system named in the scenario (plan, band, confederation).
    Left,
    /// The second system (market, company, empire).
    Right,
}

impl Side {
    /// Both sides, left first.
    pub const BOTH: [Side; 2] = [Side::Left, Side::Right];

    /// 0 for left, 1 for right.
    pub fn index(self) -> usize {
        match self {
            Side::Left => 0,
            Side::Right => 1,
        }
    }

    /// The other side.
    pub fn other(self) -> Side {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }
}

/// A kind of good or means of payment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    /// Timber (plan surplus).
    Timber,
    /// Machine tools (plan shortage).
    MachineTools,
    /// Hard currency.
    HardCurrency,
    /// Furs (pelts).
    Furs,
    /// Iron kettles.
    Kettles,
    /// Woollen blankets.
    Blankets,
    /// Horses.
    Horses,
    /// Silk.
    Silk,
    /// Grain.
    Grain,
}

/// Who hands the goods of a line to the house.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    /// The left side gives, the right side receives.
    LeftGives,
    /// The right side gives, the left side receives.
    RightGives,
}

impl Dir {
    /// The giving side.
    pub fn giver(self) -> Side {
        match self {
            Dir::LeftGives => Side::Left,
            Dir::RightGives => Side::Right,
        }
    }
}

/// One tradable line of the basket (an item flowing in one direction).
#[derive(Clone, Copy, Debug)]
pub struct LineSpec {
    /// What flows.
    pub item: Item,
    /// Who gives it.
    pub dir: Dir,
    /// Quantity change per `+`/`-` press.
    pub step: u32,
    /// Largest quantity per season.
    pub max: u32,
    /// Price in the house's own books.
    pub house_price: f64,
    /// Unit value to each side in its own metric (receiving gains it, giving loses it).
    pub value: [f64; 2],
    /// Receiving it counts toward the receiver's dependency.
    pub critical: bool,
    /// Goods advanced on credit (band x company only).
    pub credit: bool,
}

/// Constants of one scenario; all values are illustrative.
#[derive(Clone, Copy, Debug)]
pub struct ScenarioSpec {
    /// Which scenario.
    pub id: ScenarioId,
    /// Basket lines.
    pub lines: &'static [LineSpec],
    /// Share of every flow the house keeps, by policy level (InterRegimeExchange §4 "friction").
    pub frictions: &'static [f64],
    /// Contamination coefficient of the protocol, kappa_p (InterRegimeExchange §4).
    pub kappa: f64,
    /// Quarantine of the gateway, q_gateway (high for a port of trade, low for open markets).
    pub quarantine: f64,
    /// Domestic volume V_domestic of each side in its own units.
    pub domestic_volume: [f64; 2],
    /// Starting allocation simplex of each side.
    pub allocation: [Allocation; 2],
    /// Annual need for critical goods of each side (quantity), the denominator of dependency.
    pub need_quantity: [f64; 2],
    /// Weight of newly created dependency in each side's strategic terms S_i.
    pub dependency_weight: [f64; 2],
    /// Weight of contamination in each side's strategic terms S_i.
    pub contamination_weight: [f64; 2],
    /// Yearly cost of keeping the licence, post or guild standing, in house units.
    pub licence_cost: f64,
}

const fn line(
    item: Item,
    dir: Dir,
    step: u32,
    max: u32,
    house_price: f64,
    value: [f64; 2],
    critical: bool,
) -> LineSpec {
    LineSpec {
        item,
        dir,
        step,
        max,
        house_price,
        value,
        critical,
        credit: false,
    }
}

/// Scenario 1: A x M, the foreign-trade licence (§8.2 cell A-M: port of trade, smuggling, dual prices).
static PLAN_MARKET: ScenarioSpec = ScenarioSpec {
    id: ScenarioId::PlanMarket,
    lines: &[
        line(Item::Timber, Dir::LeftGives, 5, 80, 1.0, [0.8, 1.25], false),
        line(
            Item::MachineTools,
            Dir::RightGives,
            1,
            30,
            2.5,
            [2.0, 2.4],
            true,
        ),
        line(
            Item::HardCurrency,
            Dir::RightGives,
            5,
            60,
            1.0,
            [1.2, 1.0],
            false,
        ),
        line(
            Item::HardCurrency,
            Dir::LeftGives,
            5,
            60,
            1.0,
            [1.2, 1.0],
            false,
        ),
    ],
    frictions: &[0.10, 0.10, 0.10, 0.10],
    kappa: 0.8,
    quarantine: 0.7,
    domestic_volume: [250.0, 6000.0],
    allocation: [[0.10, 0.80, 0.10], [0.05, 0.15, 0.80]],
    need_quantity: [20.0, 400.0],
    dependency_weight: [2.0, 0.2],
    contamination_weight: [1.5, 0.0],
    licence_cost: 4.0,
};

/// Scenario 2: N x M, the company post (§8.2 cell N-M: made unit of account, credit in goods).
static BAND_COMPANY: ScenarioSpec = ScenarioSpec {
    id: ScenarioId::BandCompany,
    lines: &[
        line(Item::Furs, Dir::LeftGives, 2, 40, 3.0, [0.5, 3.0], true),
        line(Item::Kettles, Dir::RightGives, 1, 30, 1.0, [4.0, 1.0], true),
        line(
            Item::Blankets,
            Dir::RightGives,
            1,
            30,
            0.8,
            [3.0, 0.8],
            true,
        ),
        LineSpec {
            step: 2,
            max: 20,
            credit: true,
            ..line(Item::Kettles, Dir::RightGives, 2, 20, 1.0, [4.0, 1.0], true)
        },
    ],
    frictions: &[0.15, 0.25, 0.35],
    kappa: 0.5,
    quarantine: 0.35,
    domestic_volume: [120.0, 1500.0],
    allocation: [[0.85, 0.10, 0.05], [0.00, 0.10, 0.90]],
    need_quantity: [30.0, 60.0],
    dependency_weight: [1.0, 0.5],
    contamination_weight: [0.5, 0.0],
    licence_cost: 3.0,
};

/// Scenario 3: P x A, the border-market guild (§8.2 cell P-A: tribute, border market, raid when gifts stop).
static CONFEDERATION_EMPIRE: ScenarioSpec = ScenarioSpec {
    id: ScenarioId::ConfederationEmpire,
    lines: &[
        line(Item::Horses, Dir::LeftGives, 5, 60, 2.0, [1.2, 2.2], true),
        line(Item::Silk, Dir::RightGives, 5, 60, 1.0, [3.0, 0.8], false),
        line(Item::Grain, Dir::RightGives, 5, 80, 0.5, [1.6, 0.4], true),
    ],
    frictions: &[0.10, 0.10],
    kappa: 1.0,
    quarantine: 0.6,
    domestic_volume: [400.0, 3000.0],
    allocation: [[0.55, 0.35, 0.10], [0.05, 0.85, 0.10]],
    need_quantity: [70.0, 40.0],
    dependency_weight: [1.0, 3.0],
    contamination_weight: [0.3, 0.8],
    licence_cost: 3.0,
};

/// Returns the constants of a scenario.
pub fn spec(id: ScenarioId) -> &'static ScenarioSpec {
    match id {
        ScenarioId::PlanMarket => &PLAN_MARKET,
        ScenarioId::BandCompany => &BAND_COMPANY,
        ScenarioId::ConfederationEmpire => &CONFEDERATION_EMPIRE,
    }
}
