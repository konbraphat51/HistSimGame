//! Unit tests of the legal lab model.

use super::*;

/// Proposes a bill and bargains with the least supportive player of each blocked stage until it resolves.
fn drive_bill(sim: &mut LegalSim, domain: Domain, target: usize) -> Option<BillOutcome> {
    sim.propose(domain, target).ok()?;
    let before = sim.records().len();
    for _ in 0..80 {
        sim.step();
        if sim.records().len() > before {
            return sim.records().last().map(|r| r.outcome);
        }
        if let Some(bill) = sim.bill() {
            let stage = bill.stage;
            let assessment = sim.assess(stage, domain, target);
            let weakest = assessment
                .players
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.support.total_cmp(&b.1.support))
                .map(|(i, _)| i);
            if let Some(p) = weakest.filter(|_| bill.attempts > 0) {
                let _ = sim.bargain(stage, p, BargainKind::Patronage);
            }
        }
    }
    None
}

fn adjacent_target(sim: &LegalSim, domain: Domain) -> usize {
    let jure = sim.jure(domain).unwrap();
    if jure + 1 < LEVEL_COUNT {
        jure + 1
    } else {
        jure - 1
    }
}

#[test]
fn customary_polity_refuses_enactment_and_drifts() {
    let mut sim = LegalSim::new(Archetype::Customary, 7);
    assert_eq!(sim.propose(Domain::Labor, 3), Err(ProposeError::Customary));
    assert!(sim.bill().is_none());
    assert_eq!(sim.jure(Domain::Labor), None);
    assert_eq!(sim.enforce(Domain::Labor), Err(ActionError::Customary));
    let start: Vec<f64> = Domain::ALL.iter().map(|d| sim.facto(*d)).collect();
    for _ in 0..80 {
        sim.step();
    }
    let end: Vec<f64> = Domain::ALL.iter().map(|d| sim.facto(*d)).collect();
    assert_ne!(start, end, "custom should drift");
    for d in Domain::ALL {
        assert_eq!(sim.facto(d), sim.norm(d), "practice is the custom");
    }
    assert_eq!(sim.tension(), 0.0);
}

#[test]
fn same_bill_takes_different_paths_per_archetype() {
    let mut outcomes = Vec::new();
    for archetype in [
        Archetype::Feudal,
        Archetype::Theocracy,
        Archetype::Parliamentary,
        Archetype::OneParty,
    ] {
        let mut sim = LegalSim::new(archetype, 11);
        let stages = sim.spec().stages.len();
        let target = adjacent_target(&sim, Domain::Labor);
        let outcome = drive_bill(&mut sim, Domain::Labor, target);
        assert!(outcome.is_some(), "{archetype:?} should resolve");
        let record = sim.records().last().unwrap().clone();
        outcomes.push((archetype, stages, record));
    }
    let stage_counts: Vec<usize> = outcomes.iter().map(|o| o.1).collect();
    assert!(stage_counts.iter().any(|&n| n != stage_counts[0]));
    let spent: Vec<[f64; 5]> = outcomes.iter().map(|o| o.2.spent).collect();
    assert!(
        spent.iter().any(|s| s != &spent[0]),
        "costs differ by archetype"
    );
    // Feudal assent spends commitment, a party stamp spends attention, a parliament spends fiscal capacity.
    let by = |a: Archetype| outcomes.iter().find(|o| o.0 == a).unwrap().2.spent;
    assert!(by(Archetype::Feudal)[Stock::Commitment.index()] > 0.0);
    assert!(by(Archetype::OneParty)[Stock::Attention.index()] > 0.0);
    assert!(by(Archetype::Parliamentary)[Stock::Fiscal.index()] > 0.0);
}

#[test]
fn de_facto_lags_de_jure_and_tension_arises() {
    let mut sim = LegalSim::new(Archetype::Feudal, 3);
    let before = sim.tension();
    let target = adjacent_target(&sim, Domain::Labor);
    assert_eq!(
        drive_bill(&mut sim, Domain::Labor, target),
        Some(BillOutcome::Enacted)
    );
    assert_eq!(sim.jure(Domain::Labor), Some(target));
    let gap_now = target as f64 - sim.facto(Domain::Labor);
    assert!(gap_now > 0.5, "practice lags the new law, gap {gap_now}");
    assert!(
        sim.tension() > before + 0.03,
        "tension {} vs {before}",
        sim.tension()
    );
    for _ in 0..40 {
        sim.step();
    }
    let gap_later = target as f64 - sim.facto(Domain::Labor);
    assert!(gap_later < gap_now, "practice moves toward law over time");
}

#[test]
fn stronger_state_closes_the_gap_faster() {
    let gap_after = |archetype: Archetype| {
        let mut sim = LegalSim::new(archetype, 3);
        let target = adjacent_target(&sim, Domain::Labor);
        let jure_before = sim.jure(Domain::Labor).unwrap() as f64;
        assert_eq!(
            drive_bill(&mut sim, Domain::Labor, target),
            Some(BillOutcome::Enacted)
        );
        let jump = (target as f64 - jure_before).abs();
        for _ in 0..8 {
            sim.step();
        }
        let enacted = sim.jure(Domain::Labor).unwrap() as f64;
        (enacted - sim.facto(Domain::Labor)).abs() / jump.max(1.0)
    };
    assert!(gap_after(Archetype::Parliamentary) < gap_after(Archetype::Feudal));
}

#[test]
fn enforcement_push_costs_stocks_and_raises_effective_enforcement() {
    let mut sim = LegalSim::new(Archetype::OneParty, 2);
    let before = sim.enforcement(Domain::Labor).effective;
    let attention = sim.stocks().get(Stock::Attention);
    sim.enforce(Domain::Labor).unwrap();
    assert!(sim.stocks().get(Stock::Attention) < attention);
    assert!(sim.enforcement(Domain::Labor).effective > before);
}

#[test]
fn bargaining_raises_support_and_spends_stocks() {
    let mut sim = LegalSim::new(Archetype::Feudal, 4);
    sim.propose(Domain::Labor, 3).unwrap();
    let before = sim.assess(1, Domain::Labor, 3);
    let fiscal = sim.stocks().get(Stock::Fiscal);
    sim.bargain(1, 1, BargainKind::Patronage).unwrap();
    let after = sim.assess(1, Domain::Labor, 3);
    assert!(after.players[1].support > before.players[1].support);
    assert!(sim.stocks().get(Stock::Fiscal) < fiscal);
    assert_eq!(
        sim.bargain(0, 0, BargainKind::Promise),
        Err(ActionError::NoTarget)
    );
}

#[test]
fn simulation_is_deterministic() {
    let run = |seed: u64| {
        let mut sim = LegalSim::new(Archetype::Parliamentary, seed);
        let target = adjacent_target(&sim, Domain::Religion);
        let _ = drive_bill(&mut sim, Domain::Religion, target);
        for _ in 0..20 {
            sim.step();
        }
        format!("{:?} {:?} {:?}", sim.log(), sim.stocks(), sim.records())
    };
    assert_eq!(run(9), run(9));
    assert_ne!(run(9), run(10));
}

#[test]
fn party_reports_hide_the_gap() {
    let mut sim = LegalSim::new(Archetype::OneParty, 6);
    let target = adjacent_target(&sim, Domain::Trade);
    let _ = drive_bill(&mut sim, Domain::Trade, target);
    assert!(sim.observed_tension() <= sim.tension());
}

#[test]
fn cycling_archetypes_keeps_records_and_visits_all() {
    let mut sim = LegalSim::new(Archetype::Customary, 1);
    let mut seen = vec![sim.archetype()];
    for _ in 0..4 {
        sim.cycle_archetype();
        seen.push(sim.archetype());
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), Archetype::ALL.len());
}
