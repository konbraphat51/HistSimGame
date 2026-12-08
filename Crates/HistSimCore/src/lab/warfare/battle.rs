//! Battle resolver: cohesion breaks decide the fight, a Lanchester-type exchange only generates casualties, pursuit produces most losses.

use crate::rng::RngSplitMix;

/// One of the two sides of a battle or campaign.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The player's side.
    A,
    /// The opponent.
    B,
}

impl Side {
    /// Both sides in index order.
    pub const BOTH: [Side; 2] = [Side::A, Side::B];

    /// Returns the opposing side.
    pub fn other(self) -> Side {
        match self {
            Side::A => Side::B,
            Side::B => Side::A,
        }
    }

    /// Array index of the side.
    pub fn index(self) -> usize {
        match self {
            Side::A => 0,
            Side::B => 1,
        }
    }
}

/// Ground type of a battlefield or campaign node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terrain {
    /// Open plain: wide front, easy pursuit.
    Open,
    /// Hills: cover for the defender, slower pursuit.
    Hills,
    /// River line: narrow crossings.
    River,
    /// Forest: cover, very narrow front.
    Forest,
}

impl Terrain {
    /// Men that can be engaged at once (frontage limit).
    pub fn frontage(self) -> f64 {
        match self {
            Terrain::Open => 12_000.0,
            Terrain::Hills => 8_000.0,
            Terrain::River => 6_000.0,
            Terrain::Forest => 4_500.0,
        }
    }

    /// Share of the pursuit that the ground allows (0-1).
    pub fn openness(self) -> f64 {
        match self {
            Terrain::Open => 1.0,
            Terrain::Hills => 0.6,
            Terrain::River => 0.7,
            Terrain::Forest => 0.4,
        }
    }

    /// Cover given to the defender (0-1).
    pub fn cover(self) -> f64 {
        match self {
            Terrain::Open => 0.0,
            Terrain::Hills => 0.3,
            Terrain::River => 0.25,
            Terrain::Forest => 0.35,
        }
    }

    /// Exponent between the square (0) and linear (1) exchange law; narrow fronts are more linear.
    pub fn linearity(self) -> f64 {
        match self {
            Terrain::Open => 0.3,
            Terrain::Hills => 0.5,
            Terrain::River => 0.65,
            Terrain::Forest => 0.8,
        }
    }
}

/// Feeding state of a force.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SupplyState {
    /// Fully supplied.
    Fed,
    /// Short rations: slower cohesion recovery, some desertion.
    Strained,
    /// Starving: cohesion and strength drain.
    Starving,
}

impl SupplyState {
    /// Cohesion lost per battle hour.
    pub fn cohesion_loss_per_hour(self) -> f64 {
        match self {
            SupplyState::Fed => 0.0,
            SupplyState::Strained => 0.006,
            SupplyState::Starving => 0.02,
        }
    }

    /// Multiplier on lethality (hungry troops fight worse).
    pub fn lethality_factor(self) -> f64 {
        match self {
            SupplyState::Fed => 1.0,
            SupplyState::Strained => 0.9,
            SupplyState::Starving => 0.7,
        }
    }
}

/// A force entering a battle.
#[derive(Clone, Debug)]
pub struct Force {
    /// Men under arms.
    pub size: f64,
    /// Training and equipment quality (0-1).
    pub training: f64,
    /// Current cohesion (0-1).
    pub cohesion: f64,
    /// Commander quality (0-1).
    pub leadership: f64,
    /// Mobility for pursuit (0-1, cavalry high).
    pub mobility: f64,
    /// Accumulated march fatigue (0-1).
    pub fatigue: f64,
    /// Supply state.
    pub supply: SupplyState,
    /// Entrenchment or walls (0-1).
    pub fortification: f64,
    /// Cohesion below which the force breaks (levies high, elites low).
    pub break_threshold: f64,
    /// Whether the commander is still alive.
    pub leader_alive: bool,
}

impl Force {
    /// A reasonable fresh force.
    pub fn new(size: f64, training: f64) -> Self {
        Self {
            size,
            training,
            cohesion: 0.85,
            leadership: 0.5,
            mobility: 0.4,
            fatigue: 0.0,
            supply: SupplyState::Fed,
            fortification: 0.0,
            break_threshold: 0.4,
            leader_alive: true,
        }
    }
}

/// Reasons cohesion falls; the battle report decomposes the loser's drop over these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Factor {
    /// Own casualties.
    Casualties,
    /// Being surprised.
    Surprise,
    /// Being flanked.
    Flanking,
    /// March fatigue.
    Fatigue,
    /// Hunger.
    Supply,
    /// Loss of the commander.
    LeaderLoss,
    /// Attacking an entrenched or sheltered enemy.
    Fortification,
    /// Facing a larger enemy.
    Outnumbered,
}

impl Factor {
    /// Every factor in display order.
    pub const ALL: [Factor; 8] = [
        Factor::Casualties,
        Factor::Surprise,
        Factor::Flanking,
        Factor::Fatigue,
        Factor::Supply,
        Factor::LeaderLoss,
        Factor::Fortification,
        Factor::Outnumbered,
    ];

    fn index(self) -> usize {
        Factor::ALL.iter().position(|f| *f == self).unwrap_or(0)
    }
}

/// Stage of a battle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Lines are engaged.
    Engagement,
    /// One side broke and is being pursued.
    Pursuit,
    /// Over.
    Finished,
}

/// Notable moments, localized by the UI.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BattleEventKind {
    /// A commander fell.
    LeaderKilled(Side),
    /// A side's cohesion dropped below its threshold.
    Broke(Side),
    /// Nobody broke by the hour limit.
    Disengaged,
}

/// A timestamped battle event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BattleEvent {
    /// Battle hour.
    pub hour: u32,
    /// What happened.
    pub kind: BattleEventKind,
}

/// Per-hour state, for plotting and tests.
#[derive(Clone, Copy, Debug)]
pub struct Snapshot {
    /// Battle hour.
    pub hour: u32,
    /// Cohesion of each side.
    pub cohesion: [f64; 2],
    /// Strength of each side.
    pub size: [f64; 2],
}

/// Initial conditions of a battle.
#[derive(Clone, Debug)]
pub struct BattleSetup {
    /// Ground.
    pub terrain: Terrain,
    /// Forces of A and B.
    pub forces: [Force; 2],
    /// The side that stood still and received the attack (gets terrain cover).
    pub defender: Side,
    /// Side that achieves surprise, if any.
    pub surprise: Option<Side>,
    /// Side that gets round the enemy flank, if any.
    pub flanking: Option<Side>,
    /// Forced commander loss, for scripted scenarios.
    pub forced_leader_loss: Option<(Side, u32)>,
}

/// Ready-made teaching scenarios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattleScenario {
    /// A small drilled army surprises and flanks a larger levy.
    CohesionBeatsNumbers,
    /// Equal forces on open ground, no shocks.
    EvenFight,
    /// Outnumbered defenders hold a river line.
    RiverLine,
    /// Equal numbers, but one side is starving and tired.
    Starved,
    /// Equal armies; one commander falls.
    LeaderFalls,
}

impl BattleScenario {
    /// All scenarios in cycling order.
    pub const ALL: [BattleScenario; 5] = [
        BattleScenario::CohesionBeatsNumbers,
        BattleScenario::EvenFight,
        BattleScenario::RiverLine,
        BattleScenario::Starved,
        BattleScenario::LeaderFalls,
    ];

    /// Builds the setup of this scenario.
    pub fn setup(self) -> BattleSetup {
        let mut a = Force::new(10_000.0, 0.6);
        let mut b = Force::new(10_000.0, 0.6);
        let mut setup = BattleSetup {
            terrain: Terrain::Open,
            forces: [a.clone(), b.clone()],
            defender: Side::B,
            surprise: None,
            flanking: None,
            forced_leader_loss: None,
        };
        match self {
            BattleScenario::CohesionBeatsNumbers => {
                a = Force {
                    cohesion: 0.9,
                    leadership: 0.8,
                    mobility: 0.8,
                    break_threshold: 0.3,
                    ..Force::new(6_000.0, 0.9)
                };
                b = Force {
                    cohesion: 0.8,
                    break_threshold: 0.45,
                    ..Force::new(10_000.0, 0.35)
                };
                setup.surprise = Some(Side::A);
                setup.flanking = Some(Side::A);
            }
            BattleScenario::EvenFight => {}
            BattleScenario::RiverLine => {
                a.size = 7_000.0;
                a.fortification = 0.6;
                a.training = 0.7;
                setup.terrain = Terrain::River;
                setup.defender = Side::A;
            }
            BattleScenario::Starved => {
                b.supply = SupplyState::Starving;
                b.fatigue = 0.6;
                b.cohesion = 0.7;
            }
            BattleScenario::LeaderFalls => {
                setup.forced_leader_loss = Some((Side::B, 3));
            }
        }
        setup.forces = [a, b];
        setup
    }
}

const CASUALTY_RATE: f64 = 0.012;
const MAX_HOURS: u32 = 24;
const PURSUIT_HOURS: u32 = 6;
const PURSUIT_RATE: f64 = 0.28;
const COHESION_PER_CASUALTY: f64 = 3.0;

/// A battle in progress.
#[derive(Clone, Debug)]
pub struct Battle {
    /// Ground.
    pub terrain: Terrain,
    /// The two forces (current state).
    pub forces: [Force; 2],
    /// Defender side.
    pub defender: Side,
    /// Surprise holder.
    pub surprise: Option<Side>,
    /// Flank holder.
    pub flanking: Option<Side>,
    /// Current stage.
    pub phase: Phase,
    /// Hours elapsed.
    pub hour: u32,
    /// Winner once the other side broke; `None` for a draw or while undecided.
    pub winner: Option<Side>,
    /// Cohesion before the battle.
    pub initial_cohesion: [f64; 2],
    /// Strength before the battle.
    pub initial_size: [f64; 2],
    /// Casualties `[side][phase]` where phase 0 = engagement, 1 = pursuit.
    pub casualties: [[f64; 2]; 2],
    /// Cohesion lost per `[side][factor]` (factor order of `Factor::ALL`).
    pub cohesion_loss: [[f64; 8]; 2],
    /// Hour at which a side broke.
    pub broke_hour: Option<u32>,
    /// Per-hour history.
    pub history: Vec<Snapshot>,
    /// Notable events.
    pub events: Vec<BattleEvent>,
    forced_leader_loss: Option<(Side, u32)>,
    pursuit_hours: u32,
    rng: RngSplitMix,
}

impl Battle {
    /// Starts a battle from a setup; randomness (commander deaths) is seeded.
    pub fn new(setup: BattleSetup, seed: u64) -> Self {
        let initial_cohesion = [setup.forces[0].cohesion, setup.forces[1].cohesion];
        let initial_size = [setup.forces[0].size, setup.forces[1].size];
        let mut battle = Self {
            terrain: setup.terrain,
            forces: setup.forces,
            defender: setup.defender,
            surprise: setup.surprise,
            flanking: setup.flanking,
            phase: Phase::Engagement,
            hour: 0,
            winner: None,
            initial_cohesion,
            initial_size,
            casualties: [[0.0; 2]; 2],
            cohesion_loss: [[0.0; 8]; 2],
            broke_hour: None,
            history: Vec::new(),
            events: Vec::new(),
            forced_leader_loss: setup.forced_leader_loss,
            pursuit_hours: 0,
            rng: RngSplitMix::new(seed ^ 0xB477_1E00),
        };
        battle.record_snapshot();
        battle
    }

    /// Advances one hour; does nothing once finished.
    pub fn step(&mut self) {
        match self.phase {
            Phase::Engagement => self.step_engagement(),
            Phase::Pursuit => self.step_pursuit(),
            Phase::Finished => {}
        }
    }

    /// Runs the battle to its end.
    pub fn run_to_end(&mut self) {
        while self.phase != Phase::Finished {
            self.step();
        }
    }

    fn cover(&self, side: Side) -> f64 {
        let terrain = if side == self.defender {
            self.terrain.cover()
        } else {
            0.0
        };
        1.0 - 0.6 * (self.forces[side.index()].fortification + terrain).min(1.0)
    }

    fn engaged(&self, side: Side) -> f64 {
        self.forces[side.index()].size.min(self.terrain.frontage())
    }

    /// Lanchester-type casualties inflicted on `victim` this hour; only generates losses.
    fn exchange_casualties(&self, victim: Side) -> f64 {
        let killer = victim.other();
        let k = &self.forces[killer.index()];
        let theta = self.terrain.linearity();
        let effectiveness = (0.4 + 0.6 * k.training) * k.supply.lethality_factor();
        let raw = CASUALTY_RATE
            * effectiveness
            * self.engaged(killer).powf(1.0 - theta)
            * self.engaged(victim).powf(theta);
        (raw * self.cover(victim)).min(self.forces[victim.index()].size)
    }

    fn step_engagement(&mut self) {
        self.hour += 1;
        let losses = [
            self.exchange_casualties(Side::A),
            self.exchange_casualties(Side::B),
        ];
        for side in Side::BOTH {
            self.apply_engagement_side(side, losses[side.index()]);
        }
        self.record_snapshot();
        self.check_break();
        if self.phase == Phase::Engagement && self.hour >= MAX_HOURS {
            self.events.push(BattleEvent {
                hour: self.hour,
                kind: BattleEventKind::Disengaged,
            });
            self.phase = Phase::Finished;
        }
    }

    fn apply_engagement_side(&mut self, side: Side, loss: f64) {
        let enemy = side.other();
        let i = side.index();
        let size_before = self.forces[i].size.max(1.0);
        let leader_fell = self.roll_leader_loss(side, loss / size_before);
        let ratio = self.engaged(enemy) / self.engaged(side).max(1.0);
        let force = &self.forces[i];
        let resilience = 1.3 - 0.5 * force.training;
        let mut terms = [0.0; 8];
        terms[Factor::Casualties.index()] = COHESION_PER_CASUALTY * loss / size_before;
        if self.surprise == Some(enemy) && self.hour <= 3 {
            terms[Factor::Surprise.index()] = 0.07;
        }
        if self.flanking == Some(enemy) && self.hour >= 2 {
            terms[Factor::Flanking.index()] = 0.035;
        }
        terms[Factor::Fatigue.index()] = 0.03 * force.fatigue;
        terms[Factor::Supply.index()] = force.supply.cohesion_loss_per_hour();
        if leader_fell {
            terms[Factor::LeaderLoss.index()] = 0.15;
        }
        terms[Factor::Fortification.index()] = 0.02 * self.forces[enemy.index()].fortification;
        terms[Factor::Outnumbered.index()] = 0.02 * (ratio - 1.0).clamp(0.0, 1.5);
        let recovery = if force.leader_alive {
            0.004 * (0.5 + force.leadership)
        } else {
            0.0
        };
        let mut total = 0.0;
        for (slot, term) in terms.iter().enumerate() {
            let scaled = term * resilience;
            self.cohesion_loss[i][slot] += scaled;
            total += scaled;
        }
        let force = &mut self.forces[i];
        force.size -= loss;
        force.cohesion = (force.cohesion - total + recovery).clamp(0.0, 1.0);
        self.casualties[i][0] += loss;
    }

    fn roll_leader_loss(&mut self, side: Side, loss_fraction: f64) -> bool {
        let forced = self.forced_leader_loss == Some((side, self.hour));
        let roll = self.rng.next_f64();
        let force = &mut self.forces[side.index()];
        if !force.leader_alive {
            return false;
        }
        if forced || roll < 1.5 * loss_fraction {
            force.leader_alive = false;
            self.events.push(BattleEvent {
                hour: self.hour,
                kind: BattleEventKind::LeaderKilled(side),
            });
            return true;
        }
        false
    }

    fn margin(&self, side: Side) -> f64 {
        let force = &self.forces[side.index()];
        force.cohesion - force.break_threshold
    }

    fn check_break(&mut self) {
        let broken: Vec<Side> = Side::BOTH
            .into_iter()
            .filter(|s| self.margin(*s) < 0.0)
            .collect();
        let loser = match broken.as_slice() {
            [] => return,
            [one] => *one,
            _ => {
                if self.margin(Side::A) <= self.margin(Side::B) {
                    Side::A
                } else {
                    Side::B
                }
            }
        };
        self.winner = Some(loser.other());
        self.broke_hour = Some(self.hour);
        self.events.push(BattleEvent {
            hour: self.hour,
            kind: BattleEventKind::Broke(loser),
        });
        self.phase = Phase::Pursuit;
    }

    fn step_pursuit(&mut self) {
        self.hour += 1;
        self.pursuit_hours += 1;
        let Some(winner) = self.winner else {
            self.phase = Phase::Finished;
            return;
        };
        let loser = winner.other();
        let mobility_gap =
            (self.forces[winner.index()].mobility - self.forces[loser.index()].mobility).max(0.05);
        let fraction = PURSUIT_RATE
            * mobility_gap
            * (1.0 - self.forces[loser.index()].cohesion)
            * self.terrain.openness();
        let lost = self.forces[loser.index()].size * fraction;
        let winner_lost = self.forces[winner.index()].size * 0.001;
        self.forces[loser.index()].size -= lost;
        self.forces[loser.index()].cohesion *= 0.9;
        self.forces[winner.index()].size -= winner_lost;
        self.casualties[loser.index()][1] += lost;
        self.casualties[winner.index()][1] += winner_lost;
        self.record_snapshot();
        if self.pursuit_hours >= PURSUIT_HOURS {
            self.phase = Phase::Finished;
        }
    }

    fn record_snapshot(&mut self) {
        self.history.push(Snapshot {
            hour: self.hour,
            cohesion: [self.forces[0].cohesion, self.forces[1].cohesion],
            size: [self.forces[0].size, self.forces[1].size],
        });
    }

    /// The broken side, if any.
    pub fn loser(&self) -> Option<Side> {
        self.winner.map(Side::other)
    }

    /// Share of the loser's total cohesion loss per factor, largest first; empty without a loser.
    pub fn report_contributions(&self) -> Vec<(Factor, f64)> {
        let Some(loser) = self.loser() else {
            return Vec::new();
        };
        let losses = &self.cohesion_loss[loser.index()];
        let total: f64 = losses.iter().sum::<f64>().max(1e-9);
        let mut list: Vec<(Factor, f64)> = Factor::ALL
            .iter()
            .map(|f| (*f, losses[f.index()] / total))
            .filter(|(_, share)| *share > 0.004)
            .collect();
        list.sort_by(|x, y| y.1.total_cmp(&x.1));
        list
    }

    /// Share of a side's total casualties suffered in the pursuit phase.
    pub fn pursuit_share(&self, side: Side) -> f64 {
        let c = &self.casualties[side.index()];
        c[1] / (c[0] + c[1]).max(1e-9)
    }

    /// Total casualties of a side.
    pub fn total_casualties(&self, side: Side) -> f64 {
        self.casualties[side.index()].iter().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(scenario: BattleScenario, seed: u64) -> Battle {
        let mut battle = Battle::new(scenario.setup(), seed);
        battle.run_to_end();
        battle
    }

    #[test]
    fn small_cohesive_force_breaks_larger_one() {
        let battle = run(BattleScenario::CohesionBeatsNumbers, 1);
        assert_eq!(battle.winner, Some(Side::A));
        assert!(battle.forces[1].size > 0.0);
        assert!(battle.initial_size[0] < battle.initial_size[1]);
    }

    #[test]
    fn most_losses_occur_in_pursuit() {
        let battle = run(BattleScenario::CohesionBeatsNumbers, 1);
        let loser = battle.loser().unwrap();
        assert!(
            battle.pursuit_share(loser) > 0.5,
            "pursuit share {}",
            battle.pursuit_share(loser)
        );
        assert!(battle.total_casualties(loser) > 3.0 * battle.total_casualties(loser.other()));
    }

    #[test]
    fn battle_ends_by_cohesion_not_annihilation() {
        for scenario in BattleScenario::ALL {
            let battle = run(scenario, 3);
            for side in Side::BOTH {
                assert!(battle.forces[side.index()].size > 0.3 * battle.initial_size[side.index()]);
            }
        }
    }

    #[test]
    fn report_decomposes_loser_cohesion_loss() {
        let battle = run(BattleScenario::CohesionBeatsNumbers, 1);
        let shares = battle.report_contributions();
        let total: f64 = shares.iter().map(|(_, s)| s).sum();
        assert!((total - 1.0).abs() < 0.05);
        assert!(shares.iter().any(|(f, _)| *f == Factor::Surprise));
    }

    #[test]
    fn leader_loss_costs_cohesion() {
        let battle = run(BattleScenario::LeaderFalls, 1);
        assert!(battle.cohesion_loss[Side::B.index()][Factor::LeaderLoss.index()] > 0.0);
    }

    #[test]
    fn battles_are_deterministic() {
        let a = run(BattleScenario::RiverLine, 9);
        let b = run(BattleScenario::RiverLine, 9);
        assert_eq!(a.history.len(), b.history.len());
        assert_eq!(a.casualties, b.casualties);
        assert_eq!(a.winner, b.winner);
    }
}
