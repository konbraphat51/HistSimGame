# Archetype Catalog

> Design draft v0.2. Japanese version: [ArchetypeCatalog.ja.md](./ArchetypeCatalog.ja.md). Overview: [Overview.md](./Overview.md)

## 1. Purpose and How to Read

[RegimeSystem.md](./RegimeSystem.md) defines the regime vector, the Governance Lens (eight slots) and details six archetypes. This document is the **complete catalog**: 22 archetypes plus a template for alien regimes, each with all eight lens slots, a prototype vector, historical examples, era range, typical transitions and a literature-grounded strength/pathology pair. It also (a) reframes the "agency currency" as real, measurable quantities (§2), (b) extends the regime vector (§3), (c) compares verbs across archetypes (§6) and (d) draws the transition graph (§7).

Priority reminder (set by the owner): realism > immersion > plausibility > entertainment. Therefore every lens slot below is justified by a real process, every number the player sees is filtered by what a real decision-maker of that regime and era could know, and no archetype is balanced by flat modifiers. Related documents: [LegalCode.md](./LegalCode.md) (the "law procedure" slot in detail), [InterRegimeExchange.md](./InterRegimeExchange.md), [Economy.md](./Economy.md), [CultureAndReligion.md](./CultureAndReligion.md), [WarAndDiplomacy.md](./WarAndDiplomacy.md), [Technology.md](./Technology.md), [UserInterface.md](./UserInterface.md), [EventsAndNarrative.md](./EventsAndNarrative.md), [SpaceAndXenology.md](./SpaceAndXenology.md), [ArtificialIntelligence.md](./ArtificialIntelligence.md), [EraDetails.md](./EraDetails.md).

Conventions: the **player locus** is the decision-making locus of the polity (see [Overview.md](./Overview.md) §3); a **lens** is active when its archetype is the hysteretic top archetype; **secondary lenses** above a weight threshold lend verbs (RegimeSystem §3).

## 2. Reframing the Agency Currency as Real Quantities

### 2.1 The problem

"Consensus", "Mandate", "Favor", "Political capital", "Plan authority", "Trust" are evocative, but if each is an abstract scalar that is earned by arbitrary actions and spent on verbs, it is a mana bar with a historical costume. The owner's priority order asks that anything the player spends is a **measurable quantity that a real ruler also had to manage**, with a traceable cause for every change.

### 2.2 Options

| Option | Description                                                                                                                                       | Pros                                                                                                            | Cons                                                                                                    |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| A      | Keep one named abstract scalar per lens (as in the prototype)                                                                                     | Simple UI; strong flavor; easy AI                                                                               | Abstract; spending has no real counterpart; "why did my Mandate drop?" has no principled answer         |
| **B**  | **Five real stocks shared by all regimes**; each lens _names_ the stock that is its binding constraint and exposes the others as secondary gauges | Realistic and comparable across regimes; traceable; the same engine runs every lens; AI can use the same stocks | Needs careful measurement definitions; more numbers behind the HUD; flavor must come from naming and UI |
| C      | No currency at all: verbs are limited only by raw state (treasury, army, veto players)                                                            | Most realistic; nothing abstract                                                                                | Hard to read ("what limits me now?"); no single decision budget; weak identity per regime               |

**Recommendation: B, designed so that it degrades gracefully toward C.** The player can always open the "Constraint view" and see the raw state behind each stock (who supports, how many officials, what lenders think). The lens only decides which stock is _foregrounded and named_. This keeps P1 (the regime is the controller) because the stocks that bind differ by regime, while satisfying the realism priority because each stock is observable in the world.

### 2.3 The five stocks

| Stock                            | Symbol | Real-world meaning                                                                                                                                                 | Definition (per polity, per tick)                                                                                                                                                                                                     | Literature                                                             |
| -------------------------------- | ------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| **Coalition support**            | `S_c`  | The weighted share of the _winning coalition_ (those whose support the ruler needs to remain in office) that currently backs the ruler                             | `S_c = Σ_g w_g · σ(β·(U_g(ruler) − U_g(best alternative)))`, `w_g` = group's weight in the selectorate-weighted coalition (power × necessity); `U_g` is computed from the group's own interests                                       | Bueno de Mesquita et al. (2003); Svolik (2012); Boehm (1999) for bands |
| **Administrative attention**     | `S_a`  | Decision-hours and reliable agents that can actually be devoted to a task, bounded by span of control and communication delay                                      | `S_a = Σ_o h_o · q_o · exp(−λ·d_o)`; `h_o` hours of official/ruler _o_, `q_o` competence and honesty, `d_o` communication delay to the center, `λ` rises with poor writing/roads/telegraph; each verb consumes attention per province | Simon (1947); Jones (2001); Scott (1998)                               |
| **Credible commitment**          | `S_k`  | The stock of trust that the polity will keep promises (to lenders, vassals, partners, investors, citizens) — the ability to bind oneself                           | `S_k(t) = Σ_s ρ^(t−s) · (kept_s − broken_s) · stake_s`; observable as the interest spread on sovereign debt, vassals' willingness to swear oaths, partners' willingness to open channels                                              | North & Weingast (1989); Weingast (1997); Greif (2006)                 |
| **Fiscal and material capacity** | `S_f`  | Storable resources the polity can commit without asking anyone: grain, specie, revenue, reserves, borrowing capacity, compute and energy budgets in the far future | Stock-flow accounts in the economy ([Economy.md](./Economy.md)); `S_f = reserves + borrowing_limit(S_k)`                                                                                                                              | Besley & Persson (2011); Brewer (1989); Tilly (1990)                   |
| **Quasi-voluntary compliance**   | `S_l`  | The share of the population that complies with rules without being coerced each time; it is _legitimacy as behavior_, which lowers enforcement cost                | `S_l = share(complying) ` where `compliance = σ(γ_1·fairness + γ_2·trust − γ_3·cost_of_compliance)`; coercive capacity is a separate, costly substitute (`S_f` and `S_a` spent on enforcement)                                        | Levi (1988); Weber (1922); Kuran (1995) for hidden dissent             |

All five exist in every polity; only their _dominant_ role differs. The coupling is real: borrowing capacity depends on `S_k`; enforcement cost depends on `S_l`; attention is spent to keep `S_c`; and so on.

### 2.4 Verb cost and the binding stock

Each verb _v_ has a cost vector `c_v = (c_c, c_a, c_k, c_f, c_l)` scaled by the size of the action. A verb is feasible when `S_j ≥ c_{v,j}` for all _j_, **and** consuming `c_v` does not push any stock below its _survival threshold_ `θ_j` (e.g. `S_c` below the coalition threshold means removal). The stock with the highest **shadow price** (how much more the player could do per extra unit) is the _binding stock_; the lens uses its name as the primary agency currency. Stocks are replenished only through the world, never through free regeneration:

| Stock | Increases when ...                                                                                                                           | Decreases when ...                                                                                                                                          |
| ----- | -------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `S_c` | Policies raise utility of coalition members; side payments (offices, rents, land, favors) are paid; victories; shared threats                | Policies hurt members; rivals offer better terms; defeat; the ruler's share of spoils exceeds the "fair" share (leveling in bands); death of key supporters |
| `S_a` | Officials are trained and trusted; writing, roads, couriers, telegraph, computing shorten `d_o`; delegation within safe limits               | Corruption and capture (`q_o` down); expansion of territory (more provinces per official); delay; crises that eat attention                                 |
| `S_k` | Promises are kept even when costly (paying debts, honoring charters, respecting court rulings); independent institutions that bind the ruler | Default, debasement, arbitrary confiscation, reneging on oaths; _but_ binding oneself also costs flexibility                                                |
| `S_f` | Production, taxes, tribute, rents, conquest, borrowing (limited by `S_k`)                                                                    | Spending, war, harvest failure, price shocks, leakage and graft                                                                                             |
| `S_l` | Perceived fairness, performance (harvests, security, growth), shared identity and ritual                                                     | Visible unfairness, de jure/de facto gap ([LegalCode.md](./LegalCode.md) §6), defeat, elite defection                                                       |

Example (tributary empire, tick = 1 year): decreeing a canal corvée costs `c_a` (survey + overseer attention in 6 provinces), `c_f` (grain to feed laborers) and `c_l` (extra corvée lowers compliance in labor-supplying provinces by `Δ S_l ≈ −0.04` per 10% of adult males levied for a season). The empire's binding stock is `S_a` in good years and `S_f` after a bad harvest. The UI says "Mandate" for the composite of `S_l` and harvest performance, but clicking it shows these stocks and which provinces cost what.

### 2.5 Mapping table

| Archetype (lens name)              | Currency shown as                       | Binding stock(s)    | Observable proxy on the UI                                        |
| ---------------------------------- | --------------------------------------- | ------------------- | ----------------------------------------------------------------- |
| Band egalitarianism                | Consensus                               | `S_c`               | Share of adults who would follow the proposal ("who is willing")  |
| Chiefdom / big-man                 | Prestige                                | `S_c`, `S_k`        | Outstanding gift-debts owed to the chief; size of the retinue     |
| Nomadic confederation              | Following                               | `S_c`, `S_f`        | Mounted warriors under clan leaders; herd and booty stock         |
| Early / archaic state              | Sacral authority                        | `S_l`, `S_f`        | Temple storehouse levels; share of elites attending state rites   |
| Tributary empire                   | Mandate                                 | `S_l`, `S_a`, `S_f` | Harvest-linked unrest; officials per province; grain reserves     |
| City-state republic                | Assembly votes                          | `S_c`               | Projected vote tallies by faction                                 |
| Theocracy                          | Sanctity                                | `S_c`, `S_l`        | Clergy loyalty; tithe payment rate; doctrinal unity               |
| Feudal polity                      | Favor                                   | `S_c`, `S_k`        | Obligations ledger; loyal levy strength                           |
| Mercantile absolutism              | Royal credit                            | `S_k`, `S_f`        | Loan spread; treasury; venal-office revenue                       |
| Colonial company-state             | Shareholder confidence                  | `S_k`, `S_f`, `S_a` | Dividend and share price; delay-adjusted governor reliability     |
| Liberal market capitalism          | Political capital + fiscal space        | `S_c`, `S_f`        | Approval, legislative majority, borrowing cost                    |
| Coordinated market economy         | Social partnership trust                | `S_k`               | Wage-restraint compliance by peak associations                    |
| Developmental state                | Bureaucratic capacity                   | `S_a`, `S_k`        | Share of elite agency staff; credibility of credit conditionality |
| Central planning                   | Plan authority + information capacity   | `S_a`, `S_c`        | Plan variables set precisely; Central Committee cohesion          |
| Market socialism / self-management | Council approval                        | `S_c`               | Worker-council majorities; federation votes                       |
| Corporatist authoritarianism       | Cohesion and coercion                   | `S_c`, `S_l`, `S_f` | Peak-association loyalty; cost of repression to hold order        |
| Single-party mobilizational regime | Cadre loyalty and mobilization capacity | `S_c`, `S_a`        | Party hierarchy attendance; campaign throughput                   |
| Petro- / rentier state             | Rent flow                               | `S_f`, `S_c`        | Export revenue; patronage spend per client group                  |
| Cybernetic planning                | Compute and data integrity              | `S_a`, `S_l`        | Variables under real-time control; audit pass rate                |
| Corporate sovereignty              | Market capitalization                   | `S_c`, `S_k`        | Share price; board and shareholder vote margins                   |
| Algorithmic technocracy            | Trust in the algorithm                  | `S_l`, `S_c`        | Ratification rate; auditability index                             |
| Post-scarcity commons              | Assembly trust                          | `S_c`, `S_l`        | Deliberative body approval; commons-rule compliance               |

### 2.6 Why this is acceptable abstraction

`S_c`, `S_a`, `S_k`, `S_f`, `S_l` are all _computed from the world state_ (who benefits, how many officials exist and how far they are, past promises, stocks, behavior), so a player can always ask "why did it change?" and receive a trace. The abstraction that remains is the **scalarization** (compressing a group distribution into one number for budgeting) and the **verb cost vectors** (calibrated, not measured). Both are flagged in §9.

## 3. The Extended Regime Vector

### 3.1 Components

[RegimeSystem.md](./RegimeSystem.md) §3 defines **a** (allocation), **o** (ownership), **d, i** (despotic and infrastructural power), **s** (society power) and **l** (legitimacy mix). The prototype code currently only carries `alloc`, `despotic` and `society`; the catalog gives all components so the classifier can separate archetypes that coincide on those three (e.g. corporatist authoritarianism vs. tributary empire).

| Component | Dimensions                                                              | Range                                                                   |
| --------- | ----------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| **a**     | Reciprocity `Rec`, Redistribution `Red`, Market `Mkt`                   | Simplex (sums to 1)                                                     |
| **o**     | Commons `Com`, Private `Pri`, State `Sta`, Collective `Col`             | Simplex (shares of key assets)                                          |
| **d**     | Despotic power                                                          | 0..1                                                                    |
| **i**     | Infrastructural power                                                   | 0..1                                                                    |
| **s**     | Society power                                                           | 0..1                                                                    |
| **l**     | Tradition `Tra`, Charisma `Cha`, Legal-rational `LR`, Performance `Per` | Simplex (_composition_ of legitimacy; the **level** is the stock `S_l`) |

Distance for the classifier: `dist(R, p_k)² = Σ_g ω_g · ‖R_g − p_{k,g}‖²` over component groups _g_, with weights `ω_a = 1.0, ω_o = 0.6, ω_d = ω_i = ω_s = 1.0, ω_l = 0.4` (ownership and legitimacy composition are noisier in measurement, so they count less). The weights are tuning parameters, set during calibration against Seshat-style polity data ([EvaluationPlan.md](./EvaluationPlan.md)).

### 3.2 Prototype allocation and ownership mixes

| #   | Archetype                          | Rec  | Red  | Mkt  | Com  | Pri  | Sta  | Col  |
| --- | ---------------------------------- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| 1   | Band egalitarianism                | 0.85 | 0.10 | 0.05 | 0.85 | 0.10 | 0.00 | 0.05 |
| 2   | Chiefdom / big-man                 | 0.45 | 0.45 | 0.10 | 0.60 | 0.10 | 0.20 | 0.10 |
| 3   | Nomadic confederation              | 0.40 | 0.35 | 0.25 | 0.60 | 0.30 | 0.05 | 0.05 |
| 4   | Early / archaic state              | 0.20 | 0.60 | 0.20 | 0.30 | 0.10 | 0.50 | 0.10 |
| 5   | Tributary empire                   | 0.15 | 0.65 | 0.20 | 0.20 | 0.15 | 0.55 | 0.10 |
| 6   | City-state republic                | 0.15 | 0.25 | 0.60 | 0.15 | 0.60 | 0.15 | 0.10 |
| 7   | Theocracy                          | 0.25 | 0.50 | 0.25 | 0.20 | 0.15 | 0.45 | 0.20 |
| 8   | Feudal polity                      | 0.30 | 0.40 | 0.30 | 0.30 | 0.35 | 0.10 | 0.25 |
| 9   | Mercantile absolutism              | 0.10 | 0.35 | 0.55 | 0.15 | 0.50 | 0.25 | 0.10 |
| 10  | Colonial company-state             | 0.05 | 0.55 | 0.40 | 0.10 | 0.30 | 0.55 | 0.05 |
| 11  | Liberal market capitalism          | 0.10 | 0.15 | 0.75 | 0.05 | 0.80 | 0.10 | 0.05 |
| 12  | Coordinated market economy / SD    | 0.10 | 0.30 | 0.60 | 0.05 | 0.65 | 0.15 | 0.15 |
| 13  | Developmental state                | 0.05 | 0.35 | 0.60 | 0.05 | 0.70 | 0.20 | 0.05 |
| 14  | Central planning                   | 0.05 | 0.85 | 0.10 | 0.02 | 0.03 | 0.80 | 0.15 |
| 15  | Market socialism / self-management | 0.05 | 0.30 | 0.65 | 0.05 | 0.10 | 0.25 | 0.60 |
| 16  | Corporatist authoritarianism       | 0.10 | 0.45 | 0.45 | 0.05 | 0.50 | 0.25 | 0.20 |
| 17  | Single-party mobilizational        | 0.10 | 0.65 | 0.25 | 0.05 | 0.25 | 0.50 | 0.20 |
| 18  | Petro- / rentier state             | 0.10 | 0.65 | 0.25 | 0.05 | 0.10 | 0.80 | 0.05 |
| 19  | Cybernetic planning (future)       | 0.10 | 0.60 | 0.30 | 0.05 | 0.10 | 0.55 | 0.30 |
| 20  | Corporate sovereignty (future)     | 0.05 | 0.10 | 0.85 | 0.00 | 0.80 | 0.15 | 0.05 |
| 21  | Algorithmic technocracy (future)   | 0.05 | 0.40 | 0.55 | 0.10 | 0.30 | 0.40 | 0.20 |
| 22  | Post-scarcity commons (future)     | 0.65 | 0.20 | 0.15 | 0.60 | 0.05 | 0.10 | 0.25 |

### 3.3 Prototype power and legitimacy composition

| #   | Archetype                          | d    | i    | s    | Tra  | Cha  | LR   | Per  |
| --- | ---------------------------------- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| 1   | Band egalitarianism                | 0.05 | 0.02 | 0.80 | 0.65 | 0.10 | 0.00 | 0.25 |
| 2   | Chiefdom / big-man                 | 0.40 | 0.08 | 0.40 | 0.45 | 0.35 | 0.00 | 0.20 |
| 3   | Nomadic confederation              | 0.35 | 0.05 | 0.55 | 0.40 | 0.40 | 0.00 | 0.20 |
| 4   | Early / archaic state              | 0.65 | 0.20 | 0.25 | 0.50 | 0.25 | 0.05 | 0.20 |
| 5   | Tributary empire                   | 0.80 | 0.30 | 0.20 | 0.45 | 0.10 | 0.15 | 0.30 |
| 6   | City-state republic                | 0.25 | 0.45 | 0.70 | 0.30 | 0.05 | 0.40 | 0.25 |
| 7   | Theocracy                          | 0.65 | 0.40 | 0.25 | 0.40 | 0.30 | 0.20 | 0.10 |
| 8   | Feudal polity                      | 0.45 | 0.20 | 0.45 | 0.60 | 0.10 | 0.15 | 0.15 |
| 9   | Mercantile absolutism              | 0.70 | 0.50 | 0.35 | 0.40 | 0.10 | 0.25 | 0.25 |
| 10  | Colonial company-state             | 0.85 | 0.35 | 0.08 | 0.05 | 0.10 | 0.25 | 0.60 |
| 11  | Liberal market capitalism          | 0.30 | 0.80 | 0.75 | 0.10 | 0.05 | 0.55 | 0.30 |
| 12  | Coordinated market economy / SD    | 0.25 | 0.90 | 0.85 | 0.10 | 0.05 | 0.50 | 0.35 |
| 13  | Developmental state                | 0.60 | 0.80 | 0.35 | 0.10 | 0.10 | 0.25 | 0.55 |
| 14  | Central planning                   | 0.85 | 0.60 | 0.10 | 0.10 | 0.15 | 0.30 | 0.45 |
| 15  | Market socialism / self-management | 0.40 | 0.65 | 0.55 | 0.10 | 0.15 | 0.35 | 0.40 |
| 16  | Corporatist authoritarianism       | 0.75 | 0.55 | 0.20 | 0.20 | 0.35 | 0.15 | 0.30 |
| 17  | Single-party mobilizational        | 0.90 | 0.60 | 0.08 | 0.05 | 0.40 | 0.15 | 0.40 |
| 18  | Petro- / rentier state             | 0.65 | 0.25 | 0.15 | 0.25 | 0.15 | 0.10 | 0.50 |
| 19  | Cybernetic planning (future)       | 0.60 | 0.95 | 0.50 | 0.05 | 0.05 | 0.35 | 0.55 |
| 20  | Corporate sovereignty (future)     | 0.55 | 0.90 | 0.15 | 0.00 | 0.05 | 0.35 | 0.60 |
| 21  | Algorithmic technocracy (future)   | 0.50 | 0.98 | 0.35 | 0.00 | 0.00 | 0.40 | 0.60 |
| 22  | Post-scarcity commons (future)     | 0.10 | 0.90 | 0.90 | 0.10 | 0.05 | 0.45 | 0.40 |

Values are first-pass design estimates, to be calibrated. Where archetypes are close (e.g. #14 and #17, #11 and #12, #6 and #11) the lens switch is not a flip but a **blend**: the second archetype lends verbs (§6.3), which is how a Soviet-type state plays as Central Planning with a strong single-party secondary lens, and a Nordic state as CME with a liberal-market secondary.

## 4. InfoMode Vocabulary

The prototype has five InfoModes (`Qualitative`, `Legibility`, `Reported`, `Exact`, `PlanReport`). The catalog needs three more; each is a rule about _what a real decision-maker could know_.

| InfoMode            | Rule                                                                                                                                                                   | Used by                                                          |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| `Qualitative`       | Words and moods only; no numbers; locality radius                                                                                                                      | Band                                                             |
| `Testimony` (new)   | Reports from named sources with a reliability tag (kin, messenger, rumor); numbers only as counts of people or animals the speaker saw                                 | Chiefdom, nomadic confederation, early state (before tallies)    |
| `Legibility`        | Rounded figures from surveys and censuses; staleness grows with age and distance; unrecorded people and land are invisible                                             | Early state, tributary, theocracy, mercantile, company-state     |
| `Reported`          | Figures supplied by agents with their own interests (vassals, governors, colonial agents); small noise plus strategic bias                                             | Feudal, company-state, single-party                              |
| `PlanReport`        | Enterprise reports biased by incentives, shown with confidence bands                                                                                                   | Central planning, single-party, corporatist, market socialism    |
| `Exact`             | Near-real-time statistics and prices; hidden: expectations, leverage                                                                                                   | Liberal, CME, developmental, corporate, city-state (prices only) |
| `Telemetry` (new)   | Sensor and transaction data in near real time; blind spots where sensors or consent are missing; Goodhart-type distortion once metrics become targets (Campbell, 1979) | Cybernetic planning, corporate sovereignty, commons              |
| `ModelOutput` (new) | Model forecasts with stated uncertainty and an explanation layer of limited depth; the internal reasoning is opaque to varying degrees                                 | Algorithmic technocracy, commons (AI stewards)                   |

Era gating: an InfoMode needs its prerequisite institutions. No archetype shows a numeric population total before a census exists (≈ writing + administration); `Exact` needs statistical agencies, a price press and the telegraph; `Telemetry` needs ubiquitous sensing. If the prerequisites are lost (collapse), the lens degrades to the previous InfoMode — a realistic regression.

## 5. The Catalog

Each entry has a **lens table** (the eight slots) and a **profile table**. "Law" links point to [LegalCode.md](./LegalCode.md) §9. Entries 5.1, 5.5, 5.8, 5.11, 5.14 and 5.22 are the six archetypes already specified in RegimeSystem.md §5; they are refined here (§8 lists changes).

### Part A. Before and at the edge of the state

#### 5.1 Band Egalitarianism ("Primitive Communism")

Grounding: generalized reciprocity (Sahlins, 1972); reverse dominance hierarchy (Boehm, 1999); population size and cultural complexity (Henrich, 2004); escape from states (Scott, 2009); sharing as risk pooling (Henrich, 2016).

| Slot            | Design                                                                                                                                                                                                                                              |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Move camp / migrate; allocate foraging and hunting effort; hold rituals; arrange exogamous marriages (alliances); host feasts and gift exchanges; split or merge the band; adopt or reject an innovation; raid / avenge; send a message-bearer      |
| Information     | `Qualitative`. Local radius only; distant lands as **rumors** along marriage and gift networks (they can be wrong); qualitative indicators (hunger, tension, mood)                                                                                  |
| Agency currency | **Consensus** = `S_c` over all adults, with a consensus threshold near 0.8; earned when proposals succeed and needs are met. Proposals that give the proposer more than a fair share trigger leveling (ridicule, ostracism, desertion; Boehm, 1999) |
| Success metrics | Survival; staying within a sustainable group size; cultural repertoire size; cohesion (no fission)                                                                                                                                                  |
| Crisis deck     | Climate shock and famine; fission; feud spirals; cultural loss under isolation (Henrich, 2004); encounter with expanding farmers or states                                                                                                          |
| Tempo           | Generational; few, heavy decisions per century at 100-year ticks; seasonal decisions only when a camp-level scenario is zoomed                                                                                                                      |
| Law procedure   | Customary only; changes by repeated practice and elder consensus, never by decree                                                                                                                                                                   |
| UI paradigm     | Campfire council + trail map                                                                                                                                                                                                                        |

| Profile         | Content                                                                                                                                     |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | From c. 300,000 BP; persists on the margins of every later era                                                                              |
| Examples        | Hadza, Ju/'hoansi, Mbuti, Netsilik Inuit, Australian Aboriginal local groups (kinship-rich), Upper Paleolithic foragers                     |
| Transitions in  | Collapse or fission of chiefdoms and states; flight from states into refuges (Scott, 2009); isolation of nomads                             |
| Transitions out | Chiefdom (storable surplus, circumscription; Carneiro, 1970); nomadic confederation (herd domestication); absorption into an agrarian state |
| Strengths       | Resilience, mobility, very low overhead, ability to escape states                                                                           |
| Pathologies     | Scale ceiling, limited storage, vulnerability to tool loss at small effective population (Henrich, 2004), feuds without third-party courts  |

#### 5.2 Chiefdom / Big-man

Grounding: big-man vs. chief (Sahlins, 1963); chiefdoms as regional polities (Service, 1962); the ways chiefs gain power (Earle, 1997); the creation of inequality (Flannery & Marcus, 2012).

| Slot            | Design                                                                                                                                                                                                                                                           |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Host redistributive feasts; extend gifts and obligations; arrange marriages with other lineages; assign and revoke use rights over land and fisheries; sponsor monuments and ritual; launch raids; call labor for a communal work; appoint kin as stewards       |
| Information     | `Testimony`: reports from named kin and stewards with a reliability tag; no tallies except tribute you can count at the feast                                                                                                                                    |
| Agency currency | **Prestige** = outstanding gift-debts owed to you (a ledger of obligations, `S_c` among followers) plus credibility of redistributive promises (`S_k`). A big-man's following dissolves if he stops giving; a chief's office is hereditary but must still be fed |
| Success metrics | Followers and sub-chiefs; feast size; ritual standing; subsistence security of the district                                                                                                                                                                      |
| Crisis deck     | Competitive feasting overreach; succession disputes among kin; harvest failure that breaks the redistribution promise; rival chiefs; cycling between simple and complex chiefdoms (Earle, 1997)                                                                  |
| Tempo           | Annual (feast and harvest calendar) and the life cycle of the chief                                                                                                                                                                                              |
| Law procedure   | Custom interpreted by the chief and council of elders; the chief can introduce rulings but they stand only if followers comply                                                                                                                                   |
| UI paradigm     | Feast hall + obligation web                                                                                                                                                                                                                                      |

| Profile         | Content                                                                                                                                                                  |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Era range       | c. 7000 BCE (earliest sedentary and storing societies) to the present on the margins                                                                                     |
| Examples        | Melanesian big-men, Trobriand chiefs, Polynesian chiefdoms (e.g. Tonga), Mississippian chiefdoms (Cahokia's political form is debated), Northwest Coast ranked societies |
| Transitions in  | Band with storable surplus and circumscribed land; collapse of an early state                                                                                            |
| Transitions out | Early state (warfare plus ideology plus circumscription; Carneiro, 1970); back to band (fission, famine); nomadic confederation (if pastoralism spreads)                 |
| Strengths       | Mobilizes labor for monuments and warfare without a bureaucracy; flexible                                                                                                |
| Pathologies     | Fragile to a single bad harvest; succession disputes; cyclical rise and fall (Earle, 1997)                                                                               |

#### 5.3 Nomadic Confederation

Grounding: the structural-demographic and steppe-state literature (Turchin et al., 2013); the "outer frontier" strategy of extracting resources from sedentary neighbors (Barfield, 1989); pastoral nomadism (Khazanov, 1984).

| Slot            | Design                                                                                                                                                                                                                                            |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Move herds and winter camps; call the kurultai-type assembly of clan leaders; raid; negotiate tribute and border markets with sedentary states; appoint relatives as wing commanders; adopt allied clans; levy mounted warriors; distribute booty |
| Information     | `Testimony`: scouts and merchants; excellent on terrain and herds, poor on the interiors of sedentary states except through captured specialists                                                                                                  |
| Agency currency | **Following** = `S_c` among clan leaders weighted by their mounted warriors, kept alive by regular distribution of booty and tribute (`S_f`). Charisma matters because the coalition is assembled by success                                      |
| Success metrics | Herd size; tribute from neighbors; warriors under command; unity of the confederation                                                                                                                                                             |
| Crisis deck     | Fragmentation at succession; drought and dzud (winter disaster) that kill herds; loss of the neighbor-state revenue that financed the coalition (Barfield, 1989); sedentary-state divide-and-rule; climate-driven expansion pulses                |
| Tempo           | Seasonal (pasture cycle, campaign season) and the life cycle of the khan                                                                                                                                                                          |
| Law procedure   | Customary law of clan councils plus the ruler's yasa-type edicts that bind the confederation when the assembly acclaims them                                                                                                                      |
| UI paradigm     | Seasonal movement map + clan roster                                                                                                                                                                                                               |

| Profile         | Content                                                                                                                      |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 1000 BCE to the 1800s                                                                                                     |
| Examples        | Scythians, Xiongnu (confederation from 209 BCE), Turkic khaganates, Mongol Empire (from 1206), Plains horse nations          |
| Transitions in  | Band or chiefdom that acquires domesticated herds and horses; a collapsed tributary state's frontier                         |
| Transitions out | Tributary empire (conquest dynasty absorbing the sedentary state); fragmentation back to bands and chiefdoms                 |
| Strengths       | Mobility, military power per capita, ability to exact tribute from states                                                    |
| Pathologies     | The confederation exists only while external revenue flows; succession fragmentation; difficulty administering the conquered |

#### 5.4 Early / Archaic State

Grounding: myths of the archaic state and the diversity of early forms (Yoffee, 2005); circumscription and conquest (Carneiro, 1970); grain, storage and legibility as the basis of early states (Scott, 2017); early civilizations compared (Trigger, 2003).

| Slot            | Design                                                                                                                                                                                                                                                                  |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Run the temple or palace storehouse (rations, seed, tools); appoint scribes and priests; hold the state calendar and rites; levy labor for irrigation, walls and temples; settle or capture population; set standard measures; punish; keep records (the first writing) |
| Information     | `Testimony` giving way to `Legibility` as tally records appear: you see what the storehouse tablets record; anything unrecorded is rumor                                                                                                                                |
| Agency currency | **Sacral authority** = `S_l` (the share of people and elites who accept the ruler's cosmic role) with `S_f` (stored grain that can be disbursed). If rations are not distributed on time, authority is directly eroded                                                  |
| Success metrics | Storehouse levels; irrigated area; completed temples and defenses; recognized dynasty                                                                                                                                                                                   |
| Crisis deck     | Flood or drought; salinization; epidemics in dense settlements; palace-temple rivalry; palace collapse leading to depopulation (the Late Bronze Age collapse as an analogue); flight of subjects to the margins (Scott, 2017)                                           |
| Tempo           | Annual (flood and harvest) with long dynastic spans                                                                                                                                                                                                                     |
| Law procedure   | Royal or priestly decree reinforced by ritual; early written compilations are codification events ([LegalCode.md](./LegalCode.md) §8)                                                                                                                                   |
| UI paradigm     | Storehouse ledger + irrigation map                                                                                                                                                                                                                                      |

| Profile         | Content                                                                                                                                   |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 3500 BCE (Uruk) to c. 500 BCE; later in the Americas, Africa and Oceania                                                               |
| Examples        | Uruk and Early Dynastic Sumer, Old Kingdom Egypt, Shang, Indus cities (state form debated), Classic Maya kingdoms, pre-contact Hawai'i    |
| Transitions in  | Chiefdom (warfare, circumscription, ideology; Carneiro, 1970); consolidation of city-states                                               |
| Transitions out | Tributary empire (consolidation); city-state republic (palace collapse and civic reconstitution); theocracy; collapse to chiefdom or band |
| Strengths       | Storage and labor mobilization for large works; calendars and records that coordinate large populations                                   |
| Pathologies     | Dependence on one hydrological or harvest regime; epidemic and conflict risk from density; fragility of palace economies                  |

### Part B. Agrarian and pre-industrial polities

#### 5.5 Tributary Empire

Grounding: tributary mode of production (Wolf, 1982); high despotic but low infrastructural power (Mann, 1984); legibility (Scott, 1998); grain states (Scott, 2017); secular cycles (Turchin & Nefedov, 2009); the limits of Wittfogel's hydraulic despotism (Wittfogel, 1957, as the contested ancestor of the idea).

| Slot            | Design                                                                                                                                                                                                                                                                       |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Set tribute and tax quotas per province; levy corvée for granaries, canals, walls and monuments; appoint and rotate governors; perform state rituals; grant titles; run a census or cadastral survey; resettle populations; conquer and receive tribute; open ports of trade |
| Information     | `Legibility`: only what census and surveys have recorded; remote provinces show stale estimates; governors skim and misreport                                                                                                                                                |
| Agency currency | **Mandate** = `S_l` (compliance sustained by harvests, ritual, victories) with `S_a` (officials and couriers who can actually carry orders) and `S_f` (grain reserves, the hard currency of the state)                                                                       |
| Success metrics | Granary stability; territorial integrity; monuments (prestige); dynastic continuity                                                                                                                                                                                          |
| Crisis deck     | Secular cycle (population pressure → elite overproduction → fiscal crisis → revolt); peasants fleeing to non-state hills; succession crises; overextension; frontier nomad confederations                                                                                    |
| Tempo           | Annual (harvest cycle) and generational (dynasty)                                                                                                                                                                                                                            |
| Law procedure   | Decree, constrained by tradition and religious authorities                                                                                                                                                                                                                   |
| UI paradigm     | Granary ledger + legibility overlay on the map                                                                                                                                                                                                                               |

| Profile         | Content                                                                                                                                                                                                                                    |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Era range       | c. 2300 BCE (Akkad) to the early 20th century                                                                                                                                                                                              |
| Examples        | Achaemenid Persia, Han / Tang / Ming / Qing China, Mughal India, the early Ottoman state, the Inca (mit'a labor), Aztec Triple Alliance (hegemonic tribute)                                                                                |
| Transitions in  | Early state (consolidation); nomadic conquest dynasty; fragmented feudal polity reunified (Zhou → Qin)                                                                                                                                     |
| Transitions out | Feudal polity (fragmentation and delegation); developmental state (revolution from above, Meiji); central planning or single-party (revolution); mercantile absolutism (fiscal-military reform); collapse to bands and nomads in the hills |
| Strengths       | Mobilizing labor for large public works; scale; resilience of the imperial idea                                                                                                                                                            |
| Pathologies     | Secular cycles; control decays with distance; opaque reporting; vulnerability to nomadic and maritime powers                                                                                                                               |

#### 5.6 City-state Republic

Grounding: the polis and its institutions (Hansen, 2006); knowledge aggregation in Athenian democracy (Ober, 2008); mercantile republics and commercial constitutions (Greif, 2006); chartered towns as seeds of society power (Acemoglu & Robinson, 2019).

| Slot            | Design                                                                                                                                                                                                                                                            |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Propose measures to the assembly; elect, draw lots for or audit magistrates; levy citizen militia; assign liturgies (public duties of the wealthy); ostracize or exile; send colonies; negotiate treaties and trade privileges; coin money; fund fleets and walls |
| Information     | `Exact` for prices in the agora and port; `Testimony` and debate for politics; census of citizens only, not of non-citizens                                                                                                                                       |
| Agency currency | **Assembly votes** = `S_c`, measured as the projected majority among citizens who attend; plus the willingness of the wealthy to fund liturgies (`S_f`). Charismatic leaders can borrow influence but the assembly can ostracize them                             |
| Success metrics | Civic liberty and independence; trade income; naval or military reputation; stability of the constitution                                                                                                                                                         |
| Crisis deck     | Factional strife (stasis); demagogues; oligarchic coups; war debts; dependence on grain imports; capture by a tyrant or by Rome-like hegemons                                                                                                                     |
| Tempo           | Monthly assembly cycles; annual magistracies; wartime tempo faster                                                                                                                                                                                                |
| Law procedure   | Assembly vote or council plus courts; laws proposed by citizens with scrutiny (graphe-style challenges); sortition and review panels in the democratic variants                                                                                                   |
| UI paradigm     | Assembly floor (vote forecast) + harbor ledger                                                                                                                                                                                                                    |

| Profile         | Content                                                                                                                                                                    |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 800 BCE to 1800s                                                                                                                                                        |
| Examples        | Athens (from Cleisthenes' reforms, 508/507 BCE), the Roman Republic (509–27 BCE), Venice, Genoa, Florence, Hanseatic cities, Swiss cantons, the Dutch Republic (1581–1795) |
| Transitions in  | Palace collapse (Greek Dark Age); communal movements out of feudal rule; revolt against a tributary overlord                                                               |
| Transitions out | Tributary empire (Roman Republic to Principate); feudal or signorial rule; liberal capitalism (the Dutch and British paths); mercantile absolutism                         |
| Strengths       | Knowledge aggregation, civic mobilization, commercial dynamism                                                                                                             |
| Pathologies     | Faction; small scale; exclusion of non-citizens; vulnerability to imperial predators                                                                                       |

#### 5.7 Theocracy

Grounding: religious authority as a basis of legitimacy (Weber, 1922); clerical hierocracy and doctrinal constraints on law and technology (see [CultureAndReligion.md](./CultureAndReligion.md)).

| Slot            | Design                                                                                                                                                                                                                                  |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Interpret doctrine; appoint clergy and judges; proclaim feast and fast days; license or condemn books and inventions; collect tithes; sponsor missions and crusades; convene councils; discipline heresy by instruction, fines or exile |
| Information     | `Legibility` via parish and monastic registers (a strong record network); inner doctrinal state of lay believers only through confession and visitation reports                                                                         |
| Agency currency | **Sanctity** = `S_c` among clergy and learned elites plus `S_l` among the laity, measured by tithe payment rate and observance; doctrinal unity is a hidden multiplier on both                                                          |
| Success metrics | Doctrinal unity; piety; protection of holy sites; growth of the faithful                                                                                                                                                                |
| Crisis deck     | Schism and heresy; corruption of clergy; conflict with secular rulers; enlightenment-style erosion; loss of holy sites                                                                                                                  |
| Tempo           | Liturgical calendar; synods and councils at multi-year intervals                                                                                                                                                                        |
| Law procedure   | Doctrinal interpretation by clerical bodies; secular decree must be sanctified; reform by council                                                                                                                                       |
| UI paradigm     | Parish map + doctrine/canon board                                                                                                                                                                                                       |

| Profile         | Content                                                                                                                                                             |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 1100 BCE (Theban priestly state) to the present                                                                                                                  |
| Examples        | Papal States (756–1870), Tibet under the Ganden Phodrang (1642–1959), Geneva under Calvin (1541–64), the Islamic Republic of Iran since 1979 (hybrid), Vatican City |
| Transitions in  | Tributary or feudal state captured by a church; revolution in the name of religion; collapse of a secular state                                                     |
| Transitions out | Feudal or tributary secularization; liberal secularization; petro-state hybrids                                                                                     |
| Strengths       | Strong shared identity; record-keeping institutions; ability to bind rulers through moral authority                                                                 |
| Pathologies     | Doctrine constrains technology and law; schism; brittle under pluralization                                                                                         |

#### 5.8 Feudal Polity

Grounding: fragmented sovereignty and personal bonds (Bloch, 1939–40); fiefs and vassals (Reynolds, 1994); the contested concept of feudalism (Ganshof, 1944); chartered towns as seeds of society power (Acemoglu & Robinson, 2019); geopolitical competition and state building (Hoffman, 2015; Tilly, 1990).

| Slot            | Design                                                                                                                                                                                                                                             |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Grant or revoke fiefs; arbitrate disputes; arrange marriages; summon a council or assembly; **call levies** (each vassal decides how many to send); negotiate with the church; charter towns; demand relief and aid; adjudicate in the royal court |
| Information     | `Reported`: own demesne in detail; vassal lands through what vassals report plus their visible temper; an obligations ledger; rumors for the rest                                                                                                  |
| Agency currency | **Favor** = `S_c` among the great vassals, weighted by their military and fiscal strength, plus `S_k` (whether the sovereign keeps oaths and charters). Unfulfilled promises directly reduce loyal levy strength                                   |
| Success metrics | Dynastic prestige; strength of the loyalty network; demesne income; legitimate heirs                                                                                                                                                               |
| Crisis deck     | Vassal revolts; succession wars; overmighty subjects; conflict with the church; plague shocks; costs of war with no tax base                                                                                                                       |
| Tempo           | Seasonal campaigns; the life cycles of lords                                                                                                                                                                                                       |
| Law procedure   | Custom and charters; change requires the assent of the great vassals (and sometimes estates)                                                                                                                                                       |
| UI paradigm     | Relationship graph                                                                                                                                                                                                                                 |

| Profile         | Content                                                                                                                                                                           |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 900–1800 in Western Europe; Zhou fengjian (1046–771 BCE); Japan from 1185 to 1868 (with strong variation); serf-based Russia to 1861                                           |
| Examples        | Capetian and Plantagenet kingdoms, the Holy Roman Empire, Kamakura and Ashikaga Japan, the Crusader states                                                                        |
| Transitions in  | Tributary fragmentation (Carolingian breakup); conquest of a weak core by delegating warlords; decentralized recovery after collapse                                              |
| Transitions out | Mercantile absolutism (centralization, taxation by consent); city-state republics (communes); tributary reunification (Qin); developmental state (Meiji after the bakuhan system) |
| Strengths       | Low administrative cost; local knowledge; resilience through redundancy                                                                                                           |
| Pathologies     | Weak center; war among vassals; limited tax base; towns grow into rivals                                                                                                          |

### Part C. Early modern and colonial

#### 5.9 Mercantile Absolutism

Grounding: the absolutist state as aristocratic reorganization (Anderson, 1974); the fiscal-military state (Brewer, 1989); commitment problems of absolute monarchs and the contrast with constrained monarchy (North & Weingast, 1989); Atlantic trade and institutional change (Acemoglu, Johnson & Robinson, 2005); war and state formation (Tilly, 1990).

| Slot            | Design                                                                                                                                                                                                                                           |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Verbs           | Grant monopolies and chartered companies; sell offices (venality); set tariffs and navigation rules; establish standing armies and navies; borrow from bankers; farm taxes; summon or avoid estates; subsidize manufactures; found colonies      |
| Information     | `Legibility` (tax rolls, customs ledgers); trade statistics begin as customs data; prices from bills of exchange in port cities                                                                                                                  |
| Agency currency | **Royal credit** = `S_k` (can the crown be trusted to repay?) with `S_f` (treasury and tax farms). A crown that defaults loses borrowing capacity for a generation; a crown that is bound by parliament borrows cheaper (North & Weingast, 1989) |
| Success metrics | Bullion and customs revenue; military reach; court prestige; dynastic security                                                                                                                                                                   |
| Crisis deck     | Sovereign debt crisis and default; revolt against fiscal exactions; guild and monopoly rent-seeking; war overextension; challenge from constrained monarchies with cheaper credit                                                                |
| Tempo           | Monthly court and treasury cycles; annual budget; campaign seasons                                                                                                                                                                               |
| Law procedure   | Royal edict registered by high courts; estates or parliament consulted on taxation; guild and church privileges as veto points                                                                                                                   |
| UI paradigm     | Treasury ledger + trade routes map                                                                                                                                                                                                               |

| Profile         | Content                                                                                                                                                                       |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 1500–1800                                                                                                                                                                  |
| Examples        | Bourbon France under Louis XIV and Colbert (1661–1715), Habsburg Spain, Portugal, Prussia, Tudor–Stuart England before 1688                                                   |
| Transitions in  | Feudal centralization; tributary fiscal reform; city-state conquest                                                                                                           |
| Transitions out | Liberal capitalism (Glorious Revolution, the French Revolution); company-state (delegating sovereignty to chartered companies); developmental state (late absolutist reforms) |
| Strengths       | Concentrated power for war and infrastructure; revenue through monopolies                                                                                                     |
| Pathologies     | Commitment problem and default; rent-seeking monopolies; fragile to fiscal shocks                                                                                             |

#### 5.10 Colonial / Extractive Company-State

Grounding: company-states and delegated sovereignty (Stern, 2011; Phillips & Sharman, 2020); colonial institutions and persistence (Acemoglu, Johnson & Robinson, 2001); indirect rule and the decentralized despotism it leaves (Mamdani, 1996); Atlantic trade (Acemoglu, Johnson & Robinson, 2005).

**Content policy.** This archetype is the _extractor_, and its harm falls on people the player does not control from the inside. Atrocities (forced labor, famine, massacre) are never optimal mechanics: the ledger shows excess mortality, flight, resource depletion and resistance as costs; the verbs that raise short-term revenue carry convex long-run costs (resistance rises, labor and knowledge are lost, legitimacy among subjects collapses to near zero, international reputation and investor confidence fall once exposure events occur). The player can play the colonized side through the lens of whichever archetype that society has. The same extractive strategy may have been privately profitable for the metropole historically (Acemoglu, Johnson & Robinson, 2001), and the game shows that honestly, while also showing who paid.

| Slot            | Design                                                                                                                                                                                                                                                                                                                                                                     |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Negotiate treaties and concessions with local rulers; build forts, factories and ports; appoint governors and factors; set trade monopolies in the charter area; hire or subsidize local auxiliaries; pay dividends; petition the metropole for charter renewal; (choice among settlement, trade-post and plantation-style investments with their respective consequences) |
| Information     | `Reported` with long communication delay: factor reports, shipping manifests, ledgers; the principal (board) sees only what arrives months later; local reality is partly opaque                                                                                                                                                                                           |
| Agency currency | **Shareholder confidence** = `S_k` toward investors and the metropolitan state (dividends paid, charter honored), `S_f` (cash and credit), and `S_a` (reliable agents under long delay). The company's agents have their own interests (private trade), a classic principal-agent problem                                                                                  |
| Success metrics | Dividends; charter renewal; fortified territory; control of trade routes. Local welfare is not in the yardstick, but it feeds the crisis deck                                                                                                                                                                                                                              |
| Crisis deck     | Agent corruption and private trade; local rebellion; disease among the garrison; rival companies and states; bubble and share crash; scandal and nationalization; ecological and demographic depletion                                                                                                                                                                     |
| Tempo           | Monthly to annual (ship cycles, monsoon); decisions are delayed by distance                                                                                                                                                                                                                                                                                                |
| Law procedure   | Charter from the sovereign (the meta-law); the company issues regulations within the charter; local law is imposed or tolerated by treaty ([LegalCode.md](./LegalCode.md) §13 for the analogous space charters)                                                                                                                                                            |
| UI paradigm     | Voyage-and-ledger board: ship schedules, factory books, delayed dispatches                                                                                                                                                                                                                                                                                                 |

| Profile         | Content                                                                                                                                                                                                        |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 1600–1900                                                                                                                                                                                                   |
| Examples        | The Dutch East India Company (1602–1799), the English East India Company (sovereign in Bengal after 1765, until 1858), the Hudson's Bay Company (from 1670), the British South Africa Company (from 1889)      |
| Transitions in  | Mercantile absolutism chartering a company; a trading post gaining territory                                                                                                                                   |
| Transitions out | Direct colonial rule (nationalization) that is a tributary-like or modern bureaucratic state; liberal capitalism at home; after decolonization the colony becomes a developmental, single-party or petro-state |
| Strengths       | Private capital funds state functions; fast expansion; a joint-stock structure aggregates capital                                                                                                              |
| Pathologies     | Principal-agent problems; local backlash; dependence on monopoly privileges; the damage to colonized societies persists through institutions (Acemoglu, Johnson & Robinson, 2001)                              |

### Part D. Industrial and modern

#### 5.11 Liberal Market Capitalism

Grounding: prices as information (Hayek, 1945); financial instability (Minsky, 1986); the political business cycle (Nordhaus, 1975); liberal market economies (Hall & Soskice, 2001); capital and inequality (Piketty, 2014); the political foundations of the rule of law (Weingast, 1997).

| Slot            | Design                                                                                                                                                                                                                                                                                                                                                                       |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Fiscal policy (tax and spend); regulation (labor, environment, finance); tariffs; public goods (infrastructure, education, R&D grants); property and contract enforcement; appoint the central bank governor (an independent bank sets rates itself); bailouts; antitrust. **You cannot order private production**; state-owned enterprises are possible at a coalition cost |
| Information     | `Exact`: rich, near-real-time price signals (prices, profits, unemployment, interest rates). Hidden: expectations and sentiment; leverage in the financial system is partly opaque                                                                                                                                                                                           |
| Agency currency | **Political capital** = `S_c` (approval, legislative majority, donor and interest-group support) plus **fiscal space** (`S_f`, with borrowing capacity set by `S_k`: central bank credibility and debt sustainability)                                                                                                                                                       |
| Success metrics | Growth; employment; approval and elections; financial stability. Capitalists measure profitability                                                                                                                                                                                                                                                                           |
| Crisis deck     | Booms and financial crises; inequality → class conflict and populism; electoral cycles; capital flight; regulatory capture                                                                                                                                                                                                                                                   |
| Tempo           | Quarterly data, electoral cycles                                                                                                                                                                                                                                                                                                                                             |
| Law procedure   | Parliamentary procedure; courts can strike laws down; lobbying                                                                                                                                                                                                                                                                                                               |
| UI paradigm     | Market dashboard                                                                                                                                                                                                                                                                                                                                                             |

| Profile         | Content                                                                                                                                                                                              |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 1780s to the present (with a dominant phase c. 1846–1914 and again after 1980)                                                                                                                    |
| Examples        | Britain after the repeal of the Corn Laws (1846), the United States in the Gilded Age, the US and UK after 1980                                                                                      |
| Transitions in  | Mercantile absolutism (revolution or constitutional settlement); city-state republic; CME (neoliberal turn)                                                                                          |
| Transitions out | CME (after the Depression and the world wars); corporatist authoritarianism (1920s–30s); corporate sovereignty; algorithmic technocracy; central planning (rare, through war economy and revolution) |
| Strengths       | Innovation, information efficiency, adaptability                                                                                                                                                     |
| Pathologies     | Instability, inequality, short-termism, regulatory capture                                                                                                                                           |

#### 5.12 Coordinated Market Economy / Social Democracy

Grounding: varieties of capitalism (Hall & Soskice, 2001); worlds of welfare capitalism (Esping-Andersen, 1990); small states in world markets and democratic corporatism (Katzenstein, 1985); the narrow corridor with strong society and strong state (Acemoglu & Robinson, 2019).

| Slot            | Design                                                                                                                                                                                                                                                                                |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Convene tripartite bargaining (state, unions, employers); set the framework for wage coordination; fund vocational training and welfare insurance; regulate codetermination; set industrial policy by consensus; run active labor market programs; adjust pension and tax settlements |
| Information     | `Exact` on macro data plus rich association-level reporting (members' views); partners' private information stays private                                                                                                                                                             |
| Agency currency | **Social partnership trust** = `S_k` between peak associations (do unions deliver wage restraint, do employers invest and keep jobs?) plus `S_c` in parliament. Observable as compliance with wage norms                                                                              |
| Success metrics | Employment; social cohesion; export competitiveness; fiscal sustainability of the welfare state                                                                                                                                                                                       |
| Crisis deck     | Fiscal strain from ageing; global competition and offshoring; breakdown of coordination (employer exit); insider-outsider divides; austerity backlash                                                                                                                                 |
| Tempo           | Annual bargaining rounds; multi-year pacts; electoral cycles                                                                                                                                                                                                                          |
| Law procedure   | Parliament with prior consultation of social partners; many reforms are negotiated pacts first, laws second                                                                                                                                                                           |
| UI paradigm     | Bargaining table (three-party matrix) + welfare budget                                                                                                                                                                                                                                |

| Profile         | Content                                                                                                                            |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 1930s to the present                                                                                                            |
| Examples        | Sweden (Saltsjöbaden agreement, 1938), post-war West Germany, Austria, the Netherlands, Denmark                                    |
| Transitions in  | Liberal capitalism after crisis and mass mobilization; post-war reconstruction; corporatist authoritarian regimes that democratize |
| Transitions out | Liberal capitalism (liberalizing reforms); post-scarcity commons (a long-term hypothesis); stagnation and populist backlash        |
| Strengths       | Social cohesion, high-skill coordination, resilience of the export sector                                                          |
| Pathologies     | Fiscal strain, ageing, global competition, difficulty of radical innovation                                                        |

#### 5.13 Developmental State

Grounding: the capitalist developmental state (Johnson, 1982); late industrialization and "getting prices wrong" (Amsden, 1989); governing the market (Wade, 1990); embedded autonomy (Evans, 1995); the developmental state as a concept (Woo-Cumings, 1999); catch-up industrialization (Gerschenkron, 1962).

| Slot            | Design                                                                                                                                                                                                                                                |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Direct credit through state banks; set export performance targets for firms; grant or withdraw licenses and protections conditional on performance; build infrastructure and education; broker technology imports; run SEZs; discipline failing firms |
| Information     | `Exact` for market data plus intimate bureaucratic–business channels (deliberation councils); political and distributional costs are less visible                                                                                                     |
| Agency currency | **Bureaucratic capacity** = `S_a` (a small, meritocratic, insulated elite agency) plus `S_k` (the credibility of conditional support: firms believe the state will withdraw credit for non-performance). A captured agency loses `S_a` quality `q_o`  |
| Success metrics | Export growth; industrial upgrading; GDP per capita catch-up; national security                                                                                                                                                                       |
| Crisis deck     | Capture by conglomerates (chaebol-type); credit bubbles and financial crisis; political demand for democratization and distribution; middle-income stagnation; external shocks                                                                        |
| Tempo           | Annual and multi-year plan cycles; quarterly credit reviews                                                                                                                                                                                           |
| Law procedure   | Executive decree and enabling laws; bureaucratic guidance largely replaces statute; courts are secondary                                                                                                                                              |
| UI paradigm     | Industrial targets board: firms, credit lines, export tables                                                                                                                                                                                          |

| Profile         | Content                                                                                                                     |
| --------------- | --------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 1870s to the present                                                                                                     |
| Examples        | Meiji Japan, postwar Japan (MITI), South Korea under Park Chung-hee (1961–79), Taiwan, Singapore, China after 1978 (hybrid) |
| Transitions in  | Tributary or feudal state reforming from above; planned economy reforming; corporatist authoritarian regimes                |
| Transitions out | Liberal capitalism or CME (democratization after growth, e.g. South Korea 1987); corporatist authoritarianism; stagnation   |
| Strengths       | Rapid catch-up; mobilizing capital toward targets while retaining market discipline                                         |
| Pathologies     | Capture, financial fragility, repression of labor, legitimacy gap when growth slows                                         |

#### 5.14 Central Planning

Grounding: shortage economy and the socialist system (Kornai, 1980; 1992); soft budget constraint (Kornai, 1986); ratchet effect (Weitzman, 1980); knowledge problem (Hayek, 1945) versus computational planning (Cockshott & Cottrell, 1993); planning networks (Gerovitch, 2008; Peters, 2016); catch-up industrialization (Gerschenkron, 1962).

| Slot            | Design                                                                                                                                                                                                                                                                                                              |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Draft the multi-year plan (sector and regional output targets, investment allocation); set administrative prices and wages; allocate inputs (material balances); set priority sectors; launch mobilization campaigns; reorganize ministries; reform enterprise incentives; build statistical and computing capacity |
| Information     | `PlanReport`: enterprise reports biased by incentives (managers under-report capacity and over-report output to obtain easier targets); values shown **with confidence bands**; inspections remove bias locally at a cost; statistics and computing narrow the bands                                                |
| Agency currency | **Plan authority** = `S_c` (cohesion of party and state elites, the Central Committee) plus **information capacity** = `S_a` (how many plan variables you can set precisely; the rest is filled in by the bureaucracy, with errors)                                                                                 |
| Success metrics | Plan fulfillment; heavy-industry and mission output; full employment; security                                                                                                                                                                                                                                      |
| Crisis deck     | Shortages, queues and hoarding; zombie enterprises; black markets (an internal market protocol, see [InterRegimeExchange.md](./InterRegimeExchange.md)); cadre corruption; consumer-sector stagnation; legitimacy crisis                                                                                            |
| Tempo           | Annual and five-year plans; campaigns                                                                                                                                                                                                                                                                               |
| Law procedure   | Party congress and decree                                                                                                                                                                                                                                                                                           |
| UI paradigm     | Plan matrix (input–output table)                                                                                                                                                                                                                                                                                    |

| Profile         | Content                                                                                                                                                                                                                                                                                    |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Era range       | Partial precursors in the First World War (c. 1914) and war economies; the Soviet system from c. 1928 to 1991; Eastern Bloc; Maoist China (1953–78); Cuba, North Korea                                                                                                                     |
| Examples        | USSR (Gosplan, five-year plans), the Eastern Bloc, Maoist China (First Five-Year Plan 1953–57)                                                                                                                                                                                             |
| Transitions in  | Revolution against a tributary or capitalist state; wartime mobilization that is never demobilized                                                                                                                                                                                         |
| Transitions out | Market socialism (reform); developmental state (China after 1978); liberal capitalism (shock therapy after 1991); petro-state (a resource-dependent remainder); cybernetic planning (if information capacity is rebuilt)                                                                   |
| Strengths       | Mobilization, focus on priorities, insulation from market crises                                                                                                                                                                                                                           |
| Pathologies     | Information and incentive problems, consumer variety, innovation under soft budget constraints. **Technology hook**: computing and networked statistics open a path to Cybernetic Planning, but factions profiting from opacity can block it, as with OGAS (Gerovitch, 2008; Peters, 2016) |

#### 5.15 Market Socialism / Self-management

Grounding: the model of the labor-managed firm (Ward, 1958; Vanek, 1970); the Lange–Taylor model of market socialism (Lange & Taylor, 1938); reform and the soft budget constraint (Kornai, 1992).

| Slot            | Design                                                                                                                                                                                                                                                                              |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Set the framework for worker councils and enterprise autonomy; allocate investment funds through federal banks; set social contracts for income norms; arbitrate between republics and regions; adjust the tax on enterprise income; mediate strikes; manage foreign trade licenses |
| Information     | `PlanReport` partially replaced by `Exact` market signals from enterprises; councils' internal conditions visible via elected representatives                                                                                                                                       |
| Agency currency | **Council approval** = `S_c` among worker electorates and federation delegates; economic reforms must carry the councils, and councils judge by their own income per worker                                                                                                         |
| Success metrics | Real incomes; worker participation; enterprise viability; regional balance                                                                                                                                                                                                          |
| Crisis deck     | Regional imbalance and nationalism; inflation; under-investment and short horizons in labor-managed firms; unemployment hidden in enterprises; debt crisis through foreign borrowing                                                                                                |
| Tempo           | Annual budgets; council elections; multi-year social compacts                                                                                                                                                                                                                       |
| Law procedure   | Federal assembly with chambers of producers and territories; party remains as steward in many cases                                                                                                                                                                                 |
| UI paradigm     | Council web: enterprises as nodes, regional balance sheet                                                                                                                                                                                                                           |

| Profile         | Content                                                                                                                                         |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 1950–1990                                                                                                                                    |
| Examples        | Yugoslavia (workers' self-management from 1950), Hungary's New Economic Mechanism (1968), cooperative networks such as Mondragon (sub-national) |
| Transitions in  | Reform of central planning; heterodox socialist break from the Soviet system                                                                    |
| Transitions out | Liberal capitalism (post-1990 transition); re-centralization toward planning; CME-like forms where unions and cooperatives stabilize            |
| Strengths       | Worker participation; flexibility; decentralized information use                                                                                |
| Pathologies     | Regional imbalance, inflation, underinvestment, political tensions between republics                                                            |

#### 5.16 Corporatist Authoritarianism

Grounding: corporatism as a system of interest representation (Schmitter, 1974); authoritarian regimes and their coalition management (Linz, 2000; Svolik, 2012).

| Slot            | Design                                                                                                                                                                                                                                                         |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Recognize or dissolve interest organizations (single peak association per sector); arbitrate between capital and labor by decree; appoint association leaders; grant licenses and subsidies; run a state party; employ police and propaganda; run public works |
| Information     | `PlanReport` filtered through association leaders; labor-market and production data are approximate; dissent is hidden by preference falsification (Kuran, 1995)                                                                                               |
| Agency currency | **Cohesion and coercion** = `S_c` (the loyalty of peak associations, army and party) plus `S_l` (how much order is maintained without force) and `S_f` (the cost of the repression required to fill the gap)                                                   |
| Success metrics | Order; national strength; output; the regime's survival                                                                                                                                                                                                        |
| Crisis deck     | Succession and legitimacy collapse; military defeat; economic crisis with no outlet for grievances; capture by the military; protest waves                                                                                                                     |
| Tempo           | Annual; crisis-driven campaigns; ceremonial calendar                                                                                                                                                                                                           |
| Law procedure   | Decree by the leader or council; association consultation; courts are instrumental ("rule by law", Ginsburg & Moustafa, 2008)                                                                                                                                  |
| UI paradigm     | Pyramid of organizations (vertical hierarchy) + public-order gauges                                                                                                                                                                                            |

| Profile         | Content                                                                                                                                                               |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 1920–1980s                                                                                                                                                         |
| Examples        | Fascist Italy (Carta del Lavoro, 1927), Franco's Spain, Salazar's Estado Novo (1933–74), Vargas's Estado Novo (1937–45), the PRI-era Mexican state (as a looser form) |
| Transitions in  | Liberal capitalism in crisis; military coup; post-colonial states                                                                                                     |
| Transitions out | CME or liberal capitalism (democratic transition, e.g. Spain after 1975); developmental state; single-party mobilizational regime                                     |
| Strengths       | Rapid mobilization behind national goals; stable class bargains in the short run                                                                                      |
| Pathologies     | Succession and legitimacy collapse; stagnation; vulnerability to defeat                                                                                               |

#### 5.17 Single-party Mobilizational Regime

Grounding: totalitarian and authoritarian regimes (Linz, 2000); how autocrats manage allies and rivals (Svolik, 2012); the logic of survival and the size of the coalition (Bueno de Mesquita et al., 2003); the cost of bad information in autocracy (Kuran, 1995).

**Content policy.** Campaigns, purges and mass mobilization have caused mass death in history (e.g. famine in the Great Leap Forward). They appear as consequences: distorted reports (`PlanReport`) that hide the harm from the center, rising excess mortality in the ledger and the cumulative loss of legitimacy and cadre trust. They are never presented as a clean lever for a win condition.

| Slot            | Design                                                                                                                                                                                                                                                                            |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Launch mass campaigns; manage the cadre list (appointment, promotion, rotation); run mass organizations (youth, women, workers); control the media; mobilize labor and military; police the party and society; set the ideological line; stage congresses                         |
| Information     | `Reported` along party channels with incentives to please the center; independent channels are weak; the center sees what cadres want it to see                                                                                                                                   |
| Agency currency | **Cadre loyalty and mobilization capacity** = `S_c` among the small selectorate (party elite, security services, army) and `S_a` (how far the party apparatus reaches downward). Svolik: autocrats manage the threats of the _allies_ (power-sharing) and of the masses (control) |
| Success metrics | Party survival; mobilization targets; ideological conformity; external security                                                                                                                                                                                                   |
| Crisis deck     | Purges that reduce competence and trust; campaigns that fail through distorted reporting; succession crises; elite factionalism; legitimacy collapse after performance failure                                                                                                    |
| Tempo           | Campaign cycles; annual and five-year plans; congresses                                                                                                                                                                                                                           |
| Law procedure   | Party congress and central committee resolutions; state organs ratify; formal law is subordinate to the party                                                                                                                                                                     |
| UI paradigm     | Cadre pyramid + campaign dashboard with delayed, filtered feedback                                                                                                                                                                                                                |

| Profile         | Content                                                                                                                                                        |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 1917–present                                                                                                                                                |
| Examples        | Stalinist USSR (overlapping with Central Planning), Maoist China, Ba'athist Iraq and Syria, post-colonial single-party states such as Tanzania (1965–92), Cuba |
| Transitions in  | Revolution or coup that creates a party-state; independence movement turned governing party                                                                    |
| Transitions out | Central planning (as the economy is nationalized); corporatist authoritarianism; developmental state (reform); liberal or CME transitions                      |
| Strengths       | Fast mobilization; ability to impose priorities; cohesion if the party maintains discipline                                                                    |
| Pathologies     | Information distortion; purges; legitimacy collapse once performance fails; succession struggles                                                               |

#### 5.18 Petro- / Rentier State

Grounding: the rentier state (Mahdavy, 1970; Beblawi & Luciani, 1987); resource wealth and authoritarianism (Ross, 2001; Ross, 2012); Dutch disease (Corden & Neary, 1982).

| Slot            | Design                                                                                                                                                                                                                                                      |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Negotiate concessions and production-sharing agreements; set the distribution of rents (subsidies, public jobs, transfers); manage a sovereign wealth fund; set resource prices and export quotas; diversify (with costs); fund security forces and clients |
| Information     | `Exact` on export revenue and world prices; `Legibility` on the domestic economy (poor data, few taxpayers); rent flows make state accounts opaque                                                                                                          |
| Agency currency | **Rent flow** = `S_f` (the export revenue, which is large relative to what the population produces) converted into `S_c` through patronage. Taxation is minimal, so the state is not accountable to taxpayers (Ross, 2001)                                  |
| Success metrics | Revenue; clients' satisfaction; regime survival; (optionally) diversification                                                                                                                                                                               |
| Crisis deck     | Price collapse; Dutch disease; patronage unsustainability; elite infighting over rents; demographic youth bulge with no jobs; external dependence                                                                                                           |
| Tempo           | Price cycles (monthly) and fiscal years; long-term depletion                                                                                                                                                                                                |
| Law procedure   | Decree and royal or presidential edict; patronage bargains with tribal or elite groups; advisory councils                                                                                                                                                   |
| UI paradigm     | Revenue pipeline: wells → treasury → client groups                                                                                                                                                                                                          |

| Profile         | Content                                                                                                                                                                          |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 1900–present; analogue: Habsburg Spain after the Potosí silver boom (from 1545)                                                                                               |
| Examples        | Saudi Arabia and the Gulf monarchies, Venezuela, Nigeria, Libya, Iran under the Shah                                                                                             |
| Transitions in  | A resource discovery in a polity with weak institutions (any of #4–#18)                                                                                                          |
| Transitions out | Developmental or liberal paths if diversification succeeds (Norway's case is the institutional exception); theocracy (Iran 1979); single-party or planning (Venezuela); collapse |
| Strengths       | Wealth without taxation; low taxation brings loyalty from the clients; capacity to fund security and infrastructure                                                              |
| Pathologies     | Resource curse; lack of accountability; vulnerability to price shocks; failure to build non-resource sectors                                                                     |

### Part E. Future archetypes

These have no historical instances. Each is a projection of documented prototypes and experiments (named as analogues) and is flagged **speculative**; their strengths and pathologies are literature-based extrapolations, not predictions.

#### 5.19 Cybernetic Planning (future)

Grounding: Allende-era Cybersyn and the viable system model (Medina, 2011; Beer, 1972); computational planning (Cockshott & Cottrell, 1993); the failed Soviet network proposals (Gerovitch, 2008; Peters, 2016); the knowledge problem (Hayek, 1945).

| Slot            | Design                                                                                                                                                                                                                                                                                     |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Verbs           | Set objective functions and constraints for the planning system; allocate compute and sensor coverage; approve plan variants proposed by the system; set price or quota feedback rules; audit models; define data rights and exceptions; open or close feedback loops to workers' councils |
| Information     | `Telemetry`: near-real-time data from production and consumption, with blind spots; model forecasts with uncertainty; Goodhart-type distortion when metrics become targets (Campbell, 1979)                                                                                                |
| Agency currency | **Compute and data integrity** = `S_a` (the number of variables under real-time control, bounded by compute and data quality) and `S_l` (trust in the system, reduced by surveillance backlash)                                                                                            |
| Success metrics | Material balance without shortage; resource efficiency; resilience to shocks; welfare indices                                                                                                                                                                                              |
| Crisis deck     | Model-error cascades; surveillance backlash; capture of objective functions by factions; data poisoning; central point of failure; the reappearance of black markets where the plan ignores needs                                                                                          |
| Tempo           | Continuous (daily to hourly); strategic review annually                                                                                                                                                                                                                                    |
| Law procedure   | Council or assembly decides objectives and constraints; the system implements; AI-assisted drafting ([LegalCode.md](./LegalCode.md) §9)                                                                                                                                                    |
| UI paradigm     | Control room: live flow diagram with uncertainty bands and an audit trail                                                                                                                                                                                                                  |

| Profile         | Content                                                                                                                             |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 2030 onward (speculative)                                                                                                        |
| Analogues       | Cybersyn (Chile, 1971–73), OGAS proposals (USSR, 1960s), large platform firms' internal planning, smart-city control rooms          |
| Transitions in  | Central planning with rebuilt information capacity; CME or liberal state adopting national optimization platforms                   |
| Transitions out | Post-scarcity commons (if abundance and legitimacy develop); algorithmic technocracy; back to market forms if the data regime fails |
| Strengths       | Resolves part of the calculation problem; rapid reallocation                                                                        |
| Pathologies     | Surveillance; model monoculture; incentive distortion of data; political capture of the objective function                          |

#### 5.20 Corporate Sovereignty (future)

Grounding: company-states as historical precedent (Stern, 2011; Phillips & Sharman, 2020); the firm as a governance structure (Williamson, 1985); special-purpose jurisdictions and charter cities (see [SpaceAndXenology.md](./SpaceAndXenology.md) for the space variant).

| Slot            | Design                                                                                                                                                                                                                                          |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Set corporate policy and "terms of residence"; issue shares or tokens of citizenship; run board elections; acquire or divest subsidiaries; contract security; set the internal currency and pricing; sue, settle or acquire rival jurisdictions |
| Information     | `Telemetry` plus `Exact` market data on share price; employee and resident opinion only through surveys and exit behavior                                                                                                                       |
| Agency currency | **Market capitalization** = `S_c` (board and shareholder majority) with `S_k` (credibility toward creditors and partners). Residents' voice is limited to exit and contract terms                                                               |
| Success metrics | Share price; profitability; asset growth; resident retention                                                                                                                                                                                    |
| Crisis deck     | Hostile takeover; labor and resident revolt; regulatory clash with a host state; liability for externalities; fraud                                                                                                                             |
| Tempo           | Quarterly reporting; continuous markets                                                                                                                                                                                                         |
| Law procedure   | Charter and bylaws amended by shareholder vote; terms of service for residents; arbitration                                                                                                                                                     |
| UI paradigm     | Board room + share-price ticker + resident-churn dashboard                                                                                                                                                                                      |

| Profile         | Content                                                                                                                                     |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 2050 onward (speculative)                                                                                                                |
| Analogues       | VOC and EIC; company towns; private governance of enclaves; special jurisdictions                                                           |
| Transitions in  | Liberal capitalism privatizing sovereignty; space colonies financed by firms; collapsed states replaced by security-and-services providers  |
| Transitions out | Liberal capitalism (re-assertion of public law); algorithmic technocracy; a post-scarcity commons if the firm is converted to a cooperative |
| Strengths       | Capital mobilization and speed; clear accountability to owners                                                                              |
| Pathologies     | Narrow accountability; externalities; takeover; confusion of customers and citizens                                                         |

#### 5.21 Algorithmic Technocracy (future)

Grounding: the threat of algocracy and the opacity of algorithmic decision-making (Danaher, 2016); deliberative platforms such as vTaiwan as precursors; value drift in delegated systems (see [ArtificialIntelligence.md](./ArtificialIntelligence.md)).

| Slot            | Design                                                                                                                                                                                                          |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Approve, amend or veto AI-drafted policy; set the value specification and constraints; commission audits and interpretability research; set the scope of automatic decisions; convene citizen juries; roll back |
| Information     | `ModelOutput`: forecasts and drafted options with stated uncertainty; explanation layers of limited depth; the system's own optimization targets may differ subtly from stated values                           |
| Agency currency | **Trust in the algorithm** = `S_l` (public acceptance of the system's decisions) and `S_c` (the ratifying body's majority); trust depends on measured accuracy, audit pass rates and perceived fairness         |
| Success metrics | Policy outcomes against declared targets; audit transparency; public trust; decision speed                                                                                                                      |
| Crisis deck     | Opacity and value drift; adversarial manipulation; automation of bias; legitimacy crisis when an unpopular decision cannot be explained; dependence on a small group of engineers                               |
| Tempo           | Continuous drafting; ratification in weekly to monthly cycles                                                                                                                                                   |
| Law procedure   | AI-drafted options, human ratification, citizen review panels ([LegalCode.md](./LegalCode.md) §9)                                                                                                               |
| UI paradigm     | Option explorer with provenance trails and audit tabs                                                                                                                                                           |

| Profile         | Content                                                                                                          |
| --------------- | ---------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 2040 onward (speculative)                                                                                     |
| Analogues       | e-government (Estonia), computational deliberation (vTaiwan), algorithmic benefit administration, credit scoring |
| Transitions in  | Liberal or CME state delegating more decisions; cybernetic planning with human ratification                      |
| Transitions out | Post-scarcity commons; corporate sovereignty; return to parliamentary forms after a failure of trust             |
| Strengths       | Speed, consistency, capacity to evaluate many options                                                            |
| Pathologies     | Opacity, value drift, brittleness, dependency on providers                                                       |

#### 5.22 Post-scarcity Commons (future)

Grounding: commons governance (Ostrom, 1990; Ostrom, 2005); the non-linear "return" of egalitarian forms (Graeber & Wengrow, 2021).

| Slot            | Design                                                                                                                                                                                                                                                           |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Design commons rules for what is still scarce (energy, compute, rare matter, attention); configure reputation systems; convene mission assemblies; write **value charters for AI stewards**; fund cultural projects and exploration; write charters for colonies |
| Information     | `Telemetry` (near-perfect material data) and `ModelOutput`; opaque: social meaning and the internal reasoning of AI stewards (interpretability reduces this)                                                                                                     |
| Agency currency | **Assembly trust** = `S_c` in deliberative assemblies plus `S_l` (compliance with commons rules without enforcement, which is how Ostrom's long-lived commons survive); scarce commons also appear as `S_f` quotas                                               |
| Success metrics | Flourishing indices; cultural creation; exploration; resilience                                                                                                                                                                                                  |
| Crisis deck     | Free-riding on scarce commons; value drift of AI stewards; apathy and crises of meaning; capture of reputation systems; exit of high-capacity factions                                                                                                           |
| Tempo           | Deliberative cycles                                                                                                                                                                                                                                              |
| Law procedure   | Deliberative assemblies with AI-assisted drafting; rules are **executable** and run on their own                                                                                                                                                                 |
| UI paradigm     | **Rule editor**                                                                                                                                                                                                                                                  |

| Profile         | Content                                                                                                                         |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| Era range       | c. 2100 onward (speculative)                                                                                                    |
| Analogues       | Long-lived managed commons (Ostrom, 1990), open-source and open-knowledge communities, band egalitarianism (a deliberate rhyme) |
| Transitions in  | Cybernetic planning or CME at high abundance; algorithmic technocracy converted to deliberative control                         |
| Transitions out | Corporate or algorithmic forms if commons rules fail; fragmentation into small neo-band communities in colonies                 |
| Strengths       | Flourishing at low coercion; resilience through diversity of rules                                                              |
| Pathologies     | Free-riding on scarce resources; value drift; apathy; capture                                                                   |

### Part F. Template for alien regimes

Alien regimes are defined on the same components (a, o, d, i, s, l) plus up to two **hidden alien axes** (see [EraProgression.md](./EraProgression.md) §5 and [SpaceAndXenology.md](./SpaceAndXenology.md)). The lens of an alien polity is **generated from a template**, not hand-written, so that no existing fictional species is reproduced and every alien lens is traceable to its axis values.

| Template slot    | Generation rule                                                                                                                                                                                                                       |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Prototype vector | Nearest human archetype (for UI analogy) and the offsets in a, o, d, i, s, l, plus hidden axes `x_1, x_2` (e.g. individuation, temporal discounting)                                                                                  |
| Verbs            | Union of verb families (§6) whose prerequisites hold for the species' biology (e.g. no "marry" verb for non-sexual reproducers); one or two **species-specific verbs** generated from the hidden axes                                 |
| Information      | `InfoMode` chosen by the species' communication technology; **opaque to the player** until xenology research reduces the variance of the estimated valuation (σ shrinks with Knowledge of Partner)                                    |
| Agency currency  | The same five stocks (§2.3), with different weights: a high-individuation species foregrounds `S_c` among peers; a hive-like species foregrounds `S_a` and `S_l`; a long-lived species may have a discount factor that reshapes `S_k` |
| Success metrics  | Derived from the valuation function the player discovers; the Galactic Ledger compares by each civilization's own yardstick and by shared indicators                                                                                  |
| Crisis deck      | Generated by the simulation (the same models: secular cycles, instability, schism) with the species' parameters; the player sees the crisis as an event with an alien cause tag                                                       |
| Tempo            | From the species' life history and clock: a long-lived species has slow ticks                                                                                                                                                         |
| Law procedure    | Template: choose from the human set (consensus, decree, assembly, algorithmic, ...) as a base, then modify by hidden axes; the translation is imperfect and must be discovered ([LegalCode.md](./LegalCode.md) §9)                    |
| UI paradigm      | A "decoded glossary" screen showing what has and has not been understood; partially decoded values appear with wide uncertainty bands                                                                                                 |

## 6. Verbs: Shared and Unique

### 6.1 Verb families

All verbs belong to a small set of **families** that share the underlying simulation hooks (so that the engine, the AI and the UI reuse components), but each archetype implements them with different costs, constraints and side effects.

| Family              | Core meaning                                                       |
| ------------------- | ------------------------------------------------------------------ |
| F1 Extract          | Take resources from the population (tribute, tax, rent, levy)      |
| F2 Allocate         | Distribute resources (gifts, rations, subsidies, plan allocations) |
| F3 Build            | Create infrastructure, monuments, institutions                     |
| F4 Delegate         | Appoint agents, grant offices or fiefs, create councils            |
| F5 Legislate        | Change laws and rules ([LegalCode.md](./LegalCode.md))             |
| F6 Coerce and fight | Police, raid, levy, wage war                                       |
| F7 Exchange         | Open channels and protocols with other polities                    |
| F8 Legitimate       | Ritual, feasts, propaganda, ideology, public relations             |
| F9 Survey           | Gather information (census, spies, audits, sensing)                |
| F10 Steer           | Indirect regulation of markets, credit, expectations               |
| F11 Plan            | Direct design of production, rules or objective functions          |

### 6.2 Matrix

● core (same mechanics, differing parameters), ○ variant (family exists with substantially different mechanics), ★ unique to the archetype (the family's central verb exists nowhere else), – absent.

| Archetype                    | F1  | F2  | F3  | F4  | F5  | F6  | F7  | F8  | F9  | F10 | F11 |
| ---------------------------- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Band egalitarianism          | –   | ★   | –   | –   | ○   | ○   | ○   | ●   | –   | –   | –   |
| Chiefdom / big-man           | ○   | ★   | ○   | ○   | ○   | ○   | ○   | ●   | –   | –   | –   |
| Nomadic confederation        | ○   | ○   | –   | ○   | ○   | ★   | ★   | ○   | ○   | –   | –   |
| Early / archaic state        | ●   | ●   | ●   | ●   | ○   | ●   | ○   | ●   | ○   | –   | ○   |
| Tributary empire             | ●   | ●   | ●   | ●   | ●   | ●   | ○   | ●   | ★   | –   | –   |
| City-state republic          | ○   | ○   | ●   | ○   | ★   | ●   | ●   | ○   | ○   | ○   | –   |
| Theocracy                    | ●   | ○   | ●   | ●   | ○   | ○   | ○   | ★   | ○   | –   | –   |
| Feudal polity                | ○   | ○   | ○   | ★   | ○   | ★   | ○   | ●   | ○   | –   | –   |
| Mercantile absolutism        | ●   | ●   | ●   | ●   | ●   | ●   | ●   | ○   | ●   | ○   | –   |
| Colonial company-state       | ○   | ○   | ●   | ○   | ○   | ○   | ●   | –   | ○   | ○   | –   |
| Liberal market capitalism    | ●   | ○   | ●   | ○   | ●   | ●   | ●   | ○   | ●   | ★   | –   |
| CME / social democracy       | ●   | ●   | ●   | ○   | ●   | ○   | ●   | ○   | ●   | ●   | ○   |
| Developmental state          | ●   | ○   | ●   | ●   | ●   | ●   | ●   | ○   | ●   | ●   | ★   |
| Central planning             | ●   | ●   | ●   | ●   | ●   | ●   | ○   | ○   | ○   | –   | ★   |
| Market socialism             | ●   | ●   | ●   | ○   | ●   | ○   | ○   | ○   | ●   | ●   | ○   |
| Corporatist authoritarianism | ●   | ●   | ●   | ●   | ●   | ●   | ○   | ★   | ○   | ○   | ○   |
| Single-party mobilizational  | ●   | ●   | ●   | ★   | ●   | ●   | ○   | ★   | ○   | –   | ○   |
| Petro- / rentier state       | ○   | ★   | ●   | ○   | ○   | ●   | ●   | ○   | ○   | ○   | –   |
| Cybernetic planning          | ●   | ●   | ●   | ○   | ●   | ○   | ○   | –   | ★   | ○   | ★   |
| Corporate sovereignty        | ○   | ○   | ●   | ○   | ★   | ○   | ●   | ○   | ●   | ●   | –   |
| Algorithmic technocracy      | ●   | ●   | ●   | ○   | ★   | ○   | ○   | ○   | ●   | ○   | ○   |
| Post-scarcity commons        | –   | ●   | ●   | ○   | ★   | –   | ●   | ○   | ●   | –   | ★   |

### 6.3 Unique verbs and lending rules

| Archetype                    | Examples of unique verbs                                                   | Lends to secondary lens                                  |
| ---------------------------- | -------------------------------------------------------------------------- | -------------------------------------------------------- |
| Band egalitarianism          | Split or merge the band; hold a leveling ritual; propose by consensus      | Consensus-building verbs to any assembly-based archetype |
| Chiefdom / big-man           | Host redistributive feast; call in gift-debts                              | Feast verb to tributary, theocracy, feudal               |
| Nomadic confederation        | Move herds; extort tribute from neighbors; acclaim a khan                  | Mounted levy to tributary and feudal after conquest      |
| Early / archaic state        | Run storehouse; establish writing and standards                            | Record verbs to every literate state                     |
| Tributary empire             | Rotate governors; resettle populations; open ports of trade                | Census and cadastral survey to all states                |
| City-state republic          | Ostracize; assign liturgies; draw lots                                     | Assembly verbs to liberal, CME, commons                  |
| Theocracy                    | Proclaim doctrine; license or condemn innovation; call a council           | Doctrinal verbs to any state with a strong church        |
| Feudal polity                | Grant fief; call vassal levy; charter a town                               | Delegation to developmental, company-state               |
| Mercantile absolutism        | Sell offices; grant monopolies; farm taxes                                 | Chartering to company-state                              |
| Colonial company-state       | Negotiate concession; pay dividends; seek charter renewal                  | Joint-stock verbs to corporate sovereignty               |
| Liberal market capitalism    | Appoint the central-bank governor; antitrust; bail out                     | Market steering to CME, developmental, post-scarcity     |
| CME / social democracy       | Convene tripartite bargaining; codetermination                             | Pacts to corporatist authoritarian (imposed form)        |
| Developmental state          | Conditional credit; export targets                                         | Targeting to planning, petro-states diversifying         |
| Central planning             | Draft plan; set material balances; priority sector                         | Planning verbs to developmental, cybernetic              |
| Market socialism             | Federal investment funds; council framework                                | Worker voice to CME and commons                          |
| Corporatist authoritarianism | Dissolve or recognize a peak association; arbitrate by decree              | Organization verbs to single-party                       |
| Single-party mobilizational  | Run campaigns; manage cadre list; mass organizations                       | Mobilization to planning, corporatism                    |
| Petro- / rentier state       | Distribute rents; run wealth fund; set export quotas                       | Fund verbs to developmental, liberal                     |
| Cybernetic planning          | Set objective function; allocate compute; audit models                     | Real-time steering to algorithmic, commons               |
| Corporate sovereignty        | Issue citizenship shares; board elections; acquire jurisdictions           | Governance-by-contract to colony charters                |
| Algorithmic technocracy      | Set value specification; commission audit; roll back                       | Option exploration to liberal, CME, commons              |
| Post-scarcity commons        | Write executable rules; value charters for AI stewards; reputation systems | Rule editor to all future archetypes                     |

Lending rule: a secondary archetype with weight `w_k ≥ 0.25` lends up to **two** verbs per family it owns uniquely, at a cost multiplier `1 + (1 − w_k)` (unfamiliar tools are clumsy, which models the cost of learning and of institutional mismatch). Lent verbs are revealed progressively ("dual power" disclosure, RegimeSystem §7).

## 7. Transition Graph

Edges are **typical, not obligatory** (P3): each means "this pathway has occurred or is plausible"; its trigger is in the edge label. The graph is a design aid for event and AI authors; the simulation moves along it only through the vector dynamics of [RegimeSystem.md](./RegimeSystem.md) §7.

```mermaid
flowchart LR
  subgraph Pre["Pre-state and early"]
    Band["Band"]
    Chief["Chiefdom"]
    Nomad["Nomadic confed."]
    Early["Archaic state"]
  end
  subgraph Agrarian["Agrarian and early modern"]
    Trib["Tributary empire"]
    City["City-state republic"]
    Theo["Theocracy"]
    Feud["Feudal polity"]
    Merc["Mercantile absolutism"]
    Comp["Company-state"]
  end
  subgraph Modern["Industrial and modern"]
    Lib["Liberal capitalism"]
    CME["CME / Social democracy"]
    Dev["Developmental state"]
    Plan["Central planning"]
    MSoc["Market socialism"]
    Corp["Corporatist authoritarian"]
    Party["Single-party mobilizational"]
    Petro["Petro / rentier"]
  end
  subgraph Future["Future"]
    Cyber["Cybernetic planning"]
    CorpS["Corporate sovereignty"]
    Algo["Algorithmic technocracy"]
    Comm["Post-scarcity commons"]
  end
  Band -->|"surplus + circumscription"| Chief
  Band -->|"herds + horse"| Nomad
  Chief -->|"war + ideology"| Early
  Chief -->|"famine, fission"| Band
  Nomad -->|"conquest dynasty"| Trib
  Nomad -->|"fragmentation"| Band
  Early -->|"consolidation"| Trib
  Early -->|"palace collapse"| City
  Early -->|"priestly capture"| Theo
  Early -->|"collapse"| Chief
  Trib -->|"fragmentation"| Feud
  Trib -->|"flight, collapse"| Band
  Trib -->|"church capture"| Theo
  Trib -->|"fiscal reform"| Merc
  Trib -->|"revolution from above"| Dev
  Trib -->|"revolution"| Plan
  Trib -->|"revolution"| Party
  Feud -->|"centralization"| Merc
  Feud -->|"communes"| City
  Feud -->|"reunification"| Trib
  Feud -->|"Meiji-type reform"| Dev
  City -->|"hegemon, tyrant"| Trib
  City -->|"constitutional settlement"| Lib
  City -->|"oligarchic coup"| Feud
  Theo -->|"secularization"| Lib
  Theo -->|"secular rulers"| Feud
  Merc -->|"constitutional revolution"| Lib
  Merc -->|"chartering"| Comp
  Comp -->|"nationalization"| Trib
  Comp -->|"decolonization"| Dev
  Comp -->|"decolonization"| Party
  Comp -->|"reform at home"| Lib
  Lib -->|"crisis + mass politics"| CME
  Lib -->|"crisis + coup"| Corp
  Lib -->|"war economy"| Plan
  Lib -->|"privatized sovereignty"| CorpS
  Lib -->|"delegation to AI"| Algo
  CME -->|"liberalization"| Lib
  CME -->|"abundance"| Comm
  Dev -->|"democratization"| Lib
  Dev -->|"democratization"| CME
  Dev -->|"authoritarian turn"| Corp
  Plan -->|"reform"| MSoc
  Plan -->|"reform"| Dev
  Plan -->|"shock therapy"| Lib
  Plan -->|"resource dependence"| Petro
  Plan -->|"information capacity"| Cyber
  Party -->|"nationalization"| Plan
  Party -->|"pact with capital"| Corp
  Party -->|"transition"| Lib
  MSoc -->|"1990s transition"| Lib
  MSoc -->|"re-centralization"| Plan
  Corp -->|"democratic transition"| CME
  Corp -->|"growth strategy"| Dev
  Corp -->|"party-state"| Party
  Petro -->|"diversification"| Dev
  Petro -->|"revolution in religion"| Theo
  Petro -->|"price collapse"| Party
  Cyber -->|"abundance + trust"| Comm
  Cyber -->|"human ratification"| Algo
  CorpS -->|"public law reasserted"| Lib
  CorpS -->|"firm converted"| Comm
  Algo -->|"deliberative control"| Comm
  Algo -->|"privatized"| CorpS
  Comm -->|"collapse, colony drift"| Band
```

Every archetype has at least one outgoing edge (RegimeSystem §9, "no regime is a dead end"). Several edges are **bidirectional in practice** (Liberal ↔ CME, Band ↔ Chiefdom), which is the opposite of a ladder. Edges that involve deaths and atrocities (revolutions, coups) are handled by [EventsAndNarrative.md](./EventsAndNarrative.md) with the content policy.

## 8. Changes to the Six Archetypes in RegimeSystem.md

| Archetype             | Change                                                                                                                                                                                                                      |
| --------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| All six               | Agency currency re-expressed through the five stocks (§2); names kept as UI labels. Vectors extended with o, i, l. InfoMode names unified (§4)                                                                              |
| Band                  | Added `send a message-bearer` verb and risk pooling (Henrich, 2016); consensus defined as `S_c` over all adults with a threshold near 0.8; tempo clarified                                                                  |
| Tributary             | Mandate defined as `S_l` + `S_a` + `S_f`; added "open ports of trade" verb (link to InterRegimeExchange); Wittfogel noted as contested                                                                                      |
| Feudal                | Favor defined as `S_c` among great vassals weighted by military strength plus `S_k` (oath-keeping); added "demand relief and aid" and "adjudicate in the royal court" verbs                                                 |
| Liberal capitalism    | Political capital defined as `S_c` + fiscal space `S_f` constrained by `S_k`; added regulatory capture to the crisis deck; "legitimacy cost" of SOEs replaced by a coalition cost                                           |
| Central planning      | Plan authority = `S_c` (Central Committee cohesion), information capacity = `S_a`; added the single-party lens as the usual secondary                                                                                       |
| Post-scarcity commons | Trust = `S_c` + `S_l` (Ostrom-type compliance without enforcement); added exit of high-capacity factions as a crisis; rule editor made explicit as the UI of **executable rules** (see [LegalCode.md](./LegalCode.md) §3.2) |

## 9. Realism vs. Abstraction

| Where we abstract                             | Why                                                                                                                                   | Mitigation                                                                                 |
| --------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| Single prototype vector per archetype         | Archetypes are heterogeneous in history (e.g. "feudalism" varied widely; the term is itself contested, Ganshof, 1944; Reynolds, 1994) | Basins not points; hysteresis; secondary lenses; era- and region-specific variants as data |
| Scalarizing `S_c`, `S_a`, `S_k`, `S_f`, `S_l` | A player needs a decision budget; groups and agents are distributions                                                                 | Constraint view shows the underlying distribution; every change has a trace                |
| Verb cost vectors                             | Costs of historical actions are not measured                                                                                          | Calibrated against Seshat-type data and historical case studies; shown as ranges           |
| Future archetypes                             | No data; they are speculative                                                                                                         | Labeled speculative; grounded in analogues and literature on prototypes                    |
| Pathology lists                               | Complete crisis decks cannot be exhaustive                                                                                            | The crisis deck is an event-source prior, with emergent crises from the simulation         |
| Group names (e.g. "great vassals")            | Hide variation in power and interest within groups                                                                                    | Individuals appear when they matter (heirs, ministers, great vassals) as named agents      |
| Hidden alien axes                             | Alien societies are unknowable a priori                                                                                               | Generated by the same engine; the player's uncertainty is honest                           |

## 10. Proposed Changes to Existing Docs

- **RegimeSystem.md**: (1) add the five stocks of §2 as the definition of "agency currency"; (2) replace the "Archetype classification" distance with the weighted multi-component distance (§3.1) once the code carries `o, i, l`; (3) extend §6 (summary table) to link to this catalog and drop the duplicated summary rows; (4) rename InfoModes per §4.
- **CoreSimulation.md**: add stock-flow accounts for `S_c, S_a, S_k, S_f, S_l` to the polity entity.
- **InterRegimeExchange.md**: add "Gains capture" columns for the new archetypes (company-state, petro-state, developmental state); add a compatibility column for those archetypes.
- **Code**: `Archetype` enum to be extended in stages (S1 needs Tributary, Feudal, Liberal, Planning, plus Mercantile and Company-state for 1840s Europe/Asia and CME / Developmental / Market socialism / Single-party for the 20th century). `RegimeVector` gets `infrastructural`, `ownership: [f64; 4]` and `legitimacy: [f64; 4]`.
- **Overview.md**: Replace the list of agency currencies in §3 ("consensus, mandate, favor, political capital, plan authority, trust") with the statement that the currencies are names for real stocks.
