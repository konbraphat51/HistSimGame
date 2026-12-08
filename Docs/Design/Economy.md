# Economy

> Design draft v0.2. Japanese version: [Economy.ja.md](./Economy.ja.md). Overview: [Overview.md](./Overview.md)

This document specifies the economic layer of the shared world model ([CoreSimulation.md](./CoreSimulation.md) §1). It follows the owner's priority order: **realism > immersion > plausibility > entertainment**. Every number the player sees must come from a mechanism that can be traced and, wherever possible, calibrated against published estimates.

No region or culture receives hand-placed economic bonuses: differences in yields, goods availability and growth arise only from physical and biological inputs and institutions, as specified in [GeographyAndDivergence.md](./GeographyAndDivergence.md).

Related documents: [RegimeSystem.md](./RegimeSystem.md) (regime vector, lenses), [InterRegimeExchange.md](./InterRegimeExchange.md) (protocols at borders), [MapAndPopulation.md](./MapAndPopulation.md) (land, carrying capacity, population), [LanguageAndHeritage.md](./LanguageAndHeritage.md) (domestication and species heritage), [Technology.md](./Technology.md), [LegalCode.md](./LegalCode.md), [CultureAndReligion.md](./CultureAndReligion.md), [WarAndDiplomacy.md](./WarAndDiplomacy.md), [UserInterface.md](./UserInterface.md), [ArchetypeCatalog.md](./ArchetypeCatalog.md), [SpaceAndXenology.md](./SpaceAndXenology.md).

## 1. Overview of the Economic Layer

```mermaid
flowchart TD
  M["Map and climate<br/>(MapAndPopulation)"] --> P["Production<br/>(methods, technology)"]
  POP["Pops<br/>(strata, cohorts)"] --> P
  P --> S["Supply by good and region"]
  S --> A["Allocation<br/>reciprocity / redistribution / market"]
  A --> C["Consumption and needs"]
  A --> F["Fiscal flows and money"]
  C --> D["Demography<br/>births, deaths, migration"]
  F --> L["Inequality and class power"]
  L --> R["Regime vector drift<br/>(RegimeSystem)"]
  R --> A
  D --> POP
  X["Crisis models"] -. perturb .-> P
  X -. perturb .-> A
```

Per tick the order is: (1) climate and land state, (2) production, (3) allocation (three solvers, §5), (4) money and fiscal settlement (§6–7), (5) consumption and demography (§10), (6) distribution statistics and class power (§9), (7) crisis indicators (§11), (8) information filtering for the player (§13).

## 2. Goods

### 2.1 Taxonomy by era

A **Good** is a concrete product (for example _emmer wheat_, _flax linen_, _bronze_, _pepper_, _coal_, _electricity_, _software license_). Goods belong to a **Good Family** (staple grains, tubers, livestock products, fibers, building materials, metals, textiles, prestige goods, fuels, machines, services, information, space resources). Families are the unit of UI and of coarse simulation; goods are the unit of recipes and trade.

| Class | Examples (by era of relevance)                                                                                            | Main valuation logic                       | Typical solver                                   |
| ----- | ------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------ | ------------------------------------------------ |
| G0    | **Subsistence**: wild plants, game, fish, shellfish, water, firewood; later grains, tubers, pulses, milk, meat, oil       | Need (kcal, protein, micronutrients)       | Reciprocity, redistribution                      |
| G1    | **Raw materials**: stone (flint, obsidian), clay, hides, timber, fibers, ochre; later ores, salt                          | Need as inputs; local availability         | All                                              |
| G2    | **Crafts and tools**: pots, baskets, textiles, tools, weapons, boats, bronze, iron goods, books                           | Utility + labor content                    | Reciprocity (kin), market, redistribution        |
| G3    | **Prestige and ritual goods**: shell beads, jade, obsidian blades, spices, silk, incense, gold, dyes (Tyrian purple), art | Culture-dependent prestige (§5.5)          | Gift exchange, tribute, market                   |
| G4    | **Industrial**: coal, steam power, steel, machine tools, chemicals, electricity, oil, semiconductors, fertilizer          | Input in recipes; energy                   | Market, plan                                     |
| G5    | **Services and infrastructure**: transport, storage, security, administration, education, health, finance                 | Capacity (flow), not stock                 | State budget, market                             |
| G6    | **Information**: knowledge goods, designs, software, data, media, cultural products                                       | Non-rival; value from use and exclusion    | Market (with IP law), commons, plan              |
| G7    | **Space resources**: delta-v-priced propellant, volatiles, regolith metals, orbital power, habitat volume, compute cycles | Energy and logistics cost; light-lag value | Charter-defined (commons or appropriation), plan |

### 2.2 Goods are grounded in real species and products

Plant and animal goods are not abstract "food". Each G0/G1 biological good carries a `species_id` (a real taxon such as _Triticum monococcum_ or _Zea mays_ subsp. _mays_, or a species complex) and an agronomic profile (kcal per kg, yield function, climate and soil niche, storability, labor calendar, by-products such as straw, dung, milk, traction).

Availability follows three real processes:

1. **Wild presence**: the wild species or its progenitors must exist in a region's **wild species / biome resources** attribute ([MapAndPopulation.md](./MapAndPopulation.md) §2). This is real distribution data, so teosinte (_Zea mays_ subsp. _parviglumis_) is present in the Balsas region of Mexico, not in the Fertile Crescent.
2. **Domestication** is emergent: which species are domesticated, where and when depends on pop practices, population pressure, culture and tech. The mechanics live in [LanguageAndHeritage.md](./LanguageAndHeritage.md) and are not duplicated here. Economy only consumes the result: a `Good` becomes _cultivable_ (a PM can use it) in a polity/culture once the domesticated form exists in a connected pop.
3. **Diffusion and transfer**: domesticates spread along channels (marriage, trade, migration, conquest) with leakage ([InterRegimeExchange.md](./InterRegimeExchange.md)). Barriers are ecological (latitude and day length, Diamond, 1997) and cultural (taboos, cuisine). Large transfers between previously isolated biotas (maize, potato, cassava, tomato to the Old World; wheat, horses, cattle, sugar to the Americas; Crosby, 1972; Nunn & Qian, 2010) are modeled by the same mechanism and need no scripting: a new route that connects two biotas is what triggers them. Adoption speed depends on yield advantage over the incumbent staple, culture and seed/animal supply.

**Consequence**: the goods list of a polity is _discovered_, not given. A Paleolithic band never sees "wheat" in its menus; a Mesoamerican polity has no "horse" until contact.

### 2.3 Keeping the list from exploding

| Option | Description                                                        | Pros                                      | Cons                                                      |
| ------ | ------------------------------------------------------------------ | ----------------------------------------- | --------------------------------------------------------- |
| A      | One flat list of every good (300+)                                 | Simple data model                         | UI explosion; plan/market solvers scale badly; unreadable |
| B      | Few abstract resources (food, goods, luxury; as the prototype)     | Trivial UI                                | Cannot show species, diets, specialization; weak realism  |
| **C**  | **Three tiers: Family → Good → Variant**, era-gated and aggregated | Realism where it matters; bounded UI cost | Needs aggregation rules and substitution nests            |

**Recommendation: C.** Rules:

- **Era visibility.** A good exists in the data from the start, but is _visible_ and simulated for a polity only after it is known (domesticated, imported at least once, or invented). Typical active goods per polity: ~15 (Paleolithic), ~30–40 (Antiquity), ~60–80 (industrial), ~100 (information era). Total data set: ~250 goods.
- **Substitution nests.** Within a family goods are grouped in CES nests (Arrow et al., 1961) so that wheat, barley and millet are one "staple grain" demand with elasticity of substitution ~3 and per-good cultural weights. Solvers run on the **family level** unless a good is _strategic_ (single-source, taxed, plan-targeted, or traded across a protocol border); only then is it split out.
- **Variants** (quality grades, regional brands, generated dishes and garments from [LanguageAndHeritage.md](./LanguageAndHeritage.md)) are cosmetic and valuation modifiers; they never add solver dimensions.
- **UI**: the economy screen shows families (about 12 rows); a click expands to goods; a second click shows variants and the causal trace.

The prototype's three goods (Grain, Manufactures, Luxury; `goods.rs`) correspond to the industrial-era family aggregates (G0 staples, G2/G4 manufactures, G3 luxuries) and remain the default for coarse (LOD) simulation.

### 2.4 Energy as a cross-cutting good

Energy is tracked in a common unit (MJ of useful work). Carriers: human muscle, draft animals, firewood and charcoal, water and wind, coal, oil and gas, electricity, nuclear, solar. Per-capita energy capture is both a diagnostic (Morris, 2013; Smil, 2017) and a real constraint: the organic economy is bounded by land area (Wrigley, 2010), which is why the shift to coal appears as relaxation of a land constraint rather than a "+X% production" bonus.

## 3. Pops and Aggregation

A **Pop** is a stratum of people, not a person. Individuals exist only as named **characters** at decision loci (rulers, councils, factions) and do not enter the economy.

| Option | Description                                            | Pros                                  | Cons                                                 |
| ------ | ------------------------------------------------------ | ------------------------------------- | ---------------------------------------------------- |
| A      | Fixed pop types (peasant, craftsman, ...) per province | Cheap, familiar                       | Cannot express culture, class, status; static roles  |
| B      | Agent-based individuals                                | Maximum emergence                     | Infeasible at 10^9 persons and 300,000 years; opaque |
| **C**  | **Stratified cohorts with adaptive aggregation**       | Culture/class/occupation are explicit | More bookkeeping; needs split/merge rules            |

**Recommendation: C.** A pop record is keyed by `(region, culture, class, occupation, religion)` and stores: head count by age band (0–14, 15–49, 50+; five bands where needed for demography), mean and dispersion of log wealth (§9), skill, literacy, needs satisfaction (per family), loyalty vector toward polity/class/religion, mobilization and grievance, and the share of working hours spent on each production method.

**Class** is a position in the relations of production (elite, official, military, merchant, craft, peasant, unfree, wage worker, clergy, dependent kin); **occupation** is the task (farming, herding, smithing, administration); culture and religion come from [CultureAndReligion.md](./CultureAndReligion.md). A class may differ from the occupation: a tenant farmer and a landowning farmer share an occupation but not a class.

**Aggregation levels** (adaptive, per region):

| Level | Used when                                            | Key                                                | Typical era              |
| ----- | ---------------------------------------------------- | -------------------------------------------------- | ------------------------ |
| L0    | Eco-cell mode; distant, irrelevant regions           | `(cell, culture)`, one effective stratum           | Paleolithic, distant LOD |
| L1    | Default for provinces                                | `(province, culture, class)`                       | Neolithic onward         |
| L2    | Player's polity, neighbors, crises, protocol borders | `(province, culture, class, occupation, religion)` | Focus regions            |
| L3    | Never economic; named characters and factions        | Individuals as political actors                    | Decision loci            |

**Split/merge rules.** Split a stratum when its within-group variance of a decision-relevant variable exceeds a threshold (for example a famine hits only the tenant fraction) or when the region enters focus. Merge when two strata differ by less than ε in all state variables for _T_ ticks. Conservation of head count, goods and wealth is enforced on every split/merge. Pop quantities are floats until a stratum is below ~50 people, where it is simulated with stochastic integer counts so that tiny bands face real demographic noise (Allee effects, §10).

## 4. Production

### 4.1 Production methods

A **Production Method (PM)** is a recipe: inputs (goods, energy), outputs (goods, by-products, pollution), labor (skill, seasonality), capital or land requirements, scale and a tech/institution **requirement set**. PMs are grouped by **sector** (foraging, hunting, herding, farming, extraction, crafts, construction, transport, trade services, administration, information, ...) and each sector selects its active PM mix by the solver that governs it (§5).

Production in a region _r_ uses a nested function:

```
Q_g = A_pm · F(T_r, K, L) · Π (yield modifiers)
Agriculture:  Q = A · T^(1-α) · L^α · c(climate, soil)            (α ≈ 0.6-0.7; Ricardian land limit)
Foraging:     Q = η_f · NPP_edible(r) · area · min(1, L / L_opt)      (saturating; mobility cost m)
Industry:     Q = A · K^β · L^(1-β), with Leontief inputs x = A_io x + y
```

where `T` is productive land (from [MapAndPopulation.md](./MapAndPopulation.md) carrying capacity), `K` capital (tools, herds, buildings, machines), `L` labor-hours, `c` climate/soil/disease modifier, `A` the PM's technology multiplier.

### 4.2 How technology unlocks PMs

There is no tech tree gating "+10% farming". Knowledge nodes ([Technology.md](./Technology.md)) are _necessary conditions_ of concrete PMs, together with complements that have real analogues:

| Requirement type          | Example                                                                         |
| ------------------------- | ------------------------------------------------------------------------------- |
| Knowledge node            | Smelting, plow, crop rotation, steam engine, Haber–Bosch, ML pipeline           |
| Biological input          | Domesticated species present (see §2.2): no wheat PM without domesticated wheat |
| Material input            | Tin and copper accessible for bronze; coking coal for blast furnaces            |
| Energy and infrastructure | Water-power site, roads, irrigation, grid                                       |
| Institutional condition   | Wage labor and enforceable contracts for the factory system; patents for R&D    |
| Skill base                | Literate class for bureaucracy; trained workforce for machine tools             |

Adoption is **diffusive and incentive-driven**, not instant: a PM spreads through a sector by the replicator-like rule `d(share)/dt = κ · share · (1 − share) · (π_new − π_old)/π_old`, where `π` is the solver's own criterion (profit in markets, plan-target fulfillment under planning, tradition/prestige under reciprocity). Regimes therefore adopt the same technology at different speeds, which is part of the lens identity (market: diffuse and fast where profitable; plan: fast for targeted sectors, slow elsewhere; band: slow, robust). General-purpose technologies (Bresnahan & Trajtenberg, 1995) unlock families of PMs and produce long adoption lags.

PM yields are _modified by the productivity of local knowledge_, which is subject to loss under small effective population (Henrich, 2004), so a PM can be _forgotten_ when too few practitioners remain.

## 5. Allocation: the Three Solvers

Every sector in every region is solved by a blend of three solvers with a common interface.

```
Input:  supply s_{g,r}, need/demand profile d_{p,g}, institutions (enforcement, info capacity, transport costs)
Output: allocation x_{p,g}, residual stock, price/plan/obligation signals, leakage, information trace
```

| Option | Description                                                       | Pros                                            | Cons                                         |
| ------ | ----------------------------------------------------------------- | ----------------------------------------------- | -------------------------------------------- |
| A      | One universal market solver, regime as tax/price modifiers        | Single code path                                | Erases Polanyi's distinction; violates P1/P2 |
| **B**  | **Three native solvers blended per sector by the allocation mix** | Each regime fails in its own characteristic way | Needs conversion at seams (dual-track)       |
| C      | Per-archetype hand-written economy                                | Strong identity                                 | No hybrids; O(archetypes) code; violates P3  |

**Recommendation: B**, as already fixed in [CoreSimulation.md](./CoreSimulation.md).

### 5.1 Reciprocity solver (kin and community)

Basis: generalized reciprocity and demand sharing among foragers (Sahlins, 1972; Peterson, 1993; Gurven, 2004), risk pooling (Cashdan, 1985; Wiessner, 1982), and monitoring limits to group size (Dunbar, 1992).

For a community _c_ with `N` members and per-capita surplus/deficit `e_i = s_i − n_i`:

```
S = Σ (e_i)+            pooled surplus
D = Σ (−e_i)+           pooled deficit
φ = min(1, S·(1−τ_c) / D)   share ratio;  τ_c = 1 − 1/(1 + (N/N_c)²)   transaction/free-rider loss
receivers: x_i = s_i + φ·(−e_i)+          (deficit covered by the share ratio)
givers:    x_i = s_i − (φ·D / (1−τ_c)) · (e_i)+ / S     (contribute in proportion to their surplus)
```

`N_c` is the community's effective monitoring capacity: ~150 for face-to-face groups, raised by kin structure, ritual and moral institutions, lowered by anonymity. Demand sharing also acts as a **leveling tax** on accumulation: `ℓ = ℓ₀ · (w_i/w̄ − 1)+`, which is the economic face of the egalitarian leveling that the band lens shows as consensus loss ([RegimeSystem.md](./RegimeSystem.md) §5.1).

| Property        | Value                                                                                                                                                                                                 |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Information     | Complete and cheap inside the group (everyone knows who is hungry)                                                                                                                                    |
| Efficiency      | High insurance value against _idiosyncratic_ shocks; η_R falls with `N` beyond `N_c`                                                                                                                  |
| Speed           | Immediate; no planning cycle                                                                                                                                                                          |
| Failure modes   | **Covariate shocks** (drought hits everyone, pooling has nothing to pool); free-riding past `N_c` → fission; no capital accumulation, weak specialization; norm erosion when storable surplus appears |
| Typical regimes | Band, household economies within every regime, kin-based sectors of chiefdoms and merchant diasporas                                                                                                  |

Note: reciprocity is never absent. Household and community pooling continues inside markets and plans (household reciprocity is "the ordinary social economy"), and is first in the solving order (§5.4).

### 5.2 Redistribution and plan solver

Basis: the center collects and redistributes: chiefly storage-finance (Earle, 1997; D'Altroy & Earle, 1985), Inka-type state economy (Murra, 1980), Aztec tribute (Hassig, 1985), and the Soviet-type plan (Nove, 1983; Ellman, 2014; Ericson, 1991).

**Collection.** For good `g` in region `r`: `q_{g,r} = θ_g · ŝ_{g,r} · κ_c`, with collection effectiveness `κ_c = i_r · L_r · (1 − e)` (infrastructural power decaying with distance and lag, **legibility** of the pop and goods as measured by census/cadastre (Scott, 1998), and evasion `e`). Transport losses and spoilage apply: `loss = λ_g · d_{r,center}`, which is why grain taxes were collected near rivers and coasts.

**Allocation under a plan.** The planner builds material balances for a list of planned goods `G_p`:

```
for each planned good g:   Σ_use x_{·,g} ≤ ŝ_g + imports − exports − Σ_h a_{gh} ŝ_h  (input requirements, Leontief)
maximize   Σ_p π_p · u_p(x_p)       subject to balances, priority tiers P0..P3 filled in order
```

Planner knowledge is the **estimate** `ŝ = s · (1 + ε_bias + ε)`; `ε ~ N(0, σ²)`, with `σ² = σ₀² · (|G_p| / C_info)` where `C_info` is the information-processing capacity (administrative staff, statistics, computing; Medina, 2011; Cockshott & Cottrell, 1993) and `|G_p|` the number of planned goods. This is Hayek's (1945) knowledge problem as a number the player can reduce (more statistics, fewer planned goods, delegation) but not eliminate. Reporting bias grows with the **ratchet**: producers understate capacity by `κ_r` that rises when targets are raised after overfulfilment (Weitzman, 1980). Allocation lags by the plan cycle (annual granary stocktaking, five-year plan with quarterly corrections, real-time with computing).

Mismatch loss between planned and actual needs is approximated by `Loss_plan ≈ ½ · c_mis · σ² + leakage`, with `leakage = ℓ₀ · (1 − i)` (theft, diversion, corruption).

| Property        | Value                                                                                                                                                                                                                                                                                                                                                                    |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Strength        | Mobilization toward concentrated goals (war, big projects, catch-up industrialization; Gerschenkron, 1962; Allen, 2003); famine relief via storage when infrastructural power is high                                                                                                                                                                                    |
| Information     | Aggregated, lagged, strategically distorted                                                                                                                                                                                                                                                                                                                              |
| Failure modes   | **Shortage economy** (Kornai, 1980): soft budget constraints (Kornai, 1986) → hoarding of inputs, queues, forced substitution; bullwhip oscillations; quality sacrificed to quantity targets; _tolkachi_ and a **second economy** (Berliner, 1957; Grossman, 1977; Ledeneva, 1998) that appears as a Smuggling/illicit protocol; granary corruption in tributary systems |
| Typical regimes | Tributary, chiefdom, feudal (lord's store), mercantile (state arsenals), central planning, cybernetic planning                                                                                                                                                                                                                                                           |

### 5.3 Market solver

Basis: price adjustment to excess demand (Walras, 1874; Arrow & Debreu, 1954), implemented with deliberate imperfection.

**Demand.** For household stratum with income `m`: Stone–Geary linear expenditure system (Stone, 1954):

```
x_g = γ_g + (β_g / p_g) · (m − Σ_h p_h γ_h)      γ: subsistence/habit minimum, β: marginal budget shares
```

The `γ` terms come from need baskets (Allen's welfare-ratio basket, Allen, 2001), so Engel's law (food share falls with income) emerges. **Supply** comes from firms/households choosing PMs by expected profit; labor reallocates across sectors by wage differentials with migration frictions; investment is a share of profits plus credit (§6).

**Price adjustment.** Prices are sticky and adjust in finite steps, never to a magical equilibrium:

```
p_{g,t+1} = p_{g,t} · (1 + κ_g · z_g / (s_g + d_g)),   z_g = excess demand,  κ_g ∈ [0.05, 0.5] by market thickness
Interregional:  |p_{g,r} − p_{g,r'}| ≤ τ_{r,r'}·p       (arbitrage bounded by transport and institutional costs)
```

Market **thickness** (number of traders, market-access potential) and **integration** (roads, legal unity, trust) set `κ` and `τ`. Thin markets give violent price swings: a village market in a poor harvest cannot behave like a metropolitan exchange.

| Property        | Value                                                                                                                                                                                                   |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Strength        | Distributed use of local knowledge (Hayek, 1945); fast reallocation; innovation by many trials                                                                                                          |
| Information     | Prices carry information but not need: those without purchasing power are invisible to it                                                                                                               |
| Failure modes   | **Entitlement failure**: famine with food in stock (Sen, 1981); speculation and bubbles; monopoly; externalities and commons depletion (§11); Minsky credit cycles; inequality feeding back on politics |
| Typical regimes | Liberal capitalism, CME/LME, city republics, merchant quarters of every regime                                                                                                                          |

### 5.4 Blending: how a mixed allocation vector acts per sector

The polity mix **a = (a_R, a_D, a_M)** is the target; actual routing is local and sectoral. For good-family `g` in region `r` the weight of solver `k` is

```
w_{k,g,r} = a_k · u_{k,g} · m_{k,r}  /  Σ_j a_j · u_{j,g} · m_{j,r}
```

- `u_{k,g}` **sector aptitude**: how naturally good class `g` flows through solver `k` (table below), editable by law and culture.
- `m_{k,r}` **local enforceability**: reciprocity needs community cohesion; redistribution needs infrastructural power at `r` (decays with distance); market needs market access (roads, ports, courts).

| Good class     | u_R (reciprocity) | u_D (redistribution) | u_M (market)       |
| -------------- | ----------------- | -------------------- | ------------------ |
| G0 staples     | 1.0               | 0.8                  | 0.6                |
| G2 crafts      | 0.5               | 0.6                  | 1.0                |
| G3 prestige    | 0.7 (gift)        | 0.9 (tribute, feast) | 0.8                |
| G4 industrial  | 0.1               | 0.9                  | 1.0                |
| G5 services    | 0.4               | 1.0                  | 0.7                |
| G6 information | 0.3               | 0.5                  | 0.6 (needs IP law) |

**Solving order inside a tick**, reflecting how real economies layer:

1. Production in each PM.
2. **Center's levy** (redistribution) takes its quota first from goods routed through D, as tribute, dues or taxes in kind.
3. **Household/community pooling** (reciprocity) among kin and neighbors.
4. **Planned allocation** of the center's stock by priority.
5. **Market clearing** on the tradable residual, including purchases by households of goods from other solvers' outputs.

The blended efficiency is `η = Σ_k w_k η_k − ι`, where `ι` is an **interface friction** that rises when solvers contradict each other. The canonical case is **dual-track pricing** (China, 1980s): a quota `Q` is delivered at plan price `p_plan`, any surplus is sold at market price `p_m`; for `p_plan < p_m`, marginal incentives follow `p_m` and efficiency stays near-market while the quota remains a hidden tax. If the planner enforces `p_plan` on the whole flow while `p_plan < p*` (market clearing), excess demand `z > 0` is unmet and leaks to the smuggling protocol (queues, black market): the shortage economy. All three outcomes come from the same formula, not from special code.

Because `m_{k,r}` is local, one polity can have a market metropolis, a redistributive hinterland and reciprocal frontier valleys: the "internal heterogeneity" of [RegimeSystem.md](./RegimeSystem.md) §8, handled via zones in [MapAndPopulation.md](./MapAndPopulation.md) §12.

### 5.5 Valuation: prices, plan priorities and need/prestige

Three valuation functions coexist and are never silently converted into each other.

| Valuation               | Holder                         | Formula/Source                                                                              | Used in                          |
| ----------------------- | ------------------------------ | ------------------------------------------------------------------------------------------- | -------------------------------- |
| **Price** `p_g`         | Market participants            | Result of §5.3                                                                              | Market, taxes in currency        |
| **Plan priority** `π_g` | Planner, redistributive center | Set by the regime's priorities (defense, heavy industry, grain reserve ...); administrative | Plan solver, administered trade  |
| **Need/prestige** `v_g` | Culture and pop strata         | `v_g = need_g + prestige_g`; need from kcal/ basket; prestige culture-specific              | Gift exchange, ritual demand, UI |

**Prestige value** is positional (Veblen, 1899; Bourdieu, 1979): `prestige_g = base_g(culture) · 1/(1 + circulation_g/c_0)`, rising with exclusivity and falling as the good becomes common (sumptuary laws, monopoly of access); elites value a good for what it signals. Obsidian, cowries, jade, silk or a particular wine have valuations in culture data, not universal constants; the same good may be sacred in one culture and worthless in another (see [CultureAndReligion.md](./CultureAndReligion.md)). Exchange across regimes uses each side's own valuation ([InterRegimeExchange.md](./InterRegimeExchange.md) §3), and the player sees their own side's units plus an estimate (with variance) of the counterpart's.

## 6. Money as Institution

Money is a **bundle of institutions**, not a universal resource. Functions (medium of exchange, unit of account, store of value, means of deferred payment) can be served by different instruments and can split apart: cattle as bride-price and unit of account while grain is exchanged; silver as store of value while copper cash circulates (Von Glahn, 1996).

| Form                       | Era                   | Core mechanics                                                                                                                          | Failure modes                                                            |
| -------------------------- | --------------------- | --------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| None / gift obligation     | Paleolithic–Neolithic | Obligations tracked as social debt, not units (Mauss, 1925)                                                                             | Overobligation; feud                                                     |
| Commodity money            | Neolithic onward      | Cowries, salt, cattle, grain, shell strings: accepted by custom; value tied to the good (Menger, 1892; Hogendorn & Johnson, 1986)       | Supply shocks of the commodity; limited zone of acceptance               |
| Weighed metal / hacksilver | Bronze Age            | Assayed weight; transaction costs of weighing and trust                                                                                 | Adulteration                                                             |
| Coinage                    | c. 600 BCE onward     | State-stamped fineness `φ`; seigniorage; legal tender (Knapp, 1905)                                                                     | **Debasement** (inflation), Gresham effects, bullion famines             |
| Credit / bills / banknotes | Medieval–modern       | Bills of exchange, bank deposits, notes; money multiplier `μ = 1/(reserve ratio)`; lending creates deposits (Innes, 1913; Davies, 2002) | Bank runs, Minsky cycles (Minsky, 1986), sovereign default               |
| Fiat and central bank      | 20th century          | Legal-tender currency; money supply by policy rule; exchange-rate regimes; trilemma (Obstfeld, Shambaugh & Taylor, 2005)                | Hyperinflation (Cagan, 1956), fiscal dominance (Sargent & Wallace, 1981) |
| Reserve currency           | Modern                | One currency used by third parties for settlement and reserves; privilege and Triffin dilemma (Eichengreen, 2011; Triffin, 1960)        | Loss of confidence; sanctions as weapon                                  |
| Digital and CBDC           | Information era       | Transaction-level data enables targeted policy and surveillance                                                                         | Privacy backlash; systemic cyber risk                                    |
| Post-scarcity tokens       | Future                | Non-convertible allocation tokens for scarce commons (energy, compute, habitat slots) rather than universal exchange media              | Gaming of token rules; exclusion                                         |

**Quantity mechanics.** `M·V = P·Q` as an accounting identity, with `M` from mint/mine output, trade balance and credit creation; `V` from transaction institutions. Silver flows are real: American and Japanese silver and Chinese demand shape global money stocks (Flynn & Giráldez, 1995), and Spanish inflation follows bullion imports (Hamilton, 1934). Currency acceptance is a **network externality** with an acceptance radius (Kiyotaki & Wright, 1989): a currency spreads along channels and is lost when its issuer loses credibility.

**Hard currency and specie.** A polity's **hard-currency reserve** `H` consists of goods or claims accepted by counterparties without reciprocal obligation (bullion, reserve-currency deposits, convertible assets). Protocols that settle in currency ([InterRegimeExchange.md](./InterRegimeExchange.md) §5, "Market trade in currency") require `H ≥ settlement flow`. A polity with only inconvertible domestic money must obtain `H` by exporting, borrowing, mining or looting. Bilateral clearing and administered trade exist precisely to avoid needing `H`. Shortage of `H` is the signature external constraint of planned economies and early modern states.

## 7. Fiscal Systems, State Budget and Debt

| Regime/archetype           | Main revenue instruments                                                                                                       | Legibility basis               | Typical constraints                                   |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------ | ------------------------------ | ----------------------------------------------------- |
| Band                       | None; voluntary gifts, ritual contributions                                                                                    | Face-to-face                   | No coercive base; leveling                            |
| Chiefdom                   | Staple and wealth finance: feasts, tribute from clients (D'Altroy & Earle, 1985)                                               | Kin networks                   | Feasting overreach; competing chiefs                  |
| Tributary empire           | Land/head tax in kind, corvée, tribute from vassals, monopolies, storage                                                       | Census, cadastre (Scott, 1998) | Transport loss, official capture, collection cost     |
| Feudal                     | Dues in kind and labor, aids, rents; ruler's own demesne; no general tax                                                       | Manorial surveys, oaths        | Vassal consent, fragmentation                         |
| Theocracy                  | Tithes, temple estates, donations                                                                                              | Parish/temple rolls            | Competing religious jurisdiction                      |
| Mercantile absolutism      | Customs, monopolies, tax farming, loans from bankers, bullion                                                                  | Port records                   | Debt service; fiscal-military pressure (Brewer, 1989) |
| Liberal capitalism         | Income/consumption taxes, bonds, central bank                                                                                  | Statistics, accounts           | Parliamentary consent (North & Weingast, 1989)        |
| CME/welfare state          | Social contributions, VAT, payroll taxes                                                                                       | Registers                      | Ageing, global competition                            |
| Central planning           | **Surplus extraction by price scissors** and turnover tax; enterprise profits transferred to the budget (Preobrazhensky, 1926) | Plan reporting                 | Rigid base, hidden second-economy leakage             |
| Cybernetic / post-scarcity | Resource and compute levies; commons dividends                                                                                 | Real-time data                 | Surveillance backlash                                 |

**Tax capacity.** Revenue `T = Σ_r Σ_g θ_g · base_{g,r} · κ_c(r)`, where `κ_c` is the collection effectiveness defined in §5.2. Besley & Persson's (2011) distinction between **fiscal capacity** (can collect) and **legal capacity** (can enforce contracts) is kept as two numbers in the polity record (`i_fiscal`, `i_legal`).

**Budget.** Per tick: revenue (above), minus expenditure on armed forces, administration, infrastructure, welfare/relief, court and clergy, and interest. The state stores `balance` in its own money and in `H`. Spending is _also_ the polity's agency currency conversion: e.g. the mandate or favor of [RegimeSystem.md](./RegimeSystem.md) is partly bought by spending.

**Debt.** `dD/dt = r·D + G − T` (all in real terms with inflation). Sustainability condition: primary surplus `≥ (r − g)·D`. Borrowing cost has a spread `r = r_0 + s(debt/GDP, legitimacy, default history, commitment institutions)`; the commitment problem is what made parliaments valuable lenders' partners (North & Weingast, 1989; Stasavage, 2011). Defaults (Reinhart & Rogoff, 2009) impose a loss of credit but may be rational for absolutist rulers; debasement, financial repression and inflation are alternative resolutions with distributive effects chosen by regime. In band and tributary systems "debt" is social obligation and ruler's promise (jubilee-type cancellations are historical analogues; Graeber, 2011).

## 8. Labor Regimes

Labor is allocated by the same solvers but with **different legal and coercive statuses**, which change `L`, effort, mobility and politics.

| Regime                   | Core mechanism                                                                                       | Effort factor ε | Mobility    | Supervision cost           | Political side effects                                          |
| ------------------------ | ---------------------------------------------------------------------------------------------------- | --------------- | ----------- | -------------------------- | --------------------------------------------------------------- |
| Kin/household labor      | Division by age/sex and kinship obligations                                                          | 1.0 (own)       | High        | Low                        | Gender and generational hierarchies                             |
| Corvée                   | Seasonal labor duty to the state (Murra, 1980)                                                       | 0.6–0.8         | Low         | Medium                     | Resentment; flight to non-state zones (MapAndPopulation §6)     |
| Serfdom / labor dues     | Tied to land; dues in labor/kind (Bloch, 1939–40; Hilton, 1973)                                      | 0.7–0.9         | Low         | Medium                     | Lords' power; landed class dominance; revolts                   |
| Coerced and unfree labor | Status-based forced labor (Patterson, 1982; Kolchin, 1987; Lovejoy, 2012)                            | 0.5–0.8         | None        | **High** (Fenoaltea, 1984) | Large human costs; resistance; entrenched elites and inequality |
| Wage labor               | Labor sold under contract; reservation wage; unions (van der Linden, 2008)                           | 0.9–1.1         | Medium–High | Low–Medium                 | Class conflict; unemployment cycles                             |
| Assigned labor           | State/plan allocation to posts, work books                                                           | 0.7–0.9         | Low         | Medium                     | Shirking, shortage of effort; underground labor markets         |
| Automation               | Capital substitutes tasks; labor demand shifts to new tasks (Acemoglu & Restrepo, 2018; Autor, 2015) | n/a             | n/a         | n/a                        | Displacement, rent concentration, or post-scarcity commons      |

**Which regime emerges** is not assigned by era. Land-labor ratios drive it: where land is abundant and labor scarce, free labor is costly to hold, and elites with state power are tempted to tie labor (Domar, 1970); after population collapse (e.g. the Black Death) bargaining power shifts toward labor, with divergent outcomes by region depending on class power (Brenner, 1976). Law and class power decide the rest ([LegalCode.md](./LegalCode.md)).

**Content policy for unfree labor.** Where history includes slavery or forced labor, it appears as a _historical condition of pop statuses and class relations_, not as a purchasable optimum. There is no "acquire laborers" verb and no efficiency bonus. The simulation shows the costs honestly: high supervision costs, resistance and flight, demographic losses, institutional entrenchment of the beneficiaries, long-run inequality and legitimacy consequences, and abolition and reform pressures. The player may regulate, restrict or abolish through law, and may face the consequences of either choice. Details of presentation follow the content policy in [Overview.md](./Overview.md) §10.

## 9. Inequality and Class Power

**Representation.** Each stratum stores `(μ, σ)` of log wealth within it. Gini within a stratum is `2Φ(σ/√2) − 1` (lognormal). Between-stratum shares come from class wealth totals; regional and polity Gini are computed by mixture. This costs two floats per stratum, and avoids individual tracking. Calibration anchors: pre-industrial Gini estimates (Milanovic, Lindert & Williamson, 2011; Scheidel & Friesen, 2009), hunter-gatherer wealth transmission (Borgerhoff Mulder et al., 2009; Bowles, Smith & Borgerhoff Mulder, 2010), top-income shares (Piketty, 2014).

**Wealth dynamics.** `W_{t+1} = W_t (1 + r_c) + y − c`; if `r_c > g` for the top stratum, shares concentrate (Piketty, 2014); inheritance law and taxation modulate. Wealth is also lost in the four "levelers": mass-mobilization war, transformative revolution, state failure and lethal pandemics (Scheidel, 2017). Small-scale societies show inequality rising where storable, defensible and heritable wealth (land, herds) exists (Bowles et al., 2010).

**Class power index** for class `c`: `P_c = w_c · org_c · coerce_c · info_c`, where `w` is wealth share, `org` the organization (associations, guilds, parties), `coerce` access to violence, `info` the capacity to know and signal. Feeding the regime vector ([RegimeSystem.md](./RegimeSystem.md) §3):

| Class power configuration                               | Regime-vector effect                                                         | Mechanism (literature)                              |
| ------------------------------------------------------- | ---------------------------------------------------------------------------- | --------------------------------------------------- |
| Landed elite + coercion, weak commoners                 | despotic power `d` up; ownership shifts to private/landed; market share down | Brenner (1976); Acemoglu & Robinson (2006)          |
| Organized commoners and merchants, strong organizations | society power `s` up; legal-rational legitimacy up; constraints on state     | Acemoglu & Robinson (2019); North & Weingast (1989) |
| Median voter poorer than mean                           | redistribution demand up (redistributive taxes)                              | Meltzer & Richard (1981); Boix (2003)               |
| Large urban industrial class                            | market and state/collective ownership mix shifts; welfare institutions       | Gerschenkron (1962)                                 |
| Elite overproduction                                    | factional conflict; instability index up                                     | Turchin (2016), §11                                 |
| Collapse of redistributive reach                        | allocation mix shifts to reciprocity or market; legitimacy tension           | Tainter (1988)                                      |

Outputs: Gini, top shares, labor share, immiseration index and the **instability index** for crisis triggers. Inequality alone is not a game-over bar; what matters is whom it empowers.

## 10. Growth Regimes and Demography

Growth regimes are **not stages to unlock**; they are emergent labels for the sign of per-capita income growth `g_y` and population growth `g_N` over a moving window. The same engine yields all of them.

**Malthusian core** (organic economy, per region). Output per worker `y = A · (T/N)^(1−α)`; birth rate `b(y)` rises and death rate `d(y)` falls with `y` around a subsistence level `y_s` ("positive check"); ceilings follow carrying capacity ([MapAndPopulation.md](./MapAndPopulation.md) §4). Technology growth is proportional to the scale of the population and its connectivity: `g_A = ξ · N^φ · conn` (Kremer, 1993), so productivity gains are absorbed by population growth, producing stagnation in income (Ashraf & Galor, 2011; Clark, 2007). Real wages and welfare ratios (Allen, 2001) fluctuate with the cycles of §11. Boserup (1965) intensification gives a route to higher densities at lower labor productivity; Elvin's (1973) high-level equilibrium trap shows where a society can lock in.

**Post-Malthusian and modern.** When `g_A` outpaces population growth, `y` rises. Fertility `f` then responds to the return on child quality: `f = f(skill premium, child mortality, female education, urbanization, culture)`, producing the **demographic transition** (Galor & Weil, 2000; Galor, 2011): mortality falls first (public health, nutrition; Preston, 1975), fertility follows with a lag (Coale & Watkins, 1986; Lee, 2003), and a temporary "demographic dividend" appears. Culture adjusts: marriage and household practices shift fertility structurally, e.g. late marriage with neolocal households (historically the "European marriage pattern"; Hajnal, 1965) lowers it wherever that kinship practice emerges ([LanguageAndHeritage.md](./LanguageAndHeritage.md) §5.2). Fertility rules are therefore practice parameters, not universal curves and not regional constants.

**Cohort model.** Each pop stratum carries age bands advanced by a Leslie-matrix-like update (Leslie, 1945) with baseline mortality from model life tables (Coale & Demeny, 1966): life expectancy at birth `e_0` of 20–35 years in pre-industrial settings (driven by infant mortality), >70 in modern. Dependency ratio and labor-force size come from the bands; age structure feeds military capacity and pension/dependency costs.

| Regime label (derived) | Typical `g_N`       | Typical `g_y`  | Conditions that tend to produce it                                           |
| ---------------------- | ------------------- | -------------- | ---------------------------------------------------------------------------- |
| Malthusian             | ≲ 0.1 %/yr          | ≈ 0            | Land-limited, slow `g_A`, strong positive check                              |
| Post-Malthusian        | 0.3–1 %/yr          | small positive | Rising `g_A`, high fertility continues                                       |
| Modern growth          | falling to ≤ 1 %/yr | 1–3 %/yr       | Sustained `g_A`, human capital, energy beyond organic limits (Wrigley, 2010) |
| Post-demographic       | ≈ 0 or negative     | 0–2 %/yr       | Below-replacement fertility; automation, immigration                         |

Calibration references: Maddison Project series (Bolt et al., 2018) for income, HYDE for population, Wrigley & Schofield (1981) for English demography. World per-capita income before 1800 stays in a band of a few hundred to ~700 (1990 international dollars) in Maddison-type estimates. Calibration is statistical (§8 of [MapAndPopulation.md](./MapAndPopulation.md)): the simulation must stay in the _band_, not replicate a single time series.

## 11. Crisis Models

Each model has **state variables**, **triggers**, **early-warning indicators** (visible according to the InfoMode, §13) and **regime vulnerability**.

| Crisis                     | Model and variables                                                                                                                                                                                          | Trigger                                                | Most vulnerable regimes                                          |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------ | ---------------------------------------------------------------- |
| **Secular cycle**          | Structural-demographic: population vs. carrying capacity, real wage, elite numbers `E` vs. elite positions, state fiscal health, instability (Turchin & Nefedov, 2009; Turchin, 2003, 2016; Goldstone, 1991) | `N/K` high, wages low, `E` overproduced, fiscal stress | Tributary, feudal, absolutist                                    |
| **Financial instability**  | Minsky ladder: hedge → speculative → Ponzi financing; debt/income ratio, asset-price growth; simplified Keen (1995) dynamics                                                                                 | Credit boom followed by a shock to income or rates     | Liberal capitalism, mercantile with banking                      |
| **Shortage economy**       | Soft budget constraint → input hoarding → shortages → queues and second economy (Kornai, 1980, 1986)                                                                                                         | Overambitious targets; ratchet; forced prices          | Central planning                                                 |
| **Commons tragedy**        | Open-access fishery/forest/grazing: `dX/dt = rX(1−X/K) − qEX`; open-access effort rises until rent dissipates (Gordon, 1954; Hardin, 1968); successful local rules prevent it (Ostrom, 1990)                 | Access rises faster than institutions                  | Frontiers, collapsing states, liberal markets without regulation |
| **Famine**                 | Entitlement collapse: purchasing power or claim on food collapses, not only food supply (Sen, 1981); climate shock plus extractive policy (Davis, 2001)                                                      | Harvest failure + price spike or requisition           | Market and colonial extractive systems; also planning            |
| **Fiscal-military crisis** | Revenue lags war costs → debt, debasement, tax revolt (Goldstone, 1991; Brewer, 1989)                                                                                                                        | War, interest burden                                   | Absolutist, mercantile                                           |
| **Currency/inflation**     | Money growth > output; hyperinflation (Cagan, 1956); balance of payments under pegs; hard-currency shortage                                                                                                  | Deficit monetization; capital flight                   | Fiat regimes, planned economies in trade                         |
| **Complexity collapse**    | Diminishing returns to complexity (Tainter, 1988): upkeep costs exceed marginal benefit                                                                                                                      | Long accumulation of administrative layers             | Mature empires                                                   |
| **Climate/soil shock**     | From [MapAndPopulation.md](./MapAndPopulation.md) §3; modifies `c` and `K`                                                                                                                                   | Eruptions, droughts, cold spells                       | Dense, low-storage populations                                   |

Crises are _emergent from state variables_; the crisis deck of each lens is the set of presentation hooks for them, not a random event table.

## 12. What the Player Manipulates, per Regime

The economy verbs are exactly the levers that the real decision locus could control; others stay hidden or automatic.

| Archetype                      | Direct economic levers                                                                                                           | What the player cannot control directly                |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------ |
| Band                           | Where to forage/camp, effort split between hunting/gathering/crafts, storage taboos, feast and gift timing, band size by fission | Individual choices; norms (can only be proposed)       |
| Chiefdom                       | Feasts, patronage of specialists, client tribute requests, storage                                                               | Prestige of rivals                                     |
| Tributary empire               | Tax quotas, corvée schedule, granary policy, standard weights and measures, canals/roads, monopolies, relief                     | Real harvests; official corruption; local reports      |
| Feudal                         | Grants of land and rights, dues schedule (negotiated), taxation by aid with consent, markets and fair charters                   | Vassal behavior; castle finance                        |
| Mercantile absolutism          | Monopoly charters, tariffs, bullion export bans, loans, tax farms                                                                | Merchant behavior; foreign prices                      |
| Liberal capitalism             | Tax rates, tariffs, public investment, regulation, interest-rate via institution (if central bank is delegated, only influence)  | Prices, employment, bank decisions                     |
| CME/social democracy           | Bargaining frameworks, social insurance, vocational training, fiscal policy                                                      | Wages (negotiated), exchange rate (if pegged by union) |
| Developmental state            | Credit guidance, export targets, protection, state banks                                                                         | Firm decisions; conglomerate lobbying                  |
| Central planning               | Plan targets, priorities, administered prices, investment shares, enterprise directors                                           | True capacities (only reports); second economy         |
| Cybernetic planning (future)   | Objective functions and constraints of the planning model; data governance                                                       | Model errors; citizen reactions                        |
| Post-scarcity commons (future) | Commons rules, token quotas for scarce resources, automation governance                                                          | Preferences of citizens                                |

## 13. Economic Information per InfoMode

The player sees an _estimate_: `observed = true · (1 + b + ε)`, `ε ~ N(0, σ²)`, with lag `Δ`. `σ`, `b`, `Δ` depend on the regime's information apparatus, era and distance; the UI shows the confidence band and the source. Exact world statistics before statistical agencies are never displayed.

| Era / regime                     | Source of numbers                                                     | Typical σ, lag                           | UI form                                        |
| -------------------------------- | --------------------------------------------------------------------- | ---------------------------------------- | ---------------------------------------------- |
| Band                             | Direct observation of the camp and nearby ground                      | Qualitative; no numbers                  | Hunger, mood, game abundance (icons, words)    |
| Chiefdom                         | Storehouse counts, tribute tallies by trusted lieutenants             | Coarse counts; seasonal lag              | Tallies, named supporters                      |
| Tributary (before census)        | Reports from governors, granary reports                               | ±30 %, lag 1 season to 1 year; biased up | Report cards; "reported vs. audited" marks     |
| Tributary (with census/cadaster) | Periodic population and land registers (e.g. Han and Song households) | ±10–20 %, lag years to decades           | Registers with age of data                     |
| Feudal                           | Manorial surveys (Domesday-type), rolls of dues                       | Local accuracy, no aggregate             | Per-manor ledgers; no national total           |
| Mercantile                       | Customs ledgers, price currents, bullion accounts                     | Port data good, interior poor            | Price sheets, trade balance estimates          |
| Liberal capitalism (industrial)  | National statistics, markets; revisions                               | ±3–10 %, lag months; prices near exact   | Dashboards with revision flags                 |
| Central planning                 | Enterprise reports through hierarchy; ratchet bias                    | ±10–40 %, upward-biased, lag quarters    | Plan-fulfillment tables; audit tools (costly)  |
| Cybernetic (future)              | Real-time sensor data, model estimates                                | Low σ, model-error risk                  | Live flows with model-confidence, drift alerts |

Every number has a **"why?" trace**: clicking shows inputs, who reported, their incentives and the correction the advisor suggests (see [UserInterface.md](./UserInterface.md)). Reducing noise is itself a decision (build a census, raise audit capacity, delegate).

## 14. Performance and Aggregation Strategy

- **Scale of the problem.** ~8,000 provinces × ~12 families (6–40 goods when expanded) × 5–30 strata gives on the order of 10^6 state cells. The core tick is `O(R·G)` for allocation and `O(R·S)` for pops, with a few sparse graph operations for trade.
- **LOD by relevance.** Regions are scored by distance (in channels) to any human player and by current crisis; far regions run L0/L1 aggregates with annual updates; focus regions run L2 at the era's finest tick. Conserving totals at the boundary prevents drift.
- **Slow/fast variables.** Demography, institutions and class power update monthly–yearly; prices and stocks update per era tick only for markets in focus; plan balances update per plan cycle.
- **Layout.** Structure-of-arrays storage per region, integer ids for goods, parallel over regions; solver order in §5.4 makes regions independent except through trade edges, which are processed in a deterministic serial pass (for multiplayer determinism, see [Multiplayer.md](./Multiplayer.md)).
- **Budget (to be validated by profiling).** The full-world tick of a mid-era world should fit in a few milliseconds on a desktop CPU; the headless balancing example in the prototype (`headless_run`) is used for regression checking.

## 15. Realism vs. Abstraction

| Abstraction                                    | Why                                                                                            |
| ---------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| Pops as strata, individuals only as characters | Cost and legibility; heterogeneity preserved by `(μ, σ)` wealth and class keys                 |
| ~250 goods, family-level solvers               | UI and compute; strategic goods split out on demand                                            |
| Three solvers with a blend formula             | Polanyi's modes are idealizations; the blend and local enforceability express real mixtures    |
| Sector aptitudes `u_{k,g}` as numbers          | Parameters chosen from ethnographic/historical patterns; should be sensitivity-tested          |
| One money-stock accounting identity            | Real monetary systems are messier; instrument-specific failure modes carry most of the realism |
| Elasticities, `κ`, `N_c`, etc.                 | Calibration targets are _bands_; parameters will be fitted by pattern-oriented comparison      |
| Labor regimes by factors `ε`, supervision cost | Compresses wide historical variation; unfree labor deliberately has no optimal mechanic        |

## 16. Proposed Changes to Existing Docs

- [CoreSimulation.md](./CoreSimulation.md) §1: replace the three-line economy summary with a link to this document, and add the **Good Family / Good / Variant** tiers to the shared world model entities.
- [RegimeSystem.md](./RegimeSystem.md): add `i_fiscal` and `i_legal` (or document that `i` is their composite) and the class-power inputs in §9 as the formal drivers of regime drift.
- [InterRegimeExchange.md](./InterRegimeExchange.md): refer to the hard-currency reserve `H` (§6) as the parameter that gates "Market trade in currency", and to the dual-track formula in §5.4 for SEZ and clearing agreements.
- `Crates/HistSimCore` (`goods.rs`): later replace the three-variant `Good` enum with data-driven families and goods.

## 17. Open Questions

- How many goods in the data set are enough to support domestication stories without making the lists unwieldy? (Playtest and UI review.)
- Is the interface-friction term `ι` sufficient for dual-track outcomes, or do those need explicit per-good quota objects?
- How strongly should energy be a hard constraint in the organic economy (land-limited) versus a price?
