//! Pure formulas of the divergence model: per-seed environment draws, carrying capacity and hazard factors.

use super::regions::Region;
use crate::rng::RngSplitMix;

/// Per-seed realization of a region's uncertain physical inputs (paleoclimate wobble, species survival).
#[derive(Debug, Clone, Copy)]
pub struct RegionEnv {
    /// Productivity after the seed's climate wobble.
    pub npp: f64,
    /// Large-seeded grass candidates that survived and are usable.
    pub grasses: f64,
    /// Other crop candidates that survived.
    pub crops: f64,
    /// Domesticable large mammals that did not go extinct.
    pub mammals: f64,
}

impl RegionEnv {
    /// Draws the environment: productivity wobble of ±20 % and candidate thinning (megafauna extinction debate).
    pub fn draw(region: &Region, rng: &mut RngSplitMix) -> Self {
        let npp = (region.npp * (0.8 + 0.4 * rng.next_f64())).clamp(0.0, 1.2);
        Self {
            npp,
            grasses: thin(region.grasses, 0.8, rng),
            crops: thin(region.crops, 0.8, rng),
            mammals: thin(region.mammals, 0.7, rng),
        }
    }

    /// Weighted count of crop candidates: grasses count fully, other crops by half.
    pub fn crop_score(&self) -> f64 {
        self.grasses + 0.5 * self.crops
    }

    /// Share of storable, taxable cereals in the crop package (Mayshar et al.), 0..1.
    pub fn appropriability(&self) -> f64 {
        (self.grasses + 0.3) / (self.grasses + self.crops + 1.0)
    }
}

fn thin(count: u8, survive: f64, rng: &mut RngSplitMix) -> f64 {
    (0..count).filter(|_| rng.next_f64() < survive).count() as f64
}

/// Fraction of arable land that is usable given aridity and rivers.
pub fn water_factor(region: &Region) -> f64 {
    1.0 - region.aridity * (1.0 - region.water)
}

/// Farmable fraction of the region: arable share times water availability.
pub fn farmable(region: &Region) -> f64 {
    region.arable * water_factor(region)
}

/// Foraging density in people per km² from productivity, aridity and rivers.
pub fn forager_density(region: &Region, env: &RegionEnv) -> f64 {
    0.01 + 0.18 * env.npp.powf(1.5) * (1.0 - 0.7 * region.aridity * (1.0 - 0.5 * region.water))
}

/// Malthusian carrying capacity K (people) for the given subsistence and technology level.
pub fn capacity(region: &Region, env: &RegionEnv, agri: f64, herd: f64, tech: f64) -> f64 {
    let forage = forager_density(region, env) * (1.0 - 0.6 * agri.max(herd));
    let irrigation = 1.0 + 0.8 * region.water * region.aridity;
    let farm = farmable(region) * (2.0 + 6.0 * env.npp) * irrigation * agri;
    let pasture = (1.0 - region.arable)
        * 0.35
        * (1.0 - 0.6 * region.aridity)
        * env.npp.sqrt()
        * herd
        * (1.0 - 0.5 * agri);
    let technology = 1.0 + 0.4 * tech.max(1.0).ln();
    region.area * 1e6 * (forage + farm + pasture) * technology * (1.0 - 0.3 * region.disease)
}

/// Scale effect of population on innovation hazards: sqrt(pop / reference), clamped.
pub fn population_factor(pop: f64, reference: f64) -> f64 {
    (pop / reference).sqrt().clamp(0.3, 2.0)
}

/// Connectivity effect: effective connected population over own population, damped (Kremer).
pub fn connectivity_factor(effective_pop: f64, pop: f64) -> f64 {
    (effective_pop / pop.max(1.0)).clamp(1.0, 4.0).powf(0.3)
}

/// Share of a region's population that forms one contact pool; sprawling regions mix less (distance cost).
pub fn internal_contact(area: f64) -> f64 {
    1.0 / (1.0 + area).sqrt()
}

/// Lead metric: technology stock scaled by organizational complexity.
pub fn complexity(tech: f64, org: f64) -> f64 {
    tech * (1.0 + org)
}

#[cfg(test)]
mod tests {
    use super::super::regions::REGIONS;
    use super::*;

    fn env_of(region: &Region) -> RegionEnv {
        RegionEnv {
            npp: region.npp,
            grasses: region.grasses as f64,
            crops: region.crops as f64,
            mammals: region.mammals as f64,
        }
    }

    #[test]
    fn river_oasis_beats_desert_at_equal_aridity() {
        let nile = REGIONS.iter().find(|r| r.id == "nile").unwrap();
        let sahara = REGIONS.iter().find(|r| r.id == "sahara").unwrap();
        let nile_density = capacity(nile, &env_of(nile), 1.0, 0.0, 1.0) / (nile.area * 1e6);
        let sahara_density = capacity(sahara, &env_of(sahara), 1.0, 0.0, 1.0) / (sahara.area * 1e6);
        assert!(nile_density > 50.0 * sahara_density);
    }

    #[test]
    fn farming_raises_capacity_in_fertile_land() {
        let ganges = REGIONS.iter().find(|r| r.id == "ganges").unwrap();
        let env = env_of(ganges);
        assert!(
            capacity(ganges, &env, 1.0, 0.0, 1.0) > 5.0 * capacity(ganges, &env, 0.0, 0.0, 1.0)
        );
    }
}
