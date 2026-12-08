//! Plain data of the colony lab: sites, events, orders, news and the home government's knowledge.

/// A place a colony can be founded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// Display name.
    pub name: &'static str,
    /// Distance from home in light years.
    pub distance_ly: f64,
    /// Fixed transit time for in-system sites (ships there are not relativistic), years.
    pub fixed_transit_years: Option<f64>,
}

/// The home system's colony sites: Mars (light-minutes) and three star systems.
pub const SITES: [Site; 4] = [
    Site {
        name: "Mars",
        distance_ly: 2.38e-5,
        fixed_transit_years: Some(0.7),
    },
    Site {
        name: "Alpha Centauri",
        distance_ly: 4.37,
        fixed_transit_years: None,
    },
    Site {
        name: "Tau Ceti",
        distance_ly: 11.9,
        fixed_transit_years: None,
    },
    Site {
        name: "TRAPPIST-1",
        distance_ly: 40.7,
        fixed_transit_years: None,
    },
];

/// Lifecycle of a colony site.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    /// Not yet founded.
    Unfounded,
    /// Ship under way; lands at `landfall` (common-frame year).
    InTransit {
        /// Year the ship departed.
        departed: f64,
        /// Year the ship lands.
        landfall: f64,
    },
    /// Colony exists and is governed by its governor.
    Active,
    /// Colony has left the polity.
    Independent {
        /// Year of independence.
        since: f64,
        /// True if by agreement, false if by revolt.
        friendly: bool,
    },
}

/// Kinds of local events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    /// Life-support or harvest failure.
    Crisis,
    /// Resource find.
    Discovery,
    /// Separatist faction rises.
    SeparatistFaction,
    /// Loyalist faction rises.
    LoyalistFaction,
    /// The colony leaves the polity.
    Secession,
}

/// How the local governor handled an event, under the charter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Resolution {
    /// Acted at once within the charter.
    ActedWithinCharter,
    /// Acted at once with broad emergency powers (and gained confidence).
    ActedBroadPowers,
    /// Charter forbade acting; governor acted anyway because home is `wait_years` away.
    ActedBeyondCharter {
        /// Round-trip delay home would have needed.
        wait_years: f64,
    },
    /// Governor waited for home's answer and suffered the delay.
    WaitedForHome {
        /// Round-trip delay.
        wait_years: f64,
    },
    /// Find was reported and shared in full.
    Shared,
    /// Governor kept part of the find locally because of the remittance burden.
    PartlyRetained,
    /// Faction was absorbed into the local assembly.
    CoOptedIntoAssembly,
    /// Faction grew unchecked.
    Unchecked,
    /// Loyalists strengthened home's hand.
    Welcomed,
    /// Colony declared independence by agreement.
    NegotiatedIndependence,
    /// Colony declared independence by revolt.
    RevoltIndependence,
}

/// One local event as recorded in the colony's true history.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventRecord {
    /// Year it happened.
    pub year: f64,
    /// What happened.
    pub kind: EventKind,
    /// How the governor resolved it.
    pub resolution: Resolution,
    /// Severity or size in [0, 1].
    pub magnitude: f64,
}

/// Directives home can send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderKind {
    /// Raise the remittance share by 5 points.
    RaiseRemittance,
    /// Lower the remittance share by 5 points.
    LowerRemittance,
    /// Grant one more level of legislative autonomy.
    GrantDevolution,
    /// Send a commissioner to restore loyalty.
    DispatchCommissioner,
}

impl OrderKind {
    /// Every order type in menu order.
    pub const ALL: [Self; 4] = [
        Self::RaiseRemittance,
        Self::LowerRemittance,
        Self::GrantDevolution,
        Self::DispatchCommissioner,
    ];

    /// Whether the order changes the charter itself and so falls under the amendment rule.
    pub fn amends_charter(self) -> bool {
        !matches!(self, Self::DispatchCommissioner)
    }

    /// Whether the colony is likely to resent it.
    pub fn is_burdensome(self) -> bool {
        matches!(self, Self::RaiseRemittance | Self::DispatchCommissioner)
    }
}

/// What home believed when it issued an order (from its last news).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Premise {
    /// Year the believed state refers to, if any news had arrived.
    pub as_of: Option<f64>,
    /// Reported unrest.
    pub unrest: f64,
    /// Reported economy index.
    pub economy: f64,
    /// Remittance percent in the charter as written.
    pub remittance_percent: u8,
}

/// Which aspect of the situation differed on arrival.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    /// Unrest differs from what home believed.
    Unrest,
    /// Economy differs.
    Economy,
    /// Remittance in force differs.
    Remittance,
    /// The colony is already independent.
    Independence,
}

/// One difference between belief at issue and reality at arrival.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change {
    /// What differs.
    pub kind: ChangeKind,
    /// Value home believed.
    pub believed: f64,
    /// Actual value on arrival.
    pub actual: f64,
}

/// How the colony treated an arrived order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderOutcome {
    /// Executed.
    Applied,
    /// "Obedezco pero no cumplo": governor obeyed in words, not in deeds.
    Defied,
    /// Colony consent was required and withheld.
    Refused,
    /// Charter amendments wait for the decadal review.
    Deferred,
    /// The colony was no longer under home's authority.
    Moot,
}

/// A directive in flight or already delivered.
#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    /// What was ordered.
    pub kind: OrderKind,
    /// Year issued at home.
    pub issued: f64,
    /// Year it reaches the colony.
    pub arrive: f64,
    /// What home believed when issuing.
    pub premise: Premise,
    /// True once delivered.
    pub arrived: bool,
    /// Year a deferred amendment takes effect.
    pub deferred_until: Option<f64>,
    /// Final outcome, once decided.
    pub outcome: Option<OrderOutcome>,
    /// Differences between belief and reality on arrival.
    pub changes: Vec<Change>,
}

/// Content of a message travelling from a colony to home.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NewsKind {
    /// The ship has landed.
    Landfall,
    /// Annual report.
    Report {
        /// Population in thousands.
        population_k: f64,
        /// Economy index.
        economy: f64,
        /// Unrest as the governor reports it.
        unrest: f64,
        /// Remittance credit of the year.
        credit: f64,
    },
    /// A local event.
    Event(EventRecord),
    /// Independence declared.
    Independence {
        /// By agreement or by revolt.
        friendly: bool,
    },
}

/// A message in flight to home.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct News {
    /// Index of the sending colony.
    pub colony: usize,
    /// Year the message describes (sent).
    pub as_of: f64,
    /// Year it reaches home.
    pub arrive: f64,
    /// Content.
    pub kind: NewsKind,
}

/// What the home government knows about a colony: only what has arrived.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct KnownState {
    /// Landfall confirmed.
    pub landed: bool,
    /// Year the latest report describes.
    pub as_of: Option<f64>,
    /// Reported population in thousands.
    pub population_k: f64,
    /// Reported economy index.
    pub economy: f64,
    /// Reported unrest.
    pub unrest: f64,
    /// Remittance credit received so far.
    pub credit_total: f64,
    /// Latest events heard of (newest last).
    pub recent_events: Vec<EventRecord>,
    /// Independence heard of: (year declared, friendly).
    pub independence: Option<(f64, bool)>,
}
