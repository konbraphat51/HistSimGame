//! Model tests for the culture lab: cascade, contamination, credibility, survey and determinism.

use super::*;

fn run(lab: &mut CultureLab, years: u32) {
    for _ in 0..years {
        lab.step();
    }
}

fn cascades(lab: &CultureLab) -> usize {
    lab.log
        .iter()
        .filter(|e| matches!(e.event, Event::Cascade { .. }))
        .count()
}

fn high_falsification_lab(seed: u64) -> CultureLab {
    let mut lab = CultureLab::new(seed);
    lab.change_repression(3);
    lab.toggle_propaganda();
    run(&mut lab, 20);
    lab
}

#[test]
fn pop_sizes_sum_to_one() {
    let lab = CultureLab::new(1);
    let total: f64 = lab.pops.iter().map(|p| p.size).sum();
    assert!((total - 1.0).abs() < 1e-9);
}

#[test]
fn cascade_occurs_under_high_falsification_and_shock() {
    for seed in 1..=5 {
        let mut lab = high_falsification_lab(seed);
        assert_eq!(
            cascades(&lab),
            0,
            "no cascade before the shock (seed {seed})"
        );
        assert!(
            lab.mean_reported() - lab.mean_true() > 0.12,
            "hidden gap (seed {seed})"
        );
        lab.trigger_shock();
        run(&mut lab, 6);
        assert!(cascades(&lab) >= 1, "cascade expected (seed {seed})");
    }
}

#[test]
fn cascade_collapses_reported_support_more_than_true_support() {
    let mut lab = high_falsification_lab(3);
    let (reported, truth) = (lab.mean_reported(), lab.mean_true());
    lab.trigger_shock();
    run(&mut lab, 6);
    let cascade = lab.log.iter().find_map(|e| match e.event {
        Event::Cascade {
            reported_before,
            reported_after,
            ..
        } => Some((reported_before, reported_after)),
        _ => None,
    });
    let (before, after) = cascade.expect("cascade");
    assert!(before - after > 0.1, "reported support must drop suddenly");
    assert!(reported - lab.mean_reported() > truth - lab.mean_true() - 0.05);
}

#[test]
fn no_cascade_under_low_falsification_even_with_shock() {
    for seed in 1..=5 {
        let mut lab = CultureLab::new(seed);
        lab.change_repression(-2);
        run(&mut lab, 20);
        lab.trigger_shock();
        run(&mut lab, 6);
        assert_eq!(cascades(&lab), 0, "seed {seed}");
        assert!(
            lab.mean_reported() - lab.mean_true() < 0.12,
            "gap stays small (seed {seed})"
        );
    }
}

#[test]
fn contamination_increases_with_trade_intensity() {
    let distance_after = |trade: i8| {
        let mut lab = CultureLab::new(7);
        lab.change_trade(trade);
        run(&mut lab, 30);
        lab.mean_foreign_distance()
    };
    let (none, low, high) = (distance_after(0), distance_after(3), distance_after(9));
    assert!(none > low && low > high, "{none} {low} {high}");
}

#[test]
fn receptiveness_is_higher_for_open_low_salience_pops() {
    let mut lab = CultureLab::new(2);
    lab.change_trade(5);
    run(&mut lab, 2);
    let merchants = lab.flows[5].receptiveness.chi;
    let clans = lab.flows[9].receptiveness.chi;
    assert!(merchants > clans * 2.0, "{merchants} vs {clans}");
}

#[test]
fn rapid_contamination_triggers_backlash() {
    let mut lab = CultureLab::new(4);
    lab.change_trade(10);
    run(&mut lab, 12);
    assert!(
        lab.log
            .iter()
            .any(|e| matches!(e.event, Event::Backlash { .. }))
    );
}

#[test]
fn elite_conversion_spreads_to_masses_through_prestige() {
    let farmers_distance = |convert: bool| {
        let mut lab = CultureLab::new(5);
        if convert {
            lab.toggle_elite_conversion();
        }
        run(&mut lab, 60);
        profile_distance(&lab.pops[3].dials, &lab.foreign_profile)
    };
    assert!(farmers_distance(true) < farmers_distance(false) - 0.01);
}

#[test]
fn propaganda_builds_credibility_debt_and_abstaining_repays_it() {
    let mut lab = CultureLab::new(6);
    lab.toggle_propaganda();
    run(&mut lab, 30);
    let debt = lab.debt();
    assert!(debt > 0.2, "debt {debt}");
    lab.toggle_propaganda();
    run(&mut lab, 30);
    assert!(lab.debt() < debt);
}

#[test]
fn propaganda_raises_reported_support_in_the_short_term() {
    let mut lab = CultureLab::new(6);
    run(&mut lab, 3);
    let base = lab.mean_reported();
    lab.toggle_propaganda();
    run(&mut lab, 3);
    assert!(lab.mean_reported() > base + 0.03);
}

#[test]
fn repression_widens_the_gap_between_reported_and_true_support() {
    let gap = |level: i8| {
        let mut lab = CultureLab::new(8);
        lab.change_repression(level);
        run(&mut lab, 5);
        lab.mean_reported() - lab.mean_true()
    };
    assert!(gap(3) > gap(-2) + 0.03);
}

#[test]
fn survey_is_noisy_and_less_honest_under_repression() {
    let mut calm = CultureLab::new(9);
    calm.change_repression(-2);
    let mut harsh = CultureLab::new(9);
    harsh.change_repression(3);
    run(&mut calm, 3);
    run(&mut harsh, 3);
    assert!(calm.commission_survey() && harsh.commission_survey());
    assert!(calm.survey.as_ref().unwrap().honesty > harsh.survey.as_ref().unwrap().honesty);
    assert!(!harsh.commission_survey(), "cooldown applies");
}

#[test]
fn histogram_is_a_normalized_distribution() {
    let lab = CultureLab::new(1);
    for axis in Axis::ALL {
        let all: f64 = lab.histogram(axis, 20, None).iter().sum();
        let one: f64 = lab.histogram(axis, 20, Some(3)).iter().sum();
        assert!((all - 1.0).abs() < 1e-9 && (one - 1.0).abs() < 1e-9);
    }
}

#[test]
fn same_seed_and_actions_give_identical_runs() {
    let play = |seed: u64| {
        let mut lab = CultureLab::new(seed);
        lab.change_trade(5);
        lab.toggle_propaganda();
        run(&mut lab, 15);
        lab.trigger_shock();
        run(&mut lab, 10);
        (
            lab.pops
                .iter()
                .map(|p| p.dials[1].mean.to_bits())
                .collect::<Vec<_>>(),
            lab.mean_true().to_bits(),
            lab.log.len(),
        )
    };
    assert_eq!(play(11), play(11));
    assert_ne!(play(11).0, play(12).0);
}
