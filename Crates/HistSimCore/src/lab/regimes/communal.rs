//! Communal federation scenario: equality holds only while exit is costly and members are alike; talent leaves first.

use super::{ActionError, EventLog, LogLine, clamp01};
use crate::rng::RngSplitMix;

/// Number of communes at the start.
pub const COMMUNES: usize = 6;
/// Seasons (years) in the scenario.
pub const SEASONS: u32 = 12;
/// Skill classes of members: low, middle, high (talent that has an outside market; Abramitzky 2018).
pub const SKILL: [f64; 3] = [0.6, 1.0, 1.7];
/// Base productivity of each commune (land, tools).
const BASE_PRODUCTIVITY: [f64; COMMUNES] = [1.3, 1.15, 1.0, 0.9, 0.8, 0.7];
/// Starting members per commune by skill class.
const START_MEMBERS: [f64; 3] = [20.0, 30.0, 10.0];
/// Outside wage per unit of skill at the start; rises in booms (kibbutz exits followed the outside economy; Abramitzky 2018).
const OUTSIDE_WAGE_START: f64 = 0.95;
/// Share of the outside wage lost to the cost of leaving (home, community, network).
const EXIT_COST: f64 = 0.15;
/// Largest share of a class that leaves one commune in one season.
const EXIT_CAP: f64 = 0.25;
/// Exit response per unit of relative gain from leaving.
const EXIT_RESPONSE: f64 = 0.8;
/// A commune withdraws if its income inside is under this share of what it would earn alone, for two seasons.
const WITHDRAW_RATIO: f64 = 0.88;
/// Half-width of a delegate's mandate around the commune's preferred sharing rate.
const MANDATE_WIDTH: f64 = 0.2;
/// Cost of machinery and of arms, paid from the trade office fund.
pub const MACHINERY_COST: f64 = 14.0;
/// Cost of one set of arms.
pub const ARMS_COST: f64 = 10.0;
/// Productivity gain of a machinery level (the gateway lets a commune buy what it cannot make).
const MACHINERY_GAIN: f64 = 0.05;
/// Arms level needed to repel the army column of the late scenario.
pub const ARMS_NEEDED: u32 = 2;
/// Season in which the army column arrives.
const COLUMN_SEASON: u32 = 9;

/// One commune of the federation.
#[derive(Clone, Copy, Debug)]
pub struct Commune {
    /// Base productivity per member.
    pub base: f64,
    /// Members per skill class (fractional: shares of a population).
    pub members: [f64; 3],
    /// False once the commune withdrew.
    pub in_federation: bool,
    /// Consecutive seasons in which the federation paid it less than going alone.
    pub weak_seasons: u32,
    /// Members who left per skill class.
    pub exits: [f64; 3],
}

/// Vote of one delegate on a proposal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vote {
    /// Sharing rate the commune's mandate prefers.
    pub preferred: f64,
    /// True if the proposal lies within the mandate.
    pub yes: bool,
}

/// State of the communal-federation scenario.
pub struct CommunalSim {
    season: u32,
    sharing: f64,
    proposal: f64,
    market: f64,
    fund: f64,
    machinery: u32,
    arms: u32,
    outside_wage: f64,
    communes: [Commune; COMMUNES],
    log: EventLog,
    rng: RngSplitMix,
}

impl CommunalSim {
    /// Creates the scenario: six communes sharing 30 %, a trade office doing no market trade yet.
    pub fn new(seed: u64) -> Self {
        let communes = BASE_PRODUCTIVITY.map(|base| Commune {
            base,
            members: START_MEMBERS,
            in_federation: true,
            weak_seasons: 0,
            exits: [0.0; 3],
        });
        let mut log = EventLog::default();
        log.push(
            "Six communes of different productivity pool their product. Delegates carry mandates, nothing binds a commune that leaves.",
            "生産性の異なる6つのコミューンが成果を分け合う。代議員は委任に縛られ、離脱するコミューンを縛るものはない。",
        );
        Self {
            season: 1,
            sharing: 0.3,
            proposal: 0.3,
            market: 0.0,
            fund: 0.0,
            machinery: 0,
            arms: 0,
            outside_wage: OUTSIDE_WAGE_START,
            communes,
            log,
            rng: RngSplitMix::new(seed ^ 0xC0A3),
        }
    }

    /// Current season, starting at 1.
    pub fn season(&self) -> u32 {
        self.season
    }
    /// Sharing rate in force.
    pub fn sharing(&self) -> f64 {
        self.sharing
    }
    /// Sharing rate the player would propose.
    pub fn proposal(&self) -> f64 {
        self.proposal
    }
    /// Share of output sold through the trade office.
    pub fn market(&self) -> f64 {
        self.market
    }
    /// Trade office fund, the federation's `S_f`.
    pub fn fund(&self) -> f64 {
        self.fund
    }
    /// Machinery bought so far.
    pub fn machinery(&self) -> u32 {
        self.machinery
    }
    /// Arms bought so far.
    pub fn arms(&self) -> u32 {
        self.arms
    }
    /// Outside wage per unit of skill.
    pub fn outside_wage(&self) -> f64 {
        self.outside_wage
    }
    /// The communes.
    pub fn communes(&self) -> &[Commune; COMMUNES] {
        &self.communes
    }
    /// Event log with causes.
    pub fn log(&self) -> &EventLog {
        &self.log
    }
    /// True once all seasons are played or fewer than two communes remain.
    pub fn finished(&self) -> bool {
        self.season > SEASONS || self.members_of_federation() < 2
    }
    /// Total members who left, per skill class.
    pub fn exits_by_class(&self) -> [f64; 3] {
        let mut out = [0.0; 3];
        for c in &self.communes {
            for (o, e) in out.iter_mut().zip(c.exits) {
                *o += e;
            }
        }
        out
    }

    fn federation_indices(&self) -> Vec<usize> {
        (0..COMMUNES)
            .filter(|&i| self.communes[i].in_federation)
            .collect()
    }

    fn members_of_federation(&self) -> usize {
        self.communes.iter().filter(|c| c.in_federation).count()
    }

    fn machinery_multiple(&self) -> f64 {
        1.0 + MACHINERY_GAIN * f64::from(self.machinery)
    }

    /// Product of one member of `class` in commune `index` after market sales are set aside.
    pub fn product_of(&self, index: usize, class: usize) -> f64 {
        self.communes[index].base * SKILL[class] * self.machinery_multiple() * (1.0 - self.market)
    }

    fn head_count(&self, index: usize) -> f64 {
        self.communes[index].members.iter().sum()
    }

    /// Mean product per member of a commune, the income it would have alone.
    pub fn own_mean(&self, index: usize) -> f64 {
        let total: f64 = (0..3)
            .map(|k| self.communes[index].members[k] * self.product_of(index, k))
            .sum();
        total / self.head_count(index).max(1e-9)
    }

    /// Mean product per member over the whole federation (the sharing pool).
    pub fn pool_mean(&self) -> f64 {
        let (mut total, mut heads) = (0.0, 0.0);
        for i in self.federation_indices() {
            total += self.own_mean(i) * self.head_count(i);
            heads += self.head_count(i);
        }
        total / heads.max(1e-9)
    }

    /// Income of a member of `class` in commune `index` under the sharing rate: shared pool plus own product.
    pub fn inside_income(&self, index: usize, class: usize) -> f64 {
        self.sharing * self.pool_mean() + (1.0 - self.sharing) * self.product_of(index, class)
    }

    /// Income of the same member who leaves, after the cost of leaving.
    pub fn outside_income(&self, class: usize) -> f64 {
        self.outside_wage * SKILL[class] * (1.0 - EXIT_COST)
    }

    /// Sharing rate a commune's mandate prefers: poorer communes want more sharing.
    pub fn preferred_sharing(&self, index: usize) -> f64 {
        let pool = self.pool_mean();
        clamp01(0.5 + 1.5 * (pool - self.own_mean(index)) / pool)
    }

    /// Votes of every delegate on a proposed sharing rate.
    pub fn votes_on(&self, rate: f64) -> Vec<Option<Vote>> {
        (0..COMMUNES)
            .map(|i| {
                self.communes[i].in_federation.then(|| {
                    let preferred = self.preferred_sharing(i);
                    Vote {
                        preferred,
                        yes: (rate - preferred).abs() <= MANDATE_WIDTH + 1e-9,
                    }
                })
            })
            .collect()
    }

    /// Votes needed to pass: two thirds of the delegates present.
    pub fn votes_needed(&self) -> usize {
        (2 * self.members_of_federation()).div_ceil(3)
    }

    /// Moves the proposed sharing rate by `delta` within 0-100 %.
    pub fn adjust_proposal(&mut self, delta: f64) {
        self.proposal = ((self.proposal + delta) * 10.0).round().clamp(0.0, 10.0) / 10.0;
    }

    /// Puts the proposed sharing rate to the congress; it passes only if enough mandates allow it.
    pub fn propose(&mut self) -> Result<(), ActionError> {
        if self.finished() {
            return Err(ActionError::Finished);
        }
        let votes = self.votes_on(self.proposal);
        let yes = votes.iter().flatten().filter(|v| v.yes).count();
        let needed = self.votes_needed();
        if yes >= needed {
            self.sharing = self.proposal;
            self.log.push(
                format!(
                    "Sharing rate {:.0}% passes: {yes} of {needed} needed mandates allow it.",
                    self.proposal * 100.0
                ),
                format!(
                    "分配率{:.0}%が可決: 必要{needed}票に対し委任が許したのは{yes}票。",
                    self.proposal * 100.0
                ),
            );
            Ok(())
        } else {
            self.log.push(
                format!("Sharing rate {:.0}% fails: only {yes} delegates' mandates allow it, {needed} needed.", self.proposal * 100.0),
                format!("分配率{:.0}%は否決: 委任が許したのは{yes}票、必要は{needed}票。", self.proposal * 100.0),
            );
            Err(ActionError::Rejected)
        }
    }

    /// Cycles the share of output sold through the trade office: 0, 5, 10, 15 %.
    pub fn cycle_market(&mut self) {
        self.market = if self.market >= 0.149 {
            0.0
        } else {
            self.market + 0.05
        };
        self.market = (self.market * 100.0).round() / 100.0;
    }

    /// Buys machinery through the trade office.
    pub fn buy_machinery(&mut self) -> Result<(), ActionError> {
        self.buy(MACHINERY_COST, true)
    }

    /// Buys arms through the trade office.
    pub fn buy_arms(&mut self) -> Result<(), ActionError> {
        self.buy(ARMS_COST, false)
    }

    fn buy(&mut self, cost: f64, machinery: bool) -> Result<(), ActionError> {
        if self.finished() {
            return Err(ActionError::Finished);
        }
        if self.fund < cost {
            return Err(ActionError::Short);
        }
        self.fund -= cost;
        if machinery {
            self.machinery += 1;
            self.log.push(
                format!("Machinery bought through the trade office ({cost:.0} from market income): output +5%."),
                format!("貿易事務所で機械を購入(市場収入から{cost:.0}): 生産+5%。"),
            );
        } else {
            self.arms += 1;
            self.log.push(
                format!("Arms bought through the trade office ({cost:.0} from market income)."),
                format!("貿易事務所で武器を購入(市場収入から{cost:.0})。"),
            );
        }
        Ok(())
    }

    /// Plays one season: market sales, exits, withdrawals and outside events.
    pub fn step(&mut self) -> Result<(), ActionError> {
        if self.finished() {
            return Err(ActionError::Finished);
        }
        let output = self.total_output();
        let sold = output * self.market / (1.0 - self.market);
        self.fund += sold;
        self.log.push(
            format!("Season {}: federation output {output:.0}, {sold:.1} sold through the trade office.", self.season),
            format!("第{}季: 連邦の産出{output:.0}、うち貿易事務所経由の販売{sold:.1}。", self.season),
        );
        self.process_exits();
        self.process_withdrawals();
        self.process_events();
        self.season += 1;
        Ok(())
    }

    /// End-of-scenario summary lines.
    pub fn summary(&self) -> Vec<LogLine> {
        let exits = self.exits_by_class();
        let mut out = EventLog::default();
        out.push(
            format!("{} of {COMMUNES} communes remain. Members who left: {:.0} low-skill, {:.0} middle, {:.0} high-skill.", self.members_of_federation(), exits[0], exits[1], exits[2]),
            format!("{COMMUNES}コミューンのうち{}が残った。離脱者は低技能{:.0}人、中技能{:.0}人、高技能{:.0}人。", self.members_of_federation(), exits[0], exits[1], exits[2]),
        );
        out.push(
            "Equality held only while the gain from leaving stayed small: talent left first, and the pool shrank with it.",
            "平等は離脱の利得が小さい間だけ保たれた。才能ある者から去り、分配の原資も縮んだ。",
        );
        out.lines().to_vec()
    }

    fn total_output(&self) -> f64 {
        (0..COMMUNES)
            .filter(|&i| self.communes[i].in_federation)
            .map(|i| self.own_mean(i) * self.head_count(i) / (1.0 - self.market))
            .sum()
    }

    fn process_exits(&mut self) {
        for i in self.federation_indices() {
            for class in 0..3 {
                let inside = self.inside_income(i, class);
                let outside = self.outside_income(class);
                if outside <= inside {
                    continue;
                }
                let share = (EXIT_RESPONSE * (outside - inside) / inside).min(EXIT_CAP);
                let left = self.communes[i].members[class] * share;
                if left < 0.5 {
                    continue;
                }
                self.communes[i].members[class] -= left;
                self.communes[i].exits[class] += left;
                let skill = ["low-skill", "middle-skill", "high-skill"][class];
                let skill_ja = ["低技能", "中技能", "高技能"][class];
                self.log.push(
                    format!("{left:.0} {skill} members leave commune {}: outside {outside:.2} beats inside {inside:.2}.", letter(i)),
                    format!("コミューン{}から{skill_ja}の{left:.0}人が離脱: 外部{outside:.2}が内部{inside:.2}を上回る。", letter(i)),
                );
            }
        }
    }

    fn process_withdrawals(&mut self) {
        for i in self.federation_indices() {
            let alone = self.own_mean(i);
            let inside = self.sharing * self.pool_mean() + (1.0 - self.sharing) * alone;
            if inside < WITHDRAW_RATIO * alone {
                self.communes[i].weak_seasons += 1;
            } else {
                self.communes[i].weak_seasons = 0;
            }
            if self.communes[i].weak_seasons >= 2 && self.members_of_federation() > 2 {
                self.communes[i].in_federation = false;
                self.log.push(
                    format!("Commune {} withdraws: the federation pays {inside:.2} per member, alone it earns {alone:.2}.", letter(i)),
                    format!("コミューン{}が脱退: 連邦では1人{inside:.2}、単独なら{alone:.2}。", letter(i)),
                );
            }
        }
    }

    fn process_events(&mut self) {
        if self.season == 4 || self.season == 8 {
            self.outside_wage += 0.12;
            self.log.push(
                format!(
                    "An outside boom: wages for skilled labour rise to {:.2} per unit of skill.",
                    self.outside_wage
                ),
                format!(
                    "域外の好況: 熟練労働の賃金が技能1単位あたり{:.2}に上昇。",
                    self.outside_wage
                ),
            );
        }
        if self.season == COLUMN_SEASON {
            if self.arms >= ARMS_NEEDED {
                self.log.push(
                    "An army column arrives and is turned back by the arms the trade office bought.",
                    "軍の縦隊が到着したが、貿易事務所が買った武器で撃退した。",
                );
            } else {
                let victim = (self.rng.next_f64() * COMMUNES as f64) as usize % COMMUNES;
                for m in &mut self.communes[victim].members {
                    *m *= 0.6;
                }
                self.log.push(
                    format!("An army column arrives and the federation has no arms: commune {} loses 40% of its people.", letter(victim)),
                    format!("軍の縦隊が到着したが武器がなく、コミューン{}は人口の40%を失った。", letter(victim)),
                );
            }
        }
    }
}

/// Letter naming a commune.
pub fn letter(index: usize) -> char {
    (b'A' + index as u8) as char
}

#[cfg(test)]
mod tests {
    use super::*;

    fn high_exits(sharing: f64, wage: f64) -> f64 {
        let mut sim = CommunalSim::new(1);
        sim.sharing = sharing;
        sim.outside_wage = wage;
        sim.step().unwrap();
        sim.exits_by_class()[2]
    }

    #[test]
    fn high_sharing_with_high_outside_wage_drives_out_the_talented() {
        let drained = high_exits(0.9, 1.3);
        assert!(drained > 5.0, "{drained}");
        let thrifty = high_exits(0.1, 1.3);
        assert!(drained > thrifty * 1.5, "{drained} vs {thrifty}");
        assert!(drained > high_exits(0.9, 0.8));
    }

    #[test]
    fn mandates_decide_whether_a_proposal_passes() {
        let mut sim = CommunalSim::new(2);
        sim.proposal = 1.0;
        let _ = sim.propose();
        let mild = sim.votes_on(0.5).iter().flatten().filter(|v| v.yes).count();
        let extreme = sim.votes_on(1.0).iter().flatten().filter(|v| v.yes).count();
        assert!(mild > extreme);
        assert!(sim.votes_needed() == 4);
    }

    #[test]
    fn a_net_contributor_commune_withdraws_under_high_sharing() {
        let mut sim = CommunalSim::new(3);
        sim.sharing = 0.9;
        sim.outside_wage = 0.5;
        for _ in 0..3 {
            sim.step().unwrap();
        }
        assert!(!sim.communes()[0].in_federation);
    }

    #[test]
    fn machinery_needs_market_income() {
        let mut sim = CommunalSim::new(4);
        assert_eq!(sim.buy_machinery(), Err(ActionError::Short));
        sim.cycle_market();
        for _ in 0..3 {
            sim.step().unwrap();
        }
        assert!(sim.fund() > 0.0);
    }

    #[test]
    fn deterministic_by_seed() {
        let run = |seed| {
            let mut sim = CommunalSim::new(seed);
            while sim.step().is_ok() {}
            (
                sim.season(),
                sim.exits_by_class().map(f64::to_bits),
                sim.log().lines().len(),
            )
        };
        assert_eq!(run(7), run(7));
    }
}
