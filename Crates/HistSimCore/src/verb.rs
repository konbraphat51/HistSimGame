//! Lens-specific verbs (player actions), their costs and effects.

use crate::exchange::TradePolicy;
use crate::goods::Good;
use crate::regime::{Archetype, MARKET, REDISTRIBUTION};
use crate::world::{PolityId, World};

/// A player or AI action. Availability and cost depend on the active lens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verb {
    // Band
    HoldRitual,
    SeasonalRound,
    AdoptInnovation,
    // Tributary
    Census,
    CorveeProject,
    StateRitual,
    // Feudal
    GrantFief,
    CharterTown,
    CallCouncil,
    // Liberal capitalism
    PublicWorks,
    SubsidizeIndustry,
    Bailout,
    // Central planning
    RaisePlanTarget(Good),
    MobilizationCampaign,
    Inspection,
    ComputingCenter,
    // Common: legal code
    EnactEconomicOrder(Archetype),
    SetTradePolicy(TradePolicy),
}

impl Verb {
    /// Verbs offered by a lens (excluding the common law verbs).
    pub fn lens_verbs(archetype: Archetype) -> Vec<Verb> {
        match archetype {
            Archetype::Band => vec![Verb::HoldRitual, Verb::SeasonalRound, Verb::AdoptInnovation],
            Archetype::Tributary => vec![Verb::Census, Verb::CorveeProject, Verb::StateRitual],
            Archetype::Feudal => vec![Verb::GrantFief, Verb::CharterTown, Verb::CallCouncil],
            Archetype::LiberalCapitalism => {
                vec![Verb::PublicWorks, Verb::SubsidizeIndustry, Verb::Bailout]
            }
            Archetype::CentralPlanning => vec![
                Verb::RaisePlanTarget(Good::Grain),
                Verb::RaisePlanTarget(Good::Manufactures),
                Verb::RaisePlanTarget(Good::Luxury),
                Verb::MobilizationCampaign,
                Verb::Inspection,
                Verb::ComputingCenter,
            ],
        }
    }

    /// English label.
    pub fn label(self) -> String {
        match self {
            Verb::HoldRitual => "Hold a ritual (+cohesion)".into(),
            Verb::SeasonalRound => "Seasonal round (+food)".into(),
            Verb::AdoptInnovation => "Adopt a neighbor's innovation (+tech)".into(),
            Verb::Census => "Conduct a census (+legibility)".into(),
            Verb::CorveeProject => "Corvee: granaries and canals (+grain yield, -stability)".into(),
            Verb::StateRitual => "State ritual (+stability)".into(),
            Verb::GrantFief => "Grant a fief (+loyalty, -central power)".into(),
            Verb::CharterTown => "Charter a town (+specie, merchants gain power)".into(),
            Verb::CallCouncil => "Call a council of vassals (+stability)".into(),
            Verb::PublicWorks => "Public works (+tech, costs specie)".into(),
            Verb::SubsidizeIndustry => "Subsidize industry (manufactures price up)".into(),
            Verb::Bailout => "Bail out the banks (+stability, -specie)".into(),
            Verb::RaisePlanTarget(good) => format!("Raise plan target: {}", good.name()),
            Verb::MobilizationCampaign => "Mobilization campaign (+output, -stability)".into(),
            Verb::Inspection => "Inspection campaign (+information capacity)".into(),
            Verb::ComputingCenter => "Build a computing center (needs tech 4)".into(),
            Verb::EnactEconomicOrder(order) => format!("Enact economic order: {}", order.name()),
            Verb::SetTradePolicy(policy) => format!("Set trade policy: {}", policy.name()),
        }
    }

    /// Agency cost under the given lens. Law changes cost more where tradition binds.
    pub fn cost(self, archetype: Archetype) -> f64 {
        match self {
            Verb::EnactEconomicOrder(_) => match archetype {
                Archetype::Band => 80.0,
                Archetype::Tributary => 70.0,
                Archetype::Feudal => 60.0,
                Archetype::LiberalCapitalism => 50.0,
                Archetype::CentralPlanning => 40.0,
            },
            Verb::SetTradePolicy(_) => 25.0,
            Verb::ComputingCenter => 40.0,
            Verb::CorveeProject | Verb::MobilizationCampaign => 20.0,
            Verb::RaisePlanTarget(_) => 5.0,
            _ => 12.0,
        }
    }
}

/// Executes a verb for a polity; returns an error when it is unavailable or unaffordable.
pub fn perform(world: &mut World, polity: PolityId, verb: Verb) -> Result<(), String> {
    let archetype = world.polities[polity].regime.active;
    let is_law = matches!(verb, Verb::EnactEconomicOrder(_) | Verb::SetTradePolicy(_));
    if !is_law && !Verb::lens_verbs(archetype).contains(&verb) {
        return Err(format!("Not available under {}", archetype.name()));
    }
    let cost = verb.cost(archetype);
    if world.polities[polity].agency < cost {
        return Err(format!(
            "Needs {cost:.0} {}",
            world.polities[polity].lens().agency_name
        ));
    }
    if verb == Verb::ComputingCenter && world.polities[polity].tech < 4.0 {
        return Err("Requires technology level 4".into());
    }
    let specie_needed = match verb {
        Verb::PublicWorks => 10.0,
        Verb::Bailout => 15.0,
        _ => 0.0,
    };
    if world.polities[polity].specie < specie_needed {
        return Err(format!("Needs {specie_needed:.0} specie"));
    }
    let p = &mut world.polities[polity];
    p.agency -= cost;
    match verb {
        Verb::HoldRitual | Verb::StateRitual | Verb::CallCouncil => {
            p.stability = (p.stability + 0.06).min(1.0)
        }
        Verb::SeasonalRound => {
            p.stocks[Good::Grain.index()] += 0.3 * p.production[Good::Grain.index()].max(0.1)
        }
        Verb::AdoptInnovation => p.tech += 0.05,
        Verb::Census => p.info_capacity = (p.info_capacity + 0.05).min(1.0),
        Verb::CorveeProject => {
            p.stability -= 0.04;
            for region in world.regions.iter_mut().filter(|r| r.owner == polity) {
                region.yields[Good::Grain.index()] *= 1.02;
            }
        }
        Verb::GrantFief => {
            p.stability = (p.stability + 0.08).min(1.0);
            p.regime.vector.despotic -= 0.03;
            p.regime.vector.normalize();
        }
        Verb::CharterTown => {
            p.specie += 10.0;
            p.regime.vector.shift_alloc(MARKET, 0.03);
            p.regime.vector.society += 0.03;
            p.regime.vector.normalize();
        }
        Verb::PublicWorks => {
            p.specie -= 10.0;
            p.tech += 0.04;
        }
        Verb::SubsidizeIndustry => p.prices[Good::Manufactures.index()] *= 1.15,
        Verb::Bailout => {
            p.specie -= 15.0;
            p.stability = (p.stability + 0.1).min(1.0);
            p.boom = 0.0;
        }
        Verb::RaisePlanTarget(good) => p.plan_targets[good.index()] += 0.1,
        Verb::MobilizationCampaign => {
            p.stocks[Good::Manufactures.index()] += 0.3 * p.production[Good::Manufactures.index()];
            p.stability -= 0.05;
        }
        Verb::Inspection => p.info_capacity = (p.info_capacity + 0.04).min(1.0),
        Verb::ComputingCenter => {
            p.info_capacity = (p.info_capacity + 0.15).min(1.0);
            p.regime.vector.shift_alloc(REDISTRIBUTION, 0.02);
        }
        Verb::EnactEconomicOrder(order) => p.laws.economic_order = order,
        Verb::SetTradePolicy(policy) => p.laws.trade_policy = policy,
    }
    let name = world.polities[polity].name.clone();
    world.push_log(Some(polity), format!("{name}: {}", verb.label()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario;

    #[test]
    fn lens_restricts_verbs() {
        let mut world = scenario::build_1840(scenario::QING, 3);
        world.polities[scenario::QING].agency = 100.0;
        assert!(perform(&mut world, scenario::QING, Verb::Census).is_ok());
        assert!(perform(&mut world, scenario::QING, Verb::PublicWorks).is_err());
    }
}
