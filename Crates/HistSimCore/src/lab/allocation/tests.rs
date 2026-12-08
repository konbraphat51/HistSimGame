//! Model tests of the allocation lab: regime signatures, dual-track wedge and determinism.

use super::*;

const RECIPROCITY: [f64; SOLVER_COUNT] = [1.0, 0.0, 0.0];
const REDISTRIBUTION: [f64; SOLVER_COUNT] = [0.0, 1.0, 0.0];
const MARKET: [f64; SOLVER_COUNT] = [0.0, 0.0, 1.0];
const MIXED: [f64; SOLVER_COUNT] = [0.1, 0.45, 0.45];

fn run(mix: [f64; SOLVER_COUNT], ticks: u32) -> Economy {
    let mut economy = Economy::new(7);
    economy.set_mix(mix);
    run_more(&mut economy, ticks);
    economy
}

fn run_more(economy: &mut Economy, ticks: u32) {
    for _ in 0..ticks {
        economy.step();
    }
}

fn reported_gap(economy: &Economy) -> f64 {
    let report = economy.report();
    report.fulfilment_reported.unwrap_or(0.0) - report.fulfilment_true.unwrap_or(0.0)
}

#[test]
fn market_clears_while_plan_queues() {
    let market = run(MARKET, 40);
    let plan = run(REDISTRIBUTION, 40);
    assert!(market.report().shortage_index < 0.03);
    assert!(plan.report().shortage_index > 0.10);
    assert!(
        market
            .report()
            .goods
            .iter()
            .all(|g| g.unfilled_share < 0.05)
    );
}

#[test]
fn biased_reports_open_a_gap_between_reported_and_true_fulfilment() {
    let plan = run(REDISTRIBUTION, 40);
    assert!(reported_gap(&plan) > 0.05, "gap {}", reported_gap(&plan));
    assert!(plan.report().goods[0].underreport > 0.2);
    assert!(run(MARKET, 40).report().fulfilment_reported.is_none());
}

#[test]
fn audits_shrink_underreporting_but_cost_planner_accuracy() {
    let lax = run(REDISTRIBUTION, 40);
    let mut strict = Economy::new(7);
    strict.set_mix(REDISTRIBUTION);
    strict.adjust_monitoring(3);
    run_more(&mut strict, 40);
    assert!(strict.report().goods[0].underreport < lax.report().goods[0].underreport);
    assert!(strict.report().knowledge_sigma > lax.report().knowledge_sigma);
}

#[test]
fn monitoring_capacity_reduces_free_riding() {
    let loose = run(RECIPROCITY, 5);
    let mut watched = Economy::new(7);
    watched.set_mix(RECIPROCITY);
    watched.adjust_monitoring(4);
    run_more(&mut watched, 5);
    assert!(watched.report().community_loss[0] < loose.report().community_loss[0]);
    assert!(watched.report().losses.free_riding < loose.report().losses.free_riding);
}

#[test]
fn larger_community_loses_more_to_free_riding() {
    assert!(free_rider_loss(360.0, 250.0) > free_rider_loss(100.0, 250.0));
    assert!(free_rider_loss(10.0, 250.0) < 0.01);
}

#[test]
fn market_wealth_inequality_exceeds_reciprocity_and_grows() {
    let early = run(MARKET, 3);
    let late = run(MARKET, 60);
    let shared = run(RECIPROCITY, 60);
    assert!(late.report().gini_wealth > shared.report().gini_wealth);
    assert!(late.report().gini_wealth > early.report().gini_wealth);
}

#[test]
fn harvest_shock_raises_the_grain_price_in_a_market() {
    let mut economy = run(MARKET, 30);
    let before = economy.report().goods[Good::Grain.index()].trade_price;
    economy.harvest_shock();
    run_more(&mut economy, 2);
    assert!(economy.report().goods[Good::Grain.index()].trade_price > before);
}

#[test]
fn reciprocity_cannot_pool_a_covariate_shock() {
    let mut economy = run(RECIPROCITY, 10);
    let before = economy.report().groups[0].welfare;
    economy.harvest_shock();
    economy.step();
    assert!(economy.report().groups[0].welfare < before);
}

#[test]
fn dual_track_creates_arbitrage_only_with_a_wedge() {
    let grain = Good::Grain.index();
    let unified = run(MIXED, 20);
    assert_eq!(unified.report().goods[grain].diverted, 0.0);

    let mut dual = run(MIXED, 10);
    dual.cycle_regime(Good::Grain);
    dual.scale_plan_price(Good::Grain, 0.6);
    run_more(&mut dual, 10);
    assert!(dual.report().goods[grain].diverted > 1.0);
    assert!(dual.report().groups[5].arbitrage > 0.0);
    assert!(dual.report().losses.diverted > 0.0);
}

#[test]
fn price_control_below_clearing_price_creates_queue_and_black_market() {
    let grain = Good::Grain.index();
    let mut free = run(MIXED, 10);
    let mut controlled = run(MIXED, 10);
    controlled.cycle_regime(Good::Grain);
    controlled.cycle_regime(Good::Grain);
    controlled.scale_plan_price(Good::Grain, 0.5);
    run_more(&mut free, 15);
    run_more(&mut controlled, 15);
    let report = &controlled.report().goods[grain];
    assert!(report.unfilled_share > free.report().goods[grain].unfilled_share + 0.1);
    assert!(report.shadow_price > controlled.state(Good::Grain).plan_price * 1.2);
}

#[test]
fn mixing_modes_shifts_the_same_economy_between_signatures() {
    let rec = run(RECIPROCITY, 30).report().losses.free_riding;
    let red = run(REDISTRIBUTION, 30).report().losses.leakage;
    let mkt = run(MARKET, 30).report().losses.unaffordable;
    let mixed = run(MIXED, 30);
    assert!(rec > 0.0 && red > 0.0 && mkt > 0.0);
    assert!(mixed.report().losses.leakage > 0.0 && mixed.report().losses.unaffordable > 0.0);
}

#[test]
fn nudging_the_mix_keeps_it_normalized() {
    let mut economy = Economy::new(1);
    economy.nudge_mix(SolverKind::Market, 0.3);
    economy.nudge_mix(SolverKind::Redistribution, -0.2);
    let mix = economy.mix();
    assert!((mix.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    economy.nudge_mix(SolverKind::Reciprocity, 1.0);
    assert!((economy.mix()[0] - 1.0).abs() < 1e-9);
}

#[test]
fn runs_are_deterministic_by_seed() {
    let render = |seed| {
        let mut economy = Economy::new(seed);
        economy.set_mix(MIXED);
        run_more(&mut economy, 25);
        format!("{:?}{:?}", economy.report(), economy.log())
    };
    assert_eq!(render(3), render(3));
    assert_ne!(render(3), render(4));
}

#[test]
fn reciprocity_solver_conserves_goods_up_to_its_loss() {
    let economy = Economy::new(1);
    let groups = economy.groups();
    let ctx = SolverContext {
        community_capacity: 250.0,
        quota_rate: 1.0,
        knowledge_sigma: 0.0,
        noise: [0.0; GROUP_COUNT],
        underreport: [0.0; GROUP_COUNT],
        overreport: [0.0; GROUP_COUNT],
        priority: [2; GROUP_COUNT],
        infra: 1.0,
    };
    let supply = std::array::from_fn(|i| groups[i].pop * groups[i].productivity[0]);
    let wanted = std::array::from_fn(|i| groups[i].pop * groups[i].need[0]);
    let outcome = ReciprocitySolver.solve(&ChannelInput {
        groups,
        supply,
        wanted,
        ctx: &ctx,
    });
    let total_in: f64 = supply.iter().sum();
    let total_out: f64 = outcome.alloc.iter().sum();
    assert!((total_in - total_out - outcome.lost).abs() < 1e-6);
}
