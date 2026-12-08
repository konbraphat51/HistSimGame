//! The five agency stocks, the per-step ledger explaining their changes, and the structured event log.

use super::archetype::Archetype;
use super::text::{Domain, Stock};

/// Why a stock changed; the UI turns it into text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Natural regeneration toward the archetype's equilibrium.
    Regeneration,
    /// Tax and levy income, scaled by compliance.
    Taxes,
    /// Stage costs of a pending bill.
    Procedure,
    /// Side payment to a veto player.
    Patronage,
    /// Promise made to a veto player.
    Promise,
    /// Outstanding promises weigh on credibility.
    PromiseDebt,
    /// Enforcement push on a domain.
    EnforcementPush,
    /// Legitimacy tension erodes support and compliance.
    Tension,
    /// Law that is not applied costs credibility.
    UnkeptLaw,
    /// Evasion of unenforced law.
    Evasion,
    /// Revolt against law that is out of step with practice.
    Revolt,
}

/// One change of a stock during the current step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LedgerEntry {
    /// Stock that changed.
    pub stock: Stock,
    /// Applied change (after clamping).
    pub amount: f64,
    /// Reason of the change.
    pub cause: Cause,
}

/// Current stock levels in [0, 1].
#[derive(Clone, Debug, PartialEq)]
pub struct Stocks {
    values: [f64; 5],
}

impl Stocks {
    /// Creates stocks at the given values.
    pub fn new(values: [f64; 5]) -> Self {
        Self { values }
    }

    /// Returns the level of `stock`.
    pub fn get(&self, stock: Stock) -> f64 {
        self.values[stock.index()]
    }

    /// Whether every stock covers the cost `amounts` (order `[c, a, k, f, l]`).
    pub fn covers(&self, amounts: &[f64; 5]) -> bool {
        self.shortfall(amounts).is_none()
    }

    /// Returns the first stock that cannot cover `amounts`.
    pub fn shortfall(&self, amounts: &[f64; 5]) -> Option<Stock> {
        Stock::ALL
            .into_iter()
            .find(|s| self.values[s.index()] + 1e-9 < amounts[s.index()])
    }

    /// Changes a stock, clamps to [0, 1] and records the applied change in `ledger`.
    pub fn apply(
        &mut self,
        ledger: &mut Vec<LedgerEntry>,
        stock: Stock,
        amount: f64,
        cause: Cause,
    ) {
        let slot = &mut self.values[stock.index()];
        let next = (*slot + amount).clamp(0.0, 1.0);
        let applied = next - *slot;
        *slot = next;
        if applied.abs() > 1e-9 {
            ledger.push(LedgerEntry {
                stock,
                amount: applied,
                cause,
            });
        }
    }

    /// Pays `amounts` (order `[c, a, k, f, l]`) with `cause`.
    pub fn pay(&mut self, ledger: &mut Vec<LedgerEntry>, amounts: &[f64; 5], cause: Cause) {
        for stock in Stock::ALL {
            let amount = amounts[stock.index()];
            if amount > 0.0 {
                self.apply(ledger, stock, -amount, cause);
            }
        }
    }
}

/// How a bargain with a veto player is paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BargainKind {
    /// Offices and gifts, paid from fiscal capacity.
    Patronage,
    /// A promise for the future, paid from credibility.
    Promise,
}

/// Something that happened, kept in the log; the UI renders it per language.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A bill was introduced.
    Proposed {
        /// Domain of the bill.
        domain: Domain,
        /// Target ladder level.
        target: usize,
    },
    /// Customary polities cannot enact law.
    Refused,
    /// The stage was decided in favor.
    StagePassed {
        /// Stage index.
        stage: usize,
        /// Pass probability that was rolled.
        probability: f64,
    },
    /// The stage was decided against.
    StageBlocked {
        /// Stage index.
        stage: usize,
        /// Pass probability that was rolled.
        probability: f64,
        /// Least supportive player of the stage, if any.
        blocker: Option<usize>,
    },
    /// The stage could not be paid for.
    Stalled {
        /// Stage index.
        stage: usize,
        /// Stock that fell short.
        short: Stock,
    },
    /// The bill lapsed after repeated failures.
    Lapsed {
        /// Stage at which it lapsed.
        stage: usize,
    },
    /// The proposer withdrew the bill.
    Withdrawn,
    /// A veto player was bargained with.
    Bargained {
        /// Stage index.
        stage: usize,
        /// Player index within the stage.
        player: usize,
        /// Payment kind.
        kind: BargainKind,
    },
    /// The bill became de jure law.
    Enacted {
        /// Domain of the law.
        domain: Domain,
        /// New de jure level.
        level: usize,
    },
    /// A power holder that lost out treats the new law as optional.
    Exemption {
        /// Domain of the law.
        domain: Domain,
        /// Stage of the holder.
        stage: usize,
        /// Player index within the stage.
        player: usize,
    },
    /// De facto practice moved to another ladder rung.
    PracticeShifted {
        /// Domain of the practice.
        domain: Domain,
        /// New rung of practice.
        level: usize,
    },
    /// The state pushed enforcement in a domain.
    EnforcementPush {
        /// Domain pushed.
        domain: Domain,
    },
    /// Subjects evaded the law.
    Evasion {
        /// Domain evaded.
        domain: Domain,
    },
    /// Subjects revolted.
    Revolt {
        /// Domain of the grievance.
        domain: Domain,
    },
    /// Custom drifted to another ladder rung.
    CustomShifted {
        /// Domain of the custom.
        domain: Domain,
        /// New rung of custom.
        level: usize,
    },
    /// The selected archetype changed.
    ArchetypeChanged,
}

/// An event with the season and polity it happened in.
#[derive(Clone, Debug, PartialEq)]
pub struct LogEntry {
    /// Season counter.
    pub step: u32,
    /// Polity whose procedure the event's stage and player indices refer to.
    pub archetype: Archetype,
    /// What happened.
    pub event: Event,
}
