//! Segmentary society scenario: complementary opposition in a nested lineage tree, where influence is only the consent of other segments.

use super::{ActionError, EventLog, LogLine, clamp01};
use crate::rng::RngSplitMix;

/// Number of minimal segments (2 maximal, 4 major, 8 minimal; Evans-Pritchard 1940).
pub const SEGMENTS: usize = 8;
/// Index of the player's minimal segment.
pub const PLAYER: usize = 0;
/// Seasons (incidents) in the scenario.
pub const SEASONS: u32 = 12;
/// Compensation for a killing in cattle (Nuer blood-wealth is about 40 head; Evans-Pritchard 1940).
pub const BLOOD_WEALTH: i32 = 40;
/// Fighters per minimal segment.
pub const FIGHTERS: u32 = 10;
/// Consent boost of every segment while an outside people threatens all (Sahlins 1961, predatory expansion).
const UNITY_BOOST: f64 = 0.3;
/// Share of the unity boost that remains each season after the threat ends.
const UNITY_DECAY: f64 = 0.4;
/// Chance of accepting compensation by level of opposition (closer kin settle more easily; Evans-Pritchard 1940).
const MEDIATION_BASE: [f64; 3] = [0.75, 0.55, 0.35];
/// Initial consent of other segments by level of opposition (nearer kin consent more).
const CONSENT_BY_LEVEL: [f64; 3] = [0.75, 0.5, 0.3];

/// Level of opposition between two minimal segments: 0 same, 1 same major, 2 same maximal, 3 different maximal.
pub fn level_between(a: usize, b: usize) -> u8 {
    if a == b {
        0
    } else if a / 2 == b / 2 {
        1
    } else if a / 4 == b / 4 {
        2
    } else {
        3
    }
}

/// Segments that stand with `segment` when it is opposed at `level` (4 = an outside people): complementary opposition.
pub fn coalition(segment: usize, level: u8) -> Vec<usize> {
    (0..SEGMENTS)
        .filter(|&s| s == segment || level >= 4 || level_between(segment, s) < level)
        .collect()
}

/// A killing that demands an answer this season.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Incident {
    /// Opposing minimal segment, or `None` for an outside people.
    pub opponent: Option<usize>,
    /// Level of opposition (1-3, or 4 for an outside people).
    pub level: u8,
    /// True if the dead man was ours.
    pub victim_is_us: bool,
}

/// Answer of one segment to the call for allies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Not asked yet.
    Silent,
    /// Joined the player.
    Joined,
    /// Declined.
    Refused,
}

/// State of the segmentary-society scenario.
pub struct SegmentarySim {
    season: u32,
    cattle: i32,
    men_lost: u32,
    base_consent: [f64; SEGMENTS],
    unity: f64,
    threat_start: u32,
    incident: Option<Incident>,
    replies: [Reply; SEGMENTS],
    open_feuds: u32,
    settled: u32,
    truces: u32,
    log: EventLog,
    rng: RngSplitMix,
}

impl SegmentarySim {
    /// Creates the scenario; the outside threat arrives in a seed-dependent season.
    pub fn new(seed: u64) -> Self {
        let mut rng = RngSplitMix::new(seed ^ 0x5E61);
        let mut base_consent = [1.0; SEGMENTS];
        for (s, consent) in base_consent.iter_mut().enumerate() {
            if s != PLAYER {
                let level = level_between(PLAYER, s) as usize;
                *consent = CONSENT_BY_LEVEL[level - 1] + (rng.next_f64() - 0.5) * 0.1;
            }
        }
        let threat_start = 5 + (rng.next_f64() * 3.0) as u32;
        let mut sim = Self {
            season: 1,
            cattle: 60,
            men_lost: 0,
            base_consent,
            unity: 0.0,
            threat_start,
            incident: None,
            replies: [Reply::Silent; SEGMENTS],
            open_feuds: 0,
            settled: 0,
            truces: 0,
            log: EventLog::default(),
            rng,
        };
        sim.begin_season(None);
        sim
    }

    /// Current season, starting at 1.
    pub fn season(&self) -> u32 {
        self.season
    }
    /// Cattle owned by the player's segment.
    pub fn cattle(&self) -> i32 {
        self.cattle
    }
    /// Men lost in fights.
    pub fn men_lost(&self) -> u32 {
        self.men_lost
    }
    /// The pending incident, if the scenario is running.
    pub fn incident(&self) -> Option<Incident> {
        self.incident
    }
    /// Replies of segments to the call for allies this season.
    pub fn replies(&self) -> &[Reply; SEGMENTS] {
        &self.replies
    }
    /// Event log with causes.
    pub fn log(&self) -> &EventLog {
        &self.log
    }
    /// Feuds ended by compensation.
    pub fn settled(&self) -> u32 {
        self.settled
    }
    /// True once all seasons are played.
    pub fn finished(&self) -> bool {
        self.season > SEASONS
    }
    /// True while an outside people threatens everyone.
    pub fn threat_active(&self) -> bool {
        self.incident.is_some_and(|i| i.level >= 4)
    }

    /// Consent of a segment toward the player, including the temporary unity of a common enemy; this is the player's `S_c`.
    pub fn consent(&self, segment: usize) -> f64 {
        clamp01(self.base_consent[segment] + self.unity)
    }

    /// Influence of the player: mean consent of the other segments.
    pub fn influence(&self) -> f64 {
        let others: f64 = (0..SEGMENTS)
            .filter(|&s| s != PLAYER)
            .map(|s| self.consent(s))
            .sum();
        others / (SEGMENTS - 1) as f64
    }

    /// Chance that `segment` answers the player's call this season.
    pub fn join_chance(&self, segment: usize) -> f64 {
        let Some(incident) = self.incident else {
            return 0.0;
        };
        if incident.level >= 4 {
            0.97
        } else if coalition(PLAYER, incident.level).contains(&segment) {
            0.35 + 0.6 * self.consent(segment)
        } else {
            0.04 * self.consent(segment)
        }
    }

    /// Calls the allies; each segment answers by its own consent and by whether the quarrel is at its level.
    pub fn call_allies(&mut self) -> Result<(), ActionError> {
        let incident = self.require_incident()?;
        if self.replies.iter().any(|r| *r != Reply::Silent) {
            return Err(ActionError::AlreadyDone);
        }
        let level = incident.level;
        let own_side = coalition(PLAYER, level);
        let mut joined = 0;
        for s in (0..SEGMENTS).filter(|&s| s != PLAYER) {
            let joins = self.rng.next_f64() < self.join_chance(s);
            self.replies[s] = if joins { Reply::Joined } else { Reply::Refused };
            joined += u32::from(joins);
            if !joins {
                // A bound ally that stays home costs more consent than a stranger who was asked in vain.
                let loss = if own_side.contains(&s) && level < 4 {
                    0.08
                } else {
                    0.02
                };
                self.base_consent[s] = clamp01(self.base_consent[s] - loss);
            }
        }
        let (en, ja) = match level {
            1 => (
                "a feud with a sister segment is local: nobody is bound to join",
                "姉妹分節との争いは局地的で、誰にも参加の義務はない",
            ),
            2 => (
                "the quarrel is at major-segment level: your major segment is bound",
                "争いは大分節の水準で、同じ大分節が拘束される",
            ),
            3 => (
                "the quarrel is at maximal-segment level: your whole maximal segment is bound",
                "争いは最大分節の水準で、同じ最大分節の全員が拘束される",
            ),
            _ => (
                "an outside people attacks: all segments are bound",
                "外部の民の攻撃で、全分節が拘束される",
            ),
        };
        self.log.push(
            format!(
                "Call to allies: {joined} of {} answered; {en}.",
                SEGMENTS - 1
            ),
            format!(
                "同盟の呼びかけ: {}分節中{joined}が応じた。{ja}。",
                SEGMENTS - 1
            ),
        );
        Ok(())
    }

    /// Chance that the other side accepts compensation now.
    pub fn mediation_chance(&self) -> f64 {
        let Some(incident) = self.incident.filter(|i| i.level < 4) else {
            return 0.0;
        };
        clamp01(
            MEDIATION_BASE[incident.level as usize - 1] * (0.5 + 0.5 * self.influence())
                + 0.04 * self.joined_count() as f64,
        )
    }

    /// Proposes compensation through a mediator; accepted with a chance that falls with kin distance.
    pub fn mediate(&mut self) -> Result<(), ActionError> {
        let incident = self.require_incident()?;
        if incident.level >= 4 {
            return Err(ActionError::NotApplicable);
        }
        let chance = self.mediation_chance();
        let pct = chance * 100.0;
        if self.rng.next_f64() < chance {
            let transfer = if incident.victim_is_us {
                BLOOD_WEALTH
            } else {
                -BLOOD_WEALTH
            };
            let paid = self.apply_cattle(transfer);
            self.settled += 1;
            self.raise_consent_of_side(incident.level, 0.05);
            self.log.push(
                format!(
                    "Compensation accepted ({pct:.0}% chance): {paid:+} cattle, the feud is closed."
                ),
                format!("賠償が受け入れられた(成功率{pct:.0}%): 牛{paid:+}頭、争いは終結した。"),
            );
            self.end_season(false);
        } else {
            self.log.push(
                format!("The mediator is turned away ({pct:.0}% chance): the feud stays open."),
                format!("調停者は追い返された(成功率{pct:.0}%): 争いは続く。"),
            );
            self.end_season(true);
        }
        Ok(())
    }

    /// Strength of the player's side if it retaliates now.
    pub fn own_force(&self) -> u32 {
        FIGHTERS * (1 + self.joined_count())
    }

    /// Retaliates with the allies who joined; each side's strength is the fighters of its coalition.
    pub fn retaliate(&mut self) -> Result<(), ActionError> {
        let incident = self.require_incident()?;
        let ours = self.own_force();
        let theirs = self.opponent_force(incident);
        let win_chance = f64::from(ours) / f64::from(ours + theirs);
        let pct = win_chance * 100.0;
        let won = self.rng.next_f64() < win_chance;
        // Allies who bled for a quarrel that was not their own remember it, except against outsiders.
        let burden = if incident.level >= 4 { 0.0 } else { 0.04 };
        for s in 0..SEGMENTS {
            if self.replies[s] == Reply::Joined {
                self.base_consent[s] = clamp01(self.base_consent[s] - burden);
            }
        }
        let (gain, dead) = if won { (20, 2) } else { (-15, 4) };
        self.cattle = (self.cattle + gain).max(0);
        self.men_lost += dead;
        let (en, ja) = if won {
            ("won", "勝った")
        } else {
            ("lost", "負けた")
        };
        self.log.push(
            format!("Retaliation: {ours} fighters against {theirs} ({pct:.0}% to win), {en}; {gain:+} cattle, {dead} men dead."),
            format!("報復: {ours}人対{theirs}人(勝率{pct:.0}%)、{ja}。牛{gain:+}頭、戦死{dead}人。"),
        );
        let persists = incident.level < 4 && (!won || self.rng.next_f64() < 0.5);
        self.end_season(persists);
        Ok(())
    }

    /// Accepts a truce: no cattle change, but a victim who lets a killing pass loses face.
    pub fn truce(&mut self) -> Result<(), ActionError> {
        let incident = self.require_incident()?;
        if incident.level >= 4 {
            return Err(ActionError::NotApplicable);
        }
        self.truces += 1;
        if incident.victim_is_us {
            for s in (0..SEGMENTS).filter(|&s| s != PLAYER) {
                self.base_consent[s] = clamp01(self.base_consent[s] - 0.04);
            }
            self.log.push(
                "Truce accepted, the dead man unanswered: the kin murmur and consent falls.",
                "休戦を受け入れたが死者は報われず、親族は不満を漏らし同意が下がった。",
            );
        } else {
            self.log.push(
                "Truce accepted: the quarrel is left to cool.",
                "休戦を受け入れた。争いは冷めるに任された。",
            );
        }
        self.end_season(false);
        Ok(())
    }

    /// End-of-scenario summary lines.
    pub fn summary(&self) -> Vec<LogLine> {
        let mut out = EventLog::default();
        out.push(
            format!("{SEASONS} seasons: {} feuds settled by compensation, {} truces, {} feuds flared again, {} men lost, {} cattle left.", self.settled, self.truces, self.open_feuds, self.men_lost, self.cattle),
            format!("{SEASONS}季: 賠償で解決{}件、休戦{}件、再燃{}件、戦死{}人、牛{}頭。", self.settled, self.truces, self.open_feuds, self.men_lost, self.cattle),
        );
        out.push(
            format!("You never held an office: your influence was only the consent of other segments, {:.2} at the end.", self.influence()),
            format!("あなたは役職を持たなかった。影響力は他分節の同意だけで、最終値は{:.2}。", self.influence()),
        );
        out.push(
            "Unity against the outsiders lasted only as long as the threat.",
            "外部の脅威への団結は、脅威が続く間だけだった。",
        );
        out.lines().to_vec()
    }

    fn require_incident(&self) -> Result<Incident, ActionError> {
        if self.finished() {
            return Err(ActionError::Finished);
        }
        self.incident.ok_or(ActionError::NotApplicable)
    }

    fn joined_count(&self) -> u32 {
        self.replies.iter().filter(|r| **r == Reply::Joined).count() as u32
    }

    /// Force of the enemy coalition: its own segment always fights, the others join with a fixed chance.
    fn opponent_force(&mut self, incident: Incident) -> u32 {
        let Some(opponent) = incident.opponent else {
            return FIGHTERS * 2;
        };
        let mut men = 0;
        for s in coalition(opponent, incident.level) {
            if s == opponent || self.rng.next_f64() < 0.65 {
                men += FIGHTERS;
            }
        }
        men
    }

    fn raise_consent_of_side(&mut self, level: u8, amount: f64) {
        for s in coalition(PLAYER, level) {
            if s != PLAYER {
                self.base_consent[s] = clamp01(self.base_consent[s] + amount);
            }
        }
    }

    /// Applies a cattle transfer; a payer short of cattle pays what is left.
    fn apply_cattle(&mut self, delta: i32) -> i32 {
        let after = (self.cattle + delta).max(0);
        let applied = after - self.cattle;
        self.cattle = after;
        applied
    }

    fn end_season(&mut self, feud_persists: bool) {
        let previous = self.incident;
        self.season += 1;
        self.replies = [Reply::Silent; SEGMENTS];
        if feud_persists {
            self.open_feuds += 1;
        }
        if self.finished() {
            self.incident = None;
            return;
        }
        let carry = previous.filter(|_| feud_persists);
        let threat_was = previous.is_some_and(|i| i.level >= 4);
        if threat_was && carry.is_none() && !self.in_threat() {
            self.log.push(
                "The outsiders withdraw: the unity dissolves and old quarrels return.",
                "外部の民が去り、団結は解け、古い争いが戻ってくる。",
            );
        }
        self.begin_season(carry);
    }

    fn in_threat(&self) -> bool {
        (self.threat_start..self.threat_start + 2).contains(&self.season)
    }

    fn begin_season(&mut self, carry: Option<Incident>) {
        let in_threat = self.in_threat();
        self.unity = if in_threat {
            UNITY_BOOST
        } else {
            self.unity * UNITY_DECAY
        };
        let incident = if in_threat {
            self.log.push(
                format!(
                    "Season {}: an outside people raids all of you. Every segment answers.",
                    self.season
                ),
                format!(
                    "第{}季: 外部の民が全員を襲った。すべての分節が応じる。",
                    self.season
                ),
            );
            Incident {
                opponent: None,
                level: 4,
                victim_is_us: true,
            }
        } else if let Some(feud) = carry {
            self.log.push(
                format!("Season {}: the open feud flares again.", self.season),
                format!("第{}季: 未解決の争いが再燃した。", self.season),
            );
            feud
        } else {
            self.draw_incident()
        };
        self.incident = Some(incident);
    }

    fn draw_incident(&mut self) -> Incident {
        let roll = self.rng.next_f64();
        let level: u8 = if roll < 0.45 {
            1
        } else if roll < 0.75 {
            2
        } else {
            3
        };
        let candidates: Vec<usize> = (0..SEGMENTS)
            .filter(|&s| level_between(PLAYER, s) == level)
            .collect();
        let pick = (self.rng.next_f64() * candidates.len() as f64) as usize % candidates.len();
        let opponent = candidates[pick];
        let victim_is_us = self.rng.next_f64() < 0.55;
        let (en, ja) = if victim_is_us {
            ("kills one of yours", "があなたの者を殺した")
        } else {
            ("lost a man to yours", "の者があなたの側に殺された")
        };
        self.log.push(
            format!(
                "Season {}: segment S{opponent} (opposition level {level}) {en}.",
                self.season
            ),
            format!(
                "第{}季: 分節S{opponent}(対立の水準{level}){ja}。",
                self.season
            ),
        );
        Incident {
            opponent: Some(opponent),
            level,
            victim_is_us,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complementary_opposition_picks_alliance_level() {
        assert_eq!(coalition(0, 1), vec![0]);
        assert_eq!(coalition(0, 2), vec![0, 1]);
        assert_eq!(coalition(0, 3), vec![0, 1, 2, 3]);
        assert_eq!(coalition(5, 3), vec![4, 5, 6, 7]);
        assert_eq!(coalition(0, 4).len(), SEGMENTS);
        assert_eq!(level_between(0, 1), 1);
        assert_eq!(level_between(0, 3), 2);
        assert_eq!(level_between(0, 6), 3);
    }

    #[test]
    fn sister_feud_is_local_but_maximal_raid_binds_the_maximal_segment() {
        let mut sim = SegmentarySim::new(1);
        sim.incident = Some(Incident {
            opponent: Some(1),
            level: 1,
            victim_is_us: true,
        });
        assert!((1..SEGMENTS).all(|s| sim.join_chance(s) < 0.05));
        sim.incident = Some(Incident {
            opponent: Some(6),
            level: 3,
            victim_is_us: true,
        });
        assert!(sim.join_chance(2) > 0.35);
        assert!(sim.join_chance(5) < 0.05);
    }

    #[test]
    fn outside_threat_unites_everyone_then_dissolves() {
        let mut sim = SegmentarySim::new(2);
        sim.incident = Some(Incident {
            opponent: None,
            level: 4,
            victim_is_us: true,
        });
        assert!((1..SEGMENTS).all(|s| sim.join_chance(s) > 0.9));
        sim.unity = UNITY_BOOST;
        let high = sim.consent(5);
        sim.unity *= UNITY_DECAY;
        assert!(sim.consent(5) < high);
    }

    #[test]
    fn scenario_runs_to_the_end_and_is_deterministic() {
        let run = |seed| {
            let mut sim = SegmentarySim::new(seed);
            while !sim.finished() {
                let _ = sim.call_allies();
                if sim.mediate().is_err() {
                    sim.retaliate().unwrap();
                }
            }
            (sim.cattle(), sim.men_lost(), sim.log().lines().len())
        };
        assert_eq!(run(9), run(9));
        assert!(!SegmentarySim::new(9).summary().is_empty());
    }
}
