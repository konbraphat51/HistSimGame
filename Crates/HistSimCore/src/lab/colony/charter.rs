//! Colony charter clauses chosen before founding, and the rigidity they imply (SpaceAndXenology.md §6.3, LegalCode.md).

/// Steps `current` through `all` by `delta`, clamped at both ends.
fn step_clamped<T: Copy + PartialEq>(all: &[T], current: T, delta: i32) -> T {
    let index = all.iter().position(|v| *v == current).unwrap_or(0) as i32;
    all[(index + delta).clamp(0, all.len() as i32 - 1) as usize]
}

/// How much the colony may legislate for itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LegislativeAutonomy {
    /// Home statutes apply unchanged.
    None,
    /// A local council may petition only.
    Advisory,
    /// An elected assembly legislates local matters.
    Assembly,
    /// Full self-government except the charter itself.
    SelfGoverning,
}

impl LegislativeAutonomy {
    /// Every level, from least to most autonomy.
    pub const ALL: [Self; 4] = [
        Self::None,
        Self::Advisory,
        Self::Assembly,
        Self::SelfGoverning,
    ];

    /// Numeric level 0..=3.
    pub fn level(self) -> u8 {
        self as u8
    }

    fn rigidity(self) -> f64 {
        1.0 - f64::from(self.level()) / 3.0
    }
}

/// What the governor may do without consulting home.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmergencyPowers {
    /// Must ask home first, even for emergencies.
    Narrow,
    /// Life-support and defence emergencies only.
    Standard,
    /// Any emergency the governor declares.
    Broad,
}

impl EmergencyPowers {
    /// Every option, narrow to broad.
    pub const ALL: [Self; 3] = [Self::Narrow, Self::Standard, Self::Broad];

    fn rigidity(self) -> f64 {
        match self {
            Self::Narrow => 1.0,
            Self::Standard => 0.5,
            Self::Broad => 0.0,
        }
    }
}

/// Who may change the charter and how.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmendmentRule {
    /// Home amends by decree (arrives late, applies at once).
    HomeDecree,
    /// Both sides must consent.
    JointConsent,
    /// Changes only at the decadal review, on colonial petition.
    DecadalReview,
}

impl AmendmentRule {
    /// Every rule, most top-down first.
    pub const ALL: [Self; 3] = [Self::HomeDecree, Self::JointConsent, Self::DecadalReview];

    fn rigidity(self) -> f64 {
        match self {
            Self::HomeDecree => 1.0,
            Self::JointConsent => 0.5,
            Self::DecadalReview => 0.2,
        }
    }
}

/// Succession clause: how the governor is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GovernorSelection {
    /// Home appoints (and recalls).
    HomeAppointed,
    /// Colony elects, home confirms.
    ElectedConfirmed,
    /// Colony elects.
    ElectedLocally,
}

impl GovernorSelection {
    /// Every option, most home-controlled first.
    pub const ALL: [Self; 3] = [
        Self::HomeAppointed,
        Self::ElectedConfirmed,
        Self::ElectedLocally,
    ];

    fn rigidity(self) -> f64 {
        match self {
            Self::HomeAppointed => 1.0,
            Self::ElectedConfirmed => 0.4,
            Self::ElectedLocally => 0.0,
        }
    }
}

/// Secession clause.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitClause {
    /// Independence is revolt.
    NoExit,
    /// Independence by agreement with buy-out.
    NegotiatedExit,
    /// The colony may leave on notice.
    FreeExit,
}

impl ExitClause {
    /// Every option, most binding first.
    pub const ALL: [Self; 3] = [Self::NoExit, Self::NegotiatedExit, Self::FreeExit];

    fn rigidity(self) -> f64 {
        match self {
            Self::NoExit => 1.0,
            Self::NegotiatedExit => 0.4,
            Self::FreeExit => 0.0,
        }
    }

    /// Autonomy demand above which sustained pressure ends in independence.
    pub fn secession_threshold(self) -> f64 {
        match self {
            Self::NoExit => 0.70,
            Self::NegotiatedExit => 0.65,
            Self::FreeExit => 0.60,
        }
    }
}

/// Which exchange protocol the colony may use for trade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TradeProtocol {
    /// Home-only staple trade.
    HomeMonopoly,
    /// Third-party trade by licence.
    Licensed,
    /// Open ledger trade with anyone.
    OpenLedger,
}

impl TradeProtocol {
    /// Every option, most closed first.
    pub const ALL: [Self; 3] = [Self::HomeMonopoly, Self::Licensed, Self::OpenLedger];

    /// Share of cultural/economic exchange the protocol allows, in [0, 1].
    pub fn openness(self) -> f64 {
        match self {
            Self::HomeMonopoly => 0.1,
            Self::Licensed => 0.5,
            Self::OpenLedger => 1.0,
        }
    }

    /// Grievance added by the protocol itself (monopoly prices are resented).
    pub fn grievance(self) -> f64 {
        match self {
            Self::HomeMonopoly => 0.05,
            Self::Licensed => 0.02,
            Self::OpenLedger => 0.0,
        }
    }
}

/// An editable row of the charter editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClauseRow {
    /// Remittance share.
    Remittance,
    /// Legislative autonomy.
    Legislature,
    /// Governor emergency powers.
    Emergency,
    /// Amendment rule.
    Amendment,
    /// Governor succession.
    Governor,
    /// Secession clause.
    Exit,
    /// Trade protocol.
    Trade,
}

impl ClauseRow {
    /// Rows in editor order.
    pub const ALL: [Self; 7] = [
        Self::Remittance,
        Self::Legislature,
        Self::Emergency,
        Self::Amendment,
        Self::Governor,
        Self::Exit,
        Self::Trade,
    ];
}

/// Maximum remittance share in percent.
pub const MAX_REMITTANCE_PERCENT: u8 = 40;

/// Weighted contributions of each clause to charter rigidity (sums to `total`).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct RigidityBreakdown {
    /// Legislative autonomy contribution.
    pub legislature: f64,
    /// Emergency powers contribution.
    pub emergency: f64,
    /// Amendment rule contribution.
    pub amendment: f64,
    /// Succession contribution.
    pub governor: f64,
    /// Exit clause contribution.
    pub exit: f64,
}

impl RigidityBreakdown {
    /// Total rigidity in [0, 1].
    pub fn total(&self) -> f64 {
        self.legislature + self.emergency + self.amendment + self.governor + self.exit
    }
}

/// The charter written before founding; the colony's working copy may later be amended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Charter {
    /// Share of local output remitted to home, percent in steps of 5.
    pub remittance_percent: u8,
    /// Local legislative autonomy.
    pub legislature: LegislativeAutonomy,
    /// Governor emergency powers.
    pub emergency: EmergencyPowers,
    /// Amendment rule.
    pub amendment: AmendmentRule,
    /// Governor succession.
    pub governor: GovernorSelection,
    /// Secession clause.
    pub exit: ExitClause,
    /// Trade protocol.
    pub trade: TradeProtocol,
}

impl Default for Charter {
    fn default() -> Self {
        Self {
            remittance_percent: 10,
            legislature: LegislativeAutonomy::Advisory,
            emergency: EmergencyPowers::Standard,
            amendment: AmendmentRule::JointConsent,
            governor: GovernorSelection::ElectedConfirmed,
            exit: ExitClause::NegotiatedExit,
            trade: TradeProtocol::Licensed,
        }
    }
}

impl Charter {
    /// A maximally top-down charter (imperial model).
    pub fn rigid() -> Self {
        Self {
            remittance_percent: 20,
            legislature: LegislativeAutonomy::None,
            emergency: EmergencyPowers::Narrow,
            amendment: AmendmentRule::HomeDecree,
            governor: GovernorSelection::HomeAppointed,
            exit: ExitClause::NoExit,
            trade: TradeProtocol::HomeMonopoly,
        }
    }

    /// A devolved charter (self-government as safety valve).
    pub fn flexible() -> Self {
        Self {
            remittance_percent: 10,
            legislature: LegislativeAutonomy::SelfGoverning,
            emergency: EmergencyPowers::Broad,
            amendment: AmendmentRule::DecadalReview,
            governor: GovernorSelection::ElectedLocally,
            exit: ExitClause::NegotiatedExit,
            trade: TradeProtocol::OpenLedger,
        }
    }

    /// Changes one clause by `delta` steps (clamped).
    pub fn adjust(&mut self, row: ClauseRow, delta: i32) {
        match row {
            ClauseRow::Remittance => {
                let steps = i32::from(self.remittance_percent / 5) + delta;
                let max_steps = i32::from(MAX_REMITTANCE_PERCENT / 5);
                self.remittance_percent = (steps.clamp(0, max_steps) * 5) as u8;
            }
            ClauseRow::Legislature => {
                self.legislature = step_clamped(&LegislativeAutonomy::ALL, self.legislature, delta)
            }
            ClauseRow::Emergency => {
                self.emergency = step_clamped(&EmergencyPowers::ALL, self.emergency, delta)
            }
            ClauseRow::Amendment => {
                self.amendment = step_clamped(&AmendmentRule::ALL, self.amendment, delta)
            }
            ClauseRow::Governor => {
                self.governor = step_clamped(&GovernorSelection::ALL, self.governor, delta)
            }
            ClauseRow::Exit => self.exit = step_clamped(&ExitClause::ALL, self.exit, delta),
            ClauseRow::Trade => self.trade = step_clamped(&TradeProtocol::ALL, self.trade, delta),
        }
    }

    /// Rigidity of the charter: how little the colony can adapt locally, with per-clause weights.
    pub fn rigidity_breakdown(&self) -> RigidityBreakdown {
        RigidityBreakdown {
            legislature: 0.30 * self.legislature.rigidity(),
            emergency: 0.20 * self.emergency.rigidity(),
            amendment: 0.20 * self.amendment.rigidity(),
            governor: 0.15 * self.governor.rigidity(),
            exit: 0.15 * self.exit.rigidity(),
        }
    }

    /// Total rigidity in [0, 1].
    pub fn rigidity(&self) -> f64 {
        self.rigidity_breakdown().total()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rigid_charter_is_more_rigid_than_flexible() {
        assert!((Charter::rigid().rigidity() - 1.0).abs() < 1e-9);
        assert!(Charter::flexible().rigidity() < 0.15);
        assert!(Charter::default().rigidity() > Charter::flexible().rigidity());
    }

    #[test]
    fn adjust_clamps_at_both_ends() {
        let mut charter = Charter::default();
        charter.adjust(ClauseRow::Remittance, 100);
        assert_eq!(charter.remittance_percent, MAX_REMITTANCE_PERCENT);
        charter.adjust(ClauseRow::Remittance, -100);
        assert_eq!(charter.remittance_percent, 0);
        charter.adjust(ClauseRow::Legislature, 10);
        assert_eq!(charter.legislature, LegislativeAutonomy::SelfGoverning);
        charter.adjust(ClauseRow::Legislature, -10);
        assert_eq!(charter.legislature, LegislativeAutonomy::None);
    }
}
