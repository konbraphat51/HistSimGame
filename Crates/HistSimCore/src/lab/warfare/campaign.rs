//! Operational layer: a line of nodes with depots, supply radius, out-of-supply attrition and command delay.

use super::battle::{Battle, BattleSetup, Force, Phase, Side, SupplyState, Terrain};
use super::sample_normal;
use crate::rng::RngSplitMix;

/// Number of nodes on the campaign line.
pub const NODE_COUNT: usize = 13;
/// Node of the river line.
pub const RIVER_NODE: usize = 6;
/// Maximum supply reach of land transport in node-cost units (design §3.1, `D_max`).
pub const SUPPLY_REACH: f64 = 6.0;
/// Distance in nodes at which an army sees the enemy.
pub const SCOUT_RANGE: usize = 3;
/// Node where the player's capital (order source) stands.
pub const CAPITAL_NODE: usize = 0;
const SHAKEN_COHESION: f64 = 0.35;
const SUPPLY_HALT_INITIATIVE: f64 = 0.75;

/// What the player wants the field commander to achieve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntentKind {
    /// Take position at the river line and stay.
    HoldRiver,
    /// Advance while the enemy is estimated weaker than the threshold.
    AdvanceIfEnemyWeak,
    /// Retreat toward the depot while the enemy is estimated stronger than the threshold.
    WithdrawIfOutnumbered,
    /// Advance toward the enemy depot regardless.
    Advance,
}

impl IntentKind {
    /// All kinds in cycling order.
    pub const ALL: [IntentKind; 4] = [
        IntentKind::HoldRiver,
        IntentKind::AdvanceIfEnemyWeak,
        IntentKind::WithdrawIfOutnumbered,
        IntentKind::Advance,
    ];

    /// Whether the threshold parameter matters.
    pub fn uses_threshold(self) -> bool {
        matches!(
            self,
            IntentKind::AdvanceIfEnemyWeak | IntentKind::WithdrawIfOutnumbered
        )
    }
}

/// An order of intent with its parameter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Intent {
    /// The goal.
    pub kind: IntentKind,
    /// Enemy-to-own strength ratio used by conditional intents.
    pub threshold: f64,
}

impl Intent {
    /// Default intent.
    pub fn hold_river() -> Self {
        Self {
            kind: IntentKind::HoldRiver,
            threshold: 1.0,
        }
    }
}

/// An order travelling from the capital to the army.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PendingOrder {
    /// The order.
    pub intent: Intent,
    /// Day it was sent.
    pub issued_day: u32,
    /// Day it reaches the commander.
    pub arrives_day: u32,
}

/// Why the commander chose a move; localized by the UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// No order held yet.
    NoOrder,
    /// Executing the order as written.
    FollowingOrder,
    /// Position reached; staying.
    HeldPosition,
    /// Estimated enemy weak enough to advance.
    EnemyWeak,
    /// Estimated enemy too strong to advance.
    EnemyStrong,
    /// No enemy report; probing forward.
    NoContact,
    /// Enemy estimated stronger than the threshold; falling back.
    Outnumbered,
    /// Starving; the commander used initiative to fall back toward the depot.
    SupplyFallback,
    /// Cohesion too low to advance; falls back to recover.
    Shaken,
    /// Advancing further would leave supply; the commander halts on his own initiative.
    SupplyHalt,
    /// Contact: standing to fight.
    InContact,
}

/// A commander's decision for the day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decision {
    /// -1 toward node 0, 0 stay, +1 toward the far end.
    pub step: i8,
    /// Why.
    pub reason: Reason,
}

/// What the commander knows about the enemy, with age and error.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactReport {
    /// Node where the enemy was seen.
    pub node: usize,
    /// Estimated strength (noisy).
    pub estimated_size: f64,
    /// Days since the sighting.
    pub age_days: u32,
}

/// A depot of supplies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Depot {
    /// Node.
    pub node: usize,
    /// Owner.
    pub owner: Side,
}

/// A field army.
#[derive(Clone, Debug)]
pub struct Army {
    /// Owner.
    pub side: Side,
    /// Position.
    pub node: usize,
    /// Strength in men.
    pub size: f64,
    /// Cohesion (0-1).
    pub cohesion: f64,
    /// Training (0-1).
    pub training: f64,
    /// Commander quality (0-1).
    pub leadership: f64,
    /// Willingness to depart from stale orders (0-1).
    pub initiative: f64,
    /// Mobility (0-1).
    pub mobility: f64,
    /// March fatigue (0-1).
    pub fatigue: f64,
    /// Entrenchment, grows while stationary.
    pub fortification: f64,
    /// Current supply state.
    pub supply: SupplyState,
    /// Whether it moved today.
    pub moved: bool,
    /// Falling back to supply after starving; lasts until fed again.
    pub retreating: bool,
}

impl Army {
    fn new(side: Side, node: usize, size: f64) -> Self {
        Self {
            side,
            node,
            size,
            cohesion: 0.85,
            training: 0.6,
            leadership: 0.6,
            initiative: 0.7,
            mobility: 0.5,
            fatigue: 0.0,
            fortification: 0.0,
            supply: SupplyState::Fed,
            moved: false,
            retreating: false,
        }
    }

    fn to_force(&self) -> Force {
        Force {
            cohesion: self.cohesion,
            leadership: self.leadership,
            mobility: self.mobility,
            fatigue: self.fatigue,
            supply: self.supply,
            fortification: self.fortification,
            break_threshold: 0.4,
            ..Force::new(self.size, self.training)
        }
    }
}

/// Campaign events, localized by the UI.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CampaignEventKind {
    /// An order was dispatched; value is days in transit.
    OrderSent(u32),
    /// An order arrived.
    OrderArrived(IntentKind),
    /// An army went hungry.
    Hungry(Side, SupplyState),
    /// The armies met.
    Contact(usize),
    /// A depot was seized.
    DepotSeized(Side),
    /// A battle was applied; the winner.
    BattleResolved(Option<Side>),
}

/// A timestamped campaign event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CampaignEvent {
    /// Campaign day.
    pub day: u32,
    /// What happened.
    pub kind: CampaignEventKind,
}

/// Distance cost between two nodes: one per step, half for steps touching the river (water transport).
pub fn path_cost(nodes: &[Terrain; NODE_COUNT], from: usize, to: usize) -> f64 {
    let (lo, hi) = if from <= to { (from, to) } else { (to, from) };
    (lo..hi)
        .map(|n| {
            if nodes[n] == Terrain::River || nodes[n + 1] == Terrain::River {
                0.5
            } else {
                1.0
            }
        })
        .sum()
}

/// Maps a delivered-supply fraction to a supply state.
pub fn supply_state_for(fraction: f64) -> SupplyState {
    if fraction >= 0.4 {
        SupplyState::Fed
    } else if fraction > 0.0 {
        SupplyState::Strained
    } else {
        SupplyState::Starving
    }
}

/// Decides the day's move from the held order and what the commander knows (pure).
pub fn decide(
    army: &Army,
    intent: Option<Intent>,
    report: Option<ContactReport>,
    depot_node: Option<usize>,
    in_contact: bool,
    supply_ahead: SupplyState,
) -> Decision {
    let forward: i8 = if army.side == Side::A { 1 } else { -1 };
    let back = -forward;
    let stay = |reason| Decision { step: 0, reason };
    if in_contact {
        return stay(Reason::InContact);
    }
    let can_fall_back = depot_node.is_some_and(|d| d != army.node);
    if army.cohesion < SHAKEN_COHESION && can_fall_back {
        return Decision {
            step: back,
            reason: Reason::Shaken,
        };
    }
    let Some(intent) = intent else {
        return stay(Reason::NoOrder);
    };
    let starving_fallback = (army.supply == SupplyState::Starving || army.retreating)
        && army.initiative >= 0.5
        && intent.kind != IntentKind::WithdrawIfOutnumbered
        && depot_node.is_some_and(|d| d != army.node);
    if starving_fallback {
        return Decision {
            step: back,
            reason: Reason::SupplyFallback,
        };
    }
    let ratio = report.map(|r| r.estimated_size / army.size.max(1.0));
    let decision = decide_by_intent(army, intent, ratio, depot_node, forward);
    let halts = decision.step == forward
        && supply_ahead == SupplyState::Starving
        && army.initiative >= SUPPLY_HALT_INITIATIVE;
    if halts {
        return stay(Reason::SupplyHalt);
    }
    decision
}

fn decide_by_intent(
    army: &Army,
    intent: Intent,
    ratio: Option<f64>,
    depot_node: Option<usize>,
    forward: i8,
) -> Decision {
    let back = -forward;
    let stay = |reason| Decision { step: 0, reason };
    match intent.kind {
        IntentKind::HoldRiver => hold_river(army),
        IntentKind::Advance => Decision {
            step: forward,
            reason: Reason::FollowingOrder,
        },
        IntentKind::AdvanceIfEnemyWeak => match ratio {
            None => Decision {
                step: forward,
                reason: Reason::NoContact,
            },
            Some(r) if r < intent.threshold => Decision {
                step: forward,
                reason: Reason::EnemyWeak,
            },
            Some(_) => stay(Reason::EnemyStrong),
        },
        IntentKind::WithdrawIfOutnumbered => match ratio {
            Some(r) if r > intent.threshold && depot_node.is_some_and(|d| d != army.node) => {
                Decision {
                    step: back,
                    reason: Reason::Outnumbered,
                }
            }
            _ => stay(Reason::HeldPosition),
        },
    }
}

fn hold_river(army: &Army) -> Decision {
    use std::cmp::Ordering::*;
    match army.node.cmp(&RIVER_NODE) {
        Less => Decision {
            step: 1,
            reason: Reason::FollowingOrder,
        },
        Greater => Decision {
            step: -1,
            reason: Reason::FollowingOrder,
        },
        Equal => Decision {
            step: 0,
            reason: Reason::HeldPosition,
        },
    }
}

/// The campaign: map, depots, two armies, orders in transit and the field commander's knowledge.
#[derive(Clone, Debug)]
pub struct Campaign {
    /// Terrain per node.
    pub nodes: [Terrain; NODE_COUNT],
    /// Depots still standing.
    pub depots: Vec<Depot>,
    /// Armies of A and B.
    pub armies: [Army; 2],
    /// Current day.
    pub day: u32,
    /// Order currently held by A's commander.
    pub held_intent: Option<Intent>,
    /// Day the held order was issued (its age is `day - issued`).
    pub held_issued_day: Option<u32>,
    /// Orders in transit.
    pub pending: Vec<PendingOrder>,
    /// A's latest sighting of the enemy.
    pub report: Option<ContactReport>,
    /// A commander's latest decision.
    pub last_decision: Decision,
    /// Enemy commander's latest decision.
    pub enemy_decision: Decision,
    /// Armies share a node and no battle has been fought yet.
    pub battle_pending: bool,
    /// Recent events, oldest first.
    pub events: Vec<CampaignEvent>,
    seed: u64,
    rng: RngSplitMix,
}

impl Campaign {
    /// Creates the standard line: A depot at node 2, B depot at node 10, river at node 6.
    pub fn new(seed: u64) -> Self {
        let mut nodes = [Terrain::Open; NODE_COUNT];
        nodes[4] = Terrain::Hills;
        nodes[RIVER_NODE] = Terrain::River;
        nodes[9] = Terrain::Hills;
        nodes[11] = Terrain::Forest;
        let mut rng = RngSplitMix::new(seed ^ 0xCA3D_A160);
        let size_b = 8_500.0 + 1_500.0 * rng.next_f64();
        let mut army_b = Army::new(Side::B, 9, size_b);
        army_b.initiative = 0.8;
        Self {
            nodes,
            depots: vec![
                Depot {
                    node: 2,
                    owner: Side::A,
                },
                Depot {
                    node: 10,
                    owner: Side::B,
                },
            ],
            armies: [Army::new(Side::A, 3, 8_000.0), army_b],
            day: 0,
            held_intent: None,
            held_issued_day: None,
            pending: Vec::new(),
            report: None,
            last_decision: Decision {
                step: 0,
                reason: Reason::NoOrder,
            },
            enemy_decision: Decision {
                step: 0,
                reason: Reason::NoOrder,
            },
            battle_pending: false,
            events: Vec::new(),
            seed,
            rng,
        }
    }

    fn log(&mut self, kind: CampaignEventKind) {
        self.events.push(CampaignEvent {
            day: self.day,
            kind,
        });
        if self.events.len() > 40 {
            self.events.remove(0);
        }
    }

    /// The nearest friendly depot node for a side.
    pub fn nearest_depot(&self, side: Side) -> Option<usize> {
        let node = self.armies[side.index()].node;
        self.depots
            .iter()
            .filter(|d| d.owner == side)
            .min_by(|a, b| {
                path_cost(&self.nodes, node, a.node).total_cmp(&path_cost(
                    &self.nodes,
                    node,
                    b.node,
                ))
            })
            .map(|d| d.node)
    }

    /// Fraction of supply delivered at `node` for `side` (design §3.1); 0 without a depot.
    pub fn supply_fraction(&self, side: Side, node: usize) -> f64 {
        self.depots
            .iter()
            .filter(|d| d.owner == side)
            .map(|d| (1.0 - path_cost(&self.nodes, node, d.node) / SUPPLY_REACH).max(0.0))
            .fold(0.0, f64::max)
    }

    /// Supply state a side would have at `node`.
    pub fn supply_at(&self, side: Side, node: usize) -> SupplyState {
        supply_state_for(self.supply_fraction(side, node))
    }

    /// Days an order from the capital needs to reach a node (travel plus staff time).
    pub fn order_delay_to(&self, node: usize) -> u32 {
        1 + (path_cost(&self.nodes, CAPITAL_NODE, node) * 0.5).ceil() as u32
    }

    /// Sends an order; it reaches the commander after the command delay for his current position.
    pub fn send_order(&mut self, intent: Intent) {
        let delay = self.order_delay_to(self.armies[0].node);
        self.pending.push(PendingOrder {
            intent,
            issued_day: self.day,
            arrives_day: self.day + delay,
        });
        self.log(CampaignEventKind::OrderSent(delay));
    }

    fn deliver_orders(&mut self) {
        let day = self.day;
        let arrived: Vec<PendingOrder> = self
            .pending
            .iter()
            .filter(|o| o.arrives_day <= day)
            .copied()
            .collect();
        self.pending.retain(|o| o.arrives_day > day);
        for order in arrived {
            self.held_intent = Some(order.intent);
            self.held_issued_day = Some(order.issued_day);
            self.log(CampaignEventKind::OrderArrived(order.intent.kind));
        }
    }

    fn update_report(&mut self) {
        let a = self.armies[0].node;
        let b = self.armies[1].node;
        if a.abs_diff(b) <= SCOUT_RANGE {
            let sigma = 0.05 * (1.0 + a.abs_diff(b) as f64);
            let noise = (sigma * sample_normal(&mut self.rng)).exp();
            self.report = Some(ContactReport {
                node: b,
                estimated_size: self.armies[1].size * noise,
                age_days: 0,
            });
        } else if let Some(report) = &mut self.report {
            report.age_days += 1;
        }
    }

    fn enemy_report_of_a(&mut self) -> ContactReport {
        let noise = (0.08 * sample_normal(&mut self.rng)).exp();
        ContactReport {
            node: self.armies[0].node,
            estimated_size: self.armies[0].size * noise,
            age_days: 0,
        }
    }

    fn move_army(&mut self, side: Side, step: i8) {
        let other = self.armies[side.other().index()].node;
        let army = &mut self.armies[side.index()];
        army.moved = false;
        if step == 0 {
            return;
        }
        let target = (army.node as i64 + step as i64).clamp(0, NODE_COUNT as i64 - 1) as usize;
        if target == army.node {
            return;
        }
        // An army never crosses the other without meeting it.
        let crosses = (army.node < other) != (target < other) && target != other;
        if crosses {
            return;
        }
        army.node = target;
        army.moved = true;
    }

    fn apply_attrition(&mut self) {
        for side in Side::BOTH {
            let node = self.armies[side.index()].node;
            let state = self.supply_at(side, node);
            let army = &mut self.armies[side.index()];
            let previous = army.supply;
            army.supply = state;
            if state == SupplyState::Fed {
                army.retreating = false;
            }
            let (men, cohesion) = match state {
                SupplyState::Fed => (0.0, 0.015),
                SupplyState::Strained => (0.004, -0.01),
                SupplyState::Starving => (0.02, -0.03),
            };
            army.size *= 1.0 - men;
            army.cohesion = (army.cohesion + cohesion).clamp(0.0, 0.9);
            army.fatigue = if army.moved {
                (army.fatigue + 0.04).min(1.0)
            } else {
                (army.fatigue - 0.05).max(0.0)
            };
            army.fortification = if army.moved {
                0.0
            } else {
                (army.fortification + 0.15).min(0.6)
            };
            if state != SupplyState::Fed && state != previous {
                self.log(CampaignEventKind::Hungry(side, state));
            }
        }
    }

    fn capture_depots(&mut self) {
        for side in Side::BOTH {
            let node = self.armies[side.index()].node;
            let enemy_here = self.armies[side.other().index()].node == node;
            let before = self.depots.len();
            self.depots
                .retain(|d| !(d.node == node && d.owner != side && !enemy_here));
            if self.depots.len() < before {
                self.log(CampaignEventKind::DepotSeized(side));
            }
        }
    }

    /// Advances one day: orders arrive, commanders decide, armies move, supply bites.
    pub fn step_day(&mut self) {
        if self.battle_pending {
            return;
        }
        self.day += 1;
        self.deliver_orders();
        self.update_report();
        let decision = self.command(Side::A, self.held_intent, self.report);
        let enemy_report = self.enemy_report_of_a();
        let enemy_intent = Intent {
            kind: IntentKind::AdvanceIfEnemyWeak,
            threshold: 1.15,
        };
        let enemy_decision = self.command(Side::B, Some(enemy_intent), Some(enemy_report));
        for (side, d) in [(Side::A, decision), (Side::B, enemy_decision)] {
            if d.reason == Reason::SupplyFallback {
                self.armies[side.index()].retreating = true;
            }
        }
        self.last_decision = decision;
        self.enemy_decision = enemy_decision;
        self.move_army(Side::A, decision.step);
        self.move_army(Side::B, enemy_decision.step);
        self.apply_attrition();
        self.capture_depots();
        self.detect_contact();
    }

    fn command(
        &self,
        side: Side,
        intent: Option<Intent>,
        report: Option<ContactReport>,
    ) -> Decision {
        let army = &self.armies[side.index()];
        let forward: i64 = if side == Side::A { 1 } else { -1 };
        let ahead = (army.node as i64 + forward).clamp(0, NODE_COUNT as i64 - 1) as usize;
        decide(
            army,
            intent,
            report,
            self.nearest_depot(side),
            false,
            self.supply_at(side, ahead),
        )
    }

    fn detect_contact(&mut self) {
        let node = self.armies[0].node;
        if node != self.armies[1].node {
            return;
        }
        self.battle_pending = true;
        self.last_decision.reason = Reason::InContact;
        self.log(CampaignEventKind::Contact(node));
    }

    /// Builds the battle for the armies in contact; the one that did not move is the defender.
    pub fn battle_setup(&self) -> BattleSetup {
        let node = self.armies[0].node;
        let defender = if self.armies[1].moved && !self.armies[0].moved {
            Side::A
        } else {
            Side::B
        };
        BattleSetup {
            terrain: self.nodes[node],
            forces: [self.armies[0].to_force(), self.armies[1].to_force()],
            defender,
            surprise: None,
            flanking: None,
            forced_leader_loss: None,
        }
    }

    /// Starts the pending battle.
    pub fn start_battle(&self) -> Option<Battle> {
        self.battle_pending
            .then(|| Battle::new(self.battle_setup(), self.seed ^ u64::from(self.day)))
    }

    /// Applies a finished battle: strengths, cohesion, and the loser's retreat.
    pub fn apply_battle(&mut self, battle: &Battle) {
        if battle.phase != Phase::Finished {
            return;
        }
        for side in Side::BOTH {
            let army = &mut self.armies[side.index()];
            army.size = battle.forces[side.index()].size;
            army.cohesion = battle.forces[side.index()].cohesion;
        }
        if let Some(loser) = battle.loser() {
            let back: i64 = if loser == Side::A { -1 } else { 1 };
            let army = &mut self.armies[loser.index()];
            army.node = (army.node as i64 + 2 * back).clamp(0, NODE_COUNT as i64 - 1) as usize;
        }
        self.battle_pending = false;
        self.armies[0].fortification = 0.0;
        self.armies[1].fortification = 0.0;
        self.log(CampaignEventKind::BattleResolved(battle.winner));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_days(campaign: &mut Campaign, days: u32) {
        for _ in 0..days {
            campaign.step_day();
        }
    }

    #[test]
    fn supply_falls_with_distance_from_depot() {
        let c = Campaign::new(1);
        let near = c.supply_fraction(Side::A, 3);
        let far = c.supply_fraction(Side::A, 8);
        assert!(near > far);
        assert_eq!(c.supply_at(Side::A, 3), SupplyState::Fed);
        assert_eq!(c.supply_at(Side::A, 9), SupplyState::Starving);
    }

    #[test]
    fn out_of_supply_army_loses_strength_and_cohesion() {
        let mut fed = Campaign::new(2);
        let mut starving = Campaign::new(2);
        starving.armies[0].node = 9;
        starving.armies[0].fatigue = 0.0;
        starving.armies[1].node = 12;
        fed.armies[1].node = 12;
        let size_before = starving.armies[0].size;
        for _ in 0..5 {
            starving.apply_attrition();
            fed.apply_attrition();
        }
        assert_eq!(starving.armies[0].supply, SupplyState::Starving);
        assert!(starving.armies[0].size < 0.92 * size_before);
        assert!(fed.armies[0].size > 0.999 * size_before);
        assert!(starving.armies[0].cohesion < fed.armies[0].cohesion);
    }

    #[test]
    fn orders_arrive_after_command_delay() {
        let mut c = Campaign::new(3);
        c.send_order(Intent::hold_river());
        let eta = c.pending[0].arrives_day;
        assert!(eta >= 3);
        run_days(&mut c, eta - 1);
        assert!(c.held_intent.is_none());
        assert_eq!(c.last_decision.reason, Reason::NoOrder);
        c.step_day();
        assert!(c.held_intent.is_some());
    }

    #[test]
    fn delay_grows_with_distance_from_capital() {
        let c = Campaign::new(3);
        assert!(c.order_delay_to(8) > c.order_delay_to(3));
    }

    #[test]
    fn commander_adapts_to_starvation_within_intent() {
        let mut c = Campaign::new(4);
        c.armies[0].node = 9;
        c.armies[1].node = 12;
        c.armies[0].supply = SupplyState::Starving;
        let decision = decide(
            &c.armies[0],
            Some(Intent {
                kind: IntentKind::Advance,
                threshold: 1.0,
            }),
            None,
            c.nearest_depot(Side::A),
            false,
            SupplyState::Fed,
        );
        assert_eq!(decision.reason, Reason::SupplyFallback);
        assert_eq!(decision.step, -1);
    }

    #[test]
    fn withdraw_intent_retreats_when_outnumbered() {
        let c = Campaign::new(5);
        let report = ContactReport {
            node: 6,
            estimated_size: 12_000.0,
            age_days: 0,
        };
        let decision = decide(
            &c.armies[0],
            Some(Intent {
                kind: IntentKind::WithdrawIfOutnumbered,
                threshold: 1.2,
            }),
            Some(report),
            c.nearest_depot(Side::A),
            false,
            SupplyState::Fed,
        );
        assert_eq!(decision.reason, Reason::Outnumbered);
    }

    #[test]
    fn armies_meet_and_battle_applies() {
        let mut c = Campaign::new(6);
        c.send_order(Intent {
            kind: IntentKind::Advance,
            threshold: 1.0,
        });
        run_days(&mut c, 12);
        assert!(c.battle_pending);
        let mut battle = c.start_battle().unwrap();
        battle.run_to_end();
        c.apply_battle(&battle);
        assert!(!c.battle_pending);
        assert_ne!(c.armies[0].node, c.armies[1].node);
    }

    #[test]
    fn shaken_army_falls_back_to_recover() {
        let mut c = Campaign::new(8);
        c.armies[0].cohesion = 0.2;
        let decision = decide(
            &c.armies[0],
            Some(Intent::hold_river()),
            None,
            c.nearest_depot(Side::A),
            false,
            SupplyState::Fed,
        );
        assert_eq!(decision.reason, Reason::Shaken);
        assert_eq!(decision.step, -1);
    }

    #[test]
    fn disciplined_commander_halts_before_leaving_supply() {
        let mut c = Campaign::new(8);
        c.armies[0].initiative = 0.9;
        let advance = Some(Intent {
            kind: IntentKind::Advance,
            threshold: 1.0,
        });
        let decision = decide(
            &c.armies[0],
            advance,
            None,
            c.nearest_depot(Side::A),
            false,
            SupplyState::Starving,
        );
        assert_eq!(decision.reason, Reason::SupplyHalt);
        c.armies[0].initiative = 0.6;
        let obedient = decide(
            &c.armies[0],
            advance,
            None,
            c.nearest_depot(Side::A),
            false,
            SupplyState::Starving,
        );
        assert_eq!(obedient.step, 1);
    }

    #[test]
    fn retreat_continues_until_fed_again() {
        let mut c = Campaign::new(8);
        c.armies[0].node = 8;
        c.armies[0].retreating = true;
        c.armies[0].supply = SupplyState::Strained;
        let decision = c.command(
            Side::A,
            Some(Intent {
                kind: IntentKind::Advance,
                threshold: 1.0,
            }),
            None,
        );
        assert_eq!(decision.reason, Reason::SupplyFallback);
    }

    #[test]
    fn campaign_is_deterministic() {
        let mut a = Campaign::new(7);
        let mut b = Campaign::new(7);
        for c in [&mut a, &mut b] {
            c.send_order(Intent::hold_river());
            run_days(c, 10);
        }
        assert_eq!(a.armies[0].node, b.armies[0].node);
        assert_eq!(a.armies[1].size, b.armies[1].size);
        assert_eq!(a.report, b.report);
    }
}
