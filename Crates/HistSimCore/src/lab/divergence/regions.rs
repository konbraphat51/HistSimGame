//! Physical description of the macro-regions and the travel-cost adjacency between them.
//! Contains only physical and biological inputs; no region carries a bonus of any kind (design rule R1).

use std::sync::OnceLock;

/// Number of macro-regions.
pub const REGION_COUNT: usize = REGIONS.len();

/// One coarse macro-region with its physical and biological inputs only.
#[derive(Debug, Clone, Copy)]
pub struct Region {
    /// Stable identifier.
    pub id: &'static str,
    /// English name.
    pub name_en: &'static str,
    /// Japanese name.
    pub name_ja: &'static str,
    /// Three-letter code used on the ASCII map.
    pub code: &'static str,
    /// Representative latitude in degrees (climate-similarity input).
    pub lat: f64,
    /// Representative longitude in degrees (map placement only).
    pub lon: f64,
    /// Land area in million km².
    pub area: f64,
    /// Arable fraction of the land (soil and relief).
    pub arable: f64,
    /// Relative net primary productivity, 0..1.
    pub npp: f64,
    /// Aridity, 0 (humid) .. 1 (hyper-arid).
    pub aridity: f64,
    /// Rivers and irrigation water, 0..1 (lifts farming in arid land).
    pub water: f64,
    /// Coastline and navigable-water access, 0..1.
    pub coast: f64,
    /// Disease load (malaria, tsetse, parasites), 0..1.
    pub disease: f64,
    /// Accessible copper and tin ores, 0..1.
    pub ores: f64,
    /// Wild large-seeded grass candidates for domestication.
    pub grasses: u8,
    /// Other crop candidates (pulses, roots, tubers, fruit).
    pub crops: u8,
    /// Domesticable large-mammal candidates.
    pub mammals: u8,
    /// East-west extent of the climate belt relative to north-south, 0..1.
    pub ew_axis: f64,
}

macro_rules! region {
    ($id:expr, $en:expr, $ja:expr, $code:expr, lat $lat:expr, lon $lon:expr, area $area:expr,
     arable $arable:expr, npp $npp:expr, arid $arid:expr, water $water:expr, coast $coast:expr,
     disease $disease:expr, ores $ores:expr, species $g:expr, $c:expr, $m:expr, ew $ew:expr) => {
        Region {
            id: $id,
            name_en: $en,
            name_ja: $ja,
            code: $code,
            lat: $lat,
            lon: $lon,
            area: $area,
            arable: $arable,
            npp: $npp,
            aridity: $arid,
            water: $water,
            coast: $coast,
            disease: $disease,
            ores: $ores,
            grasses: $g,
            crops: $c,
            mammals: $m,
            ew_axis: $ew,
        }
    };
}

/// All macro-regions; candidate counts follow the Diamond-style biogeography literature in coarse form.
#[rustfmt::skip]
pub const REGIONS: [Region; 24] = [
    region!("fertile_crescent", "Fertile Crescent", "肥沃な三日月地帯", "FCr", lat 34.0, lon 40.0, area 1.5, arable 0.35, npp 0.45, arid 0.55, water 0.7, coast 0.4, disease 0.3, ores 0.7, species 6, 5, 4, ew 0.9),
    region!("nile", "Nile Valley", "ナイル川流域", "Nil", lat 27.0, lon 31.0, area 0.4, arable 0.30, npp 0.35, arid 0.95, water 1.0, coast 0.5, disease 0.4, ores 0.2, species 1, 1, 1, ew 0.6),
    region!("sahara", "Sahara", "サハラ", "Sah", lat 23.0, lon 10.0, area 8.0, arable 0.01, npp 0.05, arid 1.0, water 0.05, coast 0.1, disease 0.1, ores 0.15, species 0, 0, 0, ew 0.9),
    region!("sahel", "Sahel", "サヘル", "Sal", lat 13.0, lon 0.0, area 3.0, arable 0.30, npp 0.40, arid 0.7, water 0.35, coast 0.1, disease 0.55, ores 0.15, species 2, 2, 1, ew 1.0),
    region!("west_africa", "West Africa", "西アフリカ", "WAf", lat 8.0, lon -5.0, area 3.0, arable 0.30, npp 0.75, arid 0.25, water 0.5, coast 0.6, disease 0.9, ores 0.3, species 1, 3, 0, ew 0.5),
    region!("east_africa", "East African Highlands", "東アフリカ高地", "EAf", lat 5.0, lon 38.0, area 2.0, arable 0.40, npp 0.55, arid 0.45, water 0.4, coast 0.3, disease 0.7, ores 0.3, species 2, 2, 0, ew 0.2),
    region!("southern_africa", "Southern Africa", "南部アフリカ", "SAf", lat -25.0, lon 24.0, area 3.0, arable 0.20, npp 0.35, arid 0.65, water 0.2, coast 0.5, disease 0.4, ores 0.5, species 0, 0, 0, ew 0.3),
    region!("arabia", "Arabian Peninsula", "アラビア半島", "Ara", lat 23.0, lon 47.0, area 3.0, arable 0.03, npp 0.10, arid 0.97, water 0.08, coast 0.6, disease 0.2, ores 0.3, species 0, 0, 1, ew 0.7),
    region!("indus", "Indus Basin", "インダス川流域", "Ind", lat 28.0, lon 70.0, area 1.0, arable 0.30, npp 0.40, arid 0.75, water 0.8, coast 0.5, disease 0.4, ores 0.4, species 2, 2, 2, ew 0.8),
    region!("ganges", "Ganges Plain", "ガンジス平原", "Gan", lat 25.0, lon 83.0, area 1.2, arable 0.60, npp 0.80, arid 0.25, water 0.9, coast 0.4, disease 0.6, ores 0.3, species 2, 3, 2, ew 0.5),
    region!("yangtze", "Yangtze Basin", "長江流域", "Yan", lat 30.0, lon 112.0, area 1.6, arable 0.42, npp 0.80, arid 0.2, water 0.9, coast 0.6, disease 0.5, ores 0.6, species 2, 3, 2, ew 0.8),
    region!("yellow_river", "Yellow River Basin", "黄河流域", "Yel", lat 36.0, lon 110.0, area 1.2, arable 0.45, npp 0.55, arid 0.45, water 0.7, coast 0.4, disease 0.3, ores 0.5, species 2, 2, 1, ew 0.8),
    region!("southeast_asia", "Southeast Asia", "東南アジア", "SEA", lat 10.0, lon 105.0, area 4.0, arable 0.30, npp 0.95, arid 0.1, water 0.7, coast 0.95, disease 0.85, ores 0.6, species 1, 4, 1, ew 0.5),
    region!("steppe", "Eurasian Steppe", "ユーラシア・ステップ", "Ste", lat 48.0, lon 70.0, area 6.0, arable 0.15, npp 0.40, arid 0.6, water 0.3, coast 0.0, disease 0.15, ores 0.5, species 1, 0, 3, ew 1.0),
    region!("europe_north", "Northern Europe", "北ヨーロッパ", "EuN", lat 50.0, lon 10.0, area 3.0, arable 0.45, npp 0.60, arid 0.2, water 0.6, coast 0.7, disease 0.2, ores 0.6, species 1, 1, 2, ew 0.85),
    region!("mediterranean", "Mediterranean", "地中海沿岸", "Med", lat 40.0, lon 15.0, area 2.0, arable 0.30, npp 0.50, arid 0.45, water 0.4, coast 1.0, disease 0.35, ores 0.5, species 3, 3, 2, ew 0.95),
    region!("mesoamerica", "Mesoamerica", "メソアメリカ", "Mes", lat 18.0, lon -97.0, area 1.5, arable 0.30, npp 0.60, arid 0.45, water 0.35, coast 0.6, disease 0.5, ores 0.3, species 1, 4, 0, ew 0.1),
    region!("andes", "Andes", "アンデス", "And", lat -12.0, lon -75.0, area 1.5, arable 0.15, npp 0.40, arid 0.5, water 0.4, coast 0.6, disease 0.3, ores 0.8, species 1, 3, 2, ew 0.05),
    region!("amazon", "Amazon Basin", "アマゾン盆地", "Amz", lat -5.0, lon -62.0, area 6.0, arable 0.12, npp 1.0, arid 0.05, water 0.8, coast 0.3, disease 0.8, ores 0.1, species 0, 3, 0, ew 0.5),
    region!("eastern_woodlands", "Eastern Woodlands", "東部森林地帯", "EWo", lat 36.0, lon -85.0, area 2.0, arable 0.40, npp 0.70, arid 0.2, water 0.7, coast 0.5, disease 0.3, ores 0.4, species 1, 2, 0, ew 0.3),
    region!("great_plains", "Great Plains", "グレートプレーンズ", "Pla", lat 42.0, lon -100.0, area 3.0, arable 0.35, npp 0.45, arid 0.5, water 0.25, coast 0.0, disease 0.15, ores 0.2, species 1, 0, 0, ew 0.2),
    region!("australia", "Australia", "オーストラリア", "Aus", lat -26.0, lon 134.0, area 7.0, arable 0.06, npp 0.20, arid 0.8, water 0.1, coast 0.5, disease 0.15, ores 0.4, species 1, 1, 0, ew 0.8),
    region!("new_guinea", "Papua New Guinea", "ニューギニア", "PNG", lat -6.0, lon 145.0, area 0.8, arable 0.30, npp 0.90, arid 0.05, water 0.6, coast 0.8, disease 0.7, ores 0.3, species 0, 3, 0, ew 0.5),
    region!("japan", "Japanese Archipelago", "日本列島", "Jpn", lat 36.0, lon 138.0, area 0.4, arable 0.20, npp 0.80, arid 0.05, water 0.7, coast 1.0, disease 0.2, ores 0.3, species 0, 1, 0, ew 0.3),
];

/// Overland or sea links between regions: (a, b, travel cost; 1 = easy plain, 4 = very hard crossing).
#[rustfmt::skip]
const LINKS: [(&str, &str, f64); 38] = [
    ("fertile_crescent", "nile", 1.5), ("fertile_crescent", "arabia", 2.0), ("fertile_crescent", "indus", 2.0),
    ("fertile_crescent", "mediterranean", 1.5), ("fertile_crescent", "steppe", 2.5),
    ("nile", "sahara", 2.0), ("nile", "mediterranean", 2.5), ("nile", "east_africa", 2.5), ("nile", "arabia", 3.0),
    ("sahara", "sahel", 2.0), ("sahara", "mediterranean", 2.5),
    ("sahel", "west_africa", 1.5), ("sahel", "east_africa", 2.0), ("west_africa", "east_africa", 3.0),
    ("west_africa", "southern_africa", 3.5), ("east_africa", "southern_africa", 2.0), ("arabia", "east_africa", 3.0),
    ("indus", "ganges", 1.5), ("indus", "steppe", 2.5), ("indus", "arabia", 3.0),
    ("ganges", "southeast_asia", 2.5), ("ganges", "yangtze", 3.0), ("yangtze", "yellow_river", 1.5),
    ("yangtze", "southeast_asia", 2.0), ("yellow_river", "steppe", 2.5), ("yellow_river", "japan", 3.0),
    ("yangtze", "japan", 3.0), ("southeast_asia", "new_guinea", 3.0), ("southeast_asia", "australia", 4.0),
    ("new_guinea", "australia", 3.0), ("steppe", "europe_north", 2.0), ("europe_north", "mediterranean", 1.5),
    ("steppe", "mediterranean", 2.5), ("mesoamerica", "eastern_woodlands", 3.0), ("mesoamerica", "great_plains", 3.0),
    ("mesoamerica", "andes", 3.5), ("andes", "amazon", 2.0), ("eastern_woodlands", "great_plains", 1.5),
];

/// Looks up a region index by identifier.
pub fn region_index(id: &str) -> Option<usize> {
    REGIONS.iter().position(|region| region.id == id)
}

/// Symmetric diffusion graph: weight 0 means no link, otherwise a per-century contact strength in (0, 1].
#[derive(Debug, Clone)]
pub struct Topology {
    weights: Vec<Vec<f64>>,
    neighbors: Vec<Vec<usize>>,
}

impl Topology {
    /// Shared instance built once from `REGIONS` and `LINKS`.
    pub fn shared() -> &'static Topology {
        static TOPOLOGY: OnceLock<Topology> = OnceLock::new();
        TOPOLOGY.get_or_init(Topology::build)
    }

    fn build() -> Topology {
        let mut weights = vec![vec![0.0; REGION_COUNT]; REGION_COUNT];
        let mut neighbors = vec![Vec::new(); REGION_COUNT];
        for (a_id, b_id, cost) in LINKS {
            let a = region_index(a_id).expect("unknown region in LINKS");
            let b = region_index(b_id).expect("unknown region in LINKS");
            let weight = link_weight(&REGIONS[a], &REGIONS[b], cost);
            weights[a][b] = weight;
            weights[b][a] = weight;
            neighbors[a].push(b);
            neighbors[b].push(a);
        }
        Topology { weights, neighbors }
    }

    /// Contact strength between two regions, 0 when not adjacent.
    pub fn weight(&self, a: usize, b: usize) -> f64 {
        self.weights[a][b]
    }

    /// Indices of the regions adjacent to `region`.
    pub fn neighbors(&self, region: usize) -> &[usize] {
        &self.neighbors[region]
    }
}

/// Climate similarity (latitude, aridity), east-west corridor and coastal access, divided by travel cost.
fn link_weight(a: &Region, b: &Region, cost: f64) -> f64 {
    let similarity = (-(a.lat - b.lat).abs() / 25.0).exp() * (-(a.aridity - b.aridity).abs()).exp();
    let corridor = 0.5 + 0.25 * (a.ew_axis + b.ew_axis);
    let sea = if cost >= 2.5 {
        0.4 + 0.6 * (a.coast * b.coast).sqrt()
    } else {
        1.0
    };
    (similarity * corridor * sea / cost).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_symmetric_and_connect_every_region() {
        for (a, region) in REGIONS.iter().enumerate() {
        for a in 0..REGION_COUNT {
            assert!(
                !topology.neighbors(a).is_empty(),
                region.id
                REGIONS[a].id
            );
            for b in 0..REGION_COUNT {
                assert_eq!(topology.weight(a, b), topology.weight(b, a));
            }
        }
    }

    #[test]
    fn physical_inputs_are_in_range_and_ids_unique() {
        for (index, region) in REGIONS.iter().enumerate() {
            let fractions = [
                region.arable,
                region.npp,
                region.aridity,
                region.water,
                region.coast,
                region.disease,
                region.ores,
                region.ew_axis,
            ];
            for value in fractions {
                assert!((0.0..=1.0).contains(&value), "{} out of range", region.id);
            }
            assert_eq!(region_index(region.id), Some(index));
        }
    }

    #[test]
    fn climate_similarity_strengthens_east_west_links() {
        let topology = Topology::shared();
        let fc = region_index("fertile_crescent").unwrap();
        let indus = region_index("indus").unwrap();
        let mesoamerica = region_index("mesoamerica").unwrap();
        let andes = region_index("andes").unwrap();
        assert!(topology.weight(fc, indus) > topology.weight(mesoamerica, andes));
    }
}
