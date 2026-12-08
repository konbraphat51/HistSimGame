//! Geography and Divergence model: physical-only macro-regions, a 100-year-step development simulation,
//! Monte Carlo first-mover statistics and "why here?" hazard decomposition.
//! Prototypes `Docs/Design/GeographyAndDivergence.md` (R1: regions differ only by physical and biological inputs).

pub mod formulas;
pub mod montecarlo;
pub mod regions;
pub mod sim;
pub mod why;

pub use montecarlo::{Metric, MonteCarloReport, run_monte_carlo};
pub use regions::{REGION_COUNT, REGIONS, Region, Topology};
pub use sim::{Event, EventKind, Milestone, Origin, Reach, RegionState, Sim};
pub use why::{WhyLine, WhyReport, WhyStatus, explain};

#[cfg(test)]
mod tests {
    use super::regions::region_index;
    use super::sim::{START_YEAR, STEP_YEARS, TOTAL_STEPS};
    use super::*;

    fn finished(seed: u64) -> Sim {
        let mut sim = Sim::new(seed, true);
        sim.run_to_end();
        sim
    }

    #[test]
    fn same_seed_gives_same_world_and_different_seeds_differ() {
        let a = finished(7);
        let b = finished(7);
        let c = finished(8);
        assert_eq!(a.events().len(), b.events().len());
        for region in 0..REGION_COUNT {
            assert_eq!(a.state(region).pop, b.state(region).pop);
        }
        assert!((0..REGION_COUNT).any(|r| a.state(r).pop != c.state(r).pop));
    }

    #[test]
    fn run_ends_around_ad_1500() {
        let mut sim = Sim::new(1, false);
        sim.run_to_end();
        assert!(sim.is_finished());
        assert!(!sim.step());
        assert_eq!(sim.year(), START_YEAR + STEP_YEARS * TOTAL_STEPS as i32);
        assert_eq!(sim.year(), 1500);
    }

    #[test]
    fn leaders_vary_across_seeds() {
        let report = run_monte_carlo(1000, 50);
        let mut leaders = std::collections::BTreeSet::new();
        for metric in Metric::ALL {
            for (region, _) in report.ranked(metric) {
                leaders.insert(region);
            }
        }
        assert!(
            leaders.len() >= 3,
            "only {} regions ever lead",
            leaders.len()
        );
        for metric in [Metric::First(Milestone::Farming), Metric::LeaderAtEnd] {
            assert!(
                report.ranked(metric).len() >= 3,
                "{metric:?} has too few winners"
            );
            assert!(report.top_share(metric) < 0.5, "{metric:?} dominated");
        }
    }

    #[test]
    fn hyper_arid_regions_rarely_lead() {
        let report = run_monte_carlo(2000, 50);
        for id in ["sahara", "arabia", "australia"] {
            let region = region_index(id).unwrap();
            assert!(report.overall_share(region) < 0.03, "{id} leads too often");
            for metric in [
                Metric::First(Milestone::Cities),
                Metric::First(Milestone::State),
                Metric::LeaderAtEnd,
            ] {
                assert_eq!(report.count(metric, region), 0, "{id} won {metric:?}");
            }
        }
    }

    #[test]
    fn deserts_stay_sparse_through_the_run() {
        let sahara = region_index("sahara").unwrap();
        let nile = region_index("nile").unwrap();
        for seed in 0..10 {
            let sim = finished(seed);
            let density = |r: usize| sim.state(r).pop / (REGIONS[r].area * 1e6);
            assert!(density(sahara) < 0.2, "Sahara density {}", density(sahara));
            assert!(sim.state(sahara).agri < 0.2);
            assert!(sim.state(sahara).org < 0.2);
            // A river through the desert is far denser than the open desert.
            assert!(density(nile) > 5.0 * density(sahara));
        }
    }

    #[test]
    fn domesticates_diffuse_to_neighbours_later_than_origin() {
        let sim = finished(3);
        let mut diffused = 0;
        for region in 0..REGION_COUNT {
            if let Some(reach) = sim.reach(region, Milestone::Farming)
                && let Origin::Diffused { from } = reach.origin
            {
                diffused += 1;
                let source = sim.reach(from, Milestone::Farming).expect("source farms");
                assert!(source.step <= reach.step);
            }
        }
        assert!(diffused > 0);
    }

    #[test]
    fn why_report_explains_the_first_farmer() {
        let sim = finished(5);
        let first = sim.first_mover(Milestone::Farming).unwrap();
        let report = explain(&sim, first, Metric::First(Milestone::Farming));
        assert!(matches!(
            report.status,
            WhyStatus::Reached { first: true, .. }
        ));
        let local = report.lines.iter().find_map(|l| match l {
            WhyLine::LocalHazard { share, .. } => Some(*share),
            _ => None,
        });
        let inflow = report.lines.iter().find_map(|l| match l {
            WhyLine::InflowHazard { share, .. } => Some(*share),
            _ => None,
        });
        assert!((local.unwrap() + inflow.unwrap() - 1.0).abs() < 1e-9);
        let desert = region_index("sahara").unwrap();
        let pending = explain(&sim, desert, Metric::First(Milestone::Farming));
        assert_eq!(pending.status, WhyStatus::Pending);
    }

    #[test]
    fn monte_carlo_histogram_adds_up() {
        let report = run_monte_carlo(0, 20);
        for metric in Metric::ALL {
            let wins: u32 = (0..REGION_COUNT).map(|r| report.count(metric, r)).sum();
            let never = (report.never_share(metric) * 20.0).round() as u32;
            assert_eq!(wins + never, 20);
        }
    }
}
