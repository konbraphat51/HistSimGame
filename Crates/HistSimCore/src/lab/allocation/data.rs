//! Static scenario data of the allocation lab: goods, producer/consumer groups and their solver aptitudes.

/// Number of goods in the lab economy.
pub const GOOD_COUNT: usize = 5;
/// Number of producer/consumer groups.
pub const GROUP_COUNT: usize = 7;
/// Number of allocation solvers.
pub const SOLVER_COUNT: usize = 3;
/// Number of plan priority tiers (0 is served first).
pub const TIER_COUNT: u8 = 4;

/// Per-group values.
pub type GroupVals = [f64; GROUP_COUNT];

/// A good traded or allocated in the lab economy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Good {
    /// Staple food.
    Grain,
    /// Woven cloth.
    Cloth,
    /// Metal and wooden tools.
    Tools,
    /// Fuel and building wood (housing).
    Fuel,
    /// Prestige goods.
    Luxury,
}

impl Good {
    /// Every good in table order.
    pub const ALL: [Good; GOOD_COUNT] = [
        Good::Grain,
        Good::Cloth,
        Good::Tools,
        Good::Fuel,
        Good::Luxury,
    ];

    /// Index into per-good arrays.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// One of the three Polanyi allocation modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolverKind {
    /// Kin and community sharing.
    Reciprocity,
    /// Center collects and distributes.
    Redistribution,
    /// Price adjustment to excess demand.
    Market,
}

impl SolverKind {
    /// Every solver in mix order.
    pub const ALL: [SolverKind; SOLVER_COUNT] = [
        SolverKind::Reciprocity,
        SolverKind::Redistribution,
        SolverKind::Market,
    ];

    /// Index into the allocation mix.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Social role of a group; the UI maps it to a localized name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Valley grain farmers (kin community A).
    ValleyFarmers,
    /// Hill herders and weavers (kin community A).
    HillWeavers,
    /// River farmers (kin community B).
    RiverFarmers,
    /// Town artisans making tools and cloth.
    TownArtisans,
    /// Woodcutters supplying fuel.
    Woodcutters,
    /// Officials and garrison of the center.
    Officials,
    /// Landed elite and merchants producing luxuries.
    Elite,
}

impl Role {
    /// Every role in group order.
    pub const ALL: [Role; GROUP_COUNT] = [
        Role::ValleyFarmers,
        Role::HillWeavers,
        Role::RiverFarmers,
        Role::TownArtisans,
        Role::Woodcutters,
        Role::Officials,
        Role::Elite,
    ];
}

/// Fixed properties of a group.
#[derive(Clone, Debug)]
pub struct GroupSpec {
    /// Social role.
    pub role: Role,
    /// Head count.
    pub pop: f64,
    /// Kin community index; reciprocity pools only within it.
    pub kin: usize,
    /// Access to planned stock and diversion opportunities (0..1).
    pub connection: f64,
    /// Share of net income saved.
    pub save_rate: f64,
    /// Institutional income per capita (rents, salaries) per tick.
    pub rent: f64,
    /// Initial wealth per capita.
    pub wealth: f64,
    /// Initial plan priority tier.
    pub priority: u8,
    /// Output per capita and tick for each good.
    pub productivity: [f64; GOOD_COUNT],
    /// Subsistence need per capita and tick for each good.
    pub need: [f64; GOOD_COUNT],
}

/// Fixed properties of a good.
#[derive(Clone, Debug)]
pub struct GoodSpec {
    /// The good.
    pub good: Good,
    /// Reference price (grain is the numeraire).
    pub ref_price: f64,
    /// Sector aptitude `u_k` for reciprocity, redistribution and market (Economy.md §5.4).
    pub aptitude: [f64; SOLVER_COUNT],
    /// Marginal budget share `beta` of the Stone-Geary demand.
    pub budget_share: f64,
    /// Weight in the welfare index (needs met).
    pub welfare_weight: f64,
}

/// Goods of the default valley scenario.
pub fn default_goods() -> [GoodSpec; GOOD_COUNT] {
    let spec = |good, ref_price, aptitude, budget_share, welfare_weight| GoodSpec {
        good,
        ref_price,
        aptitude,
        budget_share,
        welfare_weight,
    };
    [
        spec(Good::Grain, 1.0, [1.0, 0.8, 0.6], 0.30, 0.55),
        spec(Good::Cloth, 3.0, [0.5, 0.6, 1.0], 0.15, 0.15),
        spec(Good::Tools, 5.0, [0.3, 0.8, 1.0], 0.10, 0.08),
        spec(Good::Fuel, 1.2, [0.9, 0.8, 0.7], 0.15, 0.15),
        spec(Good::Luxury, 8.0, [0.7, 0.9, 0.8], 0.30, 0.07),
    ]
}

/// Groups of the default valley scenario.
pub fn default_groups() -> [GroupSpec; GROUP_COUNT] {
    let farmers = |role, pop, grain| GroupSpec {
        role,
        pop,
        kin: if role == Role::ValleyFarmers { 0 } else { 1 },
        connection: 0.05,
        save_rate: 0.0,
        rent: 0.0,
        wealth: 0.0,
        priority: 2,
        productivity: [grain, 0.0, 0.0, 0.0, 0.0],
        need: [1.0, 0.18, 0.10, 0.25, 0.0],
    };
    [
        farmers(Role::ValleyFarmers, 240.0, 1.8),
        GroupSpec {
            role: Role::HillWeavers,
            pop: 120.0,
            kin: 0,
            connection: 0.05,
            save_rate: 0.0,
            rent: 0.0,
            wealth: 0.0,
            priority: 2,
            productivity: [0.5, 1.0, 0.0, 0.0, 0.0],
            need: [1.0, 0.18, 0.06, 0.30, 0.0],
        },
        farmers(Role::RiverFarmers, 200.0, 1.7),
        GroupSpec {
            role: Role::TownArtisans,
            pop: 100.0,
            kin: 2,
            connection: 0.2,
            save_rate: 0.05,
            rent: 0.0,
            wealth: 1.0,
            priority: 1,
            productivity: [0.0, 0.3, 0.7, 0.0, 0.0],
            need: [1.0, 0.20, 0.04, 0.35, 0.0],
        },
        GroupSpec {
            role: Role::Woodcutters,
            pop: 80.0,
            kin: 2,
            connection: 0.05,
            save_rate: 0.0,
            rent: 0.0,
            wealth: 0.0,
            priority: 2,
            productivity: [0.0, 0.0, 0.0, 3.2, 0.0],
            need: [1.0, 0.18, 0.08, 0.30, 0.0],
        },
        GroupSpec {
            role: Role::Officials,
            pop: 40.0,
            kin: 3,
            connection: 1.0,
            save_rate: 0.10,
            rent: 2.5,
            wealth: 2.0,
            priority: 0,
            productivity: [0.0; GOOD_COUNT],
            need: [1.0, 0.25, 0.04, 0.40, 0.4],
        },
        GroupSpec {
            role: Role::Elite,
            pop: 20.0,
            kin: 3,
            connection: 0.7,
            save_rate: 0.30,
            rent: 6.0,
            wealth: 20.0,
            priority: 1,
            productivity: [0.0, 0.0, 0.0, 0.0, 3.0],
            need: [1.0, 0.30, 0.04, 0.50, 0.5],
        },
    ]
}
