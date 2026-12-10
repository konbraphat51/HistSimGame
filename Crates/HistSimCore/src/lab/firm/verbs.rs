//! Verb availability, the binding stock, and the effects of the player's verbs.

use super::host::{Absence, Host, Stock, Verb, absent_of, verbs_of};
use super::year::{COLLECTION_RATES, FARM_LEASE_YEARS, FARM_RENT_BASE};
use super::{Binding, Blocked, CASH_SCALE, EventKind, FirmSim, NotNow};

/// Largest insider share of profit (illustrative).
const INSIDER_CAP: f64 = 0.3;
/// Lowest wage level that cutting can reach.
const WAGE_FLOOR: f64 = 0.7;
/// Smallest rival capacity that acquisitions leave.
const RIVAL_FLOOR: f64 = 160.0;
/// Share of moved cash lost when hiding it or moving it offshore (illustrative).
const CONCEALMENT_LOSS: f64 = 0.2;

impl FirmSim {
    /// All verbs of this host with their current availability, followed by the verbs the host lacks.
    pub fn verb_list(&self) -> Vec<(Verb, Result<(), Blocked>)> {
        let mut list: Vec<_> = verbs_of(self.host)
            .iter()
            .map(|v| (*v, self.availability(*v)))
            .collect();
        for (verb, absence) in absent_of(self.host) {
            list.push((*verb, Err(Blocked::Absent(*absence))));
        }
        list
    }

    /// Whether `verb` can be performed now, and if not, why.
    pub fn availability(&self, verb: Verb) -> Result<(), Blocked> {
        if !self.alive {
            return Err(Blocked::Ended);
        }
        if !verbs_of(self.host).contains(&verb) {
            let reason = absent_of(self.host)
                .iter()
                .find(|(v, _)| *v == verb)
                .map_or(Absence::NotInHost, |(_, a)| *a);
            return Err(Blocked::Absent(reason));
        }
        if self.used.contains(&verb) {
            return Err(Blocked::Already);
        }
        if let Some(reason) = self.precondition(verb) {
            return Err(Blocked::NotNow(reason));
        }
        match self.lacking(verb).first() {
            Some(stock) => Err(Blocked::Short(*stock)),
            None => Ok(()),
        }
    }

    /// Stocks too low for `verb`, most deficient first.
    pub fn lacking(&self, verb: Verb) -> Vec<Stock> {
        let mut short: Vec<(Stock, f64)> = verb
            .requirements()
            .iter()
            .filter(|r| self.stock(r.stock) + 1e-9 < r.need)
            .map(|r| (r.stock, r.need - self.stock(r.stock)))
            .collect();
        short.sort_by(|a, b| b.1.total_cmp(&a.1));
        short.into_iter().map(|(s, _)| s).collect()
    }

    fn precondition(&self, verb: Verb) -> Option<NotNow> {
        match verb {
            Verb::BidTaxFarm if self.trib.farm_years > 0 => Some(NotNow::HoldsFarm),
            Verb::SetCollectionRate if self.trib.farm_years == 0 => Some(NotNow::NoFarm),
            Verb::AcquireRival if self.lib.rival_cap <= RIVAL_FLOOR => Some(NotNow::RivalGone),
            Verb::CutWages if self.wage <= WAGE_FLOOR + 1e-9 => Some(NotNow::WageFloor),
            Verb::PartnerInsider if self.pat.insider >= INSIDER_CAP - 1e-9 => {
                Some(NotNow::InsiderCap)
            }
            _ => None,
        }
    }

    /// The stock whose shortage blocks most of the verbs that could otherwise be performed now.
    pub fn binding(&self) -> Binding {
        let open: Vec<Verb> = verbs_of(self.host)
            .iter()
            .copied()
            .filter(|v| !self.used.contains(v) && self.precondition(*v).is_none())
            .collect();
        let mut blocked: [Vec<Verb>; 5] = Default::default();
        for verb in &open {
            for stock in self.lacking(*verb) {
                blocked[stock.index()].push(*verb);
            }
        }
        let worst = Stock::ALL
            .into_iter()
            .max_by(|a, b| {
                let key = |s: &Stock| (blocked[s.index()].len(), -self.stock(*s));
                let (ka, kb) = (key(a), key(b));
                ka.0.cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
            })
            .unwrap_or(Stock::Control);
        if !blocked[worst.index()].is_empty() {
            return Binding {
                stock: worst,
                blocked: blocked[worst.index()].clone(),
                slack: 0.0,
                limiting: None,
            };
        }
        let mut best: Option<(Stock, f64, Verb)> = None;
        for verb in &open {
            for r in verb.requirements() {
                let slack = (self.stock(r.stock) - r.need) / r.need.max(0.05);
                if best.is_none_or(|(_, s, _)| slack < s) {
                    best = Some((r.stock, slack, *verb));
                }
            }
        }
        let (stock, slack, limiting) = match best {
            Some((stock, slack, verb)) => (stock, slack, Some(verb)),
            None => (worst, 0.0, None),
        };
        Binding {
            stock,
            blocked: Vec::new(),
            slack,
            limiting,
        }
    }

    /// Performs a verb: pays its stocks and applies its effect.
    pub fn perform(&mut self, verb: Verb) -> Result<(), Blocked> {
        self.availability(verb)?;
        for r in verb.requirements() {
            match r.stock {
                Stock::Liquidity => self.cash -= r.spend * CASH_SCALE,
                other => {
                    let slot = &mut self.stocks[other.index()];
                    *slot = (*slot - r.spend).max(0.0);
                }
            }
        }
        self.used.push(verb);
        self.note(EventKind::Did(verb));
        self.apply_effect(verb);
        Ok(())
    }

    fn adjust(&mut self, stock: Stock, delta: f64) {
        let slot = &mut self.stocks[stock.index()];
        *slot = (*slot + delta).clamp(0.0, 1.0);
    }

    fn apply_effect(&mut self, verb: Verb) {
        let reputation = self.stocks[Stock::Reputation.index()];
        match verb {
            Verb::SetPrice => self.lib.price_idx = (self.lib.price_idx + 1) % 4,
            Verb::InvestCapacity => {
                self.capacity += 25.0;
                self.debt += 40.0;
            }
            Verb::CutWages => {
                self.wage = (self.wage - 0.1).max(WAGE_FLOOR);
                self.adjust(Stock::Effort, -0.05);
            }
            Verb::LobbyTariff => {
                if self.rng.next_f64() < 0.45 + 0.3 * reputation {
                    self.lib.tariff_years = 4;
                    self.note(EventKind::LobbyWon);
                } else {
                    self.note(EventKind::LobbyLost);
                }
                if self.rng.next_f64() < 0.2 {
                    self.adjust(Stock::Reputation, -0.2);
                    self.adjust(Stock::Control, -0.1);
                    self.note(EventKind::LobbyExposed);
                }
            }
            Verb::AcquireRival => {
                self.capacity += 40.0;
                self.lib.rival_cap -= 40.0;
            }
            Verb::AcceptTarget => self.dev.accepted = true,
            Verb::PolicyLoan => {
                self.cash += 50.0;
                self.debt += 50.0;
            }
            Verb::Diversify => {
                let effort = self.stocks[Stock::Effort.index()];
                if self.rng.next_f64() < 0.4 + 0.3 * effort {
                    self.capacity += 25.0;
                    self.adjust(Stock::Control, 0.1);
                    self.note(EventKind::DiversifyWon);
                } else {
                    self.adjust(Stock::Reputation, -0.1);
                    self.note(EventKind::DiversifyFailed);
                }
            }
            Verb::LobbyMinistry => {
                if self.rng.next_f64() < 0.5 + 0.3 * reputation {
                    self.dev.target *= 0.92;
                    self.adjust(Stock::Control, 0.05);
                    self.note(EventKind::LobbyWon);
                } else {
                    self.note(EventKind::LobbyLost);
                }
            }
            Verb::BargainPlan => self.plan.target *= 0.92,
            Verb::HoardInputs => self.plan.hoard += 12.0,
            Verb::SendExpediter => self.plan.expedited = 15.0,
            Verb::StormPeriodEnd => self.plan.storm = true,
            Verb::PadReport => self.plan.padding = !self.plan.padding,
            Verb::BidTaxFarm => {
                self.trib.farm_years = FARM_LEASE_YEARS;
                self.trib.compliance = 0.8;
                self.trib.rate_idx = 1;
                self.note(EventKind::FarmWon);
            }
            Verb::SetCollectionRate => {
                self.trib.rate_idx = (self.trib.rate_idx + 1) % COLLECTION_RATES.len();
            }
            Verb::GiftFaction => self.adjust(Stock::Control, 0.15),
            Verb::HideWealth => self.kept += 30.0 * (1.0 - CONCEALMENT_LOSS),
            Verb::PayPatron => self.adjust(Stock::Control, 0.2),
            Verb::SwitchPatron => {
                self.pat.strength = 0.35 + 0.45 * self.rng.next_f64();
                self.stocks[Stock::Control.index()] = 0.35;
                self.note(EventKind::PatronSwitched);
            }
            Verb::PartnerInsider => self.pat.insider += 0.1,
            Verb::MoveOffshore => self.kept += 25.0 * (1.0 - CONCEALMENT_LOSS),
            Verb::FileLawsuit => {}
        }
    }

    /// Annual rent the court charges for the tax farm.
    pub fn farm_rent(&self) -> f64 {
        if self.host == Host::Tributary && self.trib.farm_years > 0 {
            FARM_RENT_BASE
        } else {
            0.0
        }
    }
}
