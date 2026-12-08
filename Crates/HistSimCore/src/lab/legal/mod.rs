//! Legal lab model: archetype-specific law-making procedures that spend agency stocks, and the de jure / de facto gap they leave.
//!
//! Prototypes LegalCode.md §3.3, §6 (enforcement, compliance, tension), §8.1 (customary law) and §9 (veto-player procedures),
//! with the five stocks of RegimeSystem.md; deliberately independent of `world::World`.

mod archetype;
mod ledger;
mod text;

#[cfg(test)]
mod tests;

pub use archetype::{Archetype, ArchetypeSpec, Cost, Player, Stage, StageMode};
pub use ledger::{BargainKind, Cause, Event, LedgerEntry, LogEntry, Stocks};
pub use text::{DOMAIN_COUNT, Domain, LEVEL_COUNT, Stock, Text};

use crate::rng::RngSplitMix;

/// Weight of the unenforced-law term in tension (LegalCode.md §6.3 `α`).
const ALPHA: f64 = 1.0;
/// Weight of the norm-gap term in tension (`β`).
const BETA: f64 = 0.8;
/// Weight of the unequal-exemption term in tension (`γ`).
const GAMMA: f64 = 0.5;
/// Ladder distance that counts as a full gap.
const GAP_SCALE: f64 = 3.0;
/// Divisor that maps the salience-weighted tension sum to [0, 1].
const TENSION_SCALE: f64 = 3.0;
/// Sharpness of a player's assent as a function of net utility.
const ASSENT_SHARPNESS: f64 = 2.0;
/// Baseline inclination to assent when indifferent.
const ASSENT_BIAS: f64 = 0.8;
/// Sharpness of majority decisions around one half.
const MAJORITY_SHARPNESS: f64 = 10.0;
/// Failed attempts at one stage after which a bill lapses.
const MAX_ATTEMPTS: u32 = 3;
/// Transfer a patronage payment buys.
const PATRONAGE_TRANSFER: f64 = 0.5;
/// Fiscal cost of one patronage payment.
const PATRONAGE_COST: f64 = 0.10;
/// Transfer a promise buys.
const PROMISE_TRANSFER: f64 = 0.4;
/// Commitment cost of one promise.
const PROMISE_COST: f64 = 0.08;
/// Attention cost of an enforcement push.
const PUSH_ATTENTION: f64 = 0.18;
/// Fiscal cost of an enforcement push.
const PUSH_FISCAL: f64 = 0.08;
/// Seasons per year.
pub const SEASONS_PER_YEAR: u32 = 4;

/// Why a bill could not be proposed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProposeError {
    /// The polity has no writing, so nothing can be enacted.
    Customary,
    /// The target equals the current de jure level.
    NoChange,
    /// Another bill is still pending.
    BillPending,
}

/// Why an action could not be performed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionError {
    /// The polity has no writing.
    Customary,
    /// There is no pending bill or the target player does not exist.
    NoTarget,
    /// A stock cannot cover the cost.
    Short(Stock),
}

/// How a bill ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BillOutcome {
    /// Became law.
    Enacted,
    /// Failed repeatedly at one stage.
    Lapsed,
    /// Withdrawn by the proposer.
    Withdrawn,
}

/// A bill working its way through the procedure.
#[derive(Clone, Debug)]
pub struct Bill {
    /// Domain of the proposed clause.
    pub domain: Domain,
    /// Proposed ladder level.
    pub target: usize,
    /// De jure level when proposed.
    pub from: usize,
    /// Stage awaiting decision.
    pub stage: usize,
    /// Seasons left until the stage is decided.
    pub wait: u32,
    /// Failed attempts at the current stage.
    pub attempts: u32,
    /// Side payments and promises per stage and player.
    pub transfers: Vec<Vec<f64>>,
    /// Resources spent on the bill, order `[c, a, k, f, l]`.
    pub spent: [f64; 5],
    /// Season in which it was proposed.
    pub started: u32,
    /// Total failed attempts.
    pub failures: u32,
}

/// Summary of a closed bill, kept to compare archetypes.
#[derive(Clone, Debug)]
pub struct BillRecord {
    /// Polity that handled the bill.
    pub archetype: Archetype,
    /// Domain of the clause.
    pub domain: Domain,
    /// Proposed level.
    pub target: usize,
    /// How it ended.
    pub outcome: BillOutcome,
    /// Seasons from proposal to end.
    pub seasons: u32,
    /// Resources spent, order `[c, a, k, f, l]`.
    pub spent: [f64; 5],
    /// Failed attempts.
    pub failures: u32,
}

/// One player's view of a bill at a stage.
#[derive(Clone, Copy, Debug)]
pub struct PlayerAssessment {
    /// Utility change `ΔU` of the bill for the player.
    pub utility: f64,
    /// Side payments and promises received.
    pub transfer: f64,
    /// Switching cost of leaving the status quo.
    pub inertia: f64,
    /// Probability that the player assents.
    pub support: f64,
}

/// Pass probability of a stage with the reasons per player.
#[derive(Clone, Debug)]
pub struct StageAssessment {
    /// Per-player assessments, in the stage's player order.
    pub players: Vec<PlayerAssessment>,
    /// Seat-weighted support for majority stages.
    pub support_share: Option<f64>,
    /// Probability that the stage passes.
    pub probability: f64,
}

/// Factors that set how fast practice follows law in one domain.
#[derive(Clone, Copy, Debug)]
pub struct EnforcementBreakdown {
    /// Infrastructural power of the state.
    pub infra: f64,
    /// Administrative attention `S_a`.
    pub attention: f64,
    /// Fidelity of local agents.
    pub loyalty: f64,
    /// Quasi-voluntary compliance `S_l`.
    pub compliance: f64,
    /// Resistance of power holders in the domain.
    pub resistance: f64,
    /// Remaining enforcement push.
    pub push: f64,
    /// Effective enforcement `e` in [0, 1].
    pub effective: f64,
}

/// The legal lab simulation for one polity.
#[derive(Clone, Debug)]
pub struct LegalSim {
    seed: u64,
    rng: RngSplitMix,
    archetype: Archetype,
    spec: ArchetypeSpec,
    season: u32,
    stocks: Stocks,
    jure: [usize; DOMAIN_COUNT],
    facto: [f64; DOMAIN_COUNT],
    norm: [f64; DOMAIN_COUNT],
    trend: [f64; DOMAIN_COUNT],
    resistance: [f64; DOMAIN_COUNT],
    holder: [Option<(usize, usize)>; DOMAIN_COUNT],
    push: [f64; DOMAIN_COUNT],
    promises: f64,
    tension: f64,
    tension_by_domain: [f64; DOMAIN_COUNT],
    bill: Option<Bill>,
    ledger: Vec<LedgerEntry>,
    log: Vec<LogEntry>,
    records: Vec<BillRecord>,
}

fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

impl LegalSim {
    /// Creates a simulation of `archetype`; all randomness derives from `seed`.
    pub fn new(archetype: Archetype, seed: u64) -> Self {
        let spec = archetype.spec();
        let mut sim = Self {
            seed,
            rng: RngSplitMix::new(seed),
            archetype,
            stocks: Stocks::new(spec.stock_base),
            jure: spec.jure,
            facto: spec.norm,
            norm: spec.norm,
            trend: [0.0; DOMAIN_COUNT],
            resistance: [0.0; DOMAIN_COUNT],
            holder: [None; DOMAIN_COUNT],
            push: [0.0; DOMAIN_COUNT],
            promises: 0.0,
            tension: 0.0,
            tension_by_domain: [0.0; DOMAIN_COUNT],
            bill: None,
            ledger: Vec::new(),
            log: Vec::new(),
            records: Vec::new(),
            season: 0,
            spec,
        };
        sim.reset(archetype);
        sim
    }

    /// Restarts as `archetype`, keeping the log and the bill records.
    fn reset(&mut self, archetype: Archetype) {
        self.archetype = archetype;
        self.spec = archetype.spec();
        self.rng = RngSplitMix::new(self.seed ^ (archetype as u64 + 1).wrapping_mul(0x9E37_79B9));
        self.stocks = Stocks::new(self.spec.stock_base);
        self.jure = self.spec.jure;
        self.norm = self.spec.norm;
        self.facto = if self.spec.writing {
            // Practice starts between law and norm: no law is applied perfectly.
            std::array::from_fn(|d| {
                self.jure[d] as f64 + 0.5 * (self.norm[d] - self.jure[d] as f64)
            })
        } else {
            self.norm
        };
        self.trend = std::array::from_fn(|_| (self.rng.next_f64() - 0.35) * 0.03);
        self.resistance = [0.0; DOMAIN_COUNT];
        self.holder = [None; DOMAIN_COUNT];
        self.push = [0.0; DOMAIN_COUNT];
        self.promises = 0.0;
        self.bill = None;
        self.ledger.clear();
        self.refresh_tension();
    }

    /// Switches to the next archetype with fresh initial conditions.
    pub fn cycle_archetype(&mut self) {
        let next = self.archetype.next();
        self.reset(next);
        self.record(Event::ArchetypeChanged);
    }

    // ---- read access -------------------------------------------------------------------------

    /// Current archetype.
    pub fn archetype(&self) -> Archetype {
        self.archetype
    }
    /// Description of the current archetype.
    pub fn spec(&self) -> &ArchetypeSpec {
        &self.spec
    }
    /// Season counter.
    pub fn season(&self) -> u32 {
        self.season
    }
    /// Current stock levels.
    pub fn stocks(&self) -> &Stocks {
        &self.stocks
    }
    /// De jure ladder level, or `None` in a customary polity.
    pub fn jure(&self, domain: Domain) -> Option<usize> {
        self.spec.writing.then(|| self.jure[domain.index()])
    }
    /// True de facto ladder position (continuous).
    pub fn facto(&self, domain: Domain) -> f64 {
        self.facto[domain.index()]
    }
    /// De facto position as the ruler's reports show it (lens information mode).
    pub fn observed_facto(&self, domain: Domain) -> f64 {
        let d = domain.index();
        if !self.spec.writing {
            return self.facto[d];
        }
        self.facto[d] + self.spec.reporting_bias * (self.jure[d] as f64 - self.facto[d])
    }
    /// Population norm (continuous ladder position).
    pub fn norm(&self, domain: Domain) -> f64 {
        self.norm[domain.index()]
    }
    /// Resistance of power holders to the law of `domain` (0..1).
    pub fn resistance(&self, domain: Domain) -> f64 {
        self.resistance[domain.index()]
    }
    /// The (stage, player) of the strongest losing power holder in `domain`.
    pub fn holder(&self, domain: Domain) -> Option<(usize, usize)> {
        self.holder[domain.index()]
    }
    /// Remaining enforcement push in `domain`.
    pub fn push(&self, domain: Domain) -> f64 {
        self.push[domain.index()]
    }
    /// Outstanding promises.
    pub fn promises(&self) -> f64 {
        self.promises
    }
    /// True legitimacy tension `T` in [0, 1].
    pub fn tension(&self) -> f64 {
        self.tension
    }
    /// Tension contribution of one domain (before weighting by salience).
    pub fn domain_tension(&self, domain: Domain) -> f64 {
        self.tension_by_domain[domain.index()]
    }
    /// Chance per season that tension triggers evasion.
    pub fn evasion_risk(&self) -> f64 {
        ((self.tension - 0.15) * 0.8).clamp(0.0, 0.6)
    }
    /// Chance per season that tension triggers a revolt.
    pub fn revolt_risk(&self) -> f64 {
        ((self.tension - 0.40) * 0.7).clamp(0.0, 0.5)
    }
    /// Tension as the ruler's reports show it.
    pub fn observed_tension(&self) -> f64 {
        let observed: [f64; DOMAIN_COUNT] =
            std::array::from_fn(|d| self.observed_facto(Domain::ALL[d]));
        self.compute_tension(&observed).0
    }
    /// The pending bill.
    pub fn bill(&self) -> Option<&Bill> {
        self.bill.as_ref()
    }
    /// Event log, oldest first.
    pub fn log(&self) -> &[LogEntry] {
        &self.log
    }
    /// Stock changes since the last step began.
    pub fn ledger(&self) -> &[LedgerEntry] {
        &self.ledger
    }
    /// Closed bills in order, across archetype changes.
    pub fn records(&self) -> &[BillRecord] {
        &self.records
    }

    /// Net change of `stock` since the last step began.
    pub fn delta(&self, stock: Stock) -> f64 {
        self.ledger
            .iter()
            .filter(|e| e.stock == stock)
            .map(|e| e.amount)
            .sum()
    }

    /// Changes of `stock` since the last step began, merged per cause, largest first.
    pub fn causes(&self, stock: Stock) -> Vec<(Cause, f64)> {
        let mut merged: Vec<(Cause, f64)> = Vec::new();
        for entry in self.ledger.iter().filter(|e| e.stock == stock) {
            match merged.iter_mut().find(|(c, _)| *c == entry.cause) {
                Some((_, sum)) => *sum += entry.amount,
                None => merged.push((entry.cause, entry.amount)),
            }
        }
        merged.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        merged
    }

    // ---- procedure assessment ----------------------------------------------------------------

    /// Assesses `stage` for a bill moving `domain` to `target`, using the pending bill's side payments if it matches.
    pub fn assess(&self, stage: usize, domain: Domain, target: usize) -> StageAssessment {
        let pending = self
            .bill
            .as_ref()
            .filter(|b| b.domain == domain && b.target == target)
            .map(|b| b.transfers[stage].as_slice());
        self.assess_with(stage, domain, target, pending)
    }

    fn assess_with(
        &self,
        stage: usize,
        domain: Domain,
        target: usize,
        transfers: Option<&[f64]>,
    ) -> StageAssessment {
        let spec = &self.spec.stages[stage];
        let from = self.jure[domain.index()] as f64;
        let d = domain.index();
        let players: Vec<PlayerAssessment> = spec
            .players
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let utility = p.salience[d]
                    * ((p.ideal[d] - from).abs() - (p.ideal[d] - target as f64).abs());
                let transfer = transfers.map_or(0.0, |t| t[i]);
                let net = utility + transfer - p.inertia;
                PlayerAssessment {
                    utility,
                    transfer,
                    inertia: p.inertia,
                    support: sigmoid(ASSENT_SHARPNESS * net + ASSENT_BIAS),
                }
            })
            .collect();
        let (support_share, probability) = match spec.mode {
            StageMode::Veto => (None, players.iter().map(|p| p.support).product()),
            StageMode::Majority => {
                let share: f64 = players
                    .iter()
                    .zip(&spec.players)
                    .map(|(a, p)| a.support * p.seat)
                    .sum();
                (Some(share), sigmoid(MAJORITY_SHARPNESS * (share - 0.5)))
            }
        };
        StageAssessment {
            players,
            support_share,
            probability,
        }
    }

    /// Probability that a bill passes every stage from `first_stage` on.
    pub fn expected_pass(&self, domain: Domain, target: usize, first_stage: usize) -> f64 {
        (first_stage..self.spec.stages.len())
            .map(|s| self.assess(s, domain, target).probability)
            .product()
    }

    /// Total cost of one attempt at every stage from `first_stage` on, order `[c, a, k, f, l]`.
    pub fn procedure_cost(&self, first_stage: usize) -> [f64; 5] {
        let mut total = [0.0; 5];
        for stage in self.spec.stages.iter().skip(first_stage) {
            for (sum, amount) in total.iter_mut().zip(stage.cost.as_array()) {
                *sum += amount;
            }
        }
        total
    }

    /// Effective enforcement in `domain` with its factors.
    pub fn enforcement(&self, domain: Domain) -> EnforcementBreakdown {
        let d = domain.index();
        let attention = self.stocks.get(Stock::Attention);
        let compliance = self.stocks.get(Stock::Compliance);
        let base = self.spec.infra
            * (0.3 + 0.7 * attention)
            * self.spec.loyalty
            * (0.4 + 0.6 * compliance);
        EnforcementBreakdown {
            infra: self.spec.infra,
            attention,
            loyalty: self.spec.loyalty,
            compliance,
            resistance: self.resistance[d],
            push: self.push[d],
            effective: (base * (1.0 - 0.8 * self.resistance[d]) + 0.35 * self.push[d])
                .clamp(0.0, 1.0),
        }
    }

    // ---- player actions ----------------------------------------------------------------------

    /// Introduces a bill that moves `domain` to ladder level `target`.
    pub fn propose(&mut self, domain: Domain, target: usize) -> Result<(), ProposeError> {
        if !self.spec.writing {
            self.record(Event::Refused);
            return Err(ProposeError::Customary);
        }
        if self.bill.is_some() {
            return Err(ProposeError::BillPending);
        }
        let from = self.jure[domain.index()];
        if target == from || target >= LEVEL_COUNT {
            return Err(ProposeError::NoChange);
        }
        self.bill = Some(Bill {
            domain,
            target,
            from,
            stage: 0,
            wait: self.spec.stages[0].duration.saturating_sub(1),
            attempts: 0,
            transfers: self
                .spec
                .stages
                .iter()
                .map(|s| vec![0.0; s.players.len()])
                .collect(),
            spent: [0.0; 5],
            started: self.season,
            failures: 0,
        });
        self.record(Event::Proposed { domain, target });
        Ok(())
    }

    /// Withdraws the pending bill; spent resources are lost.
    pub fn withdraw(&mut self) -> Result<(), ActionError> {
        let bill = self.bill.take().ok_or(ActionError::NoTarget)?;
        self.record(Event::Withdrawn);
        self.close_bill(bill, BillOutcome::Withdrawn);
        Ok(())
    }

    /// Bargains with a player of the pending bill's `stage` (current or later).
    pub fn bargain(
        &mut self,
        stage: usize,
        player: usize,
        kind: BargainKind,
    ) -> Result<(), ActionError> {
        let bill = self.bill.as_ref().ok_or(ActionError::NoTarget)?;
        if stage < bill.stage || player >= bill.transfers.get(stage).map_or(0, Vec::len) {
            return Err(ActionError::NoTarget);
        }
        let (stock, price, transfer, cause) = match kind {
            BargainKind::Patronage => (
                Stock::Fiscal,
                PATRONAGE_COST,
                PATRONAGE_TRANSFER,
                Cause::Patronage,
            ),
            BargainKind::Promise => (
                Stock::Commitment,
                PROMISE_COST,
                PROMISE_TRANSFER,
                Cause::Promise,
            ),
        };
        if self.stocks.get(stock) + 1e-9 < price {
            return Err(ActionError::Short(stock));
        }
        self.stocks.apply(&mut self.ledger, stock, -price, cause);
        if kind == BargainKind::Promise {
            self.promises += 1.0;
        }
        if let Some(bill) = self.bill.as_mut() {
            bill.transfers[stage][player] += transfer;
            bill.spent[stock.index()] += price;
        }
        self.record(Event::Bargained {
            stage,
            player,
            kind,
        });
        Ok(())
    }

    /// Pushes enforcement in `domain`: practice follows law faster for a few seasons, at a cost in goodwill.
    pub fn enforce(&mut self, domain: Domain) -> Result<(), ActionError> {
        if !self.spec.writing {
            return Err(ActionError::Customary);
        }
        let mut cost = [0.0; 5];
        cost[Stock::Attention.index()] = PUSH_ATTENTION;
        cost[Stock::Fiscal.index()] = PUSH_FISCAL;
        if let Some(short) = self.stocks.shortfall(&cost) {
            return Err(ActionError::Short(short));
        }
        let d = domain.index();
        self.stocks
            .pay(&mut self.ledger, &cost, Cause::EnforcementPush);
        let resistance = self.resistance[d];
        self.stocks.apply(
            &mut self.ledger,
            Stock::Compliance,
            -(0.01 + 0.04 * resistance),
            Cause::EnforcementPush,
        );
        self.stocks.apply(
            &mut self.ledger,
            Stock::Coalition,
            -0.03 * resistance,
            Cause::EnforcementPush,
        );
        self.push[d] = 1.0;
        self.record(Event::EnforcementPush { domain });
        Ok(())
    }

    // ---- time --------------------------------------------------------------------------------

    /// Advances one season.
    pub fn step(&mut self) {
        self.season += 1;
        self.ledger.clear();
        if self.spec.writing {
            self.advance_bill();
            self.move_practice();
        } else {
            self.drift_custom();
        }
        self.refresh_tension();
        self.apply_backlash();
        self.regenerate_stocks();
    }

    fn record(&mut self, event: Event) {
        self.log.push(LogEntry {
            step: self.season,
            archetype: self.archetype,
            event,
        });
    }

    fn advance_bill(&mut self) {
        let Some(mut bill) = self.bill.take() else {
            return;
        };
        if bill.wait > 0 {
            bill.wait -= 1;
            self.bill = Some(bill);
            return;
        }
        let stage = bill.stage;
        let cost = self.spec.stages[stage]
            .cost
            .scaled(1.0 + 0.5 * bill.attempts as f64)
            .as_array();
        if let Some(short) = self.stocks.shortfall(&cost) {
            self.record(Event::Stalled { stage, short });
            self.bill = Some(bill);
            return;
        }
        self.stocks.pay(&mut self.ledger, &cost, Cause::Procedure);
        for (spent, amount) in bill.spent.iter_mut().zip(cost) {
            *spent += amount;
        }
        let assessment = self.assess_with(
            stage,
            bill.domain,
            bill.target,
            Some(&bill.transfers[stage]),
        );
        let probability = assessment.probability;
        if self.rng.next_f64() < probability {
            self.record(Event::StagePassed { stage, probability });
            bill.stage += 1;
            bill.attempts = 0;
            if bill.stage >= self.spec.stages.len() {
                self.enact(bill);
            } else {
                bill.wait = self.spec.stages[bill.stage].duration.saturating_sub(1);
                self.bill = Some(bill);
            }
        } else {
            let blocker = assessment
                .players
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.support.total_cmp(&b.1.support))
                .map(|(i, _)| i);
            self.record(Event::StageBlocked {
                stage,
                probability,
                blocker,
            });
            bill.attempts += 1;
            bill.failures += 1;
            if bill.attempts >= MAX_ATTEMPTS {
                self.record(Event::Lapsed { stage });
                self.close_bill(bill, BillOutcome::Lapsed);
            } else {
                bill.wait = 0;
                self.bill = Some(bill);
            }
        }
    }

    fn enact(&mut self, bill: Bill) {
        let d = bill.domain.index();
        self.jure[d] = bill.target;
        self.record(Event::Enacted {
            domain: bill.domain,
            level: bill.target,
        });
        let mut worst = (0.0, None);
        for (s, stage) in self.spec.stages.iter().enumerate() {
            for (p, player) in stage.players.iter().enumerate() {
                let utility = player.salience[d]
                    * ((player.ideal[d] - bill.from as f64).abs()
                        - (player.ideal[d] - bill.target as f64).abs());
                let loss = -utility - bill.transfers[s][p];
                if loss > worst.0 {
                    worst = (loss, Some((s, p)));
                }
            }
        }
        self.resistance[d] = (worst.0 / 2.5).clamp(0.0, 1.0);
        self.holder[d] = worst.1;
        if let (true, Some((stage, player))) = (self.resistance[d] > 0.25, worst.1) {
            self.record(Event::Exemption {
                domain: bill.domain,
                stage,
                player,
            });
        }
        self.close_bill(bill, BillOutcome::Enacted);
    }

    fn close_bill(&mut self, bill: Bill, outcome: BillOutcome) {
        self.records.push(BillRecord {
            archetype: self.archetype,
            domain: bill.domain,
            target: bill.target,
            outcome,
            seasons: self.season - bill.started,
            spent: bill.spent,
            failures: bill.failures,
        });
    }

    fn move_practice(&mut self) {
        let base_e = self.enforcement(Domain::Property);
        let weak = 1.0 - (base_e.infra * (0.3 + 0.7 * base_e.attention)).clamp(0.0, 1.0);
        for domain in Domain::ALL {
            let d = domain.index();
            let before = self.facto[d].round();
            let rate = 0.8 * self.enforcement(domain).effective;
            self.facto[d] += rate * (self.jure[d] as f64 - self.facto[d]);
            self.facto[d] += 0.06 * weak * (self.norm[d] - self.facto[d]);
            self.norm[d] += 0.01 * (self.facto[d] - self.norm[d]);
            self.push[d] *= 0.7;
            let after = self.facto[d].round();
            if after != before {
                self.record(Event::PracticeShifted {
                    domain,
                    level: after as usize,
                });
            }
        }
        self.promises *= 0.97;
    }

    fn drift_custom(&mut self) {
        for domain in Domain::ALL {
            let d = domain.index();
            let before = self.norm[d].round();
            let noise = (self.rng.next_f64() - 0.5) * 0.06;
            self.norm[d] += self.trend[d] + noise;
            if !(0.0..=(LEVEL_COUNT - 1) as f64).contains(&self.norm[d]) {
                self.trend[d] = -self.trend[d];
                self.norm[d] = self.norm[d].clamp(0.0, (LEVEL_COUNT - 1) as f64);
            }
            self.facto[d] = self.norm[d];
            let after = self.norm[d].round();
            if after != before {
                self.record(Event::CustomShifted {
                    domain,
                    level: after as usize,
                });
            }
        }
    }

    fn refresh_tension(&mut self) {
        if !self.spec.writing {
            self.tension = 0.0;
            self.tension_by_domain = [0.0; DOMAIN_COUNT];
            return;
        }
        let (tension, by_domain) = self.compute_tension(&self.facto);
        self.tension = tension;
        self.tension_by_domain = by_domain;
    }

    /// Tension `T = Σ ω θ [α·gap + β·|θ−ν| + γ·x]` for given practice (LegalCode.md §6.3), normalized.
    fn compute_tension(&self, facto: &[f64; DOMAIN_COUNT]) -> (f64, [f64; DOMAIN_COUNT]) {
        let mut by_domain = [0.0; DOMAIN_COUNT];
        let mut sum = 0.0;
        for domain in Domain::ALL {
            let d = domain.index();
            let jure = self.jure[d] as f64;
            let gap = ((jure - facto[d]).abs() / GAP_SCALE).min(1.0);
            let norm_gap = ((jure - self.norm[d]).abs() / GAP_SCALE).min(1.0);
            let exemption = self.resistance[d] * (gap * 3.0).min(1.0);
            let term = ALPHA * gap + BETA * norm_gap + GAMMA * exemption;
            by_domain[d] = term;
            sum += domain.salience() * term;
        }
        ((sum / TENSION_SCALE).clamp(0.0, 1.0), by_domain)
    }

    fn worst_domain(&self) -> Domain {
        Domain::ALL
            .into_iter()
            .max_by(|a, b| {
                (a.salience() * self.tension_by_domain[a.index()])
                    .total_cmp(&(b.salience() * self.tension_by_domain[b.index()]))
            })
            .unwrap_or(Domain::Property)
    }

    fn apply_backlash(&mut self) {
        let evade_roll = self.rng.next_f64();
        let revolt_roll = self.rng.next_f64();
        if !self.spec.writing {
            return;
        }
        let worst = self.worst_domain();
        if evade_roll < self.evasion_risk() {
            self.stocks
                .apply(&mut self.ledger, Stock::Fiscal, -0.04, Cause::Evasion);
            self.stocks
                .apply(&mut self.ledger, Stock::Compliance, -0.02, Cause::Evasion);
            self.record(Event::Evasion { domain: worst });
        }
        if revolt_roll < self.revolt_risk() {
            self.stocks
                .apply(&mut self.ledger, Stock::Coalition, -0.15, Cause::Revolt);
            self.stocks
                .apply(&mut self.ledger, Stock::Compliance, -0.12, Cause::Revolt);
            let d = worst.index();
            self.facto[d] += 0.6 * (self.norm[d] - self.facto[d]);
            self.record(Event::Revolt { domain: worst });
        }
    }

    fn regenerate_stocks(&mut self) {
        let base = self.spec.stock_base;
        let t = self.tension;
        let compliance = self.stocks.get(Stock::Compliance);
        let unkept: f64 = if self.spec.writing {
            (0..DOMAIN_COUNT)
                .map(|d| (self.jure[d] as f64 - self.facto[d]).abs())
                .sum::<f64>()
                / (2.0 * DOMAIN_COUNT as f64)
        } else {
            0.0
        };
        let pull = |stocks: &Stocks, stock: Stock, rate: f64, target: f64| {
            rate * (target - stocks.get(stock))
        };
        let c = pull(&self.stocks, Stock::Coalition, 0.08, base[0]);
        self.stocks
            .apply(&mut self.ledger, Stock::Coalition, c, Cause::Regeneration);
        let a = pull(&self.stocks, Stock::Attention, 0.25, base[1]);
        self.stocks
            .apply(&mut self.ledger, Stock::Attention, a, Cause::Regeneration);
        let k = pull(&self.stocks, Stock::Commitment, 0.04, base[2]);
        self.stocks
            .apply(&mut self.ledger, Stock::Commitment, k, Cause::Regeneration);
        let f = pull(
            &self.stocks,
            Stock::Fiscal,
            0.10,
            base[3] * (0.5 + 0.5 * compliance),
        );
        self.stocks
            .apply(&mut self.ledger, Stock::Fiscal, f, Cause::Taxes);
        let l = pull(&self.stocks, Stock::Compliance, 0.06, base[4]);
        self.stocks
            .apply(&mut self.ledger, Stock::Compliance, l, Cause::Regeneration);
        self.stocks.apply(
            &mut self.ledger,
            Stock::Coalition,
            -0.05 * t,
            Cause::Tension,
        );
        self.stocks.apply(
            &mut self.ledger,
            Stock::Compliance,
            -0.06 * t,
            Cause::Tension,
        );
        self.stocks.apply(
            &mut self.ledger,
            Stock::Commitment,
            -0.2 * unkept,
            Cause::UnkeptLaw,
        );
        self.stocks.apply(
            &mut self.ledger,
            Stock::Commitment,
            -0.015 * self.promises,
            Cause::PromiseDebt,
        );
    }
}
