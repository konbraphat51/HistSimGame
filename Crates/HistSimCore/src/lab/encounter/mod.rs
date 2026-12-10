//! Encounter lab model: pick any two systems of the atlas, see how they can exchange, build gateways, and run decades of a channel.
//!
//! Prototypes StagesAndSystems.md §3 (capability bands), §8.1–8.3 (valuation classes, class matrix, added protocols) and
//! InterRegimeExchange.md §4–5 (protocol parameters, contamination formula); independent of `world::World`.

mod archetypes;
mod matrix;
mod protocols;
mod text;

#[cfg(test)]
mod tests;

pub use archetypes::{ALLOC_PARTS, ARCHETYPE_COUNT, Archetype, ArchetypeSpec, alloc_part_name};
pub use matrix::{Drivers, Failure, MatrixCell, lookup as lookup_cell};
pub use protocols::{
    Access, GatewayKind, GatewaySpec, Medium, PROTOCOL_COUNT, Protocol, ProtocolSpec,
};
pub use text::{BAND_MAX, CLASS_COUNT, Class, Text, band_text};

use crate::rng::{RngSplitMix, hash_signed};

/// Number of sides in an encounter.
pub const SIDES: usize = 2;
/// Economy size multiplier per capability band (a C5 economy dwarfs a C1 one).
const SIZE_BASE: f64 = 2.5;
/// Yearly failure hazard when all drivers are at their maximum.
const HAZARD_MAX: f64 = 0.12;
/// Channel volume relative to the domestic economy at which the volume driver saturates.
const VOLUME_REFERENCE: f64 = 0.30;
/// Volume factor of a default protocol run without its gateway ("always works at low volume", StagesAndSystems.md §8.2).
const MAKESHIFT_FACTOR: f64 = 0.5;
/// Volume factor when the cell's upgrading gateway is built.
const UPGRADE_FACTOR: f64 = 1.4;
/// Treasury each side starts with.
const FISCAL_START: f64 = 0.5;
/// Yearly treasury regeneration.
const FISCAL_REGEN: f64 = 0.03;
/// Treasury gained per unit of trade gain.
const GAIN_TO_FISCAL: f64 = 0.5;
/// Treasury moved per year from victim to actor of a hostile protocol.
const HOSTILE_TRANSFER: f64 = 0.03;
/// Dependency growth per unit of volume ratio (Hirschman, 1945).
const DEPENDENCY_GAIN: f64 = 0.10;
/// Yearly dependency decay.
const DEPENDENCY_DECAY: f64 = 0.05;
/// Yearly trust gain at zero imbalance.
const TRUST_FAIRNESS: f64 = 0.02;
/// Yearly trust loss at full imbalance.
const TRUST_IMBALANCE: f64 = 0.05;
/// Ceiling reduction per band of gap between the sides.
const TRUST_CEILING_PER_BAND: f64 = 0.04;
/// Ceiling reduction when the valuation classes differ.
const TRUST_CEILING_UNLIKE: f64 = 0.10;
/// Yearly trust decay without a channel.
const TRUST_IDLE_DECAY: f64 = 0.01;
/// Base yearly gain of Knowledge of Partner while a channel runs.
const KNOWLEDGE_BASE: f64 = 0.03;
/// Additional gain per unit of protocol leakage.
const KNOWLEDGE_LEAK: f64 = 0.05;
/// Yearly Knowledge of Partner decay without a channel.
const KNOWLEDGE_IDLE_DECAY: f64 = 0.01;
/// Share of its trust requirement that the pair's default protocol needs.
const DEFAULT_TRUST_SHARE: f64 = 0.5;
/// Share of the minimum trust below which a running channel lapses.
const LAPSE_FRACTION: f64 = 0.6;
/// Allocation drift (total variation) that triggers a log milestone.
const MILESTONE_STEP: f64 = 0.10;
/// Dependency level that triggers a log entry.
const DEPENDENCY_ALERT: f64 = 0.5;

/// Why a protocol cannot be opened right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Availability {
    /// Everything is in place.
    Open,
    /// The pair's default protocol without its gateway: runs at reduced volume and without quarantine.
    Makeshift,
    /// The pair is not designed (X × X has no player locus).
    NotDesigned,
    /// Neither side reaches the protocol's minimum capability band.
    NeedsBand {
        /// The stronger side, which would have to run it.
        side: usize,
        /// Required band.
        band: u8,
    },
    /// A side cannot speak the protocol at all.
    NoAccess {
        /// The side that cannot.
        side: usize,
    },
    /// A side must build a gateway first.
    NeedsGateway {
        /// The side that lacks it.
        side: usize,
        /// The gateway to build.
        gateway: GatewayKind,
    },
    /// The acting side needs a band lead.
    NeedsLead,
    /// Mutual trust is below the requirement.
    TrustTooLow {
        /// Required trust.
        need: f64,
        /// Current trust.
        have: f64,
    },
}

impl Availability {
    /// True if a channel can be opened.
    pub fn can_open(self) -> bool {
        matches!(self, Availability::Open | Availability::Makeshift)
    }
}

/// Why a gateway could not be built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BuildError {
    /// Nothing is missing for the selected protocol.
    NothingToBuild,
    /// A side's treasury cannot pay.
    Short {
        /// The side that cannot pay.
        side: usize,
        /// Treasury it would need.
        need: f64,
    },
}

/// A gateway that `build_gateway` just built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BuiltGateway {
    /// The side that owns it, or `None` for the pair's shared upgrading gateway.
    pub side: Option<usize>,
    /// Which institution.
    pub kind: GatewayKind,
}

/// One side of the encounter.
#[derive(Clone, Debug)]
pub struct Side {
    /// The system.
    pub archetype: Archetype,
    /// Capability band (within the archetype's range).
    pub band: u8,
    /// Current allocation mix (reciprocity, redistribution, market).
    pub alloc: [f64; ALLOC_PARTS],
    /// Allocation mix at the start of the encounter.
    pub alloc_start: [f64; ALLOC_PARTS],
    /// Treasury in [0, 1]; pays for gateways, drained by failures.
    pub fiscal: f64,
    /// Dependency on the channel in [0, 1].
    pub dependency: f64,
    /// Gateways built by this side.
    pub gateways: Vec<GatewayKind>,
    /// Market share of the allocation, one entry per year (including year 0).
    pub market_history: Vec<f64>,
    milestone: u32,
    alerted: bool,
}

impl Side {
    fn new(archetype: Archetype) -> Self {
        let spec = archetype.spec();
        Self {
            archetype,
            band: spec.band_default,
            alloc: spec.alloc,
            alloc_start: spec.alloc,
            fiscal: FISCAL_START,
            dependency: 0.0,
            gateways: Vec::new(),
            market_history: vec![spec.alloc[2]],
            milestone: 0,
            alerted: false,
        }
    }

    /// Total variation distance of the allocation from its start.
    pub fn drift(&self) -> f64 {
        0.5 * self
            .alloc
            .iter()
            .zip(&self.alloc_start)
            .map(|(a, b)| (a - b).abs())
            .sum::<f64>()
    }

    /// Relative size of the economy at the current band.
    pub fn size(&self) -> f64 {
        SIZE_BASE.powi(i32::from(self.band))
    }
}

/// An open channel: protocol and partner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Channel {
    /// The protocol in use.
    pub protocol: Protocol,
    /// Years it has run.
    pub years: u32,
    /// Years left of a suspension after a failure.
    pub suspended: u32,
}

/// Volume of a channel and the factors it is made of.
#[derive(Clone, Copy, Debug)]
pub struct Flow {
    /// Protocol volume cap (share of the smaller economy).
    pub cap: f64,
    /// Factor from mutual trust.
    pub trust_factor: f64,
    /// Factor from Knowledge of Partner.
    pub knowledge_factor: f64,
    /// Factor for a default protocol without its gateway.
    pub makeshift_factor: f64,
    /// Factor for the upgrading gateway.
    pub upgrade_factor: f64,
    /// Resulting share of the smaller economy.
    pub share: f64,
    /// Absolute volume (in units of the smallest economy).
    pub volume: f64,
    /// `V / V_domestic` of each side.
    pub ratio: [f64; SIDES],
    /// Quarantine `q` against contamination of each side.
    pub quarantine: [f64; SIDES],
}

/// Yearly hazard of the pair's characteristic failure and its parts.
#[derive(Clone, Copy, Debug)]
pub struct Hazard {
    /// Part from trade volume.
    pub volume_term: f64,
    /// Part from imbalance and dependency.
    pub imbalance_term: f64,
    /// Part from lost trust.
    pub distrust_term: f64,
    /// Total yearly probability.
    pub rate: f64,
}

/// Parts of the yearly trust change.
#[derive(Clone, Copy, Debug, Default)]
pub struct TrustParts {
    /// From the protocol itself (gifts build, coercion destroys).
    pub protocol: f64,
    /// From mutual gain with low imbalance.
    pub fairness: f64,
    /// From imbalance.
    pub imbalance: f64,
}

impl TrustParts {
    /// Total change.
    pub fn total(&self) -> f64 {
        self.protocol + self.fairness + self.imbalance
    }
}

/// Numbers of the last simulated year, for the "why" panel.
#[derive(Clone, Copy, Debug, Default)]
pub struct YearReport {
    /// Protocol that ran, if any.
    pub protocol: Option<Protocol>,
    /// True if it ran without its gateway.
    pub makeshift: bool,
    /// True if the channel was suspended after a failure.
    pub suspended: bool,
    /// Volume breakdown.
    pub flow: Option<Flow>,
    /// Trade gain per side (negative for the victim of a hostile protocol).
    pub gain: [f64; SIDES],
    /// Allocation change per side and component.
    pub contamination: [[f64; ALLOC_PARTS]; SIDES],
    /// Trust change breakdown.
    pub trust: TrustParts,
    /// Imbalance after the year.
    pub imbalance: f64,
    /// Failure hazard at the end of the year.
    pub hazard: Option<Hazard>,
    /// True if the failure struck.
    pub failed: bool,
}

/// Why a channel lapsed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LapseReason {
    /// Trust fell below what the protocol needs.
    Trust,
    /// A side can no longer meet the protocol's access or band requirement.
    Access,
}

/// A logged event with its cause in the data.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// A channel was opened.
    Opened {
        /// Protocol.
        protocol: Protocol,
        /// True if without its gateway.
        makeshift: bool,
    },
    /// The player closed the channel.
    Closed {
        /// Protocol.
        protocol: Protocol,
    },
    /// The channel lapsed by itself.
    Lapsed {
        /// Protocol.
        protocol: Protocol,
        /// Why.
        reason: LapseReason,
    },
    /// A side built a gateway.
    GatewayBuilt {
        /// Side or shared.
        side: Option<usize>,
        /// Institution.
        kind: GatewayKind,
    },
    /// The characteristic failure struck.
    Failure {
        /// Name of the failure.
        name: Text,
        /// Hazard that rolled it.
        hazard: Hazard,
        /// The weaker side that bore the loss.
        weaker: usize,
    },
    /// A suspension ended.
    Resumed {
        /// Protocol.
        protocol: Protocol,
    },
    /// A side's allocation moved by another step toward the partner.
    Contaminated {
        /// The side.
        side: usize,
        /// Total drift since the start.
        drift: f64,
    },
    /// A side became strongly dependent.
    Dependent {
        /// The side.
        side: usize,
        /// Dependency level.
        level: f64,
    },
}

/// A log line.
#[derive(Clone, Copy, Debug)]
pub struct LogEntry {
    /// Year of the encounter.
    pub year: u32,
    /// What happened.
    pub event: Event,
}

/// Contamination of one allocation component (InterRegimeExchange.md §4):
/// `Δa = κ_p × (V / V_domestic) × (a_partner − a_self) × (1 − q_gateway)`.
pub fn contamination_delta(kappa: f64, volume_ratio: f64, gap: f64, quarantine: f64) -> f64 {
    kappa * volume_ratio * gap * (1.0 - quarantine)
}

/// The encounter of two systems.
#[derive(Clone, Debug)]
pub struct EncounterSim {
    seed: u64,
    rng: RngSplitMix,
    sides: [Side; SIDES],
    trust: f64,
    knowledge: f64,
    balance: f64,
    pair_gateway: bool,
    channel: Option<Channel>,
    year: u32,
    log: Vec<LogEntry>,
    report: YearReport,
}

impl EncounterSim {
    /// Starts with a band and a market-capitalist company-state, the first of the atlas's five encounters.
    pub fn new(seed: u64) -> Self {
        let mut sim = Self {
            seed,
            rng: RngSplitMix::new(seed),
            sides: [Side::new(Archetype::Band), Side::new(Archetype::Liberal)],
            trust: 0.0,
            knowledge: 0.0,
            balance: 0.0,
            pair_gateway: false,
            channel: None,
            year: 0,
            log: Vec::new(),
            report: YearReport::default(),
        };
        sim.restart();
        sim
    }

    /// Resets the pair state (not the sides) for a fresh encounter.
    fn restart(&mut self) {
        self.rng = RngSplitMix::new(self.seed);
        for s in &mut self.sides {
            let band = s.band;
            *s = Side::new(s.archetype);
            s.band = band;
        }
        self.trust = self.initial_trust();
        self.knowledge = 0.10;
        self.balance = 0.0;
        self.pair_gateway = false;
        self.channel = None;
        self.year = 0;
        self.log.clear();
        self.report = YearReport::default();
    }

    /// Mutual trust at first contact: higher between similar systems, lower across large band gaps.
    fn initial_trust(&self) -> f64 {
        let same = self.classes()[0] == self.classes()[1];
        (0.30 + if same { 0.20 } else { 0.0 } - 0.02 * self.band_gap()).clamp(0.08, 0.70)
    }

    /// Replaces one side's system and restarts the encounter.
    pub fn set_archetype(&mut self, side: usize, archetype: Archetype) {
        self.sides[side] = Side::new(archetype);
        self.restart();
    }

    /// Starts the same pair over: fresh allocations, gateways, trust and log.
    pub fn reset(&mut self) {
        self.restart();
    }

    /// Moves a side's band by `delta` inside its archetype's range.
    pub fn shift_band(&mut self, side: usize, delta: i8) {
        let spec = self.sides[side].archetype.spec();
        let band = i16::from(self.sides[side].band) + i16::from(delta);
        self.sides[side].band =
            band.clamp(i16::from(spec.band_min), i16::from(spec.band_max)) as u8;
    }

    /// The two sides.
    pub fn sides(&self) -> &[Side; SIDES] {
        &self.sides
    }

    /// One side.
    pub fn side(&self, side: usize) -> &Side {
        &self.sides[side]
    }

    /// Valuation classes of both sides.
    pub fn classes(&self) -> [Class; SIDES] {
        [
            self.sides[0].archetype.spec().class,
            self.sides[1].archetype.spec().class,
        ]
    }

    /// The class-matrix cell of the pair (symmetric), `None` for X × X.
    pub fn cell(&self) -> Option<&'static MatrixCell> {
        let [a, b] = self.classes();
        lookup_cell(a, b)
    }

    /// Mutual trust.
    pub fn trust(&self) -> f64 {
        self.trust
    }

    /// Knowledge of Partner.
    pub fn knowledge(&self) -> f64 {
        self.knowledge
    }

    /// Signed trade balance (ledger) in [-1, 1].
    pub fn balance(&self) -> f64 {
        self.balance
    }

    /// Elapsed years.
    pub fn year(&self) -> u32 {
        self.year
    }

    /// The open channel.
    pub fn channel(&self) -> Option<&Channel> {
        self.channel.as_ref()
    }

    /// True once the pair's upgrading gateway is built.
    pub fn has_pair_gateway(&self) -> bool {
        self.pair_gateway
    }

    /// The event log, oldest first.
    pub fn log(&self) -> &[LogEntry] {
        &self.log
    }

    /// Numbers of the last year.
    pub fn report(&self) -> &YearReport {
        &self.report
    }

    /// Band difference between the sides.
    fn band_gap(&self) -> f64 {
        f64::from(self.sides[0].band.abs_diff(self.sides[1].band))
    }

    /// How well the two sides complement each other: unlike classes and uneven bands trade more profitably.
    fn complementarity(&self) -> f64 {
        let unlike = if self.classes()[0] != self.classes()[1] {
            0.10
        } else {
            0.0
        };
        (0.45 + 0.08 * self.band_gap().min(5.0) + unlike).min(1.0)
    }

    /// Index of the side with the lower band (ties: the more dependent one).
    fn weaker(&self) -> usize {
        let [a, b] = &self.sides;
        match a.band.cmp(&b.band) {
            std::cmp::Ordering::Less => 0,
            std::cmp::Ordering::Greater => 1,
            std::cmp::Ordering::Equal => usize::from(b.dependency > a.dependency),
        }
    }

    /// How `side` stands with respect to `protocol`, before pair-level rules.
    fn side_check(&self, side: usize, protocol: Protocol) -> SideCheck {
        let s = &self.sides[side];
        match s.archetype.access(protocol) {
            Access::Native => SideCheck::Ready,
            Access::Unavailable => SideCheck::NoAccess,
            Access::Gateway(g) if s.gateways.contains(&g) => SideCheck::Ready,
            Access::Gateway(g) => SideCheck::Gateway(g),
        }
    }

    /// The first thing that blocks the protocol, or `None` if all required sides are ready.
    fn blocking(&self, protocol: Protocol) -> Option<(usize, SideCheck)> {
        let checks = [self.side_check(0, protocol), self.side_check(1, protocol)];
        if protocol.spec().unilateral && checks.contains(&SideCheck::Ready) {
            return None;
        }
        let rank = |c: &SideCheck| match c {
            SideCheck::NoAccess => 0,
            SideCheck::Gateway(_) => 1,
            SideCheck::Ready => 2,
        };
        (0..SIDES)
            .map(|i| (i, checks[i]))
            .filter(|(_, c)| *c != SideCheck::Ready)
            .min_by_key(|(_, c)| rank(c))
    }

    /// Availability ignoring trust: open, makeshift or the blocking reason.
    fn access_state(&self, protocol: Protocol) -> Availability {
        let Some(cell) = self.cell() else {
            return Availability::NotDesigned;
        };
        let default = protocol == cell.default;
        // Someone must be able to run the institution: the stronger side has to reach the band.
        let host = usize::from(self.sides[1].band > self.sides[0].band);
        let min_band = protocol.spec().min_band;
        if self.sides[host].band < min_band {
            return Availability::NeedsBand {
                side: host,
                band: min_band,
            };
        }
        let mut makeshift = false;
        match self.blocking(protocol) {
            None => {}
            Some((side, SideCheck::NoAccess)) if !default => {
                return Availability::NoAccess { side };
            }
            Some((side, SideCheck::Gateway(gateway))) if !default => {
                return Availability::NeedsGateway { side, gateway };
            }
            Some(_) => makeshift = true,
        }
        if protocol.spec().needs_lead && self.sides[0].band == self.sides[1].band {
            return Availability::NeedsLead;
        }
        if makeshift {
            Availability::Makeshift
        } else {
            Availability::Open
        }
    }

    /// Highest trust the pair can reach: it falls with the band gap and with unlike valuation classes.
    pub fn trust_ceiling(&self) -> f64 {
        let unlike = if self.classes()[0] != self.classes()[1] {
            TRUST_CEILING_UNLIKE
        } else {
            0.0
        };
        (1.0 - TRUST_CEILING_PER_BAND * self.band_gap() - unlike).clamp(0.2, 1.0)
    }

    /// Trust a protocol needs; the pair's default protocol needs only half ("always works at low volume").
    pub fn trust_need(&self, protocol: Protocol) -> f64 {
        let need = protocol.spec().trust_min;
        if self.cell().is_some_and(|c| c.default == protocol) {
            need * DEFAULT_TRUST_SHARE
        } else {
            need
        }
    }

    /// Availability of a protocol for the current pair, including the trust requirement.
    pub fn availability(&self, protocol: Protocol) -> Availability {
        let state = self.access_state(protocol);
        let need = self.trust_need(protocol);
        if state.can_open() && self.trust < need {
            return Availability::TrustTooLow {
                need,
                have: self.trust,
            };
        }
        state
    }

    /// Volume of `protocol` for the current state.
    pub fn flow(&self, protocol: Protocol) -> Flow {
        let spec = protocol.spec();
        let makeshift = self.access_state(protocol) == Availability::Makeshift;
        let upgraded = self.pair_gateway && self.cell().is_some_and(|c| c.default == protocol);
        let makeshift_factor = if makeshift { MAKESHIFT_FACTOR } else { 1.0 };
        let upgrade_factor = if upgraded { UPGRADE_FACTOR } else { 1.0 };
        let trust_factor = 0.3 + 0.7 * self.trust;
        let knowledge_factor = 0.6 + 0.4 * self.knowledge;
        let share =
            spec.volume * trust_factor * knowledge_factor * makeshift_factor * upgrade_factor;
        let volume = share * self.sides[0].size().min(self.sides[1].size());
        let mut ratio = [0.0; SIDES];
        let mut quarantine = [0.0; SIDES];
        for i in 0..SIDES {
            ratio[i] = volume / self.sides[i].size();
            quarantine[i] = self.quarantine_of(i, protocol, makeshift, upgraded);
        }
        Flow {
            cap: spec.volume,
            trust_factor,
            knowledge_factor,
            makeshift_factor,
            upgrade_factor,
            share,
            volume,
            ratio,
            quarantine,
        }
    }

    /// Combined quarantine of the protocol, the side's gateway and the pair gateway.
    fn quarantine_of(
        &self,
        side: usize,
        protocol: Protocol,
        makeshift: bool,
        upgraded: bool,
    ) -> f64 {
        let own = match self.sides[side].archetype.access(protocol) {
            Access::Gateway(g) if !makeshift && self.sides[side].gateways.contains(&g) => {
                g.spec().quarantine
            }
            _ => 0.0,
        };
        let pair = match (upgraded, self.cell().and_then(|c| c.gateway)) {
            (true, Some(g)) => g.spec().quarantine,
            _ => 0.0,
        };
        1.0 - (1.0 - protocol.spec().quarantine) * (1.0 - own) * (1.0 - pair)
    }

    /// Imbalance of dependency and trade balance in [0, 1].
    pub fn imbalance(&self) -> f64 {
        let gap = (self.sides[0].dependency - self.sides[1].dependency).abs();
        (gap + 0.8 * self.balance.abs()).min(1.0)
    }

    /// Yearly hazard of the pair's characteristic failure for a channel with this flow.
    pub fn hazard(&self, flow: &Flow) -> Option<Hazard> {
        let weights = self.cell()?.failure.drivers;
        let volume = (flow.ratio[0].max(flow.ratio[1]) / VOLUME_REFERENCE).min(1.0);
        let volume_term = HAZARD_MAX * weights.volume * volume;
        let imbalance_term = HAZARD_MAX * weights.imbalance * self.imbalance();
        let distrust_term = HAZARD_MAX * weights.distrust * (1.0 - self.trust).powi(2);
        Some(Hazard {
            volume_term,
            imbalance_term,
            distrust_term,
            rate: volume_term + imbalance_term + distrust_term,
        })
    }

    /// Hazard if `protocol` were running now, or `None` when it cannot run.
    pub fn hazard_of(&self, protocol: Protocol) -> Option<Hazard> {
        if !self.access_state(protocol).can_open() {
            return None;
        }
        self.hazard(&self.flow(protocol))
    }

    /// The partner's gain as the player sees it: the true value plus noise that shrinks with Knowledge of Partner.
    pub fn estimated_gain(&self, side: usize) -> (f64, f64) {
        let sigma = 0.5 * (1.0 - self.knowledge);
        let key = self.seed ^ (u64::from(self.year) << 8) ^ side as u64;
        let truth = self.report.gain[side];
        (
            truth + sigma * hash_signed(key) * truth.abs().max(0.01),
            sigma,
        )
    }

    /// Builds the gateways the selected protocol lacks; if none, the pair's upgrading gateway of the default protocol.
    pub fn build_gateway(&mut self, protocol: Protocol) -> Result<Vec<BuiltGateway>, BuildError> {
        let mut plan: Vec<PlannedGateway> = Vec::new();
        for side in 0..SIDES {
            if let SideCheck::Gateway(kind) = self.side_check(side, protocol) {
                let ready_elsewhere =
                    protocol.spec().unilateral && self.blocking(protocol).is_none();
                if !ready_elsewhere {
                    plan.push((Some(side), kind, kind.spec().cost));
                }
            }
        }
        if plan.is_empty() {
            let cell = self.cell().ok_or(BuildError::NothingToBuild)?;
            match cell.gateway {
                Some(kind) if protocol == cell.default && !self.pair_gateway => {
                    let half = kind.spec().cost / 2.0;
                    plan.push((None, kind, half));
                }
                _ => return Err(BuildError::NothingToBuild),
            }
        }
        for side in 0..SIDES {
            let need: f64 = plan
                .iter()
                .map(|(s, _, cost)| match s {
                    Some(owner) if *owner == side => *cost,
                    None => *cost,
                    _ => 0.0,
                })
                .sum();
            if self.sides[side].fiscal + 1e-9 < need {
                return Err(BuildError::Short { side, need });
            }
        }
        let mut built = Vec::new();
        for (owner, kind, cost) in plan {
            match owner {
                Some(side) => {
                    self.sides[side].fiscal -= cost;
                    self.sides[side].gateways.push(kind);
                }
                None => {
                    for s in &mut self.sides {
                        s.fiscal -= cost;
                    }
                    self.pair_gateway = true;
                }
            }
            self.log.push(LogEntry {
                year: self.year,
                event: Event::GatewayBuilt { side: owner, kind },
            });
            built.push(BuiltGateway { side: owner, kind });
        }
        Ok(built)
    }

    /// Opens a channel with `protocol`, replacing any running one.
    pub fn open_channel(&mut self, protocol: Protocol) -> Result<(), Availability> {
        let state = self.availability(protocol);
        if !state.can_open() {
            return Err(state);
        }
        self.channel = Some(Channel {
            protocol,
            years: 0,
            suspended: 0,
        });
        self.log.push(LogEntry {
            year: self.year,
            event: Event::Opened {
                protocol,
                makeshift: state == Availability::Makeshift,
            },
        });
        Ok(())
    }

    /// Closes the channel; returns false if none was open.
    pub fn close_channel(&mut self) -> bool {
        let Some(channel) = self.channel.take() else {
            return false;
        };
        self.log.push(LogEntry {
            year: self.year,
            event: Event::Closed {
                protocol: channel.protocol,
            },
        });
        true
    }

    /// Simulates `years` years.
    pub fn step_years(&mut self, years: u32) {
        for _ in 0..years {
            self.step_year();
        }
    }

    /// Simulates one year.
    pub fn step_year(&mut self) {
        self.year += 1;
        let mut report = YearReport::default();
        match self.channel {
            None => self.idle_year(),
            Some(c) if c.suspended > 0 => self.suspended_year(c.protocol, &mut report),
            Some(c) => self.active_year(c.protocol, &mut report),
        }
        for s in &mut self.sides {
            s.market_history.push(s.alloc[2]);
        }
        report.imbalance = self.imbalance();
        self.report = report;
    }

    fn idle_year(&mut self) {
        self.trust = (self.trust - TRUST_IDLE_DECAY).max(0.0);
        self.knowledge = (self.knowledge - KNOWLEDGE_IDLE_DECAY).max(0.0);
        self.regenerate();
        self.relax_dependency(None);
    }

    fn suspended_year(&mut self, protocol: Protocol, report: &mut YearReport) {
        report.protocol = Some(protocol);
        report.suspended = true;
        self.trust = (self.trust + 0.01).min(1.0);
        self.regenerate();
        self.relax_dependency(None);
        if let Some(c) = &mut self.channel {
            c.suspended -= 1;
            if c.suspended == 0 {
                self.log.push(LogEntry {
                    year: self.year,
                    event: Event::Resumed { protocol },
                });
            }
        }
    }

    fn regenerate(&mut self) {
        for s in &mut self.sides {
            s.fiscal = (s.fiscal + FISCAL_REGEN).min(1.0);
        }
    }

    fn relax_dependency(&mut self, ratio: Option<[f64; SIDES]>) {
        for (i, s) in self.sides.iter_mut().enumerate() {
            let inflow = ratio.map_or(0.0, |r| DEPENDENCY_GAIN * r[i]);
            s.dependency =
                (s.dependency + inflow - DEPENDENCY_DECAY * s.dependency).clamp(0.0, 1.0);
        }
    }

    fn active_year(&mut self, protocol: Protocol, report: &mut YearReport) {
        let state = self.access_state(protocol);
        if !state.can_open() {
            self.lapse(protocol, LapseReason::Access);
            self.idle_year();
            return;
        }
        let spec = protocol.spec();
        let flow = self.flow(protocol);
        report.protocol = Some(protocol);
        report.makeshift = state == Availability::Makeshift;
        report.flow = Some(flow);

        self.apply_contamination(spec.kappa, &flow, report);
        self.apply_gains(spec, &flow, report);
        self.relax_dependency(Some(flow.ratio));
        self.update_balance(spec);
        self.update_trust(spec, report);
        let leak = KNOWLEDGE_BASE + KNOWLEDGE_LEAK * spec.leakage;
        self.knowledge += leak * (1.0 - self.knowledge);
        if let Some(c) = &mut self.channel {
            c.years += 1;
        }
        self.record_milestones();

        if self.trust < self.trust_need(protocol) * LAPSE_FRACTION {
            self.lapse(protocol, LapseReason::Trust);
            return;
        }
        let hazard = self.hazard(&flow);
        report.hazard = hazard;
        let roll = self.rng.next_f64();
        if let Some(h) = hazard.filter(|h| roll < h.rate) {
            self.fail(h);
            report.failed = true;
        }
    }

    fn lapse(&mut self, protocol: Protocol, reason: LapseReason) {
        self.channel = None;
        self.log.push(LogEntry {
            year: self.year,
            event: Event::Lapsed { protocol, reason },
        });
    }

    fn apply_contamination(&mut self, kappa: f64, flow: &Flow, report: &mut YearReport) {
        let before = [self.sides[0].alloc, self.sides[1].alloc];
        for i in 0..SIDES {
            let partner = before[1 - i];
            let moved: [f64; ALLOC_PARTS] = std::array::from_fn(|part| {
                contamination_delta(
                    kappa,
                    flow.ratio[i],
                    partner[part] - before[i][part],
                    flow.quarantine[i],
                )
            });
            let next: [f64; ALLOC_PARTS] =
                std::array::from_fn(|part| (before[i][part] + moved[part]).max(0.0));
            let total: f64 = next.iter().sum();
            self.sides[i].alloc = next.map(|value| value / total);
            report.contamination[i] = moved;
        }
    }

    fn apply_gains(&mut self, spec: &ProtocolSpec, flow: &Flow, report: &mut YearReport) {
        let compl = self.complementarity();
        let weaker = self.weaker();
        for i in 0..SIDES {
            let gain = flow.ratio[i] * (1.0 - spec.friction) * compl;
            if spec.hostile {
                let sign = if i == weaker { -1.0 } else { 1.0 };
                report.gain[i] = sign * HOSTILE_TRANSFER;
            } else {
                report.gain[i] = gain;
            }
            let fiscal_change = if spec.hostile {
                report.gain[i]
            } else {
                GAIN_TO_FISCAL * gain
            };
            self.sides[i].fiscal =
                (self.sides[i].fiscal + fiscal_change + FISCAL_REGEN).clamp(0.0, 1.0);
        }
    }

    fn update_balance(&mut self, spec: &ProtocolSpec) {
        let ledger = spec.balance_memory >= 0.9;
        let noise = if ledger { 0.20 } else { 0.10 };
        let lead = if ledger {
            0.003 * (f64::from(self.sides[0].band) - f64::from(self.sides[1].band)).clamp(-4.0, 4.0)
        } else {
            0.0
        };
        let shock = self.rng.next_f64() - 0.5;
        self.balance = (self.balance * spec.balance_memory + noise * shock + lead).clamp(-1.0, 1.0);
    }

    fn update_trust(&mut self, spec: &ProtocolSpec, report: &mut YearReport) {
        let imbalance = self.imbalance();
        let parts = TrustParts {
            protocol: spec.trust_drift,
            fairness: if spec.hostile {
                0.0
            } else {
                TRUST_FAIRNESS * (1.0 - imbalance)
            },
            imbalance: if spec.hostile {
                0.0
            } else {
                -TRUST_IMBALANCE * imbalance
            },
        };
        self.trust = (self.trust + parts.total()).clamp(0.0, self.trust_ceiling());
        report.trust = parts;
    }

    fn record_milestones(&mut self) {
        for i in 0..SIDES {
            let step = (self.sides[i].drift() / MILESTONE_STEP).floor() as u32;
            if step > self.sides[i].milestone {
                self.sides[i].milestone = step;
                let drift = self.sides[i].drift();
                self.log.push(LogEntry {
                    year: self.year,
                    event: Event::Contaminated { side: i, drift },
                });
            }
            if !self.sides[i].alerted && self.sides[i].dependency >= DEPENDENCY_ALERT {
                self.sides[i].alerted = true;
                let level = self.sides[i].dependency;
                self.log.push(LogEntry {
                    year: self.year,
                    event: Event::Dependent { side: i, level },
                });
            }
        }
    }

    fn fail(&mut self, hazard: Hazard) {
        let Some(cell) = self.cell() else { return };
        let failure = cell.failure;
        let weaker = self.weaker();
        self.trust = (self.trust - failure.trust_drop).max(0.0);
        self.sides[weaker].fiscal = (self.sides[weaker].fiscal - failure.weak_loss).max(0.0);
        if let Some(c) = &mut self.channel {
            c.suspended = failure.suspend_years;
        }
        self.log.push(LogEntry {
            year: self.year,
            event: Event::Failure {
                name: failure.name,
                hazard,
                weaker,
            },
        });
    }
}

/// A gateway to build: owner (`None` for the shared one), institution and cost per paying side.
type PlannedGateway = (Option<usize>, GatewayKind, f64);

/// How one side stands toward a protocol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SideCheck {
    Ready,
    NoAccess,
    Gateway(GatewayKind),
}
