//! Patronal regime scenario: access is handed to the loyal, not the able; clients defect in cascades when the patron's expected future shrinks.

use super::{ActionError, EventLog, LogLine, clamp01};
use crate::rng::RngSplitMix;

/// Number of clients.
pub const CLIENTS: usize = 8;
/// Seasons (years) in the scenario.
pub const SEASONS: u32 = 12;
/// Access points the patron can hand out each season (licences, contracts, court protection, airtime).
pub const ACCESS_BUDGET: u32 = 16;
/// Largest access a single client can hold.
pub const ACCESS_MAX: u32 = 5;
/// Rent a client expects per access point per season.
const RENT_PER_POINT: f64 = 0.8;
/// Rival offer to a client: base plus a premium for competence (able clients have better outside options).
const RIVAL_BASE: f64 = 0.7;
const RIVAL_COMPETENCE_PREMIUM: f64 = 0.6;
/// A client defects when loyalty (own expected rents / (own + rival's)) is under this, returns above the second value (hysteresis).
const DEFECT_BELOW: f64 = 0.5;
const RETURN_ABOVE: f64 = 0.6;
/// Share by which each defected client lowers the others' belief that the patron survives (Hale 2015: expectations are collective).
const CONTAGION: f64 = 0.6;
/// Survival belief lost per year of age over 60 (lame-duck dynamics).
const AGE_PENALTY: f64 = 0.02;
/// Survival belief lost per year left of the term when the term end is near (Hale 2015, Levitsky and Way 2010).
const LAME_DUCK_PENALTY: f64 = 0.07;
/// Seasons between elections.
pub const ELECTION_EVERY: u32 = 4;
/// Share of the vote that follows the poll; the rest follows client mobilization.
const VOTE_POLL_WEIGHT: f64 = 0.55;

/// A fixed description of one client.
#[derive(Clone, Copy, Debug)]
pub struct ClientSpec {
    /// English role.
    pub en: &'static str,
    /// Japanese role.
    pub ja: &'static str,
    /// Competence: how productively the client uses access.
    pub competence: f64,
    /// Votes the client can mobilize in an election.
    pub mobilization: f64,
}

/// The eight clients of the pyramid.
pub const CLIENT_SPECS: [ClientSpec; CLIENTS] = [
    ClientSpec {
        en: "Northern governor",
        ja: "北部州知事",
        competence: 0.55,
        mobilization: 2.0,
    },
    ClientSpec {
        en: "Southern governor",
        ja: "南部州知事",
        competence: 0.40,
        mobilization: 2.0,
    },
    ClientSpec {
        en: "Steel oligarch",
        ja: "鉄鋼オリガルヒ",
        competence: 0.85,
        mobilization: 1.0,
    },
    ClientSpec {
        en: "Security chief",
        ja: "治安機関の長",
        competence: 0.50,
        mobilization: 1.0,
    },
    ClientSpec {
        en: "Media owner",
        ja: "メディア所有者",
        competence: 0.60,
        mobilization: 1.5,
    },
    ClientSpec {
        en: "Chief judge",
        ja: "首席判事",
        competence: 0.35,
        mobilization: 0.5,
    },
    ClientSpec {
        en: "Customs chief",
        ja: "税関長",
        competence: 0.30,
        mobilization: 0.5,
    },
    ClientSpec {
        en: "Banker",
        ja: "銀行家",
        competence: 0.80,
        mobilization: 1.0,
    },
];

/// One client's state.
#[derive(Clone, Copy, Debug)]
pub struct Client {
    /// Access points held.
    pub access: u32,
    /// Loyalty in [0, 1]; below one half the client prefers the rival.
    pub loyalty: f64,
    /// True once the client has gone over to the rival.
    pub defected: bool,
}

/// How the scenario ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// Played all seasons in power.
    Survived,
    /// Lost an election.
    LostElection,
    /// Most clients defected.
    Abandoned,
}

/// State of the patronal-regime scenario.
pub struct PatronalSim {
    season: u32,
    age: u32,
    term_end: u32,
    poll: f64,
    growth: f64,
    economy: f64,
    clients: [Client; CLIENTS],
    ending: Option<Ending>,
    log: EventLog,
    rng: RngSplitMix,
}

/// Reasons for the clients' doubt about the patron's survival.
#[derive(Clone, Copy, Debug)]
pub struct BeliefCauses {
    /// Belief lost to the patron's age over 60.
    pub age: f64,
    /// Belief lost because the term end is near (lame duck).
    pub lame_duck: f64,
    /// Belief lost to a poll under 50 %.
    pub poll: f64,
    /// Multiplier from clients who already defected.
    pub contagion: f64,
}

/// Rent-expectation inputs of a client's loyalty, exposed for the breakdown on screen.
#[derive(Clone, Copy, Debug)]
pub struct LoyaltyBreakdown {
    /// Rents expected from the patron: access * rent * belief that the patron survives.
    pub from_patron: f64,
    /// Rents the strongest rival offers.
    pub from_rival: f64,
}

impl PatronalSim {
    /// Creates the scenario with two access points per client.
    pub fn new(seed: u64) -> Self {
        let clients = [Client {
            access: 2,
            loyalty: 0.6,
            defected: false,
        }; CLIENTS];
        let mut sim = Self {
            season: 1,
            age: 62,
            term_end: 11,
            poll: 0.55,
            growth: 0.0,
            economy: 100.0,
            clients,
            ending: None,
            log: EventLog::default(),
            rng: RngSplitMix::new(seed ^ 0x9A7B),
        };
        sim.log.push(
            "You sit atop eight clients. Every asset goes to someone loyal, not necessarily someone able.",
            "あなたは8人の庇護民の頂点に立つ。資産は有能な者ではなく忠実な者に渡る。",
        );
        sim.refresh_loyalty();
        sim
    }

    /// Current season, starting at 1.
    pub fn season(&self) -> u32 {
        self.season
    }
    /// Patron's age.
    pub fn age(&self) -> u32 {
        self.age
    }
    /// Season in which the patron's term ends.
    pub fn term_end(&self) -> u32 {
        self.term_end
    }
    /// Approval rating in [0, 1].
    pub fn poll(&self) -> f64 {
        self.poll
    }
    /// Growth of the last season.
    pub fn growth(&self) -> f64 {
        self.growth
    }
    /// Economy index (100 at the start).
    pub fn economy(&self) -> f64 {
        self.economy
    }
    /// The clients.
    pub fn clients(&self) -> &[Client; CLIENTS] {
        &self.clients
    }
    /// Event log with causes.
    pub fn log(&self) -> &EventLog {
        &self.log
    }
    /// How the scenario ended, if it has.
    pub fn ending(&self) -> Option<Ending> {
        self.ending
    }
    /// True when the scenario has ended.
    pub fn finished(&self) -> bool {
        self.ending.is_some() || self.season > SEASONS
    }
    /// True if an election is held at the end of this season.
    pub fn election_due(&self) -> bool {
        self.season.is_multiple_of(ELECTION_EVERY)
    }
    /// Number of clients who defected.
    pub fn defected_count(&self) -> usize {
        self.clients.iter().filter(|c| c.defected).count()
    }
    /// Unallocated access points.
    pub fn free_points(&self) -> u32 {
        ACCESS_BUDGET - self.clients.iter().map(|c| c.access).sum::<u32>()
    }

    /// Clients' belief that the patron is still in charge later, from age, term, poll and defections so far.
    pub fn survival_belief(&self) -> f64 {
        self.base_belief() * self.belief_causes().contagion
    }

    fn base_belief(&self) -> f64 {
        let c = self.belief_causes();
        clamp01(1.0 - c.age - c.lame_duck - c.poll)
    }

    /// Each reason the clients doubt that the patron lasts, as a loss of belief (contagion is a multiplier).
    pub fn belief_causes(&self) -> BeliefCauses {
        let left = self.term_end.saturating_sub(self.season).min(3);
        BeliefCauses {
            age: AGE_PENALTY * f64::from(self.age.saturating_sub(60)),
            lame_duck: LAME_DUCK_PENALTY * f64::from(3 - left),
            poll: 0.5 * (0.5 - self.poll).max(0.0),
            contagion: 1.0 - CONTAGION * self.defected_count() as f64 / CLIENTS as f64,
        }
    }

    /// Rents a client expects from the patron and from the strongest rival.
    pub fn breakdown(&self, index: usize) -> LoyaltyBreakdown {
        let rival_strength = 1.0 + 0.5 * (0.5 - self.poll);
        LoyaltyBreakdown {
            from_patron: f64::from(self.clients[index].access)
                * RENT_PER_POINT
                * self.survival_belief(),
            from_rival: (RIVAL_BASE + RIVAL_COMPETENCE_PREMIUM * CLIENT_SPECS[index].competence)
                * rival_strength,
        }
    }

    /// Loyalty from expected rents: patron / (patron + rival).
    pub fn loyalty_of(&self, index: usize) -> f64 {
        let b = self.breakdown(index);
        b.from_patron / (b.from_patron + b.from_rival)
    }

    /// Security of the patron (`S_c`): mobilization-weighted loyalty of clients still loyal.
    pub fn security(&self) -> f64 {
        let total: f64 = CLIENT_SPECS.iter().map(|s| s.mobilization).sum();
        let loyal: f64 = (0..CLIENTS)
            .filter(|&i| !self.clients[i].defected)
            .map(|i| CLIENT_SPECS[i].mobilization * self.loyalty_of(i))
            .sum();
        (loyal / total).abs()
    }

    /// Changes one client's access by `delta` points within the budget.
    pub fn adjust_access(&mut self, index: usize, delta: i32) -> Result<(), ActionError> {
        if self.finished() {
            return Err(ActionError::Finished);
        }
        let now = self.clients[index].access;
        let next = now as i32 + delta;
        if next < 0 || next > ACCESS_MAX as i32 {
            return Err(ActionError::NotApplicable);
        }
        if delta > 0 && self.free_points() < delta as u32 {
            return Err(ActionError::Short);
        }
        self.clients[index].access = next as u32;
        self.refresh_loyalty();
        Ok(())
    }

    /// Pushes through a referendum that moves the term end six seasons out; costs approval.
    pub fn extend_term(&mut self) -> Result<(), ActionError> {
        if self.finished() {
            return Err(ActionError::Finished);
        }
        if self.term_end > self.season + 3 {
            return Err(ActionError::NotApplicable);
        }
        self.term_end += 6;
        self.poll = clamp01(self.poll - 0.08);
        self.log.push(
            "Term-limit referendum passes: the lame-duck clock resets, but the poll drops 8 points.",
            "任期延長の国民投票が通った。レームダック化の時計は戻るが、支持率は8ポイント下がる。",
        );
        self.refresh_loyalty();
        Ok(())
    }

    /// Knocks the poll down by `amount` (a scandal or crisis) and lets expectations adjust.
    pub fn apply_poll_shock(&mut self, amount: f64) {
        self.poll = clamp01(self.poll - amount);
        self.log.push(
            format!(
                "Shock: the poll falls {:.0} points, clients revise their expectations.",
                amount * 100.0
            ),
            format!(
                "衝撃: 支持率が{:.0}ポイント下落し、庇護民は見通しを改める。",
                amount * 100.0
            ),
        );
        self.refresh_loyalty();
    }

    /// Plays one season: growth, poll, a possible shock, the defection cascade and, when due, the election.
    pub fn step(&mut self) -> Result<(), ActionError> {
        if self.finished() {
            return Err(ActionError::Finished);
        }
        self.update_growth();
        if self.rng.next_f64() < 0.12 {
            self.apply_poll_shock(0.18);
        }
        self.cascade();
        if self.defected_count() * 2 > CLIENTS {
            self.ending = Some(Ending::Abandoned);
            self.log.push(
                "More than half of the clients have gone over to the rival: you fall.",
                "庇護民の過半数が敵側に移り、あなたは失脚した。",
            );
            return Ok(());
        }
        if self.election_due() {
            self.hold_election();
        }
        self.season += 1;
        self.age += 1;
        self.refresh_loyalty();
        if self.season > SEASONS && self.ending.is_none() {
            self.ending = Some(Ending::Survived);
        }
        Ok(())
    }

    /// Vote share in an election now: poll plus the mobilization of clients, weighted by their loyalty.
    pub fn expected_vote(&self) -> f64 {
        let total: f64 = CLIENT_SPECS.iter().map(|s| s.mobilization).sum();
        let mobilized: f64 = (0..CLIENTS)
            .filter(|&i| !self.clients[i].defected && self.clients[i].access >= 1)
            .map(|i| CLIENT_SPECS[i].mobilization * self.clients[i].loyalty)
            .sum();
        VOTE_POLL_WEIGHT * self.poll + (1.0 - VOTE_POLL_WEIGHT) * mobilized / total
    }

    /// End-of-scenario summary lines.
    pub fn summary(&self) -> Vec<LogLine> {
        let mut out = EventLog::default();
        let end = match self.ending {
            Some(Ending::LostElection) => ("You lost an election", "選挙に敗れた"),
            Some(Ending::Abandoned) => ("Your clients abandoned you", "庇護民に見捨てられた"),
            _ => ("You are still in power", "あなたは権力を保っている"),
        };
        out.push(
            format!(
                "{}: {} seasons, economy index {:.0}, {} of {CLIENTS} clients defected.",
                end.0,
                self.season.saturating_sub(1),
                self.economy,
                self.defected_count()
            ),
            format!(
                "{}: {}季、経済指数{:.0}、{CLIENTS}人中{}人が離反。",
                end.1,
                self.season.saturating_sub(1),
                self.economy,
                self.defected_count()
            ),
        );
        out.push(
            "Loyalty is expected future rents: when the patron's own future shrinks, every client's does too, and they leave together.",
            "忠誠とは将来の取り分の見込みである。庇護者自身の将来が縮むと全員の見込みも縮み、まとめて去っていく。",
        );
        out.lines().to_vec()
    }

    fn refresh_loyalty(&mut self) {
        for i in 0..CLIENTS {
            self.clients[i].loyalty = self.loyalty_of(i);
        }
    }

    fn update_growth(&mut self) {
        let useful: f64 = (0..CLIENTS)
            .map(|i| {
                let cooperation = if self.clients[i].defected { 0.3 } else { 1.0 };
                CLIENT_SPECS[i].competence * f64::from(self.clients[i].access) * cooperation
            })
            .sum::<f64>()
            / f64::from(ACCESS_BUDGET);
        self.growth = 0.08 * useful - 0.005;
        self.economy *= 1.0 + self.growth;
        let target = 0.5 + 6.0 * (self.growth - 0.03);
        self.poll = clamp01(self.poll + 0.5 * (target - self.poll));
        self.log.push(
            format!(
                "Season {}: growth {:.1}% (competence of the access holders), poll {:.0}%.",
                self.season,
                self.growth * 100.0,
                self.poll * 100.0
            ),
            format!(
                "第{}季: 成長率{:.1}%(アクセス保有者の能力による)、支持率{:.0}%。",
                self.season,
                self.growth * 100.0,
                self.poll * 100.0
            ),
        );
    }

    /// Repeats defections until nobody else changes sides; each round weakens the others' belief.
    fn cascade(&mut self) {
        for round in 1..=CLIENTS {
            let mut changed = false;
            for (i, spec) in CLIENT_SPECS.iter().enumerate() {
                let loyalty = self.loyalty_of(i);
                if !self.clients[i].defected && loyalty < DEFECT_BELOW {
                    self.clients[i].defected = true;
                    changed = true;
                    self.log.push(
                        format!("Round {round}: the {} defects (rents expected from you {:.2} vs rival {:.2}).", spec.en.to_lowercase(), self.breakdown(i).from_patron, self.breakdown(i).from_rival),
                        format!("第{round}波: {}が離反(あなたからの見込み{:.2}対敵{:.2})。", spec.ja, self.breakdown(i).from_patron, self.breakdown(i).from_rival),
                    );
                } else if self.clients[i].defected && loyalty > RETURN_ABOVE {
                    self.clients[i].defected = false;
                    changed = true;
                    self.log.push(
                        format!("Round {round}: the {} comes back.", spec.en.to_lowercase()),
                        format!("第{round}波: {}が戻ってきた。", spec.ja),
                    );
                }
            }
            if !changed {
                break;
            }
        }
        self.refresh_loyalty();
    }

    fn hold_election(&mut self) {
        let vote = self.expected_vote();
        let noise = (self.rng.next_f64() - 0.5) * 0.06;
        if vote + noise > 0.5 {
            self.log.push(
                format!(
                    "Election: {:.1}% of the vote. Clients mobilized the electorate; you stay.",
                    (vote + noise) * 100.0
                ),
                format!(
                    "選挙: 得票率{:.1}%。庇護民が動員し、あなたは留任した。",
                    (vote + noise) * 100.0
                ),
            );
        } else {
            self.ending = Some(Ending::LostElection);
            self.log.push(
                format!(
                    "Election: only {:.1}% of the vote. The poll and the clients failed you.",
                    (vote + noise) * 100.0
                ),
                format!(
                    "選挙: 得票率は{:.1}%にとどまった。支持率と庇護民があなたを支えきれなかった。",
                    (vote + noise) * 100.0
                ),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calm_start_has_no_defection() {
        let sim = PatronalSim::new(1);
        assert_eq!(sim.defected_count(), 0);
        assert!((0..CLIENTS).all(|i| sim.loyalty_of(i) > 0.5));
    }

    #[test]
    fn a_loyalty_shock_produces_a_defection_cascade() {
        let mut calm = PatronalSim::new(2);
        calm.cascade();
        assert_eq!(calm.defected_count(), 0);
        let mut shocked = PatronalSim::new(2);
        shocked.apply_poll_shock(0.5);
        shocked.cascade();
        assert!(
            shocked.defected_count() >= 3,
            "{}",
            shocked.defected_count()
        );
    }

    #[test]
    fn a_lame_duck_loses_clients_without_any_shock() {
        let mut sim = PatronalSim::new(3);
        sim.season = 10;
        sim.age = 71;
        sim.cascade();
        assert!(sim.defected_count() > 0);
        let before = sim.survival_belief();
        assert!(sim.extend_term().is_ok());
        assert!(sim.survival_belief() > before);
    }

    #[test]
    fn access_is_limited_by_the_budget() {
        let mut sim = PatronalSim::new(4);
        assert_eq!(sim.free_points(), 0);
        assert_eq!(sim.adjust_access(0, 1), Err(ActionError::Short));
        sim.adjust_access(1, -1).unwrap();
        assert!(sim.adjust_access(0, 1).is_ok());
    }

    #[test]
    fn deterministic_by_seed() {
        let run = |seed| {
            let mut sim = PatronalSim::new(seed);
            while sim.step().is_ok() && !sim.finished() {}
            (sim.economy().to_bits(), sim.season(), sim.defected_count())
        };
        assert_eq!(run(6), run(6));
    }
}
