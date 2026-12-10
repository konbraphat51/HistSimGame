//! Unit tests of the gateway model.

use super::*;

fn sim(scenario: ScenarioId) -> GatewaySim {
    GatewaySim::new(scenario, 7)
}

#[test]
fn starter_baskets_are_accepted_by_both_sides() {
    for scenario in ScenarioId::ALL {
        let s = sim(scenario);
        let a = s.appraise();
        assert!(a.blocker.is_none(), "{scenario:?}");
        assert!(a.sides[0].accepts, "{scenario:?} left {:?}", a.sides[0]);
        assert!(a.sides[1].accepts, "{scenario:?} right {:?}", a.sides[1]);
    }
}

#[test]
fn the_same_basket_gains_differently_on_each_side() {
    let a = sim(ScenarioId::PlanMarket).appraise();
    assert!((a.sides[0].gain - a.sides[1].gain).abs() > 0.5);
    assert!((a.sides[0].gross - a.sides[1].gross).abs() > 1.0);
}

#[test]
fn a_side_rejects_a_deal_its_own_valuation_rates_negative_though_the_house_profits() {
    let mut s = sim(ScenarioId::PlanMarket);
    s.set_quantity(0, 10);
    s.set_quantity(1, 12);
    let a = s.appraise();
    assert!(a.sides[1].gain < 0.0, "market side should lose");
    assert!(a.house.margin > 0.0);
    let before = s.house().wealth;
    let outcome = s.propose();
    assert_eq!(outcome, Outcome::Refused(vec![Side::Right]));
    // No goods moved; the house only paid its licence.
    assert!((s.house().wealth - (before - s.spec().licence_cost)).abs() < 1e-9);
    assert!(s.last_received().iter().all(|r| *r == 0.0));
}

#[test]
fn sigma_shrinks_with_years_of_the_channel() {
    let mut s = sim(ScenarioId::PlanMarket);
    let first = s.sigma_relative(Side::Left);
    for _ in 0..6 {
        s.propose();
    }
    assert!(s.sigma_relative(Side::Left) < first * 0.6);
    assert!(s.knowledge(Side::Right) > KNOWLEDGE_START);
}

#[test]
fn estimate_is_stable_within_a_season_and_centred_on_truth() {
    let s = sim(ScenarioId::PlanMarket);
    let a = s.appraise();
    let b = s.appraise();
    assert_eq!(a.sides[0].estimate, b.sides[0].estimate);
    assert!((a.sides[0].estimate - a.sides[0].gain).abs() <= 1.74 * a.sides[0].sigma + 1e-9);
}

#[test]
fn hard_currency_needs_the_reserve() {
    let mut s = sim(ScenarioId::PlanMarket);
    s.set_quantity(3, 60);
    match s.appraise().blocker {
        Some(Blocker::NoHardCurrency { needed, have }) => assert!(needed > have),
        other => panic!("expected cash shortage, got {other:?}"),
    }
    let year = s.year();
    assert!(matches!(s.propose(), Outcome::Infeasible(_)));
    assert_eq!(s.year(), year);
}

#[test]
fn diversion_earns_money_and_weakens_the_quarantine() {
    let mut s = sim(ScenarioId::PlanMarket);
    let clean = s.appraise();
    let quarantine = s.quarantine();
    s.cycle_policy();
    s.cycle_policy();
    let dirty = s.appraise();
    assert!(dirty.house.illicit > 0.0);
    assert!(dirty.house.risk > clean.house.risk);
    assert!(s.quarantine() < quarantine);
}

#[test]
fn an_unbalanced_countertrade_ends_in_a_clearing_crisis() {
    let mut s = sim(ScenarioId::PlanMarket);
    let mut crisis = false;
    for _ in 0..8 {
        s.propose();
        crisis |= s
            .log()
            .iter()
            .any(|e| matches!(e.kind, EventKind::Clearing { .. }));
    }
    assert!(crisis, "{:?}", s.extra());
}

#[test]
fn contamination_moves_each_side_toward_the_other() {
    let mut s = sim(ScenarioId::BandCompany);
    let band_before = s.allocation(Side::Left)[MARKET];
    let company_before = s.allocation(Side::Right)[RECIPROCITY];
    for _ in 0..4 {
        s.propose();
    }
    assert!(s.allocation(Side::Left)[MARKET] > band_before);
    assert!(s.allocation(Side::Right)[RECIPROCITY] > company_before);
    for side in Side::BOTH {
        let sum: f64 = s.allocation(side).iter().sum();
        assert!((sum - 1.0).abs() < 1e-9);
    }
}

#[test]
fn a_quarantining_gateway_slows_contamination() {
    // Shift per unit of relative volume isolates the (1 - q_gateway) factor.
    let rate = |dirty: bool| {
        let mut s = sim(ScenarioId::PlanMarket);
        if dirty {
            (0..3).for_each(|_| s.cycle_policy());
        }
        let a = s.appraise();
        a.projection.allocation_delta[0][MARKET] / a.projection.volume[0]
    };
    assert!(rate(false) < rate(true));
}

#[test]
fn heavy_trapping_depletes_the_fur_stock() {
    let mut s = sim(ScenarioId::BandCompany);
    for _ in 0..10 {
        s.set_quantity(0, 30);
        s.set_quantity(1, 10);
        s.propose();
    }
    let Extra::Band(b) = s.extra() else {
        panic!("band state expected")
    };
    assert!(b.fur_stock < FUR_START * 0.5, "{}", b.fur_stock);
}

#[test]
fn light_trapping_keeps_the_stock_up() {
    let mut s = sim(ScenarioId::BandCompany);
    for _ in 0..10 {
        s.set_quantity(0, 6);
        s.set_quantity(1, 4);
        s.set_quantity(2, 2);
        s.propose();
    }
    let Extra::Band(b) = s.extra() else {
        panic!("band state expected")
    };
    assert!(b.fur_stock > FUR_START * 0.8, "{}", b.fur_stock);
}

#[test]
fn credit_grows_debt_and_erodes_sharing() {
    let mut s = sim(ScenarioId::BandCompany);
    for _ in 0..4 {
        s.set_quantity(3, 16);
        s.propose();
    }
    let Extra::Band(b) = s.extra() else {
        panic!("band state expected")
    };
    assert!(b.debt > 20.0, "{}", b.debt);
    assert!(b.cohesion < 0.8, "{}", b.cohesion);
}

#[test]
fn closing_the_market_raises_raid_risk() {
    let mut s = sim(ScenarioId::ConfederationEmpire);
    let open = s.raid_probability();
    s.set_market_open(false);
    assert!(s.raid_probability() > open);
    let closed = s.raid_probability();
    for _ in 0..3 {
        s.propose();
    }
    assert!(s.raid_probability() > closed);
    let Extra::Steppe(st) = s.extra() else {
        panic!("steppe state expected")
    };
    assert!(st.loyalty < LOYALTY_START);
}

#[test]
fn a_blocked_market_trades_nothing() {
    let mut s = sim(ScenarioId::ConfederationEmpire);
    s.set_market_open(false);
    assert_eq!(s.propose(), Outcome::Blocked(Blocker::MarketClosed));
}

#[test]
fn gift_dress_adds_status_terms() {
    let mut s = sim(ScenarioId::ConfederationEmpire);
    s.cycle_policy();
    let a = s.appraise();
    assert!(a.sides[1].strategic.prestige > 0.0);
    assert!(a.sides[0].strategic.prestige < 0.0);
}

#[test]
fn gains_capture_follows_the_domestic_structure() {
    let mut s = sim(ScenarioId::ConfederationEmpire);
    s.propose();
    let plain = s.captured(Side::Left);
    let mut dressed = sim(ScenarioId::ConfederationEmpire);
    dressed.cycle_policy();
    dressed.propose();
    let share = |c: [f64; 3]| c[0] / c.iter().sum::<f64>();
    assert!(share(dressed.captured(Side::Left)) > share(plain));
}

#[test]
fn capture_shares_sum_to_one() {
    for scenario in ScenarioId::ALL {
        let s = sim(scenario);
        for side in Side::BOTH {
            let sum: f64 = s.capture_shares(side).iter().sum();
            assert!((sum - 1.0).abs() < 1e-9, "{scenario:?} {side:?} {sum}");
        }
    }
}

#[test]
fn names_are_generated_per_seed() {
    let a = GatewaySim::new(ScenarioId::BandCompany, 1);
    let b = GatewaySim::new(ScenarioId::BandCompany, 2);
    let (Extra::Band(x), Extra::Band(y)) = (a.extra(), b.extra()) else {
        panic!("band state expected")
    };
    assert!(!x.unit.is_empty() && !x.trader.is_empty());
    assert!(x.unit != y.unit || x.trader != y.trader);
}

#[test]
fn same_seed_same_history() {
    let play = |seed: u64| {
        let mut s = GatewaySim::new(ScenarioId::ConfederationEmpire, seed);
        for _ in 0..15 {
            s.propose();
        }
        (s.house().wealth, s.log().len(), s.allocation(Side::Left))
    };
    assert_eq!(play(3), play(3));
}
