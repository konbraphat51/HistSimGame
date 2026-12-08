//! Simulation of polities holding, discovering, spreading and losing knowledge nodes.

use super::catalog::{
    CULTIVATION, Component, IRRIGATION, NODES, NUMERALS, PLOUGH, PRINTING, Resource, Style, WRITING,
};
use crate::rng::RngSplitMix;

/// Number of knowledge nodes.
pub const NODE_COUNT: usize = NODES.len();
/// Awareness level at which a polity counts as knowing that a node exists.
pub const KNOWN: f64 = 0.3;
/// Years that one simulation step covers.
pub const STEP_YEARS: i32 = 100;
/// Calendar year of step zero.
pub const START_YEAR: i32 = -10_000;
/// Tacit level below which a practice has vanished.
const VANISH: f64 = 0.02;
/// Steps that a funded node keeps its hazard bonus.
const FUNDING_STEPS: u32 = 10;
/// Number of steps between new funding units.
const FUNDING_PERIOD: u32 = 10;
/// Global calibration of the discovery hazard.
const HAZARD_SCALE: f64 = 0.35;

/// What a polity holds for one node: the four components plus bookkeeping.
#[derive(Clone, Debug, Default)]
pub struct NodeState {
    /// Knowing that the node exists ("they have iron").
    pub awareness: f64,
    /// Knowledge written down or diagrammed.
    pub codified: f64,
    /// Skill held by living carriers.
    pub tacit: f64,
    /// Tools, artefacts and infrastructure that embody the knowledge.
    pub embodied: f64,
    /// True while carriers are fewer than the maintenance level.
    pub shortage: bool,
    /// How the polity came to practise the node.
    pub origin: Option<Origin>,
}

impl NodeState {
    /// Value of one component.
    pub fn component(&self, component: Component) -> f64 {
        match component {
            Component::Awareness => self.awareness,
            Component::Codified => self.codified,
            Component::Tacit => self.tacit,
            Component::Embodied => self.embodied,
        }
    }
}

/// How a polity came to hold a node.
#[derive(Clone, Debug)]
pub enum Origin {
    /// Discovered at `step` with the recorded hazard factors.
    Discovered {
        step: u32,
        independent: bool,
        breakdown: HazardBreakdown,
    },
    /// Learned from polity `from` at `step`.
    Learned { step: u32, from: usize },
}

/// Factors of the discovery hazard `h = h0 · r · E · C · I · S · awareness · funding`.
#[derive(Clone, Debug, Default)]
pub struct HazardBreakdown {
    /// Base hazard of the node, calibrated.
    pub base: f64,
    /// Readiness from soft prerequisites.
    pub readiness: f64,
    /// People exploring the field.
    pub explorers: f64,
    /// Explorer factor `(L / L_ref)^φ`.
    pub explorer_factor: f64,
    /// Effective network size (own population plus connected populations).
    pub network: f64,
    /// Connectivity factor `(C / C_ref)^ψ`.
    pub connectivity_factor: f64,
    /// Institutional fit of the style and institutions for the field.
    pub institutions: f64,
    /// 1 when the hard prerequisites hold, otherwise 0.
    pub suitability: f64,
    /// Hard prerequisites that are not accessible.
    pub missing: Vec<Resource>,
    /// Existence-proof factor from awareness.
    pub awareness_boost: f64,
    /// Funding factor.
    pub funding: f64,
    /// Resulting hazard.
    pub hazard: f64,
    /// Probability of discovery in one step.
    pub probability: f64,
}

/// Why a practised node is maintained or decays.
#[derive(Clone, Debug, Default)]
pub struct PracticeBreakdown {
    /// Carriers from the polity itself.
    pub carriers_own: f64,
    /// Carriers contributed through open channels.
    pub carriers_network: f64,
    /// Carriers required to maintain the tacit component.
    pub required: f64,
    /// Effective practice level in [0, 1].
    pub practice: f64,
    /// Hard prerequisites that are not accessible.
    pub missing: Vec<Resource>,
}

/// A bidirectional contact between two polities.
#[derive(Clone, Debug)]
pub struct Channel {
    pub a: usize,
    pub b: usize,
    /// Information leakage of the channel.
    pub leakage: f64,
    /// Contact volume, also the share of traded goods.
    pub volume: f64,
}

/// An abstract polity.
#[derive(Clone, Debug)]
pub struct Polity {
    /// Index used for the letter label.
    pub index: usize,
    /// Physical setting, English.
    pub terrain_en: &'static str,
    /// Physical setting, Japanese.
    pub terrain_ja: &'static str,
    pub population: f64,
    /// Population the land supports without cultivation.
    pub base_capacity: f64,
    /// Institutional development in [0, 1].
    pub institutions: f64,
    pub style: Style,
    /// Resources the polity holds itself.
    pub resources: Vec<Resource>,
    pub knowledge: Vec<NodeState>,
    /// Remaining steps of funding per node.
    pub funded: Vec<u32>,
}

/// One entry of the event log.
#[derive(Clone, Debug)]
pub struct Event {
    pub step: u32,
    pub kind: EventKind,
}

/// What happened.
#[derive(Clone, Debug)]
pub enum EventKind {
    Discovered {
        polity: usize,
        node: usize,
        independent: bool,
        breakdown: HazardBreakdown,
    },
    AwarenessSpread {
        from: usize,
        to: usize,
        node: usize,
    },
    Learned {
        from: usize,
        to: usize,
        node: usize,
        component: Component,
    },
    Shortage {
        polity: usize,
        node: usize,
        carriers: f64,
        required: f64,
    },
    Lost {
        polity: usize,
        node: usize,
    },
    Plague {
        polity: usize,
        before: f64,
        after: f64,
    },
    Isolated {
        polity: usize,
    },
    Reconnected {
        polity: usize,
    },
    StyleChanged {
        polity: usize,
        style: Style,
    },
    Funded {
        polity: usize,
        node: usize,
    },
}

struct Template {
    terrain_en: &'static str,
    terrain_ja: &'static str,
    style: Style,
    population: f64,
    resources: &'static [Resource],
}

use Resource::*;

const TEMPLATES: [Template; 5] = [
    Template {
        terrain_en: "river valley",
        terrain_ja: "河谷",
        style: Style::Tributary,
        population: 1500.0,
        resources: &[Clay, Grain, River, Fibre, Copper],
    },
    Template {
        terrain_en: "highlands",
        terrain_ja: "高地",
        style: Style::Band,
        population: 600.0,
        resources: &[Copper, Tin, Iron, Timber, Clay],
    },
    Template {
        terrain_en: "coast",
        terrain_ja: "海岸",
        style: Style::Market,
        population: 900.0,
        resources: &[Coast, Timber, Fibre, Tin, Clay],
    },
    Template {
        terrain_en: "steppe",
        terrain_ja: "草原",
        style: Style::Band,
        population: 700.0,
        resources: &[Grain, Iron, Timber, Fibre],
    },
    Template {
        terrain_en: "island",
        terrain_ja: "島",
        style: Style::Theocratic,
        population: 250.0,
        resources: &[Coast, Fibre, Clay, Timber],
    },
];

const CHANNEL_PAIRS: [(usize, usize); 6] = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 0), (0, 2)];

/// The whole simulation: polities, channels, event log and a seeded generator.
#[derive(Clone, Debug)]
pub struct KnowledgeWorld {
    pub step: u32,
    pub polities: Vec<Polity>,
    pub channels: Vec<Channel>,
    /// True while a polity has cut all its channels.
    pub isolated: Vec<bool>,
    /// Index of the player's polity.
    pub player: usize,
    /// Funding units the player may spend.
    pub funds: u32,
    pub events: Vec<Event>,
    rng: RngSplitMix,
}

impl KnowledgeWorld {
    /// Creates a world; the seed shuffles which setting each polity gets and perturbs sizes and channels.
    pub fn new(seed: u64) -> Self {
        let mut rng = RngSplitMix::new(seed ^ 0x6B6E_6F77_6C65_6467);
        let mut order: Vec<usize> = (0..TEMPLATES.len()).collect();
        for i in (1..order.len()).rev() {
            order.swap(i, (rng.next_u64() % (i as u64 + 1)) as usize);
        }
        let polities = order
            .iter()
            .enumerate()
            .map(|(index, &t)| Self::make_polity(index, &TEMPLATES[t], &mut rng))
            .collect();
        let channels = CHANNEL_PAIRS
            .iter()
            .map(|&(a, b)| Channel {
                a,
                b,
                leakage: 0.3 + 0.5 * rng.next_f64(),
                volume: 0.3 + 0.5 * rng.next_f64(),
            })
            .collect();
        Self {
            step: 0,
            polities,
            channels,
            isolated: vec![false; TEMPLATES.len()],
            player: 0,
            funds: 3,
            events: Vec::new(),
            rng,
        }
    }

    fn make_polity(index: usize, template: &Template, rng: &mut RngSplitMix) -> Polity {
        let population = template.population * (0.85 + 0.3 * rng.next_f64());
        let mut knowledge = vec![NodeState::default(); NODE_COUNT];
        knowledge[0] = NodeState {
            awareness: 1.0,
            tacit: 0.7,
            embodied: 0.3,
            ..NodeState::default()
        };
        Polity {
            index,
            terrain_en: template.terrain_en,
            terrain_ja: template.terrain_ja,
            population: population * 0.8,
            base_capacity: population * 1.4,
            institutions: if template.style == Style::Band {
                0.2
            } else {
                0.4
            },
            style: template.style,
            resources: template.resources.to_vec(),
            knowledge,
            funded: vec![0; NODE_COUNT],
        }
    }

    /// Calendar year of a step.
    pub fn year_of(&self, step: u32) -> i32 {
        START_YEAR + step as i32 * STEP_YEARS
    }

    /// Calendar year of the current step.
    pub fn year(&self) -> i32 {
        START_YEAR + self.step as i32 * STEP_YEARS
    }

    /// True while the channel carries traffic (neither end is isolated).
    pub fn channel_open(&self, channel: &Channel) -> bool {
        !self.isolated[channel.a] && !self.isolated[channel.b]
    }

    /// Open channels of a polity as (neighbour, channel).
    pub fn open_neighbours(&self, polity: usize) -> Vec<(usize, &Channel)> {
        self.channels
            .iter()
            .filter(|c| self.channel_open(c) && (c.a == polity || c.b == polity))
            .map(|c| (if c.a == polity { c.b } else { c.a }, c))
            .collect()
    }

    /// Access to a resource in [0, 1]: 1 when held, otherwise the best trade share of a neighbour holding it.
    pub fn access(&self, polity: usize, resource: Resource) -> f64 {
        if self.polities[polity].resources.contains(&resource) {
            return 1.0;
        }
        self.open_neighbours(polity)
            .iter()
            .filter(|(q, _)| self.polities[*q].resources.contains(&resource))
            .map(|(_, c)| c.volume)
            .fold(0.0, f64::max)
    }

    /// Hard prerequisites of a node that the polity cannot reach (access below 0.5).
    pub fn missing_resources(&self, polity: usize, node: usize) -> Vec<Resource> {
        NODES[node]
            .hard
            .iter()
            .copied()
            .filter(|&r| self.access(polity, r) < 0.5)
            .collect()
    }

    /// Whether the player knows that the node exists.
    pub fn known_by_player(&self, node: usize) -> bool {
        self.polities[self.player].knowledge[node].awareness >= KNOWN
    }

    /// Literacy of a polity: its tacit level of Writing.
    pub fn literacy(&self, polity: usize) -> f64 {
        self.polities[polity].knowledge[WRITING].tacit
    }

    /// Effective practice level of a node in [0, 1]; zero without access to its resources.
    pub fn practice(&self, polity: usize, node: usize) -> f64 {
        if !self.missing_resources(polity, node).is_empty() {
            return 0.0;
        }
        let state = &self.polities[polity].knowledge[node];
        let written = state.codified
            * self
                .literacy(polity)
                .max(if node == WRITING { 1.0 } else { 0.0 });
        (0.6 * state.tacit + 0.25 * written + 0.15 * state.embodied).clamp(0.0, 1.0)
    }

    /// Readiness from soft prerequisites: product of practice^weight.
    pub fn readiness(&self, polity: usize, node: usize) -> f64 {
        NODES[node]
            .soft
            .iter()
            .map(|&(j, w)| self.practice(polity, j).powf(w))
            .product()
    }

    /// Specialists and explorers of a polity.
    pub fn workforce(&self, polity: usize) -> f64 {
        let p = &self.polities[polity];
        p.population * p.style.profile().specialization * (0.5 + 0.5 * p.institutions)
    }

    /// Carriers one polity can devote to each active node (the workforce is shared among them).
    fn carriers_per_node(&self, polity: usize) -> f64 {
        let active = self.polities[polity]
            .knowledge
            .iter()
            .filter(|s| s.tacit >= VANISH)
            .count();
        self.workforce(polity) / (1.0 + 0.08 * active as f64)
    }

    /// Carriers needed to maintain a node.
    pub fn required_carriers(node: usize) -> f64 {
        NODES[node].tacit_min * (1.0 + NODES[node].difficulty)
    }

    fn network_carriers(&self, polity: usize, node: usize, per_node: &[f64]) -> f64 {
        self.open_neighbours(polity)
            .iter()
            .filter(|(q, _)| {
                self.polities[*q].knowledge[node].tacit > 0.3 && self.practice(*q, node) > 0.1
            })
            .map(|(q, c)| c.volume * 0.5 * per_node[*q])
            .sum()
    }

    /// Breakdown of the maintenance of a node in a polity.
    pub fn practice_breakdown(&self, polity: usize, node: usize) -> PracticeBreakdown {
        let per_node: Vec<f64> = (0..self.polities.len())
            .map(|p| self.carriers_per_node(p))
            .collect();
        self.practice_breakdown_with(polity, node, &per_node)
    }

    fn practice_breakdown_with(
        &self,
        polity: usize,
        node: usize,
        per_node: &[f64],
    ) -> PracticeBreakdown {
        let missing = self.missing_resources(polity, node);
        let own = if missing.is_empty() {
            per_node[polity]
        } else {
            0.0
        };
        PracticeBreakdown {
            carriers_own: own,
            carriers_network: self.network_carriers(polity, node, per_node),
            required: Self::required_carriers(node),
            practice: self.practice(polity, node),
            missing,
        }
    }

    /// Discovery hazard of a node for a polity with its factors.
    pub fn hazard(&self, polity: usize, node: usize) -> HazardBreakdown {
        let def = &NODES[node];
        let p = &self.polities[polity];
        let missing = self.missing_resources(polity, node);
        let explorers = self.workforce(polity);
        let network = p.population
            + self
                .open_neighbours(polity)
                .iter()
                .map(|(q, c)| c.volume * self.polities[*q].population)
                .sum::<f64>();
        let fit = p.style.profile().fit[def.field.index()];
        let funding = if p.funded[node] > 0 { 3.0 } else { 1.0 };
        let mut b = HazardBreakdown {
            base: HAZARD_SCALE * def.base_hazard,
            readiness: self.readiness(polity, node),
            explorers,
            explorer_factor: (explorers / 20.0).sqrt(),
            network,
            connectivity_factor: (network / 500.0).powf(0.25),
            institutions: fit * (0.6 + 0.8 * p.institutions),
            suitability: if missing.is_empty() { 1.0 } else { 0.0 },
            missing,
            awareness_boost: 1.0 + 3.0 * p.knowledge[node].awareness,
            funding,
            ..HazardBreakdown::default()
        };
        b.hazard = b.base
            * b.readiness
            * b.explorer_factor
            * b.connectivity_factor
            * b.institutions
            * b.suitability
            * b.awareness_boost
            * b.funding;
        b.probability = 1.0 - (-b.hazard).exp();
        b
    }

    /// Advances the world by one step (100 years).
    pub fn step(&mut self) {
        self.grow_populations();
        self.maintain_knowledge();
        self.roll_discoveries();
        self.diffuse();
        self.update_institutions_and_funds();
        self.step += 1;
    }

    fn log(&mut self, kind: EventKind) {
        self.events.push(Event {
            step: self.step,
            kind,
        });
    }

    fn grow_populations(&mut self) {
        for p in 0..self.polities.len() {
            let pr = |n: usize| self.practice(p, n);
            let capacity = self.polities[p].base_capacity
                * (1.0 + pr(CULTIVATION) + 0.5 * pr(IRRIGATION) + 0.3 * pr(PLOUGH));
            let pop = &mut self.polities[p].population;
            *pop = (*pop + 0.03 * *pop * (1.0 - *pop / capacity)).max(10.0);
        }
    }

    fn maintain_knowledge(&mut self) {
        let per_node: Vec<f64> = (0..self.polities.len())
            .map(|p| self.carriers_per_node(p))
            .collect();
        let mut next = Vec::new();
        let mut events = Vec::new();
        for p in 0..self.polities.len() {
            let row: Vec<NodeState> = (0..NODE_COUNT)
                .map(|k| self.next_state(p, k, &per_node, &mut events))
                .collect();
            next.push(row);
        }
        for (p, row) in next.into_iter().enumerate() {
            self.polities[p].knowledge = row;
        }
        for kind in events {
            self.log(kind);
        }
    }

    fn next_state(
        &self,
        p: usize,
        k: usize,
        per_node: &[f64],
        events: &mut Vec<EventKind>,
    ) -> NodeState {
        let pol = &self.polities[p];
        let def = &NODES[k];
        let profile = pol.style.profile();
        let mut s = pol.knowledge[k].clone();
        let breakdown = self.practice_breakdown_with(p, k, per_node);
        let accessible = breakdown.missing.is_empty();
        let carriers = breakdown.carriers_own + breakdown.carriers_network;
        let ratio = carriers / breakdown.required;
        let had_practice = s.tacit >= VANISH;
        if had_practice {
            if ratio >= 1.0 {
                s.tacit += 0.10 * (1.0 - s.tacit) * ratio.min(2.0) / 2.0;
                s.shortage = false;
            } else {
                s.tacit -= 0.08 * profile.decay * (1.0 - ratio);
                if !s.shortage && s.tacit > 0.2 {
                    events.push(EventKind::Shortage {
                        polity: p,
                        node: k,
                        carriers,
                        required: breakdown.required,
                    });
                }
                s.shortage = true;
            }
            if s.tacit < VANISH {
                s.tacit = 0.0;
                s.shortage = false;
                s.origin = None;
                events.push(EventKind::Lost { polity: p, node: k });
            }
        } else {
            s.tacit = 0.0;
            let source = s.codified.max(s.embodied);
            if accessible && ratio >= 1.0 && source > 0.1 {
                s.tacit = 0.04 * source + VANISH;
            }
        }
        if s.tacit > 0.3 && accessible {
            s.embodied += 0.04 * (s.tacit - s.embodied).max(0.0);
        } else {
            s.embodied -= 0.01 * profile.decay;
        }
        let literacy = self.literacy(p);
        let printing = self.practice(p, PRINTING);
        if s.tacit > 0.3 {
            let rate = 0.015
                * profile.codify
                * def.codifiability
                * (0.15 + 1.6 * literacy + 1.2 * printing);
            s.codified += rate * (1.0 - s.codified);
        }
        s.codified -= 0.003 * (1.0 - literacy);
        s.codified = s.codified.clamp(0.0, 1.0);
        s.embodied = s.embodied.clamp(0.0, 1.0);
        s.tacit = s.tacit.clamp(0.0, 1.0);
        let base = s.tacit.max(s.codified).max(s.embodied);
        let floor = if s.awareness >= KNOWN { KNOWN } else { 0.0 };
        s.awareness = base.max((s.awareness - 0.004).max(floor));
        s
    }

    fn roll_discoveries(&mut self) {
        let mut hits = Vec::new();
        for p in 0..self.polities.len() {
            for k in 0..NODE_COUNT {
                if self.polities[p].knowledge[k].tacit >= VANISH {
                    continue;
                }
                let breakdown = self.hazard(p, k);
                if self.rng.next_f64() < breakdown.probability {
                    hits.push((p, k, breakdown));
                }
            }
        }
        for (p, k, breakdown) in hits {
            let state = &mut self.polities[p].knowledge[k];
            let independent = state.awareness < KNOWN;
            state.tacit = state.tacit.max(0.15);
            state.embodied = state.embodied.max(0.05);
            state.awareness = 1.0;
            state.origin = Some(Origin::Discovered {
                step: self.step,
                independent,
                breakdown: breakdown.clone(),
            });
            self.log(EventKind::Discovered {
                polity: p,
                node: k,
                independent,
                breakdown,
            });
        }
    }

    fn diffuse(&mut self) {
        let snapshot = self.clone();
        for ci in 0..self.channels.len() {
            let channel = self.channels[ci].clone();
            if !snapshot.channel_open(&channel) {
                continue;
            }
            for (src, dst) in [(channel.a, channel.b), (channel.b, channel.a)] {
                for k in 0..NODE_COUNT {
                    if snapshot.practice(src, k) >= 0.1 {
                        self.transfer(&snapshot, &channel, src, dst, k);
                    }
                }
            }
        }
    }

    fn transfer(
        &mut self,
        snap: &KnowledgeWorld,
        channel: &Channel,
        src: usize,
        dst: usize,
        k: usize,
    ) {
        let def = &NODES[k];
        let openness = snap.polities[dst].style.profile().openness;
        let absorb = 0.2 + 0.8 * snap.readiness(dst, k);
        let s_src = &snap.polities[src].knowledge[k];
        let s_dst = &snap.polities[dst].knowledge[k];
        let r_aw = self.rng.next_f64();
        let r_tacit = self.rng.next_f64();
        let r_code = self.rng.next_f64();
        let r_emb = self.rng.next_f64();
        let step = self.step;
        let mut events = Vec::new();
        let d = &mut self.polities[dst].knowledge[k];
        if r_aw < (channel.leakage * openness * 0.3).min(0.9) && d.awareness < 0.6 {
            if s_dst.awareness < KNOWN {
                events.push(EventKind::AwarenessSpread {
                    from: src,
                    to: dst,
                    node: k,
                });
            }
            d.awareness = 0.6;
        }
        let aware = d.awareness >= KNOWN;
        let accessible = snap.missing_resources(dst, k).is_empty();
        let p_tacit = channel.leakage
            * channel.volume
            * 0.12
            * openness
            * absorb
            * (0.15 + 0.85 * def.observability);
        if aware && accessible && s_src.tacit > 0.3 && s_src.tacit > d.tacit && r_tacit < p_tacit {
            if snap.practice(dst, k) < 0.1 {
                d.origin = Some(Origin::Learned { step, from: src });
                events.push(EventKind::Learned {
                    from: src,
                    to: dst,
                    node: k,
                    component: Component::Tacit,
                });
            }
            d.tacit = (d.tacit + 0.25 * (s_src.tacit - d.tacit)).max(0.1);
            d.awareness = 1.0;
        }
        let literacy = snap.literacy(dst);
        let printing = snap.practice(src, PRINTING);
        let p_code = channel.leakage
            * channel.volume
            * 0.2
            * def.codifiability
            * openness
            * absorb
            * (0.3 + 0.7 * literacy)
            * (1.0 + printing);
        if s_src.codified > 0.1 && s_src.codified > d.codified && r_code < p_code.min(0.9) {
            if s_dst.codified < 0.1 {
                events.push(EventKind::Learned {
                    from: src,
                    to: dst,
                    node: k,
                    component: Component::Codified,
                });
            }
            d.codified += 0.3 * (s_src.codified - d.codified);
            d.awareness = 1.0;
        }
        if s_src.embodied > 0.2 && s_src.embodied > d.embodied && r_emb < channel.volume * 0.2 {
            d.embodied += 0.2 * (s_src.embodied - d.embodied);
            d.awareness = d.awareness.max(0.6);
        }
        for kind in events {
            self.log(kind);
        }
    }

    fn update_institutions_and_funds(&mut self) {
        for p in 0..self.polities.len() {
            let target = 0.3 + 0.4 * self.literacy(p) + 0.2 * self.practice(p, NUMERALS);
            let inst = &mut self.polities[p].institutions;
            *inst += 0.02 * (target - *inst);
            for f in &mut self.polities[p].funded {
                *f = f.saturating_sub(1);
            }
        }
        if (self.step + 1).is_multiple_of(FUNDING_PERIOD) {
            self.funds = (self.funds + 1).min(5);
        }
    }

    /// Cuts all channels of a polity, or reconnects it when already isolated.
    pub fn toggle_isolation(&mut self, polity: usize) {
        self.isolated[polity] = !self.isolated[polity];
        let kind = if self.isolated[polity] {
            EventKind::Isolated { polity }
        } else {
            EventKind::Reconnected { polity }
        };
        self.log(kind);
    }

    /// A plague kills 60 percent of a polity's population.
    pub fn plague(&mut self, polity: usize) {
        let before = self.polities[polity].population;
        let after = (before * 0.4).max(10.0);
        self.polities[polity].population = after;
        self.log(EventKind::Plague {
            polity,
            before,
            after,
        });
    }

    /// Switches a polity to the next research style; institutions are disrupted.
    pub fn cycle_style(&mut self, polity: usize) {
        let p = &mut self.polities[polity];
        p.style = p.style.next();
        p.institutions *= 0.8;
        let style = p.style;
        self.log(EventKind::StyleChanged { polity, style });
    }

    /// Spends one funding unit to triple the player's discovery hazard for a node for ten steps.
    pub fn fund(&mut self, node: usize) -> bool {
        let player = self.player;
        if self.funds == 0 || self.polities[player].knowledge[node].tacit >= VANISH {
            return false;
        }
        self.funds -= 1;
        self.polities[player].funded[node] = FUNDING_STEPS;
        self.log(EventKind::Funded {
            polity: player,
            node,
        });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::knowledge::{BRONZE, FIRE};

    fn pottery_world(isolate: bool, plague: bool) -> KnowledgeWorld {
        let mut w = KnowledgeWorld::new(7);
        for p in &mut w.polities {
            p.population = 300.0;
            p.base_capacity = 300.0;
            p.style = Style::Tributary;
            p.knowledge[2] = NodeState {
                awareness: 1.0,
                tacit: 0.8,
                embodied: 0.2,
                ..NodeState::default()
            };
        }
        w.polities[1].population = 3000.0;
        w.polities[1].base_capacity = 3000.0;
        w.isolated[0] = isolate;
        if plague {
            w.plague(0);
            w.polities[0].base_capacity = 40.0;
        }
        w
    }

    fn run(w: &mut KnowledgeWorld, steps: usize) {
        for _ in 0..steps {
            w.step();
        }
    }

    #[test]
    fn isolation_and_population_loss_decays_tacit_knowledge() {
        let mut isolated = pottery_world(true, true);
        let mut connected = pottery_world(false, false);
        run(&mut isolated, 40);
        run(&mut connected, 40);
        let lost = isolated.polities[0].knowledge[2].tacit;
        let kept = connected.polities[0].knowledge[2].tacit;
        assert!(
            lost < 0.2,
            "isolated small group should lose pottery, tacit {lost}"
        );
        assert!(
            kept > 0.5,
            "connected group should keep pottery, tacit {kept}"
        );
        assert!(isolated.events.iter().any(|e| matches!(
            e.kind,
            EventKind::Shortage {
                polity: 0,
                node: 2,
                ..
            }
        )));
    }

    #[test]
    fn hard_prerequisites_block_discovery() {
        let mut w = KnowledgeWorld::new(3);
        let p = 0;
        w.polities[p].resources.retain(|r| *r != Resource::Tin);
        for i in 0..w.isolated.len() {
            w.isolated[i] = i == p;
        }
        w.polities[p].knowledge[5] = NodeState {
            awareness: 1.0,
            tacit: 0.9,
            embodied: 0.9,
            ..NodeState::default()
        };
        let b = w.hazard(p, BRONZE);
        assert_eq!(b.hazard, 0.0);
        assert!(b.missing.contains(&Resource::Tin));
        run(&mut w, 150);
        assert!(w.polities[p].knowledge[BRONZE].tacit < VANISH);
    }

    #[test]
    fn trade_access_lifts_a_hard_prerequisite() {
        let mut w = KnowledgeWorld::new(3);
        w.polities[0].resources.retain(|r| *r != Resource::Tin);
        w.polities[1].resources.push(Resource::Tin);
        w.channels[0].volume = 0.7;
        assert!(w.missing_resources(0, BRONZE).is_empty());
        w.toggle_isolation(0);
        assert!(w.missing_resources(0, BRONZE).contains(&Resource::Tin));
    }

    #[test]
    fn same_seed_gives_same_history() {
        let mut a = KnowledgeWorld::new(11);
        let mut b = KnowledgeWorld::new(11);
        run(&mut a, 80);
        run(&mut b, 80);
        assert_eq!(format!("{:?}", a.events), format!("{:?}", b.events));
        assert_eq!(format!("{:?}", a.polities), format!("{:?}", b.polities));
        let mut c = KnowledgeWorld::new(12);
        run(&mut c, 80);
        assert_ne!(format!("{:?}", a.events), format!("{:?}", c.events));
    }

    #[test]
    fn knowledge_is_discovered_and_spreads_over_time() {
        let mut w = KnowledgeWorld::new(5);
        run(&mut w, 150);
        let discovered = w
            .events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Discovered { .. }))
            .count();
        let learned = w
            .events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Learned { .. }))
            .count();
        assert!(discovered >= 8, "discoveries: {discovered}");
        assert!(learned >= 2, "diffusion events: {learned}");
        assert!(w.polities.iter().all(|p| p.knowledge[FIRE].tacit > 0.3));
    }

    #[test]
    fn awareness_precedes_practice() {
        let mut w = KnowledgeWorld::new(5);
        run(&mut w, 150);
        let spread = w
            .events
            .iter()
            .any(|e| matches!(e.kind, EventKind::AwarenessSpread { .. }));
        assert!(spread);
    }
}
