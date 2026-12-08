//! Welfare, practice-regime fit, propaganda credibility, reported versus true support, and the preference-falsification cascade (Kuran/Granovetter).

use super::{AXIS_COUNT, CultureLab, Event};

/// Support level the regime claims in propaganda.
const CLAIMED_SUPPORT: f64 = 0.90;
/// Credibility lost per unit of claim-reality gap per year while propaganda runs.
const CREDIBILITY_DECAY: f64 = 0.05;
/// Credibility regained per year while propaganda is off.
const CREDIBILITY_RECOVERY: f64 = 0.015;
/// Welfare lost per unit shock level and vulnerability.
const SHOCK_WELFARE_LOSS: f64 = 0.8;
/// Welfare gained from trade at full intensity and full market acceptance.
const TRADE_WELFARE_GAIN: f64 = 0.15;
/// Diffuse support: goodwill independent of outputs (Easton's reservoir).
const DIFFUSE_SUPPORT: f64 = 0.02;
/// Cost-of-speaking scale at full fear.
const SPEAKING_COST: f64 = 0.45;
/// Hidden gap needed for a mass revelation to count as a cascade.
const CASCADE_GAP: f64 = 0.12;
/// Weighted share of new revelations in one year that counts as a cascade.
const CASCADE_SHARE: f64 = 0.25;
/// Per-axis weight of the practice-regime fit (ritual and hierarchy matter most).
const FIT_WEIGHT: [f64; AXIS_COUNT] = [1.0, 1.0, 1.2, 1.2, 1.0];

impl CultureLab {
    /// Recomputes welfare from base, trade gains and the shock.
    pub(super) fn update_welfare(&mut self) {
        let trade = self.trade_intensity();
        let shock = self.shock_level;
        for pop in &mut self.pops {
            let gain = TRADE_WELFARE_GAIN * trade * pop.dials[1].mean;
            let loss = SHOCK_WELFARE_LOSS * pop.vulnerability * shock;
            pop.welfare = (pop.base_welfare + gain - loss).clamp(0.0, 1.0);
        }
    }

    /// Updates credibility: claims that contradict reality accumulate debt; success and abstinence repay it.
    pub(super) fn update_credibility(&mut self) {
        let gap = (CLAIMED_SUPPORT - self.mean_true()).max(0.0);
        let verified = (self.weighted(|_, p| p.welfare) - 0.6).max(0.0);
        let before = self.credibility;
        if self.controls.propaganda {
            self.credibility -= CREDIBILITY_DECAY * gap;
        } else {
            self.credibility += CREDIBILITY_RECOVERY;
        }
        self.credibility = (self.credibility + 0.1 * verified).clamp(0.0, 1.0);
        for (bit, level) in [(1u8, 0.5), (2u8, 0.25)] {
            if before >= level && self.credibility < level && self.warned_levels & bit == 0 {
                self.warned_levels |= bit;
                self.push(Event::CredibilityLow {
                    credibility: self.credibility,
                });
            } else if self.credibility > level + 0.2 {
                self.warned_levels &= !bit;
            }
        }
    }

    /// Computes fit and true support, then resolves reporting and the cascade.
    pub(super) fn update_support(&mut self) {
        let reported_before = self.mean_reported();
        let gap_before = reported_before - self.mean_true();
        let share_before = self.revealed_share();
        let persuasion = if self.controls.propaganda {
            0.10 * self.credibility
        } else {
            0.0
        };
        let weights_total: f64 = FIT_WEIGHT.iter().sum();
        for pop in &mut self.pops {
            let dist: f64 = pop
                .dials
                .iter()
                .zip(self.regime_ideal.iter().zip(FIT_WEIGHT))
                .map(|(d, (ideal, w))| w * (d.mean - ideal).abs())
                .sum::<f64>()
                / weights_total;
            pop.fit = (1.0 - 2.5 * dist).clamp(0.0, 1.0);
            pop.true_support =
                (DIFFUSE_SUPPORT + 0.5 * pop.welfare + 0.45 * pop.fit + persuasion).clamp(0.0, 1.0);
        }
        let rounds = self.reveal_preferences();
        self.report_support();
        let share_after = self.revealed_share();
        self.log_revelation(
            rounds,
            share_before,
            share_after,
            reported_before,
            gap_before,
        );
    }

    /// Iterates the Granovetter threshold model: pops speak up when grievance exceeds the cost of speaking.
    fn reveal_preferences(&mut self) -> u32 {
        for pop in &mut self.pops {
            if pop.revealed && pop.true_support > 0.6 {
                pop.revealed = false;
            }
        }
        let mut rounds = 0;
        for _ in 0..12 {
            let cost = self.speaking_cost();
            let mut changed = false;
            for pop in &mut self.pops {
                let grievance = ((0.55 - pop.true_support) * 2.5).clamp(0.0, 1.0);
                if !pop.revealed && grievance > 0.0 && grievance > cost {
                    pop.revealed = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
            rounds += 1;
        }
        rounds
    }

    /// Cost of speaking out: fear, eased by safety in numbers and by the regime's credibility debt.
    pub fn speaking_cost(&self) -> f64 {
        SPEAKING_COST
            * self.fear()
            * (1.0 - 0.9 * self.revealed_share())
            * (1.0 - 0.5 * self.debt())
    }

    /// Falsification pressure: share of the gap to the official line that pops cover up.
    pub fn falsification_pressure(&self) -> f64 {
        let propaganda = if self.controls.propaganda {
            0.35 * self.credibility
        } else {
            0.0
        };
        (0.5 * self.fear() + propaganda).clamp(0.0, 0.9)
    }

    fn report_support(&mut self) {
        let pressure = self.falsification_pressure();
        for pop in &mut self.pops {
            pop.reported_support = if pop.revealed {
                pop.true_support
            } else {
                pop.true_support + pressure * (CLAIMED_SUPPORT - pop.true_support).max(0.0)
            };
        }
    }

    fn log_revelation(
        &mut self,
        rounds: u32,
        share_before: f64,
        share_after: f64,
        reported_before: f64,
        gap_before: f64,
    ) {
        let jump = share_after - share_before;
        if jump > 1e-9 {
            if jump >= CASCADE_SHARE && gap_before >= CASCADE_GAP {
                self.push(Event::Cascade {
                    rounds,
                    share: share_after,
                    reported_before,
                    reported_after: self.mean_reported(),
                    true_mean: self.mean_true(),
                    fear: self.fear(),
                    debt: self.debt(),
                    shock: self.shock_level,
                });
            } else {
                let count = self.pops.iter().filter(|p| p.revealed).count();
                self.push(Event::Protest {
                    count,
                    share: share_after,
                });
            }
        }
        if share_after >= 0.5 && !self.crisis {
            self.crisis = true;
            self.push(Event::Crisis);
        }
    }
}
