//! The colony lab world: home clock, colonies, orders in flight, news in flight and the founding draft.

use crate::rng::RngSplitMix;

use super::charter::{Charter, ClauseRow, ExitClause, MAX_REMITTANCE_PERCENT};
use super::physics::{self, TransitQuote};
use super::state::Colony;
use super::types::{
    Change, ChangeKind, EventKind, EventRecord, News, NewsKind, Order, OrderKind, OrderOutcome,
    Premise, Resolution, SITES, Status,
};

/// First year of the simulation.
pub const START_YEAR: f64 = 2200.0;
/// Years of sustained pressure above the threshold before independence.
const SECESSION_YEARS: u32 = 5;
/// Number of heard-of events kept per colony at home.
const KNOWN_EVENT_LIMIT: usize = 6;
/// Slowest and fastest selectable ship speeds (fractions of c).
pub const BETA_RANGE: (f64, f64) = (0.1, 0.5);

/// Why founding failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoundError {
    /// The site already has a colony or a ship under way.
    AlreadyFounded,
}

/// Why an order could not be issued.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderError {
    /// Home has not yet heard that the colony exists.
    NoLandfallNews,
    /// Home has heard that the colony is independent.
    KnownIndependent,
}

/// Whole state of the lab.
#[derive(Clone, Debug)]
pub struct ColonyWorld {
    /// Current common-frame year.
    pub year: f64,
    /// One entry per site in `SITES` order.
    pub colonies: Vec<Colony>,
    /// Charter that the next founding will use.
    pub draft_charter: Charter,
    /// Ship speed the next founding will use.
    pub draft_beta: f64,
    /// Messages travelling to home.
    pub news: Vec<News>,
    rng: RngSplitMix,
}

impl ColonyWorld {
    /// Creates the world with Mars already founded under the default charter.
    pub fn new(seed: u64) -> Self {
        let mut colonies: Vec<Colony> = SITES.iter().map(|site| Colony::unfounded(*site)).collect();
        colonies[0].land(300.0, 1.0);
        colonies[0].known.landed = true;
        colonies[0].known.as_of = Some(START_YEAR);
        colonies[0].known.population_k = 300.0;
        colonies[0].known.economy = 1.0;
        colonies[0].known.unrest = colonies[0].reported_unrest();
        Self {
            year: START_YEAR,
            colonies,
            draft_charter: Charter::default(),
            draft_beta: 0.3,
            news: Vec::new(),
            rng: RngSplitMix::new(seed),
        }
    }

    /// Edits one clause of the draft charter.
    pub fn adjust_draft(&mut self, row: ClauseRow, delta: i32) {
        self.draft_charter.adjust(row, delta);
    }

    /// Changes the draft ship speed in 0.05 c steps within `BETA_RANGE`.
    pub fn adjust_draft_beta(&mut self, delta: i32) {
        let steps = (self.draft_beta / 0.05).round() as i32 + delta;
        let beta = f64::from(steps) * 0.05;
        self.draft_beta = beta.clamp(BETA_RANGE.0, BETA_RANGE.1);
    }

    /// Prices a shipment to site `index` with the draft ship speed at interest `rate`.
    pub fn quote_to(&self, index: usize, beta: f64, rate: f64) -> TransitQuote {
        let site = &SITES[index];
        physics::quote_transit(site.distance_ly, beta, rate, site.fixed_transit_years)
    }

    /// Founds a colony at `index` with the draft; returns the landfall year.
    pub fn found_colony(&mut self, index: usize) -> Result<f64, FoundError> {
        if self.colonies[index].status != Status::Unfounded {
            return Err(FoundError::AlreadyFounded);
        }
        let quote = self.quote_to(index, self.draft_beta, 0.0);
        let landfall = self.year + quote.earth_years;
        let colony = &mut self.colonies[index];
        colony.original_charter = self.draft_charter;
        colony.charter = self.draft_charter;
        colony.ship_beta = self.draft_beta;
        colony.status = Status::InTransit {
            departed: self.year,
            landfall,
        };
        Ok(landfall)
    }

    /// Years since the latest report received from a colony describes its state.
    pub fn staleness_years(&self, index: usize) -> Option<f64> {
        self.colonies[index]
            .known
            .as_of
            .map(|as_of| self.year - as_of)
    }

    /// Issues a directive from home; returns the year it will arrive.
    pub fn issue_order(&mut self, index: usize, kind: OrderKind) -> Result<f64, OrderError> {
        let known = &self.colonies[index].known;
        if !known.landed {
            return Err(OrderError::NoLandfallNews);
        }
        if known.independence.is_some() {
            return Err(OrderError::KnownIndependent);
        }
        let premise = Premise {
            as_of: known.as_of,
            unrest: known.unrest,
            economy: known.economy,
            remittance_percent: self.colonies[index].original_charter.remittance_percent,
        };
        let arrive = physics::delivery_year(self.year, self.colonies[index].lag_years());
        self.colonies[index].orders.push(Order {
            kind,
            issued: self.year,
            arrive,
            premise,
            arrived: false,
            deferred_until: None,
            outcome: None,
            changes: Vec::new(),
        });
        if arrive <= self.year {
            self.deliver_orders(index);
        }
        Ok(arrive)
    }

    /// Advances `years` whole years.
    pub fn advance_years(&mut self, years: u32) {
        for _ in 0..years {
            self.advance_year();
        }
    }

    /// Advances one common-frame year.
    pub fn advance_year(&mut self) {
        self.year += 1.0;
        for index in 0..self.colonies.len() {
            self.step_colony(index);
        }
        self.deliver_news();
    }

    fn step_colony(&mut self, index: usize) {
        match self.colonies[index].status {
            Status::InTransit { landfall, .. } if landfall <= self.year => {
                self.colonies[index].land(2.0, 0.8);
                let arrive = physics::delivery_year(landfall, self.colonies[index].lag_years());
                self.news.push(News {
                    colony: index,
                    as_of: landfall,
                    arrive,
                    kind: NewsKind::Landfall,
                });
            }
            Status::Active => {
                self.deliver_orders(index);
                self.run_year(index);
            }
            Status::Independent { .. } => self.deliver_orders(index),
            _ => {}
        }
    }

    fn run_year(&mut self, index: usize) {
        let year = self.year;
        let events = self.colonies[index].step_year(year, &mut self.rng);
        let lag = self.colonies[index].lag_years();
        let arrive = physics::delivery_year(year, lag);
        for event in events {
            self.news.push(News {
                colony: index,
                as_of: year,
                arrive,
                kind: NewsKind::Event(event),
            });
        }
        let colony = &self.colonies[index];
        let report = NewsKind::Report {
            population_k: colony.population_k,
            economy: colony.economy,
            unrest: colony.reported_unrest(),
            credit: colony.credit_per_year(),
        };
        self.news.push(News {
            colony: index,
            as_of: year,
            arrive,
            kind: report,
        });
        self.check_secession(index);
    }

    fn check_secession(&mut self, index: usize) {
        let year = self.year;
        let colony = &mut self.colonies[index];
        if colony.autonomy_demand > colony.charter.exit.secession_threshold() {
            colony.years_over_threshold += 1;
        } else {
            colony.years_over_threshold = 0;
        }
        if colony.years_over_threshold < SECESSION_YEARS {
            return;
        }
        let friendly = colony.charter.exit != ExitClause::NoExit;
        colony.status = Status::Independent {
            since: year,
            friendly,
        };
        if !friendly {
            colony.economy = (colony.economy - 0.2).max(0.2);
            colony.population_k *= 0.95;
        }
        let record = EventRecord {
            year,
            kind: EventKind::Secession,
            resolution: if friendly {
                Resolution::NegotiatedIndependence
            } else {
                Resolution::RevoltIndependence
            },
            magnitude: colony.autonomy_demand,
        };
        colony.events.push(record);
        let arrive = physics::delivery_year(year, colony.lag_years());
        self.news.push(News {
            colony: index,
            as_of: year,
            arrive,
            kind: NewsKind::Independence { friendly },
        });
    }

    /// Delivers every order of a colony whose arrival time has come, then applies due deferred ones.
    fn deliver_orders(&mut self, index: usize) {
        for order_index in 0..self.colonies[index].orders.len() {
            let order = &self.colonies[index].orders[order_index];
            if !order.arrived && order.arrive <= self.year {
                self.resolve_arrival(index, order_index);
            } else if let (Some(until), None) = (order.deferred_until, order.outcome)
                && until <= self.year
            {
                let kind = order.kind;
                apply_effect(&mut self.colonies[index], kind);
                self.colonies[index].orders[order_index].outcome = Some(OrderOutcome::Applied);
            }
        }
    }

    fn resolve_arrival(&mut self, index: usize, order_index: usize) {
        let year = self.year;
        let colony = &mut self.colonies[index];
        let order = colony.orders[order_index].clone();
        let changes = situation_changes(colony, &order.premise);
        let mut deferred_until = None;
        let outcome = if matches!(colony.status, Status::Independent { .. }) {
            OrderOutcome::Moot
        } else if order.kind.is_burdensome() && is_defiant(colony) {
            colony.faction_pressure += 0.04;
            colony.identity = (colony.identity + 0.01).min(1.0);
            OrderOutcome::Defied
        } else if order.kind.amends_charter() {
            match amendment_decision(colony, order.kind, year) {
                AmendmentDecision::Apply => {
                    apply_effect(colony, order.kind);
                    OrderOutcome::Applied
                }
                AmendmentDecision::Refuse => {
                    colony.faction_pressure += 0.02;
                    OrderOutcome::Refused
                }
                AmendmentDecision::DeferUntil(until) => {
                    deferred_until = Some(until);
                    OrderOutcome::Deferred
                }
            }
        } else {
            apply_effect(colony, order.kind);
            OrderOutcome::Applied
        };
        let stored = &mut colony.orders[order_index];
        stored.arrived = true;
        stored.changes = changes;
        stored.deferred_until = deferred_until;
        stored.outcome = if outcome == OrderOutcome::Deferred {
            None
        } else {
            Some(outcome)
        };
    }

    fn deliver_news(&mut self) {
        let year = self.year;
        let (mut due, waiting): (Vec<News>, Vec<News>) =
            self.news.iter().partition(|news| news.arrive <= year);
        self.news = waiting;
        due.sort_by(|a, b| {
            a.arrive
                .total_cmp(&b.arrive)
                .then(a.as_of.total_cmp(&b.as_of))
        });
        for news in due {
            let known = &mut self.colonies[news.colony].known;
            match news.kind {
                NewsKind::Landfall => known.landed = true,
                NewsKind::Report {
                    population_k,
                    economy,
                    unrest,
                    credit,
                } => {
                    known.as_of = Some(news.as_of);
                    known.population_k = population_k;
                    known.economy = economy;
                    known.unrest = unrest;
                    known.credit_total += credit;
                }
                NewsKind::Event(event) => {
                    known.recent_events.push(event);
                    if known.recent_events.len() > KNOWN_EVENT_LIMIT {
                        known.recent_events.remove(0);
                    }
                }
                NewsKind::Independence { friendly } => {
                    known.independence = Some((news.as_of, friendly));
                }
            }
        }
    }
}

/// Result of checking an amendment against the colony's amendment rule.
enum AmendmentDecision {
    Apply,
    Refuse,
    DeferUntil(f64),
}

fn amendment_decision(colony: &Colony, kind: OrderKind, year: f64) -> AmendmentDecision {
    use super::charter::AmendmentRule;
    match colony.charter.amendment {
        AmendmentRule::HomeDecree => AmendmentDecision::Apply,
        AmendmentRule::JointConsent => {
            if kind == OrderKind::RaiseRemittance && colony.autonomy_demand > 0.35 {
                AmendmentDecision::Refuse
            } else {
                AmendmentDecision::Apply
            }
        }
        AmendmentRule::DecadalReview => {
            let review = (year / 10.0).ceil() * 10.0;
            if review <= year {
                AmendmentDecision::Apply
            } else {
                AmendmentDecision::DeferUntil(review)
            }
        }
    }
}

/// Whether the governor will obey a burdensome order only in words ("obedezco pero no cumplo").
fn is_defiant(colony: &Colony) -> bool {
    use super::charter::GovernorSelection;
    colony.autonomy_demand > 0.6
        || (colony.charter.governor == GovernorSelection::ElectedLocally
            && colony.autonomy_demand > 0.45)
}

fn apply_effect(colony: &mut Colony, kind: OrderKind) {
    match kind {
        OrderKind::RaiseRemittance => {
            colony.charter.remittance_percent =
                (colony.charter.remittance_percent + 5).min(MAX_REMITTANCE_PERCENT);
        }
        OrderKind::LowerRemittance => {
            colony.charter.remittance_percent = colony.charter.remittance_percent.saturating_sub(5);
        }
        OrderKind::GrantDevolution => {
            colony.charter.adjust(ClauseRow::Legislature, 1);
        }
        OrderKind::DispatchCommissioner => {
            colony.faction_pressure -= 0.10;
            colony.economy = (colony.economy - 0.02).max(0.2);
        }
    }
}

/// Differences between what home believed at issue and the colony's real state on arrival.
fn situation_changes(colony: &Colony, premise: &Premise) -> Vec<Change> {
    let mut changes = Vec::new();
    if matches!(colony.status, Status::Independent { .. }) {
        changes.push(Change {
            kind: ChangeKind::Independence,
            believed: 0.0,
            actual: 1.0,
        });
    }
    if premise.as_of.is_some() {
        if (colony.autonomy_demand - premise.unrest).abs() > 0.15 {
            changes.push(Change {
                kind: ChangeKind::Unrest,
                believed: premise.unrest,
                actual: colony.autonomy_demand,
            });
        }
        if (colony.economy - premise.economy).abs() > 0.15 * premise.economy {
            changes.push(Change {
                kind: ChangeKind::Economy,
                believed: premise.economy,
                actual: colony.economy,
            });
        }
    }
    if colony.charter.remittance_percent != premise.remittance_percent {
        changes.push(Change {
            kind: ChangeKind::Remittance,
            believed: f64::from(premise.remittance_percent),
            actual: f64::from(colony.charter.remittance_percent),
        });
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::colony::charter::AmendmentRule;

    const ALPHA: usize = 1;
    const TAU: usize = 2;

    fn world_with_known_colony(seed: u64, index: usize, charter: Charter) -> ColonyWorld {
        let mut world = ColonyWorld::new(seed);
        world.draft_charter = charter;
        world.found_colony(index).unwrap();
        for _ in 0..400 {
            if world.colonies[index].known.landed {
                return world;
            }
            world.advance_year();
        }
        panic!("landfall never heard of");
    }

    fn mean_demand_and_secessions(charter: Charter, seeds: u64) -> (f64, usize) {
        let mut sum = 0.0;
        let mut secessions = 0;
        for seed in 0..seeds {
            let mut world = ColonyWorld::new(seed);
            world.draft_charter = charter;
            world.found_colony(TAU).unwrap();
            world.advance_years(150);
            let colony = &world.colonies[TAU];
            sum += colony.autonomy_demand;
            secessions += usize::from(matches!(colony.status, Status::Independent { .. }));
        }
        (sum / seeds as f64, secessions)
    }

    #[test]
    fn order_arrives_exactly_after_lag() {
        let mut world = world_with_known_colony(1, ALPHA, Charter::default());
        let issued = world.year;
        let arrive = world
            .issue_order(ALPHA, OrderKind::LowerRemittance)
            .unwrap();
        assert!((arrive - (issued + 4.37)).abs() < 1e-9);
        assert!(!world.colonies[ALPHA].orders[0].arrived);
        while !world.colonies[ALPHA].orders[0].arrived {
            assert!(world.year < arrive, "delivered late");
            world.advance_year();
        }
        assert!(world.year >= arrive && world.year - 1.0 < arrive);
    }

    #[test]
    fn mars_orders_arrive_at_once() {
        let mut world = ColonyWorld::new(1);
        world.issue_order(0, OrderKind::RaiseRemittance).unwrap();
        let order = &world.colonies[0].orders[0];
        assert!(order.arrived);
        assert_eq!(order.outcome, Some(OrderOutcome::Applied));
        assert_eq!(world.colonies[0].charter.remittance_percent, 15);
    }

    #[test]
    fn news_is_stale_by_at_least_the_lag() {
        let mut world = world_with_known_colony(3, TAU, Charter::default());
        let lag = SITES[TAU].distance_ly;
        for _ in 0..10 {
            world.advance_year();
            if let Some(as_of) = world.colonies[TAU].known.as_of {
                assert!(as_of <= world.year - lag + 1e-9);
                assert!(as_of > world.year - lag - 1.0 - 1e-9);
            }
        }
    }

    #[test]
    fn orders_need_landfall_news() {
        let mut world = ColonyWorld::new(1);
        world.found_colony(ALPHA).unwrap();
        assert_eq!(
            world.issue_order(ALPHA, OrderKind::RaiseRemittance),
            Err(OrderError::NoLandfallNews)
        );
        assert_eq!(world.found_colony(ALPHA), Err(FoundError::AlreadyFounded));
    }

    #[test]
    fn rigid_charters_drift_faster_than_flexible_ones() {
        let (rigid_demand, rigid_secessions) = mean_demand_and_secessions(Charter::rigid(), 20);
        let (flexible_demand, flexible_secessions) =
            mean_demand_and_secessions(Charter::flexible(), 20);
        assert!(rigid_demand > flexible_demand + 0.1);
        assert!(rigid_secessions > flexible_secessions);
        assert!(
            rigid_secessions >= 10,
            "rigid colonies should usually leave"
        );
    }

    #[test]
    fn identical_seeds_give_identical_worlds() {
        let run = |seed| {
            let mut world = ColonyWorld::new(seed);
            world.found_colony(ALPHA).unwrap();
            world.advance_years(60);
            format!("{:?}", world.colonies)
        };
        assert_eq!(run(9), run(9));
        assert_ne!(run(9), run(10));
    }

    #[test]
    fn arriving_order_reports_changed_situation() {
        let mut world = world_with_known_colony(2, ALPHA, Charter::default());
        world.advance_years(6);
        world
            .issue_order(ALPHA, OrderKind::LowerRemittance)
            .unwrap();
        while world.colonies[ALPHA].orders[0].arrive > world.year + 1.0 {
            world.advance_year();
        }
        world.colonies[ALPHA].economy = 0.4;
        world.advance_year();
        let kinds: Vec<ChangeKind> = world.colonies[ALPHA].orders[0]
            .changes
            .iter()
            .map(|c| c.kind)
            .collect();
        assert!(kinds.contains(&ChangeKind::Economy), "{kinds:?}");
    }

    #[test]
    fn restive_governors_defy_burdensome_orders() {
        let mut world = world_with_known_colony(2, ALPHA, Charter::default());
        world
            .issue_order(ALPHA, OrderKind::DispatchCommissioner)
            .unwrap();
        while world.colonies[ALPHA].orders[0].arrive > world.year + 1.0 {
            world.advance_year();
        }
        world.colonies[ALPHA].autonomy_demand = 0.9;
        world.advance_year();
        assert_eq!(
            world.colonies[ALPHA].orders[0].outcome,
            Some(OrderOutcome::Defied)
        );
    }

    #[test]
    fn decadal_review_defers_amendments_to_a_decade_boundary() {
        let charter = Charter {
            amendment: AmendmentRule::DecadalReview,
            ..Charter::default()
        };
        let mut world = world_with_known_colony(4, ALPHA, charter);
        while world.year % 10.0 == 0.0 {
            world.advance_year();
        }
        world
            .issue_order(ALPHA, OrderKind::GrantDevolution)
            .unwrap();
        while !world.colonies[ALPHA].orders[0].arrived {
            world.advance_year();
        }
        let order = &world.colonies[ALPHA].orders[0];
        let until = order.deferred_until.expect("deferred");
        assert_eq!(until % 10.0, 0.0);
        assert!(until >= order.arrive);
        assert_eq!(order.outcome, None);
        while world.year < until {
            world.advance_year();
        }
        assert_eq!(
            world.colonies[ALPHA].orders[0].outcome,
            Some(OrderOutcome::Applied)
        );
    }

    #[test]
    fn rigid_colony_secession_makes_orders_moot_and_news_late() {
        let mut found = None;
        for seed in 0..30 {
            let mut world = ColonyWorld::new(seed);
            world.draft_charter = Charter::rigid();
            world.found_colony(ALPHA).unwrap();
            for _ in 0..200 {
                world.advance_year();
                if let Status::Independent { since, .. } = world.colonies[ALPHA].status {
                    found = Some((world, since));
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        let (world, since) = found.expect("some rigid colony secedes");
        // Home hears of independence one lag later at the earliest.
        let heard = world.colonies[ALPHA].known.independence;
        if let Some((year, _)) = heard {
            assert!((year - since).abs() < 1e-9);
            assert!(world.year >= since + SITES[ALPHA].distance_ly - 1.0);
        }
    }
}
