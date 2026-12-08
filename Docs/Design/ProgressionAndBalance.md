# Progression, Goals and Balance

> Design draft v0.2. Japanese version: [ProgressionAndBalance.ja.md](./ProgressionAndBalance.ja.md). Overview: [Overview.md](./Overview.md)

## 1. Purpose and Principles

[Overview.md](./Overview.md) §7 chose **sandbox Ambitions + the Era Ledger** (option A + C) over explicit victory conditions. This document specifies that choice: what a player is trying to do, how a polity's life is judged, what happens when it ends, how difficulty is set, and how the simulation is balanced under the owner's priority order (**realism > immersion > plausibility > entertainment/balance**).

Five principles follow from that order.

| #   | Principle                                    | Consequence                                                                                                                                                                                                                     |
| --- | -------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| G1  | **Goals are real quantities**                | Every goal is a measurable state of the simulated world (a granary stock, a death rate, a Gini coefficient), never an abstract score.                                                                                           |
| G2  | **Goals are the regime's own**               | Ambitions come from the Governance Lens's success metrics and from what the polity's power holders actually demand (P1).                                                                                                        |
| G3  | **No single winner, no single scale**        | The Era Ledger is a profile, not a score. Comparing a band with a planned economy on one number would reintroduce the ladder of history (P3).                                                                                   |
| G4  | **Balance is calibration, not equalization** | The simulation is tuned to reproduce historical baselines; regimes are allowed to be unequal where history says they were (P6, [RegimeSystem.md](./RegimeSystem.md) §9).                                                        |
| G5  | **Frustration is treated with legibility**   | Failure must be explainable and, where the lens's information allows, foreseeable. We never soften outcomes with hidden rubber-banding ([ArtificialIntelligence.md](./ArtificialIntelligence.md) forbids AI bonuses; see §6.4). |

## 2. Goal Architecture

Four layers, from hardest to softest.

```mermaid
flowchart TB
  C["Continuity floor<br/>(the polity still exists / has a successor)"] --> A["Ambitions<br/>(regime-specific, optional, commitments to supporters)"]
  A --> L["Era Ledger<br/>(own yardstick + common indicators, at era boundaries)"]
  L --> H["Chronicle and Legacy<br/>(what remains after the player leaves)"]
```

| Layer              | Question                                      | Forced?                   | Failure means                                        |
| ------------------ | --------------------------------------------- | ------------------------- | ---------------------------------------------------- |
| Continuity floor   | Do you still exist as a decision locus?       | Yes (physical)            | Game-over procedure (§5)                             |
| Ambitions          | What did you promise your supporters?         | No, but expected          | Loss of agency currency / legitimacy; no "game over" |
| Era Ledger         | How did your people fare, by whose yardstick? | Automatic                 | Nothing is lost; a record is written                 |
| Chronicle / Legacy | What did you leave behind in the long run?    | Automatic (after the end) | Nothing; this is the epilogue                        |

**Alternatives for the overall goal model** (extends Overview §7):

| Option | Description                                                           | Realism | Immersion                 | Verdict                                                                          |
| ------ | --------------------------------------------------------------------- | ------- | ------------------------- | -------------------------------------------------------------------------------- |
| A      | Victory conditions (domination, score)                                | Low     | Low (no ruler "wins")     | Only as optional multiplayer scenario rules ([Multiplayer.md](./Multiplayer.md)) |
| B      | Pure sandbox, no goals                                                | High    | Medium (aimless)          | Rejected: weak sense of direction; poor onboarding                               |
| C      | **Ambitions (commitments) + Era Ledger (profile) + continuity floor** | High    | High (rulers had agendas) | **Recommended**                                                                  |

**Recommendation: C.** Real rulers had agendas, but those agendas were constrained by coalitions and judged in retrospect by others. Ambitions model the former; the Ledger models the latter. Self-concordant goals (those that match the actor's values) sustain motivation better than externally imposed ones (Sheldon & Elliot, 1999), and goals that are specific and moderately hard improve performance (Locke & Latham, 2002) — hence Ambitions are specific, measurable, and drawn from the player's own lens rather than from a global list.

## 3. Ambitions

### 3.1 Definition

An **Ambition** is a _public commitment_ of the decision locus to a measurable target over a horizon, held on behalf of a supporting coalition. It is a political object first, a "quest" second.

| Field               | Content                                                                                                                                           |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| `holder`            | Who expects it: the band, the court, the great vassals, the electorate, the party congress, the assembly. Derived from the lens's power holders.  |
| `quantity`          | One or more simulation state variables, defined as in §4.2 where applicable.                                                                      |
| `observed_by`       | The in-world estimator through which progress is _seen_ (census, chronicler, enterprise reports, price index). Progress bars use observed values. |
| `target`, `horizon` | Threshold and deadline (e.g., "granary reserve ≥ 3 years of consumption within 20 years").                                                        |
| `cost_of_pursuit`   | The real opportunity cost: resources, attention (agency currency), contamination risk, legitimacy. Shown before adoption.                         |
| `stake`             | What the holder does on success or failure (§3.4).                                                                                                |
| `grounding`         | Historical analogue shown in the Codex (e.g., "state granary policy; compare Ever-Normal Granaries").                                             |

### 3.2 Sources of Ambitions

1. **Lens catalog**: each archetype ships a list of typical ambitions (§3.3), tied to its success metrics.
2. **Coalition demands**: when a power holder's satisfaction falls (e.g., vassals unhappy over succession), the simulation _proposes_ an ambition ("the great vassals expect an oath for your heir"). Ignoring it has the real consequence the holder would impose.
3. **Situational**: threats and opportunities generate ambitions (a rising neighbor → "secure a buffer"; a famine → "restore reserves").
4. **Player-authored**: the player may declare any measurable target from the Ledger indicators (§4). The coalition's reaction depends on whether it shares that value; this is where autonomy (Ryan et al., 2006) is expressed without breaking realism.

### 3.3 Catalog by archetype (examples)

| Archetype             | Example Ambitions (real quantity)                                                                                                                                                       | Typical trade-off                                       |
| --------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------- |
| Band egalitarianism   | Survive N consecutive bad winters at the current band size; keep the cultural repertoire intact across 10 generations; maintain a mating network of ≥ 4 neighboring bands (Wobst, 1974) | Mobility vs. storage; alliance obligations vs. autonomy |
| Chiefdom / Big-man    | Host a feast of ≥ X guests; raise a monument within 15 years; hold prestige-good flows from two partners                                                                                | Competitive feasting overreach (leveling backlash)      |
| Tributary empire      | Hold a reserve of ≥ 3 years' consumption; complete a cadastre of ≥ 80% of provinces; dynastic continuity for 200 years                                                                  | Extraction vs. peasant flight; legibility costs         |
| Nomadic confederation | Keep tribute from a sedentary neighbor through two successions                                                                                                                          | Raiding vs. predictable tribute (Turchin et al., 2013)  |
| Feudal polity         | Obtain oaths of the great vassals for the heir; charter ≥ N towns while keeping vassal loyalty above a threshold                                                                        | Income now vs. merchant power later                     |
| Liberal capitalism    | Unemployment below X% for a full electoral cycle; debt-to-GDP below Y; avoid a banking crisis during a boom                                                                             | Growth vs. inequality and stability (Minsky, 1986)      |
| Central planning      | Fulfill the plan for priority sectors **as audited, not as reported**; reach Z% electrification; raise statistical coverage                                                             | Mobilization vs. information distortion (Kornai, 1980)  |
| Developmental state   | Close X% of the GDP-per-capita gap to the leader; raise export share of target industries                                                                                               | Capture by conglomerates (Johnson, 1982)                |
| Post-scarcity commons | A constitution that survives two generations of steward drift; keep commons depletion below a limit                                                                                     | Free-riding vs. enforcement (Ostrom, 1990)              |

### 3.4 Lifecycle and consequences

```mermaid
stateDiagram-v2
  [*] --> Proposed
  Proposed --> Active: adopted (costs agency currency / attention)
  Proposed --> Declined: refused (holder reacts)
  Active --> Fulfilled: observed quantity reaches target
  Active --> Failed: horizon passes
  Active --> Abandoned: openly dropped
  Fulfilled --> Audited: Era Ledger compares observed vs true value
  Failed --> Audited
  Audited --> [*]
```

- **No free rewards.** A fulfilled Ambition produces no bonus. Its benefits are by-products of the real activity (a built granary, an oath network) plus the reduced legitimacy tension of having kept a promise. A failed one costs agency currency and may trigger the holder's reaction (vassal grumbling, election loss, cadre purge).
- **Observed vs. true.** Progress is shown from the _observed_ estimate. Under central planning an Ambition can read "fulfilled" in enterprise reports and be revealed as partly fictitious at the Ledger audit ("Potemkin fulfillment"); under a tributary census the target may be reached on paper. This is intentional and ties directly to InfoMode ([RegimeSystem.md](./RegimeSystem.md) §4).
- **Conflicts are normal.** Ambitions held by different holders can be mutually incompatible; the UI shows the conflict graph (selectorate logic, Bueno de Mesquita et al., 2003).
- **Scaled to position.** A beleaguered polity is offered attainable Ambitions (preserve institutions, language, a diaspora network) whose success shows up in the Legacy layer (§5.4).

## 4. The Era Ledger

### 4.1 Structure

Triggered at each **polity-local era boundary** ([EraProgression.md](./EraProgression.md) §1; boundaries are soft) and always at the end of the player's polity. Five panels.

| Panel | Content                                                                                                                                           | Uses information from                             |
| ----- | ------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------- |
| A     | **Own yardstick**: the lens's success metrics over the era (§4.3)                                                                                 | The regime's in-world estimators                  |
| B     | **Common welfare indicators** (§4.2), each with: value, uncertainty band, peer distribution, and nearest historical analogue                      | In-world estimators; peers from contemporaries    |
| C     | **Ambition outcomes**: observed vs. audited, with consequences                                                                                    | Both                                              |
| D     | **Chronicler's account**: the top causal factors of the era, aggregated from the "Why?" traces ([EventsAndNarrative.md](./EventsAndNarrative.md)) | Simulation ground truth, worded in-voice          |
| E     | **Hindsight appendix**: true values and reconstruction error, unlocked after the era closes (like later historians' reconstructions)              | Simulation ground truth (explicitly out-of-world) |

Panel E resolves a tension between realism and plausibility. During play the player sees only what a ruler could know; after the era, the game shows what _really_ happened (as modern historians reconstruct it from archives, Maddison-style), so that surprising outcomes become understandable and the player learns where the lens misled them.

### 4.2 Common welfare indicators (real-data-like definitions)

All indicators are computed per polity from the Pop layer ([MapAndPopulation.md](./MapAndPopulation.md), [Economy.md](./Economy.md)). Each is defined like its real-world counterpart so that outputs can be compared with historical data.

| Indicator                           | Definition in the simulation                                                                                                                                                                                                                                 | Real-world analogue / sources                                                                               | Earliest in-world estimator                                                                                               |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| Life expectancy                     | Period life table from age-specific mortality: `e0 = Σ L_x / ℓ_0`; also `e15`, and child mortality `5q0`                                                                                                                                                     | Model life tables (Coale & Demeny, 1966); Riley (2005); Gurven & Kaplan (2007) for foragers                 | Oral memory of dead kin (band); bills of mortality and life tables (Graunt, 1662; Halley, 1693); vital registration       |
| Nutrition                           | Per-capita available energy / requirement; **prevalence of undernourishment** = share of pops whose intake (log-normal around the mean, with coefficient of variation from inequality) falls below the minimum requirement; mean adult stature as an outcome | FAO-style undernourishment; Fogel (2004); Steckel (1995)                                                    | Visible hunger, stature, harvest reports; ration records; surveys                                                         |
| Material living standard            | **Welfare ratio** = income of a typical unskilled household / cost of a subsistence basket; per-capita output in international-dollar terms                                                                                                                  | Allen (2001); Maddison (2001); Bolt & van Zanden (2020)                                                     | Grain prices and wages (chronicles); price indices; national accounts (Gregory King's estimates, 1690s; 20th-c. accounts) |
| Literacy                            | Share of adults (15+) able to read and write a short statement; pre-modern proxy: signature literacy; numeracy proxy: age heaping                                                                                                                            | UNESCO definition; Buringh & van Zanden (2009); A'Hearn et al. (2009)                                       | Counting scribes and schools; marriage-register signatures; census questions                                              |
| Violence                            | Violent deaths per 100,000 per year, split into interpersonal homicide, war (battle and civilian), state violence                                                                                                                                            | Eisner (2003); Lacina & Gleditsch (2005); contested foragers data: Bowles (2009) vs. Fry & Söderberg (2013) | Feuds remembered; casualty claims; court rolls; criminal statistics                                                       |
| Inequality                          | Gini of income (or house size/wealth where income is meaningless) and **extraction ratio** `E = G / G*`, where `G* = (α−1)/α` is the maximum feasible Gini for mean income `α` × subsistence                                                                 | Milanovic, Lindert & Williamson (2011); Kohler et al. (2017); Scheidel (2017); Atkinson (1970)              | Visible wealth contrasts; tax rolls; income tax data (late 19th c.); household surveys                                    |
| Unfreedom                           | Share of population in compulsory labor or bondage (slavery, serfdom, corvée beyond the customary share, forced labor). Reported as register data and consequences, never as an optimization knob (content policy)                                           | Historical registers; modern forced-labor statistics                                                        | Registers, manumission records, labor inspection                                                                          |
| Voice                               | Share of adults with a formal or customary say in collective decisions, plus society power `s` from the regime vector                                                                                                                                        | Boix, Miller & Rosato (2013); Coppedge et al. (2011)                                                        | Council attendance; franchise law; election turnout                                                                       |
| Ecological load                     | Population / regional carrying capacity; forest and soil condition; later, emissions per capita                                                                                                                                                              | HYDE land use (Klein Goldewijk et al., 2017); emissions inventories                                         | Observed erosion, shortages of wood, pollution complaints; later monitoring                                               |
| Population and knowledge repertoire | Head count; size of the cultural/technical repertoire                                                                                                                                                                                                        | HYDE; McEvedy & Jones (1978); Henrich (2004)                                                                | Census; craft-lore inventories                                                                                            |

**Display rules.**

- **Numbers appear when the world could produce them.** Before a measuring institution exists, the Ledger shows qualitative wording and ranges ("many children die before their fifth winter"); the width of the band narrows with statistical capacity (Desrosières, 1998; Porter, 1995; Jerven, 2013 on how poor-quality statistics persist even today). The _hindsight appendix_ (panel E) shows the true values.
- **No composite score by default.** HDI-style indices embed value weights (Sen, 1999); a single number would let the player "optimize" a metric that history's actors would not have recognized.
- **Peer and analogue context.** Every indicator is shown against the distribution among contemporary polities and a nearest historical analogue ("comparable to England c. 1700") — never against a "target".

**Alternatives for the common-indicator presentation:**

| Option | Description                                                                                 | Pros                                                    | Cons                                                            |
| ------ | ------------------------------------------------------------------------------------------- | ------------------------------------------------------- | --------------------------------------------------------------- |
| A      | One composite index (HDI-like)                                                              | Simple; sortable                                        | Hidden value weights; invites score-chasing; violates P3 and G3 |
| **B**  | Profile (radar/table) with peer percentile and historical analogue; optional player weights | Honest about value pluralism; supports many play styles | Harder to read at a glance                                      |
| C      | Dominance ordering only ("better on all indicators")                                        | No weights                                              | Almost never applicable; uninformative                          |

**Recommendation: B**, with an optional "my priorities" slider set that merely re-sorts the profile for the player's own reading, never feeding back into the simulation.

### 4.3 Own yardstick (Panel A)

| Archetype             | Yardstick (from the lens's success metrics)                                                 |
| --------------------- | ------------------------------------------------------------------------------------------- |
| Band                  | Survival; size within sustainable range; cultural repertoire; cohesion                      |
| Tributary empire      | Granary stability; territorial integrity; monuments; dynastic continuity                    |
| Feudal                | Dynastic prestige; loyalty network strength; demesne income                                 |
| Liberal capitalism    | Growth; employment; approval; financial stability; profitability (for the capitalist class) |
| Central planning      | Plan fulfillment (_audited_); heavy-industry and mission output; full employment; security  |
| Post-scarcity commons | Flourishing indices; cultural creation; exploration; resilience                             |

A polity that drifts between archetypes receives the Ledger of every archetype whose weight `w_k` exceeded a threshold during the era, which makes regime drift visible (P3).

## 5. Game-over Conditions and Continuity

### 5.1 What can end the player's polity

| Event                        | Detection rule                                                                                                                            | Realistic precedent                                                      |
| ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| **Extinction**               | Population below a minimum viable size, or all pops assimilated/dead, with no dependent pops                                              | Collapse of isolated populations (Henrich, 2004); demographic extinction |
| **Absorption**               | Loss of sovereignty over law and external relations (annexation, voluntary union); vassalage is **not** absorption                        | Conquest; dynastic union; the Sea Peoples-era collapses (Cline, 2014)    |
| **Fragmentation**            | The polity splits into several successors, none controlling the decision locus                                                            | Collapse of ancient states (Tainter, 1988; Yoffee & Cowgill, 1988)       |
| **Dispersal into non-state** | Infrastructural power falls below the threshold at which the polity is more than an administration; pops leave for hills, seas or steppes | Escape from states (Scott, 2009)                                         |
| **Decapitation / overthrow** | The decision locus is removed but the polity continues (coup, revolution, deposition)                                                     | Revolutions ([RegimeSystem.md](./RegimeSystem.md) §7) — the player stays |
| **End of the world**         | All human polities extinct (or the scenario's own terminal condition)                                                                     | —                                                                        |

Only the first four can end the player's current polity; the fifth keeps the player (per RegimeSystem §7).

### 5.2 What happens to the player — options

| Option | Description                                                                                          | Realism         | Immersion                        | Verdict                     |
| ------ | ---------------------------------------------------------------------------------------------------- | --------------- | -------------------------------- | --------------------------- |
| A      | Hard game over; reload                                                                               | High (no magic) | Low (cliff)                      | Only for "strict chronicle" |
| B      | Automatically become the largest successor                                                           | Medium          | Medium                           | Rejected: arbitrary         |
| **C**  | **Continuity choice**: pick among candidate successors ranked by continuity; or end with an Epilogue | High            | High (a people outlives a state) | **Recommended**             |

### 5.3 The continuity rule (Option C)

When the player's polity ends, the game collects candidate **successors**: polities (including newly formed remnants, and non-state bands) that inherit part of the old one. Each receives a continuity score

`C_j = w_p·P_j + w_i·I_j + w_c·K_j + w_l·L_j + w_m·M_j`

with `P` the share of the core population, `I` institutional continuity (inherited law clauses, capital, offices), `K` cultural and linguistic overlap, `L` legitimacy claims (dynastic/ideological), `M` the share of material assets. Initial weights (tuning parameters, §8): `0.35 / 0.25 / 0.20 / 0.10 / 0.10`; threshold `C_min = 0.30`.

- Candidates with `C_j ≥ C_min` are offered, listed with a plain-language rationale ("your people, under a different house"). The player may also choose to end the game.
- The new decision locus keeps the **inherited agency currency only partly**; the regime may differ, so a lens switch happens with the standard mitigations (dual power, progressive verb disclosure, advisor; [Overview.md](./Overview.md) §8).
- Dispersal into non-state yields a **band-lens successor**: the player continues as the people who left. This realizes P3 (no regime is a dead end) and gives a distinctive late-game experience.
- If no candidate passes the threshold, the **Epilogue** begins.

### 5.4 Epilogue: Chronicle and Legacy run

After the end, the simulation fast-forwards a fixed horizon (default 200 in-game years, coarse LOD, AI-only) and the **Legacy panel** reports what persisted: descendant population share, inherited institutions and legal ideas, spread of technologies, languages and religious traditions, place names and monuments. This is the _longue durée_ of the game's title: what a polity leaves behind is usually larger than what it achieved. It also gives weak or doomed positions a reachable form of success (§6.2).

In multiplayer the rule is replaced by the scenario's own elimination policy ([Multiplayer.md](./Multiplayer.md)).

## 6. Difficulty

### 6.1 Principle

No AI bonuses, no hidden handicaps. Difficulty is a property of the **starting position** and of how much **assistance** the player chooses.

| Option | Description                                            | Realism | Verdict                                     |
| ------ | ------------------------------------------------------ | ------- | ------------------------------------------- |
| A      | AI resource/production bonuses by difficulty level     | Low     | Rejected: breaks causality and plausibility |
| B      | Player penalties                                       | Low     | Rejected for the same reason                |
| **C**  | **Realistic starting positions** + optional assistance | High    | **Recommended**                             |

### 6.2 Position Brief

Every scenario opens with a **Position Brief**, computed from the world state and phrased with the lens's own information (so it may contain errors). Dimensions are measured, not chosen:

| Dimension             | Measured as                                                                                                                |
| --------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| Relative capability   | Share of the regional capability sum (CINC-like composite of population, output, military; Singer, Bremer & Stuckey, 1972) |
| Threat exposure       | Capability of neighbors weighted by distance and logistics ([WarAndDiplomacy.md](./WarAndDiplomacy.md))                    |
| Buffer                | Defensible terrain, distance, storable reserves, retreat options (hills, steppes, seas)                                    |
| Structural fragility  | Legitimacy tension, phase of the secular cycle (Turchin & Nefedov, 2009), fiscal state                                     |
| Information advantage | Statistical capacity and spy networks relative to peers                                                                    |

The Brief labels the position qualitatively (**Ascendant / Contested / Peripheral / Beleaguered**) and explains the typical historical fate of comparable positions. A "historical outcome" spoiler is off by default.

**Unwinnable by realism, still playable.** A position such as a small isolated band meeting an expanding state may have a poor survival expectation. The Brief says so, and the Ambition catalog offers goals reachable in that position (Legacy-oriented: preserve a language or institutions, keep a diaspora network). Realism is preserved; frustration is reduced by clear expectations (§9).

### 6.3 Assistance (not power)

| Setting               | Effect                                                                                                                                                   | Does it change the world? |
| --------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------- |
| Counsel depth         | Amount of explanation by advisors ([UserInterface.md](./UserInterface.md)); never exceeds what in-world advisors could know                              | No                        |
| Auto-pause triggers   | Which events pause the game                                                                                                                              | No                        |
| Historical-event mode | From "free" to "guided" (scripted exogenous shocks follow the historical record: climate, plagues); see [EventsAndNarrative.md](./EventsAndNarrative.md) | Exogenous shocks only     |
| Seed and volatility   | World seed and the stochastic variance of exogenous shocks (within historically plausible ranges)                                                        | Yes, but transparent      |
| Strict chronicle      | No rewind; one autosave (§9.4)                                                                                                                           | No                        |

### 6.4 AI parity

AI polities play by the same rules, with the same information limits ([ArtificialIntelligence.md](./ArtificialIntelligence.md)). AI aggression and planning horizon are regime-specific behavioral parameters calibrated to historical behavior, not difficulty dials.

## 7. Balancing Methodology (Realism First)

### 7.1 What "balance" means here

| Layer                           | Question                                                         | Method                                                                                        |
| ------------------------------- | ---------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| **Calibration** (realism)       | Does the engine reproduce historical stylized facts?             | Headless runs vs. datasets (§7.3)                                                             |
| **Validation** (realism)        | Does it reproduce facts it was _not_ tuned on?                   | Held-out datasets, windows, regions; expert review ([EvaluationPlan.md](./EvaluationPlan.md)) |
| **Asymmetry audit**             | Are inequalities between regimes the historically expected ones? | Regime × environment matrix (§7.4)                                                            |
| **Playability** (entertainment) | Is the result understandable and engaging?                       | Playtests; only by adjusting parameters whose reality is under-determined (§8)                |

The order matters: playability tuning is allowed only inside the envelope that calibration and validation leave open.

### 7.2 Pipeline

```mermaid
flowchart LR
  P["Parameter set θ<br/>(classes A–D, §8)"] --> S["Headless runs<br/>(AI-only, N seeds, example headless_run)"]
  S --> O["Output statistics<br/>(population, GDP, polity counts, welfare)"]
  O --> D["Compare with targets<br/>(HYDE, Maddison, Seshat, ...)"]
  D -->|pass| V["Validation on held-out data"]
  D -->|fail| T["Sensitivity analysis<br/>(Morris screening → Sobol indices)"]
  T --> C["Calibrate θ<br/>(Latin hypercube / Bayesian calibration)"]
  C --> P
  V --> R["Release candidate: record θ, seeds, commit"]
```

- **Pattern-oriented modeling** (Grimm et al., 2005): the model must reproduce several independent patterns at once, which constrains parameters more than any single fit. Combined with the _generative sufficiency_ criterion (Epstein, 1999) — if the model cannot grow the pattern from micro-rules, the micro-rules are wrong — and _history-friendly modeling_ (Malerba et al., 1999) — the model is tested on whether it can reproduce historical episodes qualitatively, then explored counterfactually.
- **Sensitivity before calibration**: screening with Morris (1991) elementary effects to find influential parameters; variance-based indices (Saltelli et al., 2008) on those; exploration with Latin hypercube sampling (McKay et al., 1979). Calibrate influential parameters with Bayesian calibration of an emulator (Kennedy & O'Hagan, 2001).
- **Seeds**: at least 200 seeds per configuration for distributional targets, reporting medians and 5–95% bands, not single runs. Fixed regression seeds are kept in CI ([Architecture.md](../Architecture.md)).
- **Empirical validation of agent-based models** has no single accepted standard; we follow the structured approach of Windrum, Fagiolo & Moneta (2007) (calibration, indirect validation against held-out patterns, and descriptive validation) and the verification and validation guidance of Sargent (2013).
- **Two run types.** _Replay_ runs apply the known exogenous shocks (volcanic winters, pandemics, sea-level curve) and compare trajectories; _free_ runs do not and compare distributions. A model that matches replay but not free runs is overfitted to the script.

### 7.3 Calibration targets

Targets are **envelopes and distributions**, not points. All numeric targets below are _starting values from the literature and must be re-extracted from the datasets when the harness is built_ (marked "verify").

| Dataset                                                        | Quantity                                                                                                                                                                                                       | Target (initial)                                                                                                                                                                  | Notes                                                                                                                                                                                           |
| -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **HYDE 3.2** (Klein Goldewijk et al., 2017)                    | World and regional population at benchmark dates; urban/cropland share                                                                                                                                         | World ≈ 4.4 M at 10,000 BCE (lower–upper range < 0.01–8.9 M in the HYDE 3.2 paper); later benchmarks within HYDE's own low–high scenarios                                         | HYDE publishes low/high; require the run's median to lie inside the band at ≥ 90% of benchmark dates. Cross-check against McEvedy & Jones (1978)                                                |
| **HYDE 3.2**                                                   | Regional growth rates by millennium                                                                                                                                                                            | Long-run Malthusian growth ≈ 0.0x%/yr before 1500 (verify from series)                                                                                                            | The post-Malthusian takeoff must emerge from Galor & Weil (2000)-type dynamics, not be scripted                                                                                                 |
| **Maddison Project** (Maddison, 2001; Bolt & van Zanden, 2020) | World GDP per capita growth by period                                                                                                                                                                          | Approximately 0.05%/yr (1500–1820), ≈ 0.5% (1820–1870), ≈ 1.3% (1870–1913), ≈ 0.9% (1913–1950), ≈ 2.9% (1950–1973), ≈ 1.3% (1973–1998) (all _verify_ against the current release) | Compare **indices and growth rates**, not levels: the 2020 release uses 2011 international dollars, Maddison (2001) used 1990 dollars. Regional divergence (the "great divergence") must emerge |
| **Maddison Project**                                           | Distribution of national GDP per capita; share of leader                                                                                                                                                       | Spread (e.g., ratio of 90th to 10th percentile) in 1820 ≈ 3–4×; ≫ 10× by 1950 (verify)                                                                                            | Tests whether divergence follows from regimes + exchange rather than from scripted bonuses                                                                                                      |
| **Seshat** (Turchin et al., 2015; 2018)                        | Distribution of the social complexity PC1 and its nine components (population, territory, capital size, hierarchy levels, government, infrastructure, information systems, texts, money) over time and regions | Game polities' complexity scores, mapped from sim variables to the nine characteristics, match Seshat's distribution (PC1 explains ≈ 77% of variance in the 2018 sample; verify)  | Seshat is a **sample of regions**, not a census; use it for shape, not counts                                                                                                                   |
| **Taagepera, Turchin**                                         | Empire size and duration distributions; peak territories                                                                                                                                                       | Heavy-tailed size distribution; peak areas up to a few million km² for pre-industrial empires; typical durations of centuries (Taagepera, 1997; Turchin, 2009; verify)            | Per-archetype collapse hazards should match (§7.4)                                                                                                                                              |
| **Tilly (1990); Gleditsch & Ward (1999)**                      | Number of independent political units in Europe and in the world                                                                                                                                               | Europe ≈ 500 around 1500 → ≈ 25 by 1900 (Tilly; approximate, verify); world system membership from 1816 (Gleditsch & Ward)                                                        | Polity count is an _emergent_ statistic from war and diplomacy                                                                                                                                  |
| **Turchin & Nefedov (2009)**                                   | Secular-cycle period and amplitude                                                                                                                                                                             | Cycles of ≈ 200–300 years in agrarian states, with intercycle phases (verify)                                                                                                     | Check with PSI-like indicators (Goldstone, 1991)                                                                                                                                                |
| **Riley (2005); Gurven & Kaplan (2007)**                       | Life expectancy                                                                                                                                                                                                | Foragers e0 roughly 20–40 years (high child mortality); world e0 high 20s–low 30s around 1800; ≈ 45–50 by 1950 (verify)                                                           | Child mortality and e15 targeted separately                                                                                                                                                     |
| **Eisner (2003); Lacina & Gleditsch (2005)**                   | Homicide and battle-death rates                                                                                                                                                                                | Medieval European homicide on the order of tens per 100,000, falling an order of magnitude or more by the 20th century (verify)                                                   | Forager violence ranges are contested (Bowles, 2009 vs. Fry & Söderberg, 2013): calibrate to the _union_ of ranges and report both                                                              |
| **Reba, Reitsma & Seto (2016)**                                | City size distribution                                                                                                                                                                                         | Rank–size regularities; largest city per era                                                                                                                                      | Checks the Pop aggregation                                                                                                                                                                      |
| **Boix, Miller & Rosato (2013)**                               | Share of democracies/regime types from 1800                                                                                                                                                                    | Frequencies of regime types over time                                                                                                                                             | Regime classification (RegimeSystem §3) mapped to their coding                                                                                                                                  |

**Uncertainty in the targets.** Historical datasets disagree and are model-based themselves (HYDE low/high; Maddison revisions). Therefore: (1) targets carry bands; (2) when datasets conflict, calibrate to the union and show both in the Codex; (3) fit errors are reported with sensitivity to the choice of dataset.

### 7.4 Acceptable asymmetry

| Principle                                     | Test                                                                                                                                                                                                                                                                 |
| --------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Situational fitness**                       | For each regime × environment cell (frontier innovation, catch-up industrialization, low-density foraging, large public works, ...) compute outcome metrics; the _ordering_ must match the literature (RegimeSystem §9), but magnitudes are free within the evidence |
| **Pathologies must bite**                     | Each archetype's crisis deck (RegimeSystem §5) must fire at the historically expected frequency (e.g., secular-cycle collapses in tributary states; shortage episodes in planning)                                                                                   |
| **No unexplained dominance**                  | If one regime dominates every environment, investigate: either a modeling error (fix) or a historical fact (document in the Codex). Never "nerf" by an arbitrary multiplier                                                                                          |
| **Survival hazards match the record**         | Per-archetype hazard of absorption/fragmentation per century within Seshat/Taagepera ranges                                                                                                                                                                          |
| **Unwinnable is allowed, unexplained is not** | Positions with poor survival expectation are labeled in the Position Brief (§6.2) and have Legacy goals                                                                                                                                                              |

**Alternatives for balancing weight:**

| Option | Description                                                                                | Verdict                              |
| ------ | ------------------------------------------------------------------------------------------ | ------------------------------------ |
| A      | Equalize win rates across regimes                                                          | Rejected: contradicts P6 and realism |
| B      | Tune for fun, patch realism afterward                                                      | Rejected: owner's priority order     |
| **C**  | Calibrate/validate to history first; tune only under-determined parameters for playability | **Recommended**                      |

## 8. Tuning Parameters

Parameters are classified by **provenance**; the class decides who may change them and on what evidence.

| Class | Meaning                                                  | Who may change it, on what evidence                                                |
| ----- | -------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| **A** | Empirical constant (fixed to data)                       | Only on new data or corrected source                                               |
| **B** | Literature range (calibrated within the published range) | Calibration pipeline; document the range and source                                |
| **C** | Design abstraction (no direct empirical counterpart)     | Free, but must be reported in the Codex and in the Realism vs. abstraction section |
| **D** | UX / pacing only (no effect on world outcomes)           | Playtests                                                                          |

| Parameter (symbol)                               | Class | Initial range (placeholder, to be calibrated)             | Calibrated against / source             | Affects                            |
| ------------------------------------------------ | ----- | --------------------------------------------------------- | --------------------------------------- | ---------------------------------- |
| Mortality schedule level (Coale–Demeny level)    | A/B   | Levels spanning e0 ≈ 20–70                                | Riley (2005); Gurven & Kaplan (2007)    | Life expectancy, population growth |
| Fertility baseline `TFR`                         | B     | 4–7 pre-transition; endogenous decline                    | HYDE; demographic transition literature | Population curve                   |
| Carrying-capacity multipliers by land use        | B     | Per-biome, per-technology                                 | HYDE land use                           | Malthusian ceiling                 |
| Technology discovery scalar (Kremer coefficient) | B     | Growth rate ∝ pop; doubling horizons of 10²–10⁴ years     | Kremer (1993)                           | Takeoff timing                     |
| Diffusion leakage per protocol `λ_p`             | B/C   | See [InterRegimeExchange.md](./InterRegimeExchange.md) §4 | Historical diffusion cases              | Technology spread, contamination   |
| Contamination rate `κ`                           | C     | 0–0.05 per period                                         | Qualitative historical cases            | Regime drift                       |
| Legibility decay with distance                   | C     | Per-lens, per-communication-tech                          | Scott (1998); communication speeds      | Information noise                  |
| Report bias (planning)                           | B/C   | Under-reporting capacity 5–30%                            | Weitzman (1980); Kornai (1980)          | Planning outcomes                  |
| Secular-cycle elite overproduction rate          | B     | Produces ≈ 200–300-year cycles                            | Turchin & Nefedov (2009)                | Crisis timing                      |
| Enforcement cost of a clause                     | C     | Per clause                                                | [LegalCode.md](./LegalCode.md)          | De jure/de facto gap               |
| War attrition coefficients; supply radius        | B/C   | Per era and technology                                    | Lanchester (1916); van Creveld (1977)   | Warfare outcomes                   |
| Shock frequencies (climate, plague, eruptions)   | A/B   | From proxy records                                        | Paleoclimate and plague literature      | Exogenous crises                   |
| Continuity weights `w_p, w_i, w_c, w_l, w_m`     | C     | `0.35, 0.25, 0.20, 0.10, 0.10`; `C_min = 0.30`            | None (abstraction)                      | Successor offers (§5.3)            |
| Legacy horizon                                   | C     | 100–500 in-game years                                     | None                                    | Epilogue                           |
| AI risk aversion, planning horizon               | B/C   | Per archetype                                             | Historical behavior                     | AI conduct                         |
| Auto-pause thresholds; notification triage       | D     | —                                                         | Playtests                               | Pacing, frustration                |
| Advisor verbosity                                | D     | 3 levels                                                  | Playtests                               | Legibility                         |

## 9. Anti-Frustration Without Breaking Realism

### 9.1 Failure taxonomy and responses

| Failure type          | Example                     | Response (all legible, none soften the outcome)                                                                                 |
| --------------------- | --------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| Exogenous shock       | Volcanic winter, plague     | Shown as exogenous with its prior probability in era-appropriate wording; buffers (storage, alliances) are real, visible levers |
| Information failure   | Reports misled the decision | Hindsight appendix shows what the true state was and which estimator failed                                                     |
| Execution failure     | Overextended supply lines   | "Why?" trace lists the binding constraint (logistics, capacity, delay)                                                          |
| Structural / position | Beleaguered position        | Position Brief predicted it; Legacy goals provide success conditions                                                            |
| Self-inflicted        | Ignored an Ambition holder  | Trace highlights the decision, the earlier warning, and the alternative                                                         |

### 9.2 Legible causes

Every state change that costs the player something carries a **"Why?" trace**: a ranked list of causal factors with magnitudes, generated from the simulation's own contributions (not authored text), phrased in the lens's voice and linked to historical analogues ([EventsAndNarrative.md](./EventsAndNarrative.md), [UserInterface.md](./UserInterface.md)). This is the core mechanism for plausibility (納得性): players may disagree with the model, but they can inspect it. Explanations that are contrastive and selective are the ones people find satisfying (Lombrozo, 2006; Hilton, 1990; Miller, 2019), so traces name the few dominant causes and the closest counterfactual ("had the granary held two more years of grain, the revolt would not have started").

### 9.3 Early warnings

Warnings must arrive through the lens's information channels, with realistic lead time.

| Lens               | Warning surface (diegetic)                                                                      |
| ------------------ | ----------------------------------------------------------------------------------------------- |
| Band               | Gossip, restlessness, dreams reported at the fire, scouts' accounts                             |
| Tributary          | Governors' petitions, harvest reports, flight of tax households, omens interpreted by officials |
| Feudal             | Vassals' absence from court, tone of letters, the church's sermons                              |
| Liberal capitalism | Yield curves, credit spreads, polls, capital outflows                                           |
| Central planning   | Queue lengths, shortage reports, inspection findings, rising plan "corrections"                 |

**Rules.** (1) A warning's lead time is at least two decision cycles of the lens or the system's time constant, whichever is longer, _when the underlying process is slow_ (secular cycles, fiscal strain); sudden shocks have none. (2) Warnings carry honest uncertainty: false alarms occur at a rate that reflects the estimator's reliability. (3) **Points of no return** are flagged before they are crossed, because the sim can compute them (e.g., hazard of revolt above a threshold) and the lens's advisors can plausibly say "there is little time left". If a lens's information is too poor to foresee a process, the game does not invent a warning; it teaches through the hindsight appendix. This mirrors research on human mismanagement of complex dynamic systems: delays and feedbacks defeat intuition (Dörner, 1996; Sterman, 1994; Diehl & Sterman, 1995), so legibility is the fair countermeasure, not hidden help.

### 9.4 Save, rewind and branching

| Option | Description                                                                                         | Realism                                 | Frustration | Verdict                         |
| ------ | --------------------------------------------------------------------------------------------------- | --------------------------------------- | ----------- | ------------------------------- |
| A      | Ironman only (one autosave)                                                                         | High (no do-overs)                      | High        | Offered as **Strict chronicle** |
| B      | Unlimited reload with fresh randomness                                                              | Low (save-scumming rerolls chance)      | Low         | Rejected                        |
| **C**  | **Branching chronicle**: saves and rewinds allowed, but exogenous events are tied to the world seed | High (chance is fixed; choices are not) | Medium–low  | **Recommended default**         |

In C, exogenous shocks are keyed by `(world seed, event id, date)` rather than by position in a random stream, so reloading and replaying the same decisions yields the same shocks; only decisions (and their causal consequences) change the outcome. Branches are recorded (provenance) and shown in the Chronicle as "alternate histories"; they are never merged. Shared comparisons and multiplayer ignore rewound runs ([Multiplayer.md](./Multiplayer.md): no rewind). Juul (2013) argues that failure is central to a game's value when it is _meaningful_ and understandable; branching lets players explore counterfactuals, which grand-strategy players value (Apperley, 2018; Grufstedt, 2022).

### 9.5 Pacing support (no effect on the world)

Pause at any time; fast-forward stops on irreversible or ambiguous events; notification triage by relevance to the lens; Ambitions broken into reachable steps; a "what changed since I last looked" digest. Flow research suggests matching challenge to skill (Csikszentmihalyi, 1990), and dynamic difficulty adjustment is a well-known option (Hunicke, 2005), but we refuse the _world-altering_ forms of it (G5); skill is supported through information and pacing only.

## 10. Interactions with Other Documents

| Document                                                              | Interaction                                                   |
| --------------------------------------------------------------------- | ------------------------------------------------------------- |
| [RegimeSystem.md](./RegimeSystem.md)                                  | Yardsticks, power holders, lens switches on succession        |
| [CoreSimulation.md](./CoreSimulation.md) / [Economy.md](./Economy.md) | Indicator definitions, calibration targets                    |
| [MapAndPopulation.md](./MapAndPopulation.md)                          | Life tables, carrying capacity, HYDE alignment                |
| [ArtificialIntelligence.md](./ArtificialIntelligence.md)              | AI parity; behavior calibration                               |
| [EventsAndNarrative.md](./EventsAndNarrative.md)                      | "Why?" traces, exogenous shock schedule, Chronicler's account |
| [UserInterface.md](./UserInterface.md)                                | Ledger screens, warning surfaces                              |
| [EvaluationPlan.md](./EvaluationPlan.md)                              | Player studies, expert review                                 |
| [PresentationDirection.md](./PresentationDirection.md)                | Ledger and document styling                                   |

## 11. Realism vs. Abstraction

| Where we abstract                                  | Why                                                                                                                               |
| -------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| Ambitions as explicit objects                      | Real agendas are diffuse; making them measurable gives the player something to aim at (grounded in coalition demands, not points) |
| Continuity score weights                           | No theory gives exact weights; chosen as tunable abstraction (class C) and always shown with rationale                            |
| Legacy run at coarse LOD                           | Cost; the result is a statistical sketch, flagged as such                                                                         |
| Hindsight appendix                                 | Out-of-world information shown after the fact; it is how historians know what rulers did not                                      |
| Position Brief categories                          | Four qualitative labels summarize a multi-dimensional situation                                                                   |
| Calibration to datasets that are themselves models | Datasets (HYDE, Maddison) are reconstructions with large error; targets use bands                                                 |

## 12. Proposed Changes to Existing Docs

- [Overview.md](./Overview.md) §7: add the continuity floor and the Legacy layer to the goal model; §11: link to [EvaluationPlan.md](./EvaluationPlan.md).
- [RegimeSystem.md](./RegimeSystem.md) §5: add an "Ambitions" row to the lens (or fold it into _Success metrics_) so that every archetype ships a catalog.
- [CoreSimulation.md](./CoreSimulation.md): add the welfare indicators of §4.2 as first-class simulation outputs.
- [EraProgression.md](./EraProgression.md) §5: the Galactic Ledger should use the same panel structure (with the hindsight appendix).

## 13. Open Questions

1. Should Ambitions be allowed to be hidden from the player (as real factions' demands often were) or always visible? (Leaning: visible demands, hidden intensity.)
2. How strictly should "audited" values be withheld until the Ledger — would a costly in-world audit verb (inspections) be sufficient for planned-economy players?
3. Continuity weights: do player testers accept "the people, under a different house" as the same game, or does it feel like a loss? To be tested ([EvaluationPlan.md](./EvaluationPlan.md)).
4. How are Ledger indicators defined for alien civilizations (hidden axes)? See [SpaceAndXenology.md](./SpaceAndXenology.md).
