//! The "same plant, five games" comparison: a simple default policy run under every host on one seed.

use super::{EndCause, FirmSim, Host, Stock, Verb};

/// Result of running the default policy under one host.
#[derive(Clone, Debug, PartialEq)]
pub struct HostSummary {
    /// The host.
    pub host: Host,
    /// Years the first legal entity survived (the horizon if it did not end).
    pub years_survived: u32,
    /// Why the entity ended, if it did.
    pub end_cause: Option<EndCause>,
    /// Capital of the house at the end of the run.
    pub house_capital: f64,
    /// Whether the house still exists.
    pub house_alive: bool,
    /// The stock that was binding in most years.
    pub binding: Stock,
}

/// Performs the simple default policy of a host for one year (before `end_year`).
pub fn apply_default_policy(sim: &mut FirmSim) {
    let control = sim.stock(Stock::Control);
    match sim.host() {
        Host::Liberal | Host::Planning => {}
        Host::Developmental => {
            let _ = sim.perform(Verb::AcceptTarget);
        }
        Host::Tributary => {
            let _ = sim.perform(Verb::BidTaxFarm);
            if control < 0.35 {
                let _ = sim.perform(Verb::GiftFaction);
            }
        }
        Host::Patronal => {
            if control < 0.4 {
                let _ = sim.perform(Verb::PayPatron);
            }
        }
    }
}

/// Runs the default policy for `years` under every host with the same seed (same world shocks).
pub fn compare_hosts(seed: u64, years: u32) -> Vec<HostSummary> {
    Host::ALL
        .into_iter()
        .map(|host| {
            let mut sim = FirmSim::new(seed, host);
            for _ in 0..years {
                if !sim.is_alive() {
                    break;
                }
                apply_default_policy(&mut sim);
                sim.end_year();
            }
            HostSummary {
                host,
                years_survived: sim.entity_age(),
                end_cause: sim.ended().map(|(cause, _)| cause),
                house_capital: sim.house_capital(),
                house_alive: sim.is_house_alive(),
                binding: sim.most_binding_stock(),
            }
        })
        .collect()
}
