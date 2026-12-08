# Geography and Divergence — No Built-in Winners

> Design draft v0.2 (2026-12-08). Japanese version: [GeographyAndDivergence.ja.md](./GeographyAndDivergence.ja.md). Overview: [Overview.md](./Overview.md)

This document decides **why any region gets ahead, and why it may fall behind again**. It owns the rule that only physical and biological inputs may differ between regions, the causal chains from geography to advantage, the realistic mechanisms that erode leads, and the Monte Carlo validation that checks the game has no hidden favorite. Carrying capacity and the map grid are specified in [MapAndPopulation.md](./MapAndPopulation.md); crops and generated cultures in [LanguageAndHeritage.md](./LanguageAndHeritage.md).

## 1. Goal

Many historical strategy games start late enough that one region, usually Western Europe, is already ahead, and they reinforce that lead with region-specific technologies, institutions and events. This game starts with the emergence of _Homo sapiens_, so it must answer the question those games skip: **who gets ahead, and why?**

The owner's requirements:

1. Depending on how history unfolds, **any continent** can become the leading center.
2. Real geography still constrains: a hyper-arid desert does not support dense populations unless something (a river, irrigation, trade) changes that.

These are compatible because the literature on long-run development attributes the early timing of agriculture and states largely to **biogeography** (Diamond, 1997; Olsson & Hibbs, 2005), while the later leadership of particular regions is attributed to **institutions, contingency and shifting value of endowments** (Acemoglu, Johnson & Robinson, 2002; Pomeranz, 2000; Allen, 2009). Geography loads the dice differently in different eras; it does not fix the winner.

## 2. Principles

| #   | Principle                                      | Rule                                                                                                                                                                                                                            |
| --- | ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| R1  | **Only physical and biological inputs differ** | Regions differ by climate, terrain, water, soils, wild species, disease ecology, minerals and position. No region, continent or lineage has a hand-placed bonus                                                                 |
| R2  | **Advantage is relative to era and regime**    | The same endowment can be an asset in one era and a liability in another (coal before steam, ruggedness under slave raiding, steppe before gunpowder). Value is computed from technology and regime, never stored as a constant |
| R3  | **Contingency is real**                        | Climate shocks, epidemics, inventions, successions and battles are stochastic; early choices lock in. Different seeds give different winners                                                                                    |
| R4  | **Leads erode for real reasons**               | Anti-snowball effects come from published mechanisms (Malthusian absorption, secular cycles, advantages of backwardness, leapfrogging, diffusion), never from catch-up bonuses                                                  |
| R5  | **No essentialism**                            | No genetic, racial or innate cultural trait explains outcomes. Population differences come from exposure history and carried practices                                                                                          |
| R6  | **Verify by Monte Carlo**                      | The absence of a built-in favorite is a testable property of the simulation (§9)                                                                                                                                                |

## 3. Physical Input Layers

All layers are real-world data on an equal-area grid ([MapAndPopulation.md](./MapAndPopulation.md)), varying through time where the physical world varied.

| Layer                           | Content                                                                              | What it drives                                                                                                | Grounding                                                         |
| ------------------------------- | ------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| Climate and paleoclimate        | Temperature, precipitation, seasonality, growing season; glacial–interglacial change | Net primary productivity, crop suitability, disease vectors, building and clothing needs                      | Paleoclimate reconstructions (dataset choice in MapAndPopulation) |
| Productivity                    | Net primary productivity, wild food density                                          | Forager carrying capacity; deserts and tundra very low                                                        | Binford (2001) forager densities vs. environment                  |
| Soils and water                 | Soil fertility, rivers, floodplains, groundwater, irrigation potential               | Farming capacity; river oases in deserts become hotspots wherever they exist                                  | HYDE 3.2 for calibration (Klein Goldewijk et al., 2017)           |
| Wild domesticable species       | Ranges of crop progenitors and large domesticable mammals                            | Where and how early agriculture and herding can start ([LanguageAndHeritage.md](./LanguageAndHeritage.md) §6) | Diamond (1997); Olsson & Hibbs (2005)                             |
| Megafauna                       | Large-mammal populations, which humans can hunt down                                 | Which future domesticates survive; prey availability                                                          | Sandom et al. (2014), debated (tunable human vs. climate share)   |
| Disease ecology                 | Malaria suitability, tsetse habitat, other vector and reservoir zones                | Mortality, draft animals, cavalry, settlement of outsiders                                                    | Alsan (2015)                                                      |
| Climatic similarity             | Similarity of day length, temperature and rain regime between cells                  | Diffusion speed of crops, animals and techniques; the east–west axis effect emerges where it exists           | Diamond (1997); Laitin, Moortgat & Robinson (2012)                |
| Coasts, rivers, winds, currents | Navigable rivers, harbors, monsoon and trade-wind systems                            | Transport cost; value changes with maritime technology                                                        | —                                                                 |
| Terrain ruggedness              | Slope variance, mountains                                                            | Transport cost (negative), defense and refuge (positive)                                                      | Nunn & Puga (2012); Scott (2009)                                  |
| Minerals and energy             | Copper, tin, iron, gold, silver, coal, oil, uranium, ... at real deposits            | Metallurgy needs specific ores (bronze needs tin, which is rare); coal matters only after steam               | Pomeranz (2000)                                                   |
| Landmass and connectivity       | Size of the connected population pool over time (land bridges with sea level)        | Innovation rate; isolation can cause loss of skills                                                           | Kremer (1993); Henrich (2004); Lambeck et al. (2014)              |
| Hazards                         | Earthquakes, volcanoes, floods, drought regimes (e.g., El Niño), plague reservoirs   | Shocks; dense centers are hit harder                                                                          | —                                                                 |

## 4. What Is Not an Input

| Forbidden input                                                                        | Reason                                                                                                                                                                                                                                           |
| -------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Region- or continent-specific modifiers ("European ingenuity", "Asian bureaucracy")    | Violates R1; encodes outcomes as causes                                                                                                                                                                                                          |
| Lineage-specific technologies, units or institutions in emergent mode                  | Technologies are generic and depend on materials and knowledge ([Technology.md](./Technology.md)); institutions emerge from the regime system                                                                                                    |
| Scripted events tied to real regions in emergent mode                                  | Real events belong to historical bookmarks only (§8)                                                                                                                                                                                             |
| Genetic or innate traits affecting cognition, temperament or "aptitude" of populations | Scientifically unsupported as an explanation of development differences; the genetic-diversity account of development (Ashraf & Galor, 2013) was criticized on factual and methodological grounds (Guedes et al., 2013), and it would violate R5 |
| Hidden catch-up bonuses for laggards ("rubber-banding")                                | Violates R4 and the realism priority; leads erode through modeled mechanisms instead                                                                                                                                                             |

The one biological population trait that is modeled, lactase persistence, is a consequence of dairying and affects diet only ([LanguageAndHeritage.md](./LanguageAndHeritage.md) §5.3). Immunity is modeled as the **exposure history** of a population.

## 5. How Advantages Arise

Each chain below is a model mechanism, not a scripted outcome. Every step is visible in the "why?" trace of the affected region.

### 5.1 Carrying capacity and the Malthusian frame

Before the demographic transition, productivity gains turn mostly into **more people**, not richer people (Ashraf & Galor, 2011):

$$K_r(t) = A(t) \cdot Y_r(\text{tech}, \text{crop package}, \text{water}) \cdot (1 - \text{loss}_r)$$

where $K_r$ is the carrying population of cell $r$, $Y_r$ the food potential from the physical layers under the current technology and crops, and $\text{loss}_r$ storage, disease and conflict losses. Population approaches $K_r$ with a lag ([MapAndPopulation.md](./MapAndPopulation.md)); this is the generalization of the land-pressure factor already in the prototype (`(carrying / population)^0.4` in `world.rs`).

Consequences:

- **Deserts stay sparse** because $Y_r$ is near zero, except where water exists: a river through a desert becomes one of the densest places on Earth, whichever continent it is on.
- **Early density is an advantage for scale** (more inventors, larger armies) and a vulnerability (famine and epidemics).

### 5.2 The domestication package

The number and quality of domesticable species reachable from a region (locally plus by diffusion) sets when farming and herding can start and how productive they are (Olsson & Hibbs, 2005). Two refinements:

- **Appropriability matters for hierarchy.** Storable, visible, seasonal cereals make taxation possible; roots and tubers harvested continuously do not. Cereal dependence, not land productivity as such, predicts early hierarchy and states (Mayshar, Moav & Pascali, 2022). In the game, the crop package shifts the regime vector toward redistribution and despotic power ([RegimeSystem.md](./RegimeSystem.md)).
- **Diffusion along similar climates.** A package spreads quickly between climatically similar cells and slowly across climatic barriers, so long east–west zones of similar climate tend to share packages early (Diamond, 1997; Laitin, Moortgat & Robinson, 2012). The effect is computed from climate data, so it appears wherever the geography produces it.

### 5.3 Scale and connectivity

Innovation rates scale with the size of the connected population (Kremer, 1993), and small isolated groups can lose skills (Henrich, 2004):

$$\dot{T} = \delta \cdot N_{\text{eff}}^{\psi} \cdot T^{\phi}, \quad N_{\text{eff}} = \sum_j N_j \cdot c_{ij}$$

where $c_{ij}$ is the contact strength between populations (trade, migration, shared polity) and $T$ the knowledge stock ([Technology.md](./Technology.md)). Landmass size and sea level ([Overview.md](./Overview.md) §5) therefore matter through **who can talk to whom**, not through a continent bonus.

### 5.4 State formation and frontier warfare

Large states form where intense interstate competition and military technology diffuse; the horse and the steppe frontier were central in the Old World (Turchin et al., 2013). In the game, where horses survive and are domesticated, and where steppe borders farmland, is emergent from §3 and from megafauna history. A world in which horses went extinct before domestication has a different state-formation map.

### 5.5 Disease and contact

- **Crowd diseases** arise from density and close contact with domesticated animals (Wolfe, Dunavan & Diamond, 2007). Spillover events are drawn with a rate proportional to population density × livestock contact.
- **Exposure history** decides what happens at contact: populations that have never met a disease suffer very high mortality; the side with the larger disease pool gains a terrible advantage (McNeill, 1976). This is shown through consequences, never offered as a verb ([Overview.md](./Overview.md) §10 content policy).
- **Disease barriers** protect as well as constrain: tsetse zones block draft animals and cavalry, affecting agriculture and political centralization (Alsan, 2015); malaria zones deter outside settlers.

### 5.6 Energy and industrialization

Industrialization requires a conjunction, not a destiny: accessible coal (or another dense energy source), high wages relative to energy and capital costs that make labor-saving machines pay, and market or state demand (Pomeranz, 2000; Allen, 2009). Any region that meets the conjunction can industrialize; the timing depends on its regime (markets, plans or tribute mobilize it differently, per [Economy.md](./Economy.md)).

### 5.7 Maritime reach and competition

Ocean-going expansion needs timber, harbors, favorable winds and currents, navigation knowledge and a reason to sail. Sustained military innovation is favored when several comparable states compete continuously and spend heavily on war (Hoffman, 2015). Whether a region becomes such a competitive state system emerges from terrain, war dynamics and regimes ([WarAndDiplomacy.md](./WarAndDiplomacy.md)), not from a regional flag.

## 6. Why Leads Do Not Snowball

| Mechanism                  | Model                                                                                                                                                              | Grounding                                          |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------- |
| Malthusian absorption      | Pre-modern gains become density, not income; dense centers become fragile                                                                                          | Ashraf & Galor (2011)                              |
| Secular cycles             | Population pressure → elite overproduction → fiscal crisis → breakdown, on century scales                                                                          | Turchin & Nefedov (2009)                           |
| Advantages of backwardness | Late adopters import mature technology and mobilize with banks or the state; their gap shrinks fast                                                                | Gerschenkron (1962)                                |
| Leapfrogging               | A leader's experience with the old technology makes the new one less attractive at first; a lower-wage entrant adopts it and overtakes when it proves superior     | Brezis, Krugman & Tsiddon (1993)                   |
| Reversal of fortune        | Conquerors set up extractive institutions where they find dense, rich populations and settler institutions where land is empty; the ranking of regions can reverse | Acemoglu, Johnson & Robinson (2002)                |
| Diffusion and leakage      | Knowledge leaks through exchange channels and migration                                                                                                            | [InterRegimeExchange.md](./InterRegimeExchange.md) |
| Shocks hit centers harder  | Epidemics, sieges and climate shocks scale with density and connectivity                                                                                           | McNeill (1976)                                     |
| Overextension              | Administrative reach and logistics fall with distance; large empires pay rising control costs                                                                      | [WarAndDiplomacy.md](./WarAndDiplomacy.md)         |

There is no rubber-banding. If none of these mechanisms fires, a lead persists, as some did for centuries in real history.

## 7. Sources of Contingency

| Source                  | Model                                                                                                              |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------ |
| Climate shocks          | Volcanic winters, multi-year droughts and monsoon failures drawn from distributions fitted to paleoclimate records |
| Epidemics               | Spillover events (§5.5); spread along the contact network                                                          |
| Inventions              | Poisson discovery with rate from §5.3; a discovery can occur anywhere the preconditions hold                       |
| Leaders and successions | Stochastic personalities and succession disputes ([LegalCode.md](./LegalCode.md))                                  |
| Battles                 | Outcome variance from cohesion and information ([WarAndDiplomacy.md](./WarAndDiplomacy.md))                        |
| Migrations              | Push from shocks and pull from opportunity                                                                         |
| Lock-in                 | Early choices of crops, kinship, scripts and institutions persist through path dependence                          |
| Decisions               | The player and AI polities                                                                                         |

## 8. Historical Bookmarks vs. Emergent Worlds

| Option | Description                                                                        | Pros                                                                               | Cons                                       |
| ------ | ---------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------- | ------------------------------------------ |
| A      | Emergent worlds only                                                               | Purest expression of the design                                                    | Loses familiar starts; harder onboarding   |
| **B**  | **Emergent campaign from 300,000 BP + historical bookmarks seeded from real data** | Real inequality at a real date is shown honestly; emergent play is still available | Two content pipelines                      |
| C      | Historical bookmarks with "equalized" starting positions                           | "Fair" multiplayer                                                                 | Contradicts realism; misrepresents history |

**Recommendation: B.** A historical bookmark (e.g., 1840) starts with the real distribution of population, technology, institutions and wealth, because that is the historical fact. That distribution is stored only as **state variables** (stocks, knowledge, institutions, channels), never as permanent modifiers, so it can erode under §6 like any other lead. In addition, any moment of an emergent run can be saved as an **own-world bookmark** ([LanguageAndHeritage.md](./LanguageAndHeritage.md) §8).

## 9. Monte Carlo Divergence Validation

The claim "no built-in winner" must be tested, not asserted.

### 9.1 Procedure

1. Run $N$ AI-only worlds (target $N = 1{,}000$) from 300,000 BP, or from 15,000 BP with a fast-forwarded Paleolithic, with different seeds.
2. For each run, record which macro-region first reaches each milestone: sedentism, farming, first state, writing, bronze, iron, ocean navigation, industrialization, spaceflight.
3. Compute the distribution of first movers per milestone and its entropy $H_m = -\sum_k p_{m,k} \log p_{m,k}$.

### 9.2 Targets

| Target                           | Expectation                                                                                                                                                                                           |
| -------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Geography-bound early milestones | Farming and early states may concentrate in regions with rich domesticable species (several independent centers, as in real history). This concentration is realistic and should not be "fixed"       |
| Contingent later milestones      | Industrialization and spaceflight first movers should be spread across several macro-regions; no macro-region above a set share (initial target 40%) across runs                                      |
| Physical constraints hold        | Hyper-arid cells without rivers or irrigation never exceed forager or pastoral densities; arctic cells stay sparse before industrial energy                                                           |
| Literature correlations          | Biogeographic endowment predicts the timing of farming across runs (Olsson & Hibbs, 2005); its predictive power for modern income is weaker and runs through institutions (Spolaore & Wacziarg, 2013) |
| No unexplained favorite          | A sensitivity analysis attributes outcome variance to inputs. If a region wins often, the cause must be a physical input or a generic mechanism, not an artifact                                      |

### 9.3 Artifact hunting

Typical hidden biases to check: map projection (use an equal-area grid), cell size differences, data resolution differences between continents, scenario-design defaults copied from Eurasian history, and tuning done only on Eurasian test cases. **Tuning may only change physical parameters and generic mechanisms**, never region-specific values.

## 10. Advantage Is Relative to Era and Regime

| Endowment                | Early era                                         | Middle era                                                               | Industrial and later                          |
| ------------------------ | ------------------------------------------------- | ------------------------------------------------------------------------ | --------------------------------------------- |
| River floodplain         | Dense farming, irrigation states (redistribution) | Granary of empires; flood and silting risk                               | Hydropower, agro-industry; pollution          |
| Steppe                   | Sparse foragers                                   | Horse pastoralists dominate pre-gunpowder warfare (Turchin et al., 2013) | Grain belt with machinery; weak military edge |
| Rugged mountains         | Refuge, low density                               | Refuge from states and raids (Scott, 2009; Nunn & Puga, 2012)            | Transport costs; tourism, hydropower          |
| Tsetse and malaria zones | Protection against intruders                      | No draft animals or cavalry (Alsan, 2015)                                | Disease control technology changes value      |
| Coal                     | Irrelevant                                        | Fuel where wood is scarce                                                | Industrial base (Pomeranz, 2000)              |
| Desert                   | Very sparse                                       | Caravan trade corridors where pack animals exist                         | Oil, solar energy                             |
| Small isolated island    | Skill loss risk (Henrich, 2004)                   | Naval base if sailing technology exists                                  | Strategic base, tourism                       |

The regime changes the value too: a tributary empire extracts most from a dense floodplain; a band thrives where the state cannot reach; a market economy gains most from coasts and connectivity; a planning economy from concentrated resource deposits it can mobilize ([RegimeSystem.md](./RegimeSystem.md)).

## 11. Player Experience and UI

- **"Why here?" overlay.** For any cell, the carrying capacity and current advantages are decomposed into physical layers and mechanisms (e.g., "Density 3/km²: arid, no river; pastoral capacity limited by water at 12 km spacing").
- **Honest constraints with real strategies.** A desert polity sees why it is sparse and which historical strategies exist: oasis networks, caravan trade, pastoralism, irrigation works, raiding and protection. Sparse regions have historically been powerful through trade and mobility; the game must make those strategies viable, not hand out bonuses.
- **Divergence Ledger.** At each era boundary ([Overview.md](./Overview.md) §7 Era Ledger), the game compares the world with real history: "In real history farming began in about a dozen centers; in your world it began in seven, the earliest on the lower course of a river you named X, because ...".
- **Seed browser.** Players can see the distribution of outcomes from the Monte Carlo runs for their own map seed, to understand what was likely and what was luck.

## 12. Realism vs. Abstraction

| Abstraction                                                         | Why                                                                                                               |
| ------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| Macro-regions for validation statistics                             | Needed to summarize runs; the simulation itself uses cells                                                        |
| Physical layers at coarse resolution in deep time                   | Data and performance; resolution rises with era ([EraProgression.md](./EraProgression.md))                        |
| Parameterized megafauna extinction driver                           | The scientific debate is unresolved (Sandom et al., 2014); the parameter is exposed                               |
| Industrialization conjunction reduced to energy, wage ratio, demand | A compressed form of a large literature (Pomeranz, 2000; Allen, 2009); other factors enter via regimes            |
| Disease ecology reduced to a few vector and reservoir zones         | Captures the mechanisms with the largest historical effects                                                       |
| Contested axis hypothesis used only via climatic similarity         | Quantitative evidence for the axis effect is limited; computing diffusion from climate data avoids hard-coding it |

## 13. Interactions and Proposed Changes

- [MapAndPopulation.md](./MapAndPopulation.md): use an equal-area grid and physical layers only; carrying capacity per §5.1.
- [Technology.md](./Technology.md): inventions are generic, depend on materials and knowledge, and follow the rate of §5.3.
- [EraDetails.md](./EraDetails.md): describe real regional outcomes as what historical bookmarks reproduce, not as era rules.
- [CoreSimulation.md](./CoreSimulation.md): link to this document from the population and technology sections.
- Prototype (`scenario.rs`): its region yields and populations are historical bookmark data (§8), consistent with this document.
