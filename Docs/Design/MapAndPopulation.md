# Map and Population

> Design draft v0.2. Japanese version: [MapAndPopulation.ja.md](./MapAndPopulation.ja.md). Overview: [Overview.md](./Overview.md)

This document specifies the world's space (map, terrain, climate, sea level), its settlements and people (carrying capacity, population, migration, epidemics, urbanization), the data used to calibrate them, the starting positions, and what each polity knows about the map. Priority order: **realism > immersion > plausibility > entertainment**.

Related: [EraProgression.md](./EraProgression.md) (time resolution, LOD table), [Economy.md](./Economy.md) (pops, production), [RegimeSystem.md](./RegimeSystem.md) §8 (internal heterogeneity), [InterRegimeExchange.md](./InterRegimeExchange.md) (border protocols), [LanguageAndHeritage.md](./LanguageAndHeritage.md) (domestication, place names), [GeographyAndDivergence.md](./GeographyAndDivergence.md) (why regional differences must come only from physical inputs), [CultureAndReligion.md](./CultureAndReligion.md), [WarAndDiplomacy.md](./WarAndDiplomacy.md), [SpaceAndXenology.md](./SpaceAndXenology.md), [UserInterface.md](./UserInterface.md), [EraDetails.md](./EraDetails.md).

**Design rule (data-driven physics only).** Terrain, carrying capacity and resources are computed from physical and biological layers (climate, net primary production, growing season, soil, water, relief, coasts, minerals, wild species, disease ecology). The map contains **no hand-placed bonus** for any continent, region or culture. Why this is also the basis of the game's long-run divergence between regions is argued in [GeographyAndDivergence.md](./GeographyAndDivergence.md) and not repeated here.

## 1. Map Representation and Level of Detail

### 1.1 Options

| Option | Description                                                                                        | Pros                                                | Cons                                                                         |
| ------ | -------------------------------------------------------------------------------------------------- | --------------------------------------------------- | ---------------------------------------------------------------------------- |
| A      | Regular raster grid at one resolution                                                              | Simple; natural for climate and sea level           | Wrong unit for politics; wasteful in empty land; no named places             |
| B      | Hand-drawn province polygons (as in most grand strategy games)                                     | Familiar; good identity                             | Era-specific; hand-authored bias; cannot show Paleolithic or shifting coasts |
| **C**  | **Fixed global tile substrate + era-dependent groupings (eco-cells, provinces) derived from data** | One physical truth; LOD by regrouping; reproducible | Needs an offline derivation pipeline and stable-id rules                     |

**Recommendation: C.**

### 1.2 Layers

| Layer                   | Unit                                                                                   | Count (land)                              | Role                                                                                                       |
| ----------------------- | -------------------------------------------------------------------------------------- | ----------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| S: source rasters       | 5′ grids (HYDE, climate, soil, bathymetry)                                             | millions of cells                         | Raw data; never simulated directly                                                                         |
| T: **tiles**            | Equal-area hexagons (discrete global grid; Sahr, White & Kimerling, 2003), ~2,500 km²  | ~60,000–75,000 incl. exposed shelf at LGM | Physical state: relief, climate, soil, NPP, wild species, sea-level fraction                               |
| C: **eco-cells**        | 15–40 contiguous tiles of one eco-region (Olson et al., 2001; Dinerstein et al., 2017) | ~2,000–3,000                              | Paleolithic simulation unit; Holocene LOD for sparse regions                                               |
| P: **provinces**        | 4–12 contiguous tiles; split or merged by density and geography                        | **5,000–10,000** at maximum detail        | Political/economic unit from the Neolithic; target count as in [EraProgression.md](./EraProgression.md) §3 |
| Z: sea zones            | Contiguous ocean tiles (straits, gulfs, shelf seas, open ocean)                        | ~500–800                                  | Naval movement, fisheries, exposed shelf at low sea level                                                  |
| N: orbital nodes, stars | See [SpaceAndXenology.md](./SpaceAndXenology.md)                                       | ~10²–10³                                  | Solar and interstellar eras                                                                                |

Tiles keep their identity for the whole game; eco-cells and provinces are **groupings of tiles** (a tile belongs to exactly one eco-cell and one province at a time), so land use, population and sea-level changes remain consistent when the LOD changes. Tile-level state is stored sparsely for tiles outside focus.

### 1.3 Era LOD and province counts

| Era (see [EraProgression.md](./EraProgression.md)) | Active simulation unit                                   | Approx. active units | Notes                                                                                                     |
| -------------------------------------------------- | -------------------------------------------------------- | -------------------- | --------------------------------------------------------------------------------------------------------- |
| 0. Paleolithic                                     | Eco-cells; bands move over tiles                         | 2,000–3,000          | Coastlines from the sea-level curve; no borders                                                           |
| 1. Neolithic                                       | Eco-cells splitting into provinces where villages appear | 3,000–4,000          | Provinces created when a cell holds a settled population above a threshold or irrigation/valley structure |
| 2. Antiquity                                       | Provinces                                                | ~4,500–6,000         | River valleys and coasts finest                                                                           |
| 3–4. Post-classical, early modern                  | Provinces                                                | ~6,000–8,000         | Density-driven splits (Yangtze, Ganges, Rhine, Nile)                                                      |
| 5–6. Industrial, information                       | Provinces                                                | 8,000–10,000         | Maximum detail; metropolitan areas as settlement entities, not provinces                                  |
| 7. Solar                                           | Orbital nodes + Earth provinces (frozen LOD)             | —                    | See [SpaceAndXenology.md](./SpaceAndXenology.md)                                                          |

### 1.4 How provinces are derived from real geography

Provinces are produced offline by a reproducible pipeline (`Tools/MapBuild`), never by hand, so that the map is auditable and free of authored bias:

1. **Cost surface.** Travel cost between tile centers from slope, rivers (cheap downstream, barrier across), sea and mountain passes (Pre-modern speed: foot ~20–30 km/day; river boats and sea faster).
2. **Seeds.** Natural hub tiles (river confluences, harbors, passes, oases) ranked by a central-place score, and real historical settlements from city data (Reba, Reitsma & Seto, 2016) where available.
3. **Region growing.** Multi-source cost-distance growing (a weighted Voronoi) under constraints: stay within one watershed unless a pass or ford joins it, keep within ~1–3 days of travel to the seed (rule of administrative reach), prefer stopping at ridges, deserts and straits, and limit expected population to a band (for 1000 CE HYDE density) so dense regions get more, smaller provinces.
4. **Alignment.** Where authoritative boundaries exist (administrative-1 units, historical polity borders from Cliopatria, Bennett et al., 2025; modern borders from CShapes, Weidmann, Kuse & Gleditsch, 2010) they bias the cuts as soft constraints; they are _not_ imposed so that a province is never anachronistic in earlier eras.
5. **Naming.** Real exonyms and endonyms from historical gazetteers where known; otherwise generated by the language engine of [LanguageAndHeritage.md](./LanguageAndHeritage.md), keyed to the culture's language lineage and local geography.
6. **Validation.** Province area, population and adjacency statistics are checked against historical administrative units (size distributions, number of neighbors); outliers are reviewed.

## 2. Terrain, Climate and Biome Attributes

Every **tile** stores the following physical layers (all derived from data sets in §8):

| Group                              | Attributes                                                                                                                                                                                                                                 | Use                                                                                |
| ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------- |
| Relief and hydrology               | Elevation, slope, ruggedness (terrain friction), river network, watershed, lake fraction, coast length, harbor quality, bathymetry                                                                                                         | Movement cost, defense, irrigation, ports, sea-level exposure                      |
| Climate                            | Mean temperature, precipitation, seasonality, growing-degree days, growing season length, aridity index, interannual variability, frost risk (monthly climatologies per climate epoch)                                                     | Yield, NPP, disease, water stress                                                  |
| Biome and productivity             | Biome class (Olson et al., 2001), Köppen–Geiger class (Beck et al., 2018), NPP, edible fraction, forest/grassland shares                                                                                                                   | Foraging capacity, grazing, fuel and timber                                        |
| Soil and water                     | Soil quality and fertility, water availability, salinity risk, floodplain share (HWSD-type soil layers)                                                                                                                                    | Arable fraction, irrigation yields                                                 |
| **Wild species / biome resources** | List of real wild taxa present with abundance index: edible plants and progenitors of crops (e.g. cereal grasses, pulses, tubers), large herbivores and progenitors of livestock, fish and shellfish, fiber and dye plants, timber species | Foraging yield; **domestication candidates** (see below)                           |
| Minerals and energy                | Real deposit locations by type: flint/obsidian, clay, salt, copper, tin, iron, gold and silver, coal, oil, gas, uranium, rare earths; accessibility depth                                                                                  | Unlock of material inputs for production methods ([Economy.md](./Economy.md) §4.2) |
| Disease ecology                    | Pathogen stress index, vector habitat (malaria, tsetse), zoonotic reservoir richness (Tallavaara, Eronen & Luoto, 2018)                                                                                                                    | Mortality modifiers, epidemic seeding (§6)                                         |
| Connectivity                       | Axis orientation (east–west vs. north–south corridors), passes, straits, river and coast networks                                                                                                                                          | Diffusion speed of crops and technology                                            |

**Wild species data.** Distributions come from real occurrence and range data (for example GBIF occurrence records, range maps of crop wild relatives; Castañeda-Álvarez et al., 2016) filtered by paleoclimate niche models for earlier epochs. The map therefore says _which wild plants and animals exist where and when_, not which will be domesticated. **Which species are domesticated, where and when is emergent** and is handled in [LanguageAndHeritage.md](./LanguageAndHeritage.md); domesticated goods and their transfers feed [Economy.md](./Economy.md) §2.2. No tile has a "this region invents agriculture" flag. Candidate screening (body size, growth rate, social structure for animals; Diamond, 1997) is applied by trait data on species, not by region.

**Climate through time.** Each tile has monthly climatologies per **climate epoch**, interpolated between epochs: transient reconstructions for the last 120,000 years (Beyer et al., 2020), high-resolution downscaling since the LGM (Karger et al., 2023), and Holocene temperature histories (Marcott et al., 2013). Modern climate comes from WorldClim-type layers (Fick & Hijmans, 2017).

## 3. Dynamic Sea Level and Climate Events

### 3.1 Sea level and coastlines

The global mean sea level `h(t)` follows a reconstructed curve (Lambeck et al., 2014; Spratt & Lisiecki, 2016): about −120 m at the Last Glacial Maximum (c. 21–26 ka), rising by c. 120 m to the mid-Holocene, with episodes of rapid rise such as meltwater pulse 1A (c. 14.6 ka; Deschamps et al., 2012). Each tile stores a **hypsometric curve** (area fraction below elevation `z`) for land and shelf; its land fraction at time `t` is `f_land(t) = 1 − A(z ≤ h(t) − Δ_iso(t)) / A_tile` where `Δ_iso` is an isostatic offset (coarse GIA correction, Peltier et al., 2015, to be applied from precomputed tables). Outputs: exposed shelf (Beringia, Sunda, Sahul, Doggerland), inundated lowlands (and ports), changing strait widths and island-to-peninsula transitions. Coastline updates are run at the era's coarse tick while rates are large and annually once stable.

| Option | Description                                      | Pros / cons                                                       |
| ------ | ------------------------------------------------ | ----------------------------------------------------------------- |
| A      | Static modern coastline                          | Simple; unrealistic for the prologue (loses Beringia, Sundaland)  |
| **B**  | **Curve-driven coastline with local hypsometry** | Good fidelity at modest cost; deterministic; compatible with data |
| C      | Full ice-sheet and GIA simulation                | Over-scoped; no gameplay gain                                     |

**Recommendation: B.** Future sea level uses IPCC AR6 scenario envelopes (IPCC, 2021) and the polity's emissions in the modern era (see [EraDetails.md](./EraDetails.md)).

### 3.2 Climate events

| Event type (examples)                                                                                                       | Forcing                         | Effect on tiles                                             |
| --------------------------------------------------------------------------------------------------------------------------- | ------------------------------- | ----------------------------------------------------------- |
| Glacial cycles, stadial/interstadial swings (Dansgaard–Oeschger-type)                                                       | Orbital and ice-sheet dynamics  | Biome shifts, desert extent, shelf exposure                 |
| Younger Dryas (c. 12.9–11.7 ka), 8.2 ka event                                                                               | Meltwater, ocean circulation    | Cold and arid spells; pressure on early food producers      |
| Mid-Holocene African humid period and its end                                                                               | Orbital monsoon changes         | Green Sahara and later aridification                        |
| Late Antique Little Ice Age from 536 CE (Büntgen et al., 2016); 1257–1258 and 1815 eruptions, Little Ice Age (Parker, 2013) | Volcanic aerosols, solar minima | Short cold shocks, failed harvests, epidemics               |
| ENSO and monsoon failures                                                                                                   | Ocean–atmosphere variability    | Regional droughts and floods (famine triggers; Davis, 2001) |
| Anthropogenic warming (scenarios)                                                                                           | Emissions of the modern era     | Warming, sea-level, desertification, new disease ranges     |

| Option | Description                                                                                                                                                          | Pros / cons                                                      |
| ------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| A      | Fully scripted historical climate                                                                                                                                    | Maximum realism; no replay variation                             |
| B      | Fully stochastic (statistical models)                                                                                                                                | Replayable; ahistorical coincidence of events                    |
| **C**  | **Real baseline for the large forcings (glacial/Holocene trends), seeded stochastic overlay for short events; "Chronicle" flag makes dated eruptions deterministic** | Realistic plus variation; modes differ in explicit, legible ways |

**Recommendation: C.** Default = Chronicle (documented dated events occur on their dates; the player cannot cause them); the "Variation" mode redraws short events with historical frequencies from the seed. Climate is exogenous to the player until the modern era. Each shock is a named entry in the cause trace ("Cold spell after the eruption of 536: growing season −1.5 weeks in Northern Europe"); the player may see it only in the form real contemporaries could (omens, failed harvest, cloud over the sun) until the observing apparatus exists ([Economy.md](./Economy.md) §13).

## 4. Carrying Capacity

Carrying capacity `K_r` is **not a constant** but the output of a calculation on physical layers, the subsistence mode and technology; it is soft and responds to trade and institutions.

```
K_r(t) = [ Σ_m  NPP_edible,m(r,t) · A_r · u_m · e_m(tech)  ] / (kcal_person · (1 − waste)) + K_import(r,t)
```

- `NPP_edible,m` edible primary and secondary production for mode `m` (foraging, hunting, fishing, herding, rainfed farming, irrigated farming), from climate, soil and biome layers. Net primary production is the bound on all biological energy (Imhoff et al., 2004; Haberl et al., 2007).
- `A_r` usable land after slope, soil and salinity filters; `u_m` the fraction under mode `m`; `e_m(tech)` the conversion efficiency (harvest per ha, crop varieties actually available (**depends on domestication and diffusion**, [Economy.md](./Economy.md) §2.2), fallow cycle, tools).
- `kcal_person` ≈ 2,000–2,400 kcal/day average; `waste` post-harvest losses and seed reserve.
- `K_import` additional food available through trade and tribute, limited by transport cost (cities, ports).

**Hunter-gatherer densities.** Foragers follow environmental productivity, biodiversity and pathogen load (Binford, 2001; Kelly, 1995; Tallavaara et al., 2018): from ≲0.01 persons/km² in arctic and desert tiles to ~0.1–0.5 in rich temperate zones and above 1 in exceptionally productive coastal salmon or shellfish regions. Mobility cost enters through `e_m`. **Farmers** reach several to tens of persons per km² on rainfed land and up to hundreds per km² in intensive irrigated rice systems (Boserup's ladder: forest fallow → bush fallow → annual fallow → multicropping; Boserup, 1965), at falling labor productivity. These are _ranges to be reproduced_, not inputs.

The population dynamic in §6 relaxes toward `K_r`; the Malthusian pressure `N/K` is a first-class input to crisis models ([Economy.md](./Economy.md) §11) and to migration. Carrying capacity is explained to the player in the UI as a stack of contributions (climate, soil, crops available, tools, imports), each with its source layer.

## 5. Settlement Types

A **settlement** is an entity inside a province (tile-anchored) with a type, population, functions and infrastructure. Only the largest few per province are individually tracked; the rest is lumped into rural population.

| Type                           | Typical size   | Appearance rule                                                                                     | Functions and notes                                                                                   |
| ------------------------------ | -------------- | --------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| Camp (seasonal)                | 10–50          | Mobile bands; location chosen each season                                                           | Foraging base; no infrastructure; "settlement" only as a remembered place                             |
| Base camp / hamlet             | 30–150         | Sedentism begins when mobility cost > benefit (rich, storable, defensible resources; Binford, 2001) | Storage, ritual place; group size near monitoring limit (Dunbar, 1992)                                |
| Village                        | 150–2,000      | Farming or rich-resource foraging with storable surplus                                             | Granary, shrine, local market day; elite (big-man) possible                                           |
| Town                           | 2,000–20,000   | Surplus above rural needs + function (market, crossing, port, temple)                               | Craft specialization, administration, walls                                                           |
| City                           | 20,000–500,000 | Hinterland and imports can feed `U_max` (see §7); political or trade role                           | Capital, ports, major markets, universities; high mortality ("urban graveyard") before the modern era |
| Metropolis                     | 0.5–10 M       | Industrial/information era food and energy supply chains                                            | Finance, industry, megaprojects                                                                       |
| Megacity                       | >10 M          | UN definition (UN DESA, 2019)                                                                       | Infrastructure stress; sprawl; risk concentration                                                     |
| Orbital habitat / surface base | 10²–10⁶        | Space era (O'Neill, 1974; [SpaceAndXenology.md](./SpaceAndXenology.md))                             | Life-support-limited; `K` from power, mass and closure of recycling loops                             |

City ranks follow a rank–size regularity with tolerated deviations (Zipf-type; Gabaix, 1999), and urban output scales superlinearly with size in the modern era (Bettencourt et al., 2007). Both are **calibration checks** (§8), not rules imposed on the sim. A settlement's **infrastructure** (walls, granaries, harbor, aqueducts, markets, roads) is a set of built capacities requiring investment, upkeep and (for the planned economy) plan allocation; it affects `K_import`, defense, trade friction.

## 6. Population Model

### 6.1 Size and growth

Population is carried by the pop strata of [Economy.md](./Economy.md) §3 and aggregated up to tile/province for map questions. For each stratum: births, deaths and age bands follow the demographic model of [Economy.md](./Economy.md) §10. Growth is bounded by `K_r` through food availability (mortality and fertility respond to nutrition) rather than by a hard cap:

```
dN/dt = N · [ b(y, culture) − d(y, disease, conflict) ] · A(N)            A(N): Allee factor for tiny groups
Allee:   A(N) = N / (N + N_half)       (mate finding, cooperation; minimum viable networks of a few hundred; Wobst, 1974)
```

For very small populations (<50) births and deaths are drawn as integers, and loss of cultural knowledge below effective size thresholds is possible (Henrich, 2004; [Technology.md](./Technology.md)).

### 6.2 Migration

Migration is modeled as flows between neighboring tiles/provinces with utility `U_j` including expected income or food, safety, kin presence, and knowledge of the destination:

```
m_{i→j} = μ · N_i · max(0, U_j − U_i − c_move) · exp(−d_ij / λ) · k_{ij}
```

where `d_ij` is travel cost (§1.4), `λ` the range scale for the mode (foot, boat, caravan, rail), `k_ij ∈ [0,1]` the migrants' **knowledge** of `j` (fog of war, §10) and `c_move` the barrier of leaving community and kin. Foragers also respond with the **ideal free distribution** (Fretwell & Lucas, 1970): they spread until payoffs equalize across tiles, with fission at `N_c` ([Economy.md](./Economy.md) §5.1).

Migration types:

| Type                          | Driver                                                                                                | Notes                                                              |
| ----------------------------- | ----------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| Dispersal/colonization        | Population pressure `N/K`, new land (Sahul, Americas, Pacific)                                        | Founder effects; knowledge loss risk                               |
| Seasonal and pastoral         | Climate seasonality; herding cycles                                                                   | Nomads carry a travelling economy; route rights as protocols       |
| Economic                      | Wage and income gaps; urban demand (Lee, 1966)                                                        | Rural–urban; labor regime matters (corvée and serfdom restrain it) |
| Forced and refugee            | War, famine, expulsions, enslavement (shown by consequences)                                          | Counts as demographic loss for origin and shock for destination    |
| **Flight to non-state space** | State extraction too high: tax, corvée, conscription, epidemics concentrated in the dense valley core | See below                                                          |
| Colonial settlement           | State or company policy; land claims                                                                  | Triggers frontier conflict and epidemic risk (§6.4)                |

**Flight to non-state zones (Scott, 2009).** Valley states concentrate people and are vulnerable to epidemics and to extraction; rugged terrain, forests and marshes reduce state reach (the "friction of terrain"; van Schendel, 2002 for the Zomia concept). A stratum flees when its burden `E_i = θ·κ + corvée + conscription + epidemic stress` exceeds its tolerance `E*` (a function of loyalty/legitimacy), with flow

```
f_{i→z} = φ · max(0, E_i − E*) · A_z · (1 − control_z)      A_z accessibility and carrying capacity of the refuge
```

Refugees shift toward less legible subsistence (swidden, root and tuber crops, foraging) and mobile social forms, which lowers the state's revenue and census legibility ([Economy.md](./Economy.md) §7), and can build a **non-state polity** in the refuge region ([RegimeSystem.md](./RegimeSystem.md) band/tribal archetypes). Scott's thesis for Southeast Asian uplands is influential but debated as a universal generalization; the game therefore treats it as _one mechanism_ that activates under measurable conditions, not an assumption that all uplanders are refugees.

**Diaspora.** A minority that settles in another polity's towns retains culture and ties. Trade diasporas lower trade friction `τ` along their network through trust and information (Curtin, 1984; Rauch & Trindade, 2002), carry religion and technology (leakage), and can become political actors (privileged enclaves, §12). Diaspora pops are normal pops with a `home_network` link and an assimilation clock ([CultureAndReligion.md](./CultureAndReligion.md)).

### 6.3 Epidemics

Disease is a spatial SEIR-type metapopulation process (Kermack & McKendrick, 1927) on the settlement/province graph, with compartments aggregated per stratum.

```
dS/dt = −β_r S I / N     dE/dt = β_r S I / N − σE     dI/dt = σE − γI − μ_p I     dR/dt = γI
β_r = β_0 · density_factor(settlement type) · connectivity(trade, travel) · (1 − quarantine_r)
```

Each **pathogen** is a registry entry: transmission mode, `R_0`, incubation, case fatality `μ_p` for naive and exposed populations, reservoir species and region, climate/vector dependence. The **endemic disease pool** of a region (from disease ecology layers, domestic animal contact, density history) gives its population partial immunity; trade routes, armies, ships and pilgrimages transport pathogens along channels. Real historical outbreaks (Justinianic plague, Black Death: Benedictow, 2004, with mortality estimates for Europe ranging widely, roughly 30–60 % of the population; Harper, 2017; 1918 influenza: Spinney, 2017) are **plausible emergent outcomes** of the model and its ecology, and in Chronicle mode (§3.2) their _seeding events_ (arrival of a plague strain at a port in a given year) follow the record **in historical bookmarks only**. In emergent worlds Chronicle fixes only physical events (eruptions, solar and orbital forcing); human-mediated events such as pathogen arrivals emerge from the model ([GeographyAndDivergence.md](./GeographyAndDivergence.md) §2).

**Verbs by regime.** Quarantine and lazaretto (Venice, Ragusa), border closure (cost: trade), relief and medical care, religious rituals (effect through morale), sanitation works in the industrial era, vaccination and public health later. The band lens shows only rumors and local sickness; liberal states see reports with lag.

### 6.4 Columbian-exchange-type disease shocks

A disease shock occurs whenever a **naive population** meets a pathogen pool it has never been exposed to, with `μ_p(naive) ≫ μ_p(exposed)`. In the Americas after 1492, Old World pathogens (smallpox, measles, influenza, typhus) met populations with no prior exposure, in an environment of conflict, labor demands and displacement; modern estimates of the demographic loss are very large (tens of millions, with high uncertainty about both pre-contact size and loss: Cook, 1998; Livi-Bacci, 2006; Koch et al., 2019) and reached ecological effects that appear in the land-cover record. Related ecological transfers follow (Crosby, 1972, 1986; Nunn & Qian, 2010; Diamond, 1997 on the origin of epidemic diseases: Wolfe, Dunavan & Diamond, 2007). Design consequences:

- No scripted "Great Dying": the shock is _produced by contact_ between disease pools and by the transport network (ships, crowding). The same model gives Old World pandemic spreads (McNeill, 1976) and Pacific and Arctic shocks.
- The loss is shown as a **cause trace** (pathogen, route, immunity status, secondary effects such as labor shortage and famine) and is **not** a lever to optimize. Epidemic loss as a "weapon" is not offered; the model includes only the unintended consequences of contact and how polities react to them.
- Counter-forces: previous exposure and quarantine slow the effect, while crowding, hunger and war worsen it.
- Return effects: abandoned farmland, forest regrowth (Koch et al., 2019), labor shortage, and the shift in labor regimes ([Economy.md](./Economy.md) §8).

## 7. Urbanization

Urban population is limited by the agricultural surplus that can be moved to cities:

```
U_max(c) = [ Σ_{r ∈ hinterland(c)} (Q_food,r − n_rural · N_rural,r) · (1 − transport_loss(d_rc, mode)) ] / n_urban
```

Food moves cheaply by river or sea and expensively overland, so the hinterland is a cost-distance area (von Thünen, 1826; Wrigley, 1967 on London's growth) and large premodern cities sit on water. Pre-industrial cities usually had a natural decrease (higher mortality than births) and were sustained by migration (the urban graveyard effect; Sharlin, 1978), so the urban share depends on rural surplus _and_ rural population pressure. Ranges to be reproduced from data: pre-modern world urban share typically a few to ~10 % with exceptional regions higher (de Vries, 1984; Bairoch, 1988), and ~55 % in 2018 (UN DESA, 2019). Industrialization changes the constraint: energy and rail replace the transport limit (see [Economy.md](./Economy.md) §2.4), and urban mortality falls with sanitation. City entries in the data (Reba et al., 2016; Chandler, 1987) are checks of results, not initial forcing beyond bookmarks.

## 8. Data Calibration

**Principle.** Data sets give **initial conditions at bookmarks** and **targets for pattern-oriented validation** (Grimm et al., 2005); they do not script the course of play. A no-player ("Chronicle baseline") run must reproduce macro-patterns within the uncertainty bands, while player divergence is allowed.

| Data set                                                                                                          | Used for                                                                                        | Coverage                       | Caveats                                                                                  |
| ----------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- | ------------------------------ | ---------------------------------------------------------------------------------------- |
| **HYDE 3.2** (Klein Goldewijk et al., 2017); newer releases 3.3+ exist (same model family; check current version) | Population density, cropland, grazing land at 5′ grids                                          | 10,000 BCE–2015 CE             | Model-based; quality low before ~1500 CE; use Lower/Upper scenarios as uncertainty bands |
| McEvedy & Jones (1978)                                                                                            | Country-level population cross-check                                                            | 400 BCE–1975                   | Old estimates; coarse                                                                    |
| **Seshat** (Turchin et al., 2015; 2018)                                                                           | Polity attributes (population, territory, hierarchy, institutions), social-complexity dimension | 10,000 BCE–present (by polity) | Expert-coded with uncertainty ranges; uneven coverage                                    |
| **Cliopatria** (Bennett et al., 2025; part of the Seshat project)                                                 | Polity territories 3400 BCE–2024 CE (≥ ~5,000 km² and ≥ 50 years)                               | Polities, mostly states        | Maps reflect one scholarly view; borders uncertain; small and non-state polities absent  |
| Maddison Project (Bolt et al., 2018)                                                                              | Per-capita income and GDP series                                                                | 1 CE–present (sparse early)    | Reconstructions; wide error early                                                        |
| Allen (2001)                                                                                                      | Wages and prices; welfare ratios                                                                | Europe/Asia, 1300–1900         | Select cities                                                                            |
| Reba et al. (2016); Chandler (1987)                                                                               | City locations and sizes                                                                        | 3700 BCE–2000 CE               | Biased to literate cultures                                                              |
| Paleoclimate: Beyer et al. (2020); Karger et al. (2023); Marcott et al. (2013)                                    | Climate layers per epoch                                                                        | 120 ka–present                 | Model reconstructions                                                                    |
| Sea level: Lambeck et al. (2014); Spratt & Lisiecki (2016)                                                        | Coastlines                                                                                      | LGM–present; 800 ka stack      | Regional variation from isostasy                                                         |
| Olson et al. (2001); Dinerstein et al. (2017); Beck et al. (2018)                                                 | Eco-regions and climate classes                                                                 | Present, projected back        | Modern vegetation as proxy for the past                                                  |
| Paleolithic population: Tallavaara et al. (2015); Bocquet-Appel (2011)                                            | Hunter-gatherer densities and the Neolithic demographic transition                              | Pleistocene–Holocene           | Few data points                                                                          |
| Land use: Kaplan et al. (2011); Stephens et al. (2019); Ellis et al. (2013)                                       | Cross-check of land-cover history                                                               | Holocene                       | Competing reconstructions                                                                |
| Wild species and traits: occurrence databases; Castañeda-Álvarez et al. (2016)                                    | Wild species layer                                                                              | Present, niche-modelled back   | Distribution shifts and extinctions (megafauna)                                          |

**Method.** Every calibration target is a **band**, not a point: a no-player run is accepted when, at checkpoint dates, regional populations stay within HYDE Lower–Upper, polity count/size distributions match Seshat/Cliopatria in shape, city rank–size and urban share fall in the data ranges, and income stays within Maddison-type bands. Failed patterns identify mechanism problems rather than being patched with local bonuses ([GeographyAndDivergence.md](./GeographyAndDivergence.md)). Data versions and uncertainty are shown in the UI "data notes" so that an informed player can see where the model rests on weak evidence.

## 9. Starting Positions per Bookmark

A bookmark builds the world state from data and offers the player a list of real or generated candidate polities. The game states honestly how well-documented each start is.

| Bookmark (approx.)        | Initial world                                                                                                                                                     | Candidate starts                                                                           | Data quality                                    |
| ------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ----------------------------------------------- |
| 300,000 BP                | African populations of early _H. sapiens_ across a mosaic of habitats (Jebel Irhoud and other pan-African sites; Hublin et al., 2017); other hominins elsewhere   | Several bands of ~25–50 in different eco-cells (savanna, Mediterranean coast, lake basins) | Very low (fossil sites only); generative priors |
| ~70,000–50,000 BP         | Dispersal out of Africa; earlier dispersals possible (e.g. Levant fossils; Hershkovitz et al., 2018); Neanderthals and Denisovans in Eurasia (Green et al., 2010) | Bands on the dispersal fronts; Sahul arrival as an objective (c. 50–65 ka, dates debated)  | Low                                             |
| ~20,000 BP (LGM)          | Low sea level; Beringia, Sunda, Sahul, Doggerland exposed; refugia; ice sheets                                                                                    | Refugium bands (Iberia, Balkans, Levant, Sunda, Africa), Beringian bands                   | Low–medium (climate good, population rough)     |
| ~10,000 BCE               | Holocene onset; early sedentism (e.g. Levant, Japan Jōmon; broad foraging societies)                                                                              | Foragers, early villages, pre-pottery sites                                                | Low–medium                                      |
| ~5,000 BCE                | Neolithic spreads; independent centers of plant domestication emerge from simulation, not from flags (see [LanguageAndHeritage.md](./LanguageAndHeritage.md))     | Farming villages, herders, foragers                                                        | Medium                                          |
| ~3,000 BCE                | Early states and cities in several river valleys                                                                                                                  | Early states, chiefdoms, city-states, pastoral peoples                                     | Medium (Seshat/Cliopatria begin)                |
| 1 CE, 500, 1000           | Classical empires and their successor states; steppe confederations                                                                                               | Tributary empires, city-states, feudal polities, nomadic confederations                    | Medium–high                                     |
| 1450                      | Pre-contact configuration of Afro-Eurasia and the Americas, before the Columbian exchange                                                                         | Tributary, feudal, mercantile, nomadic, theocratic, chiefdom polities                      | High                                            |
| 1840 (slice S1)           | Industrializing Europe, Qing, Tokugawa, Russia; colonial networks                                                                                                 | Liberal, absolutist, tributary, feudal remnants                                            | High                                            |
| 1928 / 1945 / 1991 / 2025 | Planning era onsets, Cold War blocs, post-Cold War; modern world                                                                                                  | CME/LME, central planning, developmental states, post-colonial polities                    | Very high (national statistics)                 |
| 2050–2300                 | Solar era; see [SpaceAndXenology.md](./SpaceAndXenology.md)                                                                                                       | Corporate, cybernetic, commons                                                             | Scenario-based (projection)                     |

**Initialization.** (1) Tile populations from HYDE (interpolated), disaggregated into strata by culture/class priors; (2) polity territories from Cliopatria/Seshat where they exist, **generated** from the model with priors otherwise (with the data-quality label); (3) regime vectors mapped from Seshat variables where available and archetype prototypes otherwise; (4) technology, domesticated species and languages from archaeological and linguistic data, or from a short pre-bookmark "spin-up" run of the engine for earlier eras; (5) knowledge layers per polity (§10). Initial conditions carry uncertainty; a seed draws from the range, so replays begin from slightly different but plausible worlds.

Candidate polities are not equalized: some starts are unwinnable by design if the historical situation was (small band next to an expanding empire). The UI shows a **situation card** (strengths, threats, goals within reach).

## 10. Fog of War: Knowledge of the Map per Regime and Era

Each polity has a **knowledge layer** over tiles: `unknown`, `rumor`, `outline`, `sketched`, `surveyed`, `mapped`, with a **quality** (positional error, age) and **belief content** (which features it thinks are there, possibly false). The player sees the polity's _belief_ map, not the true map.

**Sources of knowledge.**

| Source                  | Mechanism                                                                                                                                                                   |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Direct presence         | Vision radius by travel mode; seasonal rounds of foragers build detailed local maps                                                                                         |
| Social networks         | Marriage, gift and trade partners carry **rumors** that decay with distance and can be wrong (distorted distances, mythical features)                                       |
| Specialists             | Navigators and explorers (e.g. Pacific wayfinding; Lewis, 1972), caravan guides, pilgrims, surveyors                                                                        |
| Records                 | Itineraries, portolan charts, gazetteers, cadastral surveys; copying with errors                                                                                            |
| Exchange                | Map exchange as a protocol; theft/espionage; state secrecy (e.g. Portuguese master map kept secret; Soviet maps deliberately distorted for ordinary users, Postnikov, 2002) |
| Instruments and science | Triangulation surveys, accurate longitude (late 18th c.), aerial survey, satellite imagery (from 1960), global positioning                                                  |

**Cartographic knowledge by era** (real traditions the player may inherit or acquire; Harley & Woodward, 1987–; Brotton, 2012):

| Era                    | What a polity can know                                                                                                         | Examples of real knowledge states                                                      |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------- |
| Paleolithic–Neolithic  | Local radius, routes by landmark, song/story maps, seasonal territory; rumors along exchange networks                          | Wayfinding traditions; obsidian traded far beyond personal knowledge                   |
| Antiquity              | Itineraries, regional gazetteers, early world pictures; Mediterranean and Indian Ocean coastal knowledge (periploi)            | Ptolemy's _Geography_ (c. 150 CE) as a synthesis with large errors                     |
| Post-classical         | Compass-era portolan charts for Mediterranean/Black Sea; Islamic and Chinese geographic compendia; mappae mundi                | Al-Idrisi's world map (1154); Fra Mauro's map (1450)                                   |
| Early modern           | Oceanic charts, Mercator projection, national and colonial surveys; Americas coasts gradually mapped; interior largely unknown | Waldseemüller (1507), Mercator (1569), Ortelius atlas (1570); Cassini survey of France |
| Industrial             | Systematic national surveys; marine chronometer; polar and interior exploration                                                | Imperial surveys (Edney, 1997)                                                         |
| Modern and information | Complete coverage; secrecy and disinformation remain political tools                                                           | Satellite imagery, GPS                                                                 |

**Regime differences.**

| Regime                | Map knowledge style                                                                                                  |
| --------------------- | -------------------------------------------------------------------------------------------------------------------- |
| Band                  | Detailed local knowledge (seasonal rounds), vague beyond; information as rumor with trust ratings; no "overview map" |
| Tributary empire      | Administrative maps and registers: excellent for taxable land and roads, thin beyond the frontier                    |
| Feudal                | Manor/estate-level knowledge; no unified map; frontier knowledge is local lords' knowledge                           |
| Mercantile / maritime | Navigational charts and pilot books: coasts and routes good, interiors poor; maps as commercial secrets              |
| Liberal capitalism    | Public map market, scientific societies; the player knows more, but with commercial bias                             |
| Central planning      | Detailed economic geography, but maps can be falsified or restricted                                                 |

**Implementation.** Layers are stored sparsely per polity (bitsets plus per-tile quality for tiles in the "known" set); "phantom features" (e.g. a mythical land) are belief-only objects that vanish when surveyed, which makes false belief a real, traceable cause of decisions such as expeditions. Knowledge affects migration `k_ij`, army movement, trade route planning and diplomacy: orders cannot target what the polity does not know. Honest UI: the map is drawn in the style of the era with uncertain edges ([PresentationDirection.md](./PresentationDirection.md), [UserInterface.md](./UserInterface.md)).

## 11. Borders and Frontier Zones (Non-State Space)

Modern linear borders are a recent institution (Winichakul, 1994 on the "geo-body"). The game models **control**, not ownership polygons.

```
control_{p,t} = i_p · exp(−d(t,seat_p)/λ_p) · (1 − friction_t)   with  Σ_p control_{p,t} ≤ 1  (rest = autonomous or non-state)
```

where `i_p` is infrastructural power ([RegimeSystem.md](./RegimeSystem.md)), `d` the cost-distance (including communication delay), `λ_p` the reach scale increasing with transport/communication technology (loss-of-strength gradient; Boulding, 1962). The map is drawn from this field.

| Border/zone type          | Condition                                                                                                        | Examples                                           | Exchange protocol                 |
| ------------------------- | ---------------------------------------------------------------------------------------------------------------- | -------------------------------------------------- | --------------------------------- |
| Sovereign (linear)        | One `control > 0.7`; defined by treaty and survey                                                                | Modern states                                      | Market, tariffs, treaties         |
| Contested                 | Two claimants each > 0.3                                                                                         | Disputed provinces, war zones                      | Raid, smuggling                   |
| Tributary/suzerain        | Vassal retains local control; suzerain has symbolic or fiscal claims (mandala or galactic polity: Tambiah, 1977) | Chinese tributary system, Southeast Asian kingdoms | Tribute, port of trade            |
| **Frontier / non-state**  | No polity above ~0.3; local polities or bands dominate                                                           | Steppe, Zomia highlands, Amazon, Sahel margins     | Gift, silent trade, raid, tribute |
| Overlapping jurisdictions | Personal or religious jurisdictions overlap by group                                                             | Feudal Europe; millet systems                      | Customary law, charters           |
| Common/seasonal           | Shared pasture or fishery                                                                                        | Transhumance corridors                             | Treaties/commons rules            |

**Non-state space is not empty land.** Frontier tiles contain **local polities** (bands, tribes, maroon communities, pastoral groups) as low-resolution actors with their own regimes and goals; they are simulated, can trade, raid, ally or be absorbed. Frontier dynamics follow documented patterns: **frontier zones as incubators of cohesion** (Turchin, 2006), nomad–sedentary interdependence (Lattimore, 1940; Barfield, 1989), and internal African frontiers (Kopytoff, 1987). Border **edges** carry attributes (friction, crossing points such as passes and ports, fortifications, seasonality, shared rivers), and every edge is a **protocol edge** per [InterRegimeExchange.md](./InterRegimeExchange.md). A wall or a garrison changes edge friction but never fully closes it unless the cost is paid; smuggling emerges when prices differ across a border (see [Economy.md](./Economy.md) §5.4).

## 12. Internal Regime Zones

A region can host zones with a regime different from its parent polity ([RegimeSystem.md](./RegimeSystem.md) §8). A **Zone** is an object attached to a set of tiles or a settlement:

```
Zone { id, parent_polity, type, tiles | settlement, regime R_z, charter (law overrides, permitted protocols),
       autonomy α, revenue share ρ, leakage ℓ, contamination (spillover) κ_z, term/expiry }
```

| Zone type                                           | Historical analogues                                      | Typical regime and protocol                                                                       |
| --------------------------------------------------- | --------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| Special economic zone                               | Shenzhen (1980), export processing zones                  | Market inside, plan/state outside; high leakage and strong contamination                          |
| Port of trade / treaty port / factory               | Dejima, Canton factories, Hanseatic Kontore, treaty ports | Administered or extraterritorial exchange; **quarantined** or privileged enclave                  |
| Colony / company territory                          | Chartered companies; settler and trading colonies         | Charter-governed; autonomy `α` grows with communication delay; labor regimes by its economy       |
| Vassal / tributary state                            | Tributary kingdoms; feudal vassals                        | Autonomous with tribute; protocol = tribute and investiture                                       |
| Autonomous region / free city                       | Free imperial cities; autonomous regions                  | Local law; fiscal bargain with the parent                                                         |
| Military frontier                                   | Habsburg Military Frontier; Cossack hosts                 | Defense service in exchange for self-rule                                                         |
| Reserved or protected lands (shown by consequences) | Reservations, mission settlements, mandate territories    | Imposed status after conquest or treaty; the model shows loss of land and autonomy and its legacy |
| Commons/charter zone                                | Antarctic-type or space commons                           | Commons rules, non-appropriation                                                                  |

**Mechanics.**

- **Autonomy** `α = f(communication_delay, enforcement capacity, local power, charter)`; it grows when `d/λ_p` is large. Space colonies sit at the extreme (light-lag; [SpaceAndXenology.md](./SpaceAndXenology.md)).
- **Internal protocol.** The zone border applies the same exchange machinery: friction, leakage and contamination parameters come from the zone's charter, not from international relations.
- **Drift and spillover.** The zone's regime vector drifts toward its local conditions; contamination `κ_z` spills into neighboring provinces along channels. SEZ-type zones may spread (Shenzhen model) or be walled off; a zone can **secede**, **fail**, or **dominate** the parent.
- **Fiscal link.** Revenue sharing `ρ` and tax bargaining ([Economy.md](./Economy.md) §7) bind the zone; unrest follows if the parent's draw outruns legitimacy.
- **UI.** A regime-layer map mode and a zone ledger show jurisdiction layers; legality (de jure charter) and practice (de facto) are shown separately ([LegalCode.md](./LegalCode.md)).

## 13. Data Model Summary

```mermaid
classDiagram
  class Tile { id; hex_geometry; elevation; climate_epochs; npp; soil; wild_species; minerals; disease_ecology; hypsometry }
  class EcoCell { id; tiles; biome }
  class Province { id; tiles; name; eco_cell; control_by_polity }
  class Settlement { id; type; population; functions; infrastructure }
  class PopStratum { culture; class; occupation; age_bands; wealth_mu_sigma }
  class Zone { type; regime; charter; autonomy }
  class KnowledgeLayer { polity; tile_state; quality; beliefs }
  Tile "many" --> "1" EcoCell
  Tile "many" --> "1" Province
  Province "1" --> "many" Settlement
  Province "1" --> "many" PopStratum
  Province "1" --> "many" Zone
  KnowledgeLayer --> Tile
```

## 14. Realism vs. Abstraction

| Abstraction                                                             | Why                                                                                                        |
| ----------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| ~2,500 km² tiles and 5,000–10,000 provinces                             | Compute and legibility; real historical units were far more varied (and some entire kingdoms were smaller) |
| Eco-regions/climate based on present patterns, adjusted by paleoclimate | Past vegetation is uncertain; use proxies and niche models                                                 |
| Hypsometric coastlines without ice-sheet/GIA simulation                 | Fidelity at low cost; regional isostatic errors accepted                                                   |
| Carrying capacity as a flow-balance formula                             | Real subsistence is cultural and strategic; the formula only sets a plausible ceiling                      |
| SEIR on province graph with strata                                      | Individual contact networks are abstracted into β and connectivity                                         |
| Control as a continuous field                                           | Real states are patchwork; the continuous field is a compression with threshold types                      |
| Knowledge layers as discrete states                                     | Real knowledge is graded and social; the quality score carries the graded part                             |
| Bookmark initialization from model-based data (HYDE)                    | The best available global source; uncertain and flagged in the UI                                          |

## 15. Proposed Changes to Existing Docs

- [EraProgression.md](./EraProgression.md) §3: point to the layered tile/eco-cell/province definition here and to the per-era unit counts in §1.3.
- [RegimeSystem.md](./RegimeSystem.md) §8: reference the **Zone** object (§12) as the implementation of the per-province regime layer.
- [CoreSimulation.md](./CoreSimulation.md) §0: add **Tile**, **Settlement**, **Zone**, **KnowledgeLayer** to the entity list.
- Overview §5: "land provinces from the Neolithic onward" is consistent; note that provinces are groupings of persistent tiles.

## 16. Open Questions

- Tile size: is ~2,500 km² fine enough for rivers and island chains (Aegean, Polynesia) or should coastal tiles be subdivided adaptively?
- Which data sets can be redistributed under the repository license? (HYDE, WorldClim, GBIF terms must be checked.)
- How should uncertainty bands (HYDE Lower/Upper) propagate into per-seed variation without invalidating bookmark comparability?
- How much of Sahul/Pacific voyaging should the knowledge system represent beyond the _rumor_ mechanism?
