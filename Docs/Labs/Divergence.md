# Lab: Geography and Divergence

> Japanese version: [Divergence.ja.md](./Divergence.ja.md). Lab id: `divergence`. Launch: `cargo run -p histsim_lab`, then choose "Geography and Divergence".

## Experience to check

**"Which continent leads varies by seed, yet geography still matters (deserts stay thin), and for any outcome I can ask 'why here?'"**

The lab simulates 24 coarse macro-regions from 10,000 BC to AD 1500 in 100-year steps. Regions differ **only by physical and biological inputs** (rule R1): arable fraction, productivity, aridity, rivers, coast, disease load, ores, counts of domesticable grasses, crops and large mammals, east-west axis, latitude and travel-cost links. There is no regional, cultural or genetic bonus field anywhere in the model.

## Design sections prototyped

- `GeographyAndDivergence.md` §2 (R1-R6), §3 (physical layers), §5.1 (Malthusian carrying capacity), §5.2 (domestication package and diffusion along similar climates), §5.3 (Kremer-style scale and connectivity), §5.5 (density-driven epidemics), §6 (anti-snowball mechanisms), §7 (contingency), §9 (Monte Carlo validation), §11 ("why here?" overlay and seed browser).
- `MapAndPopulation.md` (carrying capacity, in coarse form).

## Controls

| Key        | Action                                                                            |
| ---------- | --------------------------------------------------------------------------------- |
| Space      | Advance 100 years                                                                 |
| Enter      | Advance 1,000 years                                                               |
| f          | Fast-forward to AD 1500                                                           |
| m          | Run 200 Monte Carlo seeds and open the histogram view                             |
| Tab        | Cycle views: Overview, Map, Monte Carlo                                           |
| w          | Toggle the "Why here?" panel (replaces the physical-inputs panel)                 |
| Up / Down  | Select a region (j / k also work)                                                 |
| Left/Right | Select the metric for the why panel and the histogram (h / l also work)           |
| n          | New seed (next seed number)                                                       |
| r          | Restart the current seed                                                          |
| F2         | Toggle English / Japanese (reserved by the launcher), Esc returns to the launcher |

Overview columns: population bar and number, complexity bar (technology x (1 + organization), relative to the current leader), and flags `FHCSWM` (Farming, Herding, Cities, State, Writing, Metallurgy). A yellow flag means this region was the world's first to reach it; green means it reached it later.

## What the model does

- **Population** follows a Malthusian logistic toward carrying capacity: foraging density from productivity and aridity, farming and herding capacity from arable land, water (rivers lift farming in arid land), crop package and technology, reduced by disease load.
- **Domestication** is a hazard: local candidate species x population pressure x farmable land x population scale x connectivity, plus an inflow hazard from neighbours that already have it, weighted by climate similarity (latitude and aridity), east-west corridor and travel cost. Writing and metallurgy work the same way (writing needs organization and cereals, metallurgy needs ores and farming).
- **Innovation** (knowledge stock) grows with effective connected population (Kremer), with imitation of more advanced neighbours; tiny isolated pools lose skills (Henrich).
- **Organization** (state formation) grows from farming, population scale, water and the cereal share of the crop package (appropriability, Mayshar et al.); rivers in arid land add a circumscription effect.
- **Shocks and anti-snowball**: climate shocks (more likely in arid regions), epidemics (rise with density, herd contact and disease load; spread along links), and collapse of large, overextended states. Shocks hit dense, organized regions harder. There is no catch-up bonus; leads erode only through these mechanisms, diffusion and imitation.
- **Contingency**: each seed draws a ±20% productivity wobble per region, random survival of domesticable species (the megafauna-extinction debate, as a parameter), Poisson-like innovation luck and a persistent per-region political fortune (successions and wars).
- **Lead metric**: complexity = technology x (1 + organization). The Monte Carlo view records who is first in each milestone, who leads at AD 1500, and who led for the most centuries.
- **"Why here?"**: for the selected region and metric, shows the averaged factors during the waiting period (species, population, connectivity, environment), the split of cumulative hazard between local invention and inflow from neighbours, the main source region, the shocks suffered and the waiting time. For leadership metrics it shows population, farming, organization, technology and centuries led.

## Suggested 5-minute play script

1. Open the lab, press `Space` a few times, then `Enter` to jump 1,000 years at a time. Watch the first farming appear in the event log (yellow = world first). **Notice:** the first farmers are usually regions with many grass and crop candidates, but not always the same one.
2. Press `w`, select the region that farms first, and read the panel. **Notice:** the split between local invention and inflow tells you whether it invented or imported the package, and which neighbour was the source.
3. Select the Sahara and press `Right` to cycle metrics. **Notice:** "Not reached", while the Nile (a river through the same desert) farms early and becomes much denser than the open desert.
4. Press `f` to run to AD 1500, then `Tab` to the map. **Notice:** the leader is rarely the region you expect from real history; arid and isolated regions stay gray.
5. Press `n` and `f` a few times (new seeds). **Notice:** the leader and the order of milestones change.
6. Press `m`. In the histogram, step through the metrics with Left/Right. **Notice:** early milestones concentrate in regions with rich candidate species; later leadership spreads across several regions; Sahara, Arabia and Australia are at or near zero. The "this run" marker shows where your seed sits in the distribution.

## Simplifications versus the design document

- 24 hand-made macro-regions instead of an equal-area grid; physical values are coarse literature-style estimates, not datasets.
- Milestones end at AD 1500; ocean navigation, industrialization and spaceflight are not modeled, so the lab cannot yet test the "no region above 40%" target for late milestones. The leader at AD 1500 is used instead.
- Contact is a fixed link graph with no Americas-Eurasia or Pacific contact before 1500, and no change in sea level or land bridges.
- Climate is static apart from random shocks (no glacial-interglacial or Holocene trends).
- Regimes, trade policy and institutions are absent; organization is a single number.
- Epidemics have no exposure-history memory; disease load only reduces capacity and raises shock probability.
- Parameters were tuned only on generic mechanisms and physical values (design §9.3): when a region led too often, its physical inputs were reconsidered (e.g. arable fraction of rainforest soils), never a regional bonus.

## Open questions for the play test

- Does the "why here?" panel feel like a real explanation, or do the averaged factors need to be shown as time lines?
- Are the early-milestone concentrations (Fertile Crescent, Yangtze, Southeast Asia, Ganges) plausible enough, or does the model over-reward warm, wet, large regions?
- Should sparse regions (Sahara, Arabia, steppe) have viable but different strategies visible here (caravans, pastoralism), as design §11 asks?
- Is a 100-year step with per-century hazards the right granularity for the Era Ledger "Divergence Ledger" text?
- Which late-milestone proxies (energy, wage ratio, maritime reach) should be added so the 40% target can be tested?
