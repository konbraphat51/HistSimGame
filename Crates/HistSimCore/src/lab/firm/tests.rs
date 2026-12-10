//! Unit tests of the firm lab model.

use super::*;

fn run_years(sim: &mut FirmSim, years: u32) {
    for _ in 0..years {
        if !sim.is_alive() {
            break;
        }
        apply_default_policy(sim);
        sim.end_year();
    }
}

#[test]
fn hosts_expose_different_verb_sets() {
    let sets: Vec<Vec<Verb>> = Host::ALL.iter().map(|h| verbs_of(*h).to_vec()).collect();
    for (i, a) in sets.iter().enumerate() {
        assert!((4..=5).contains(&a.len()));
        for b in sets.iter().skip(i + 1) {
            assert!(
                a.iter().all(|v| !b.contains(v)),
                "verbs must be host specific"
            );
        }
    }
    let sim = FirmSim::new(1, Host::Planning);
    let list = sim.verb_list();
    assert!(
        list.iter().any(|(v, r)| *v == Verb::SetPrice
            && matches!(r, Err(Blocked::Absent(Absence::PricesFixed))))
    );
    let liberal = FirmSim::new(1, Host::Liberal);
    assert_eq!(
        liberal.availability(Verb::BidTaxFarm),
        Err(Blocked::Absent(Absence::NotInHost))
    );
}

#[test]
fn same_seed_gives_the_same_world_under_every_host() {
    let mut a = World::new(7);
    let mut b = World::new(7);
    for _ in 0..30 {
        assert_eq!(a.next_year(), b.next_year());
    }
    let mut x = FirmSim::new(7, Host::Liberal);
    let mut y = FirmSim::new(7, Host::Tributary);
    x.end_year();
    y.end_year();
    assert_eq!(x.figure(Figure::DemandPct), y.figure(Figure::DemandPct));
}

#[test]
fn ratchet_raises_the_plan_target_after_overfulfilment() {
    let mut seen = false;
    for seed in 0..40 {
        let mut sim = FirmSim::new(seed, Host::Planning);
        for _ in 0..6 {
            let before = sim.plan_target();
            sim.end_year();
            if !sim.is_alive() {
                break;
            }
            if sim.last_fulfilment().unwrap_or(0.0) >= 1.02 {
                assert!(sim.plan_target() > before);
                seen = true;
            }
        }
    }
    assert!(seen, "some year should be overfulfilled");
}

#[test]
fn confiscation_is_possible_in_tributary_and_impossible_in_liberal() {
    let mut tributary = false;
    for seed in 0..80 {
        let mut trib = FirmSim::new(seed, Host::Tributary);
        run_years(&mut trib, 25);
        tributary |= trib.ended().map(|e| e.0) == Some(EndCause::Confiscated);
        let mut lib = FirmSim::new(seed, Host::Liberal);
        run_years(&mut lib, 25);
        assert_ne!(lib.ended().map(|e| e.0), Some(EndCause::Confiscated));
    }
    assert!(
        tributary,
        "a tributary house should be confiscated on some seed"
    );
}

#[test]
fn house_outlives_the_entity_with_kept_capital_and_can_refound() {
    let mut found = false;
    for seed in 0..80 {
        let mut sim = FirmSim::new(seed, Host::Tributary);
        let _ = sim.perform(Verb::HideWealth);
        run_years(&mut sim, 30);
        if !sim.is_alive() && sim.is_house_alive() {
            assert!(sim.kept() >= HOUSE_MIN);
            let kept = sim.kept();
            sim.refound().expect("refound");
            assert!(sim.is_alive());
            assert!(sim.kept() < kept);
            assert_eq!(sim.entity_number(), 2);
            found = true;
            break;
        }
    }
    assert!(found);
}

#[test]
fn house_ends_without_capital() {
    let mut sim = FirmSim::new(1, Host::Patronal);
    sim.end_entity(EndCause::Raided);
    assert!(!sim.is_house_alive());
    assert_eq!(sim.refound(), Err(RefoundError::HouseEnded));
}

#[test]
fn shortage_of_a_stock_blocks_verbs_and_names_the_binding_stock() {
    let mut sim = FirmSim::new(3, Host::Liberal);
    sim.stocks[Stock::Attention.index()] = 0.12;
    let binding = sim.binding();
    assert_eq!(binding.stock, Stock::Attention);
    assert!(binding.blocked.contains(&Verb::InvestCapacity));
    assert_eq!(
        sim.availability(Verb::InvestCapacity),
        Err(Blocked::Short(Stock::Attention))
    );
}

#[test]
fn compare_runs_all_hosts_and_is_deterministic() {
    let a = compare_hosts(5, 20);
    assert_eq!(a.len(), 5);
    assert_eq!(a, compare_hosts(5, 20));
}

#[test]
fn performing_a_verb_spends_stocks_and_applies_effects() {
    let mut sim = FirmSim::new(2, Host::Liberal);
    let attention = sim.stock(Stock::Attention);
    sim.perform(Verb::InvestCapacity).unwrap();
    assert!(sim.stock(Stock::Attention) < attention);
    assert_eq!(sim.capacity(), START_CAPACITY + 25.0);
    assert_eq!(sim.perform(Verb::InvestCapacity), Err(Blocked::Already));
}

#[test]
fn refusing_every_export_target_loses_the_ministry() {
    let mut sim = FirmSim::new(3, Host::Developmental);
    for _ in 0..20 {
        if !sim.is_alive() {
            break;
        }
        sim.end_year();
    }
    assert_eq!(sim.ended().map(|e| e.0), Some(EndCause::Merged));
}

#[test]
fn planning_dismisses_after_two_years_below_95_percent() {
    let mut sim = FirmSim::new(11, Host::Planning);
    sim.plan.target = 400.0;
    sim.end_year();
    assert!(sim.is_alive());
    sim.end_year();
    assert_eq!(sim.ended().map(|e| e.0), Some(EndCause::Dismissed));
}
