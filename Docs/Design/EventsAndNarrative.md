# Events and Narrative

> Design draft v0.2. Japanese version: [EventsAndNarrative.ja.md](./EventsAndNarrative.ja.md). Overview: [Overview.md](./Overview.md)

## 1. Role and Principles

Events and narrative are where the simulation becomes a story the player recognizes as _history_. Under the design priority (realism > immersion > plausibility > entertainment) they obey four rules:

| Rule                                     | Meaning                                                                                                                                                                                                                               |
| ---------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| E1 State, not date                       | Human events occur because the simulated state makes them likely, never because a calendar says so. Only natural and astronomical drivers may be date-pinned (§2.3).                                                                  |
| E2 Events are patterns, not magic        | An event may name, detect or sample a situation, but its effects flow through ordinary simulation variables so that the Why? trace ([UserInterface.md](./UserInterface.md) §7) can explain them. No event edits state "from nowhere". |
| E3 Grounded in the historical record     | Every template cites real cases and the literature behind its mechanism, and carries an evidence grade.                                                                                                                               |
| E4 Narrative reports; it does not decide | Chronicles and reports are generated from simulation facts and the regime's voice; they never introduce facts, and the narrative layer never feeds back into the simulation.                                                          |

## 2. Event System

### 2.1 Options

| Option | Description                                                                                                                                                                                                        | Pros                                                             | Cons                                                                                                              |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| A      | **Scripted historical timeline**: events at their real dates (e.g. fixed 1914, 1929)                                                                                                                               | Familiar; easy to author; great set pieces                       | Violates P3 and E1; rails the player; contradicts a counterfactual sandbox; "history happens regardless of state" |
| B      | **Purely emergent**: no event objects; the player reads raw state changes                                                                                                                                          | Maximal fidelity                                                 | Low legibility and immersion; no points of decision framed as situations                                          |
| **C**  | **Emergent simulation with historically grounded event templates triggered by state**: the simulation produces pressures; templates recognize, name and sometimes sample them, then offer lens-appropriate choices | Legible and immersive; consistent with P3, P5; dates are outputs | Template authoring and calibration cost; risk of "template-shaped history"                                        |

**Recommendation: C.** A template is a **situation recognizer plus a decision frame**. It is a lens through which the world is narrated, and there are fewer templates than the combinatorics of states; the simulation supplies variation.

### 2.2 Pipeline

```mermaid
flowchart LR
  S["World state<br/>(tracked variables, networks)"] --> M["Monitors<br/>(predicates, hazards)"]
  X["Exogenous drivers<br/>(climate, volcanism, astronomy)"] --> M
  M --> T["Template matching<br/>(preconditions + hazard)"]
  T --> I["Instantiation<br/>(bind actors, places)"]
  I --> D["Delivery<br/>(via channel + delay, lens-filtered)"]
  D --> C["Choice frame<br/>(verbs, costs, delay)"]
  C --> E["Effects through<br/>simulation levers"]
  E --> S
  E --> L["Event log + cause records"]
  L --> N["Narrative generation<br/>(chronicle, report)"]
```

- **Two template kinds.** **Detected** templates label a pattern the simulation already produced (a famine when excess mortality passes a threshold; a succession crisis when a ruler dies without a settled heir). They create the decision frame, not the cause. **Sampled** templates draw stochastic shocks from hazards (a plague arrival, a harvest failure, an assassination attempt) whose rate depends on state.
- **Hazard model.** For template _k_ with covariates _z_ (state indicators, normalized), the instantaneous rate is `h_k = h0_k × exp(Σ_j β_kj × z_j)` per year of in-game time, and the per-tick probability is `p = 1 − exp(−h_k × Δt)`. Baseline `h0_k` and coefficients `β_kj` are calibrated against the historical databases (Seshat; Turchin et al., 2015) and the cited literature. Draws use the per-subsystem seeded streams ([Multiplayer.md](./Multiplayer.md) §6.2).
- **Exposure is the state.** A tributary state with a high elite-overproduction index has a higher hazard of fiscal crisis (Turchin & Nefedov, 2009; Goldstone, 1991). The player can see (in their lens-filtered way) the warning signals, which is what a historian of the time might have noticed.
- **Director for presentation only.** To avoid notification overload, a presentation director may _batch, defer and order_ already-occurred events (see [UserInterface.md](./UserInterface.md) §9). It never changes whether an event happens. Pacing control of causality (a "dramatic director") is rejected as unrealistic.
- **Persistence and chains.** Templates can set **situation flags** that remain in the state (a regency, a debt overhang) and alter later hazards; chains emerge from this state rather than from scripted sequences.

### 2.3 Date-Pinned Exogenous Drivers

| Option | Description                                                                                                   | Pros                                                             | Cons                                     |
| ------ | ------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- | ---------------------------------------- |
| A      | Pinned to the real record (e.g. the 1815 Tambora eruption and the cold year after; eclipses; sea-level curve) | Realistic world; comparable to history                           | Replays face identical shocks            |
| B      | Randomized from the same distributions                                                                        | Variety                                                          | Loses historical anchoring               |
| **C**  | **Pinned by default; "alternate nature" option randomizes**                                                   | Both; consistent with the sea-level curve (Lambeck et al., 2014) | Needs paleoclimate and volcanic datasets |

**Recommendation: C.** Natural drivers (volcanic forcing, climate reconstructions, astronomical events, sea level) are the _only_ date-pinned items; their human effects come from the simulation. Pinned drivers appear in the chronicle as natural facts.

## 3. Event Template Schema

| Field             | Content                                                                                                                                          |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `id`              | Stable identifier (`crisis.tributary.fiscal_collapse`)                                                                                           |
| `kind`            | Detected / Sampled / Exogenous                                                                                                                   |
| `category`        | Natural, Structural, Institutional, Diplomatic, Dynastic, Technological, Cultural, Economic, Epidemic, Military, Regime-transition, Space, Alien |
| `lens_tags`       | Archetypes for which this is an eligible crisis or situation (the lens crisis deck)                                                              |
| `era_prior`       | Soft prior over eras (a weight, not a gate): plausibility, e.g. banking panics presuppose credit instruments                                     |
| `preconditions`   | Predicates over state, e.g. `fiscal_stress > 0.7 and elite_overproduction > 0.6`; may refer to institutions that must exist                      |
| `hazard`          | `h0` and covariate coefficients (Detected templates use thresholds)                                                                              |
| `bindings`        | How actors and places are selected (e.g. the most indebted vassal; the province with the lowest legibility)                                      |
| `perceived_by`    | Who learns and through which channel; delay rule; perception vocabulary ([UserInterface.md](./UserInterface.md) §6)                              |
| `perceived_cause` | The in-fiction explanation(s) the persona may hold (omens, treachery, divine anger, market panic), keyed by culture                              |
| `choices[]`       | Each: verb, cost (agency currency and other), delay, availability by lens/state, expected-effect range                                           |
| `effects[]`       | Changes expressed as **simulation levers** (rates, stocks, flags), each with a cause tag for the Why? trace                                      |
| `follow_ups`      | Situation flags set; hazards modified                                                                                                            |
| `cooldown`        | Saturation rule so one situation does not trigger duplicates                                                                                     |
| `analogues[]`     | Real cases (name, period, region) with citations                                                                                                 |
| `evidence`        | A: well-documented mechanism; B: contested; C: speculative (shown in the Archive)                                                                |
| `sensitivity`     | Content tier 0–3 (§9) and the review record                                                                                                      |
| `counterfactual`  | Anchors linking to real-history events (§8)                                                                                                      |
| `text_keys`       | Localization keys; variants; voice slots                                                                                                         |
| `calibration`     | Target frequency per century by archetype and era for testing                                                                                    |

Sample (abridged YAML):

```yaml
id: crisis.tributary.fiscal_collapse
kind: Sampled
lens_tags: [Tributary]
era_prior: { antiquity: 1.0, postclassical: 1.0, early_modern: 0.8 }
preconditions:
  all:
    - granary_ratio < 0.5 # reserves / annual need
    - elite_overproduction > 0.6
hazard:
  h0: 0.004 # per year
  beta: { fiscal_stress: 1.8, real_wage_decline: 1.1, legibility_gap: 0.9 }
perceived_by: { channel: memorial, delay: courier }
perceived_cause: { default: [heaven_displeased, corrupt_officials] }
choices:
  - verb: cut_court_expenses
    cost: { mandate: 8 }
    effect_range: { fiscal_stress: [-0.15, -0.05] }
  - verb: raise_quotas
    cost: { mandate: 3 }
    effect_range:
      { fiscal_stress: [-0.10, 0.00], peasant_flight_hazard: [+0.2, +0.6] }
effects:
  - lever: tax_arrears
    delta: +0.12
    cause: structural.secular_cycle
analogues:
  - {
      name: "Late Ming fiscal crisis",
      period: "1620s–1640s",
      region: East Asia,
    }
evidence: B
sensitivity: 1
```

## 4. Event Taxonomy and Frequencies

| Category           | Examples                                                    | Driver                                                                         | Notes                                            |
| ------------------ | ----------------------------------------------------------- | ------------------------------------------------------------------------------ | ------------------------------------------------ |
| Natural            | Drought, flood, volcanic winter, sea-level rise, eclipse    | Exogenous drivers (pinned) with local sampling                                 | Human effects are simulated                      |
| Structural         | Secular-cycle crisis, resource overshoot                    | Stock-flow thresholds (Turchin & Nefedov, 2009)                                | Slow; warning signals provided                   |
| Institutional      | Succession dispute, vassal revolt, parliamentary deadlock   | Law/legitimacy tension, power balances ([LegalCode.md](./LegalCode.md))        | Choices tie to the lens law procedure            |
| Economic           | Banking panic, shortage, currency crisis, black-market boom | Credit growth (Minsky, 1986); shortage (Kornai, 1980)                          | Need relevant institutions                       |
| Epidemic           | Plague arrival, endemic burden                              | Contact networks and population density                                        | See [MapAndPopulation.md](./MapAndPopulation.md) |
| Diplomatic         | Envoy request, border incident, protocol breach             | Channel states, trust ([InterRegimeExchange.md](./InterRegimeExchange.md))     | Generated from channel and trust variables       |
| Military           | Mutiny, siege, rout, logistics failure                      | War engine ([WarAndDiplomacy.md](./WarAndDiplomacy.md))                        | Reports delayed by distance                      |
| Cultural/religious | Schism, heresy, prophetic movement, language shift          | Culture and belief dynamics ([CultureAndReligion.md](./CultureAndReligion.md)) | Not scripted conversions                         |
| Technological      | Diffusion of a skill; loss under isolation; breakthrough    | Knowledge graph ([Technology.md](./Technology.md))                             | Regression is possible (Henrich, 2004)           |
| Regime transition  | Dual power, coup, reform                                    | Hysteresis ([RegimeSystem.md](./RegimeSystem.md) §7)                           | Triggers lens-switch onboarding                  |
| Space/alien        | Colony drift, light-lag crisis, first contact               | [SpaceAndXenology.md](./SpaceAndXenology.md)                                   | Same templates with alien parameters             |

**Pacing target** (to be tuned by telemetry): player-facing choice events per in-game decade and per hour of play are lens-dependent: bands see few heavy events; planners see frequent bulletins and rare crises. Frequency is tested against the calibration field of each template using headless AI runs (the balancing aid in `histsim_core/examples`).

## 5. Crisis Decks by Archetype

A **crisis deck** is the set of templates eligible for a lens ([RegimeSystem.md](./RegimeSystem.md) §4). Each deck is built from the literature's pathologies for that regime, with no regime exempt (P6). Severity is graded (warning, crisis, breakdown) so that early signals are visible and mitigation is possible; outcomes are not pre-decided.

| Archetype                 | Crisis (template)                          | State trigger / hazard drivers                                     | Presentation (perceived as)                           | Typical responses and trade-offs                                | Historical analogues                                     |
| ------------------------- | ------------------------------------------ | ------------------------------------------------------------------ | ----------------------------------------------------- | --------------------------------------------------------------- | -------------------------------------------------------- |
| **Band**                  | Climate shock and famine                   | Resource yield shock vs. stored reserves                           | "The animals did not return"                          | Migrate, split, appeal to neighbors (gift), ritual              | Younger Dryas and Holocene shifts                        |
|                           | Fission                                    | Group size above ceiling; tension from disputes                    | "The camp is too large to hold one fire"              | Split with kin ties intact; relocate                            | Fission-fusion in foragers (Boehm, 1999)                 |
|                           | Feud spiral                                | Unresolved killing, honor debts                                    | "Blood calls for blood"                               | Compensation, exile, marriage ties                              | Ethnographic feuds                                       |
|                           | Cultural loss under isolation              | Effective population below threshold                               | "Nobody remembers how to make the net"                | Seek contact, intermarriage, travel                             | Tasmania (Henrich, 2004)                                 |
|                           | Encounter with expanding farmers/states    | Neighbor expansion, disease                                        | "Strangers with fields"                               | Withdraw, trade, ally, accept tribute (protocol choice)         | Frontier cases (Scott, 2009)                             |
| **Tributary**             | Secular-cycle fiscal crisis                | Elite overproduction, declining real wages, fiscal stress          | Memorial: "granaries are empty; heaven is displeased" | Cut court spending, raise quotas (costs: flight), reform census | Late Ming; Roman third century (Turchin & Nefedov, 2009) |
|                           | Peasant flight to the hills                | Quota pressure, legibility drop, uplands available                 | "Households no longer in the registers"               | Amnesty, garrison, resettle                                     | Zomia (Scott, 2009)                                      |
|                           | Succession crisis                          | No settled heir, rival claimants                                   | "The palace is divided"                               | Ritual legitimization, purge, concession                        | Dynastic interregna                                      |
|                           | Overextension                              | Reach exceeds logistics and legibility                             | "The frontier asks again for grain"                   | Retrench, delegate, fortify                                     | Roman and Chinese frontier policy                        |
|                           | Governor capture                           | Weak inspections, long distance                                    | "The province is loyal in name"                       | Rotation, inspectors (cost: attention)                          | Provincial warlordism                                    |
| **Feudal**                | Vassal revolt / overmighty subject         | Debt of favor, weak demesne, grievance                             | "Count X has not come to court"                       | Concession, war, marriage                                       | Magna Carta crisis (1215)                                |
|                           | Succession war                             | Disputed claims, divisible inheritance                             | "Two kings in one kingdom"                            | Arbitration, coalition                                          | Anarchy (England, 12th c.)                               |
|                           | Conflict with the church                   | Competing authority over appointments                              | "The bishop denies the rite"                          | Compromise, appeal, coercion                                    | Investiture controversy                                  |
|                           | Plague shock                               | Contact and density; labor scarcity changes bargaining             | "Villages empty; wages rise"                          | Labor laws, concessions (drift risk)                            | Black Death and the 1381 revolt                          |
|                           | Chartered towns outgrow lords              | Merchant wealth, charter terms                                     | "The burghers keep their own court"                   | Taxes, new charters                                             | Communes and assemblies (Acemoglu & Robinson, 2019)      |
| **Liberal capitalism**    | Credit boom and bust                       | Leverage, asset prices, interest rates                             | Indicators and "the market fell" with lag             | Bailout (moral hazard), monetary action, austerity              | Panic of 1873; 1929; 2008 (Minsky, 1986)                 |
|                           | Inequality and populism                    | Rising concentration; stagnation; electoral cycle                  | Polls, protests                                       | Redistribution, repression, reform                              | Gilded Age and interwar politics (Piketty, 2014)         |
|                           | Capital flight                             | Policy uncertainty, interest differentials                         | "Reserves are draining"                               | Capital controls (drift), rates                                 | Currency crises                                          |
|                           | Electoral cycle distortion                 | Election timing; pressure for stimulus                             | Election countdown                                    | Delay reforms; accept costs                                     | Political business cycle (Nordhaus, 1975)                |
| **Central planning**      | Shortages, queues and hoarding             | Plan vs. capacity mismatch; soft budget constraint; price controls | Bulletins; queues; "deficit" goods                    | Reallocate, raise prices, allow limited markets (drift)         | Kornai (1980; 1986)                                      |
|                           | Ratchet and misreporting                   | Target setting from last output; incentives                        | Reports "fulfilled" with bands widening               | Inspections, new incentive schemes (costs)                      | Weitzman (1980)                                          |
|                           | Black-market expansion                     | Gap between administrative and shadow prices                       | Smuggling and "second economy"                        | Crackdown, legalization                                         | Late socialist second economies                          |
|                           | Cadre corruption and capture               | Bureaucratic opacity; factions                                     | Anti-corruption campaigns                             | Purge, transparency tech (compute)                              | Soviet OGAS episode (Gerovitch, 2008; Peters, 2016)      |
|                           | Consumer stagnation and legitimacy erosion | Priority to heavy industry                                         | Discontent, strikes                                   | Shift priorities, reform                                        | Eastern-bloc 1970s–80s                                   |
| **Post-scarcity commons** | Free-riding on scarce commons              | Weak rules and monitoring (Ostrom, 1990)                           | Resource gauges                                       | Rule revision                                                   | Commons governance cases                                 |
|                           | AI steward value drift                     | Opaque models; weak audit                                          | Audit anomalies                                       | Re-charter, interpretability                                    | Speculative (evidence C)                                 |
|                           | Apathy / crisis of meaning                 | Low engagement indicators                                          | Cultural indices                                      | Projects, exploration                                           | Speculative (evidence C)                                 |

Other archetypes' decks follow the summary table in [RegimeSystem.md](./RegimeSystem.md) §6 and are detailed in [ArchetypeCatalog.md](./ArchetypeCatalog.md): chiefdoms (competitive feasting overreach), nomadic confederations (succession fragmentation), city-states (factional strife), theocracies (schism and heresy), mercantile absolutism (sovereign debt), CME (fiscal strain, ageing), developmental states (conglomerate capture), market socialism (regional imbalance and inflation), corporatist authoritarianism (succession), corporate sovereignty (hostile takeover), cybernetic planning (model-error cascades), algorithmic technocracy (opacity).

**Rules for decks.**

- **No guaranteed doom.** A deck contains hazards, not scheduled collapses; collapse is one outcome of unmanaged pressure.
- **Mitigation has costs and realistic limits.** A response may fail, backfire (raising quotas increases peasant flight) or defer the problem.
- **Even-handedness.** Every regime has comparable crisis severity _in its own terms_; none is the "correct ending of history" (P6; Gerschenkron, 1962).
- **Cross-regime crises.** Contagion across borders (financial panic, epidemics, ideological contamination) travels through channels ([InterRegimeExchange.md](./InterRegimeExchange.md)).

## 6. Historical Figures

### 6.1 Options

| Option | Description                                                                                                                                                          | Pros                                          | Cons                                                    |
| ------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------- | ------------------------------------------------------- |
| A      | No real people; procedurally generated characters only                                                                                                               | No legal or ethical risk; no "great man" bias | Weak immersion; loses recognition and educational hooks |
| B      | Real figures scripted as in history                                                                                                                                  | Recognizable                                  | Violates E1 and P3                                      |
| **C**  | **Real deceased figures as simulated agents** with attributes inferred from the record, allowed to diverge; generated characters fill the rest; living persons never | Immersion, education, counterfactual play     | Source work; review burden; risk of mythologizing       |

**Recommendation: C, with strict rules.**

- **Evidence suggests individuals matter, but boundedly.** Leader deaths affect growth in autocracies far more than in constrained regimes (Jones & Olken, 2005); the design therefore gives figures real but bounded effects, strongest where institutional constraints are weakest (despotic power high, society power low). Structural pressures remain the main drivers (Turchin & Nefedov, 2009).
- **Figure = agent with uncertain attributes.** A figure card has: ability dimensions (administration, command, diplomacy, learning, charisma), each with a **range** reflecting source uncertainty; ideological positions on regime axes; kin and patronage ties; health and mortality hazard; a **historical anchor** (what the real person did). The anchor is used only for counterfactual labeling (§8), not for scripting: the simulated person may never rise, die early, or act otherwise.
- **Appearance conditions.** A named figure appears only when the simulated conditions for their rise exist (court position, social network, state of the polity). Otherwise the office is filled by a generated person of the same culture.
- **Naming and dating rule (see §9.5).** Named real figures are limited by time since death and by review: before 1900 by default; 1900–1990 only with review in an explicit historical mode; recently deceased as office-holders without names; living persons never.
- **Even-handedness.** Figures from all regimes and regions are included; figure cards state evidence quality and contested interpretations (evidence grade A/B/C), and hagiographic sources are weighted down.
- **No deification and no victim instrumentalization.** Figures are neither heroes nor villains by label; descriptions use sourced facts. Victims of atrocities are not turned into named tokens for gameplay.
- **Generated figures.** Procedural names from culture-specific naming models; traits drawn from culture and regime; biographies are generated from simulation facts.

## 7. Narrative Generation

### 7.1 Goals

Give the player the **voice of the era**: a chronicle of what happened in the way that regime and culture would have recorded it, and an **after-action report** that bridges immersion and plausibility by comparing what was known with what was true.

### 7.2 Approaches

| Option | Description                                                                                                     | Pros                                                | Cons                                                                              |
| ------ | --------------------------------------------------------------------------------------------------------------- | --------------------------------------------------- | --------------------------------------------------------------------------------- |
| A      | Hand-authored text per event                                                                                    | Best prose                                          | Does not scale; repetitive; no world-specific details                             |
| **B**  | **Template and grammar based generation from simulation facts**, with voice parameters and distortion operators | Deterministic, localizable, fact-faithful, scalable | Prose quality depends on authoring; needs variety control                         |
| C      | LLM generation constrained by facts                                                                             | Fluent                                              | Hallucination risk; non-determinism; cost; licensing; safety for sensitive topics |

**Recommendation: B as the system of record.** An optional LLM stylistic rewrite (C) may be offered as a presentation-only layer for the player's own copy, never persisted as fact, never feeding the simulation, off for classroom and for sensitive tiers, and with all numbers and names locked. This is consistent with determinism ([Multiplayer.md](./Multiplayer.md) §6.2) and E4.

### 7.3 Pipeline

Following the narratological distinction between _fabula_ (what happened) and _sjuzhet_ (how it is told) used in narrative generation (Short & Adams, 2017; Evans & Short, 2014):

1. **Select facts** from the event log and cause records: events above a significance threshold, plus the contributions that the author could have known.
2. **Choose the author**: court annalist, temple scribe, rival envoy, merchant letter, party bulletin, oral storyteller, ministry yearbook, press, AI steward log. The author fixes the information available (the lens's epistemic filter, with delay) and the **bias profile**.
3. **Apply distortion operators** (rule-based and recorded so they can be revealed later): omit, inflate, deflate, attribute to omen or providence, scapegoat, euphemize, round, flatter, mythologize (oral compression).
4. **Realize** through localized templates and grammars with lexical variety and a recency memory that prevents repetition.
5. **Record provenance**: every sentence stores the fact ids it came from, so the Archive can show "chronicle vs. record".

| Author           | Era/regime            | Typical voice                          | Typical distortions                       |
| ---------------- | --------------------- | -------------------------------------- | ----------------------------------------- |
| Oral storyteller | Band                  | Mythic, memorable, formulaic           | Mythologize, compress time, moral framing |
| Court annalist   | Tributary, feudal     | Annals by year; omens; ritual language | Flatter, omen attribution, omit failures  |
| Temple scribe    | Theocracy, tributary  | Providential                           | Attribute to providence; exaggerate piety |
| Rival envoy      | Any                   | Dispatch to own court                  | Misread norms; deflate rival              |
| Merchant letter  | Trade states          | Practical, price-centered              | Rounding; selective                       |
| Press / yearbook | Industrial and modern | Dated reporting with statistics        | Partisan framing; publication lag         |
| Party bulletin   | Central planning      | Fulfillment language                   | Overreport; euphemism; blame saboteurs    |
| Steward log      | Post-scarcity         | Structured audit                       | Opacity; confidence statements            |

The **hindsight reveal** shows what the author omitted or bent ("the annals do not mention the famine in Province 7; your granary clerks recorded losses of about a third"). Distortion thus teaches about sources, a point central to historical thinking (Wineburg, 2001; White, 1973).

### 7.4 After-Action Report

At crises, regime changes, era boundaries and the end of a session the player can open a report with sections:

| Section        | Content                                                                                             |
| -------------- | --------------------------------------------------------------------------------------------------- |
| Situation      | What the realm looked like (as known at the time)                                                   |
| Decisions      | Player and delegate actions with their stated rationale                                             |
| What happened  | Outcomes, in the era voice                                                                          |
| Why            | Top causes from the trace, with responsibility tags (your decision, delegate, external, structural) |
| Known vs. true | What the lens showed against the real values (hindsight), highlighting blind spots                  |
| Divergence     | Differences from real history (§8)                                                                  |
| Analogues      | Real cases with citations                                                                           |

### 7.5 Quality Control

- **Fact fidelity test:** each generated sentence must trace to fact ids; automated checks compare numbers and names with the log.
- **Variety:** template variants chosen with recency memory; minimum distinct phrasing per event type.
- **Length control:** summary levels (line, paragraph, page).
- **Localization:** Japanese texts are authored (not machine-translated) with the voice appropriate to the period and culture; register notes live in the glossary ([UserInterface.md](./UserInterface.md) §14).

## 8. Counterfactual Labeling

The game is a sandbox in which history will diverge ([Overview.md](./Overview.md) §7; Apperley, 2018; Loban, 2021; Grufstedt, 2022). The player should always be able to learn **what diverged from real history, why, and how plausible the divergence is**, without the game policing divergence or rewarding fidelity.

### 8.1 Historical Baseline

A **historical baseline** database provides, for each period, anchors: polity existence and extent, regime archetype estimate, population (HYDE 3.2; Klein Goldewijk et al., 2017), polity-level attributes (Seshat; Turchin et al., 2015), key events, technologies, and persons, each with a source and evidence grade. The baseline is meta-knowledge. It is never used by the simulation or the AI, and it is shown to the player only in the Archive, in hindsight, and when the player opts in to spoilers.

### 8.2 Labels

| Label           | Meaning                                                                                                                                  |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| Matches history | A simulated outcome corresponding to a baseline anchor                                                                                   |
| Echo            | A different actor or time with a mechanism analogous to a real case ("like the Black Death, but in 1190")                                |
| Fork            | A real anchor event that did not occur; shows the first blocking condition ("the conditions for X failed because Y")                     |
| Alternate       | Emergent event with no real counterpart but with a plausible mechanism                                                                   |
| Unprecedented   | Outcome beyond any historical analogue (e.g. an industrial regime in a society lacking prerequisite knowledge); flagged for model review |

### 8.3 Divergence Tracking

- **Divergence index** `D_d(t)` per domain `d` (borders, regime, population, technology, events): normalized distance between simulated state and baseline, computed continuously and shown as a timeline in the Archive.
- **Branch points**: find the earliest decisions or random draws whose alteration plausibly changes an anchor. Exact counterfactual re-simulation is expensive; the design uses (1) **cause traces** to link a fork to the blocking condition and (2) optional **shadow runs** with the same seed and the player's inputs removed (AI regents only) at selected anchors to estimate whether the anchor would have happened without the player.
- **Plausibility check** for forks and "Unprecedented" cases follows criteria from counterfactual methodology: minimal rewrite, consistency with established theory and evidence, and proximity to what actors could have considered (Tetlock & Belkin, 1996; Lebow, 2010; Ferguson, 1997).
- **No fidelity reward.** The game neither rewards nor penalizes matching history (P3). Labels only inform.
- **Spoiler control.** Players who do not want to know the real outcomes keep baseline panels hidden until the Archive.

## 9. Content Policy for Sensitive History

### 9.1 Principles

| #   | Principle                                                | Meaning                                                                                                                                                                                                 |
| --- | -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| C1  | Representation is not endorsement                        | The simulation includes what happened, including its injustices; this is necessary for realism and for P6.                                                                                              |
| C2  | **Atrocities are consequences, never optimal mechanics** | No verb whose purpose is atrocity; harms appear as outcomes of systems and choices, with costs visible. No scoring or progression is gained from them (§9.3).                                           |
| C3  | Human cost is visible                                    | Suffering and loss appear in the same ledgers as gains, in the Era Ledger's common welfare indicators, and in the narrative from the perspective of those affected.                                     |
| C4  | No glorification, no gamification of suffering           | No celebratory audio, rewards, achievements or tropes ("exterminate") attached to atrocities (Ford, 2016).                                                                                              |
| C5  | Perspective plurality                                    | Events can be viewed through other lenses in the Archive; indigenous, colonized and enslaved societies are actors with lenses and agency, not obstacles or resources (Mukherjee, 2018; Hammar, 2017).   |
| C6  | Evidence over ideology                                   | Each sensitive template has sourced mechanisms, evidence grade, and contested points marked.                                                                                                            |
| C7  | Even-handedness across regimes                           | The same standard of consequence applies to any regime's mass harms (colonial famines, collectivization famines, wartime atrocities), with no regime treated as exempt or uniquely condemned by design. |
| C8  | No essentializing                                        | Groups are not given inherent traits; differences come from institutions, ecology and history.                                                                                                          |
| C9  | Dignity and living memory                                | Respect for descendants and affected communities; no mockery of victims or sacred matters; recent events handled with extra care.                                                                       |
| C10 | Honesty, not sanitization                                | The game does not erase atrocities; settings can lower _graphic granularity_ but never remove the fact of harm.                                                                                         |

### 9.2 Content Tiers

| Tier | Scope                                                                                                                                                                                                                 | Handling                                                                                                       |
| ---- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| 0    | Ordinary history (trade, farming, administration)                                                                                                                                                                     | Standard review                                                                                                |
| 1    | Contested politics and religion, ideology, succession disputes, economic doctrines                                                                                                                                    | Review by two reviewers; evidence notes                                                                        |
| 2    | Systemic coercion: slavery, serfdom, forced labor, colonial extraction, famines linked to policy, wartime plunder                                                                                                     | Mandatory expert review; consequence ledger required; victim-perspective text required; no player-optimal path |
| 3    | Mass atrocity: massacres, ethnic cleansing, genocide, deliberate mass starvation                                                                                                                                      | Mandatory expert and community review; no player verb; documentary tone; content note; classroom controls      |
| 4    | Contemporary: living persons, current disputes, ongoing conflicts, near-future politics                                                                                                                               | Anonymization and fictionalization rules (§9.5); legal review                                                  |
| X    | Prohibited: sexual violence depiction, graphic torture or gore, child harm, instruction-like content on violence or hate; recruitment-style propaganda for extremist movements; slurs outside quoted, annotated voice | Not implemented                                                                                                |

### 9.3 Mechanical Rules for Atrocities

The central challenge: realism says some atrocities were profitable or effective for perpetrators in narrow terms (Fogel-style accounting of slavery's profitability is debated; terror sometimes produced short-run submission), and the priority list puts realism first, but the owner's policy forbids making atrocity the optimal mechanic. The resolution is to model them honestly _and completely_, so that the full ledger is never favorable.

| Rule                               | Specification                                                                                                                                                                                                                                                                                                                                            |
| ---------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| No atrocity verbs                  | No "genocide", "exterminate" or "enslave population" action. Law clauses (e.g. permit or abolish coerced labor, citizenship and status rules, rules of war conduct) are the lever; the _institution_ is a state of the world, with its causes and effects                                                                                                |
| Emergent harm with causes          | Mass harms emerge from interacting systems (ideology, war, scarcity, status law, weak constraints) via templates with hazards, and are traced in Why? to those causes, including the player's own earlier choices where applicable                                                                                                                       |
| Full-cost accounting               | Every coercive institution carries all of: demographic loss, flight, resistance, loss of tacit knowledge, legitimacy tension, long-run institutional damage (extractive path dependence; Acemoglu & Robinson, 2006), reputation/trust loss in protocols, and a persistent **legacy** variable (grievance across generations)                             |
| Honest short-term profile          | Where history shows narrow short-term gains to beneficiaries, the simulation shows them to the beneficiaries' metrics (this is realism and shows why elites chose it) and the ledger shows who bore the costs                                                                                                                                            |
| Ledger visibility                  | The Era Ledger's common welfare indicators (mortality, freedom, displacement, distribution) always display human costs; "success" on a regime's own yardstick cannot hide them                                                                                                                                                                           |
| No net-optimal exploit             | The AI balance suite includes an **atrocity-dominance test**: headless runs measure whether coercive or violent-escalation strategies beat alternatives on long-horizon composite indicators across seeds; a pass is required before release, and a failure is treated as a model defect                                                                 |
| AI behavior                        | AI polities use coercive systems only when their regime state, law and incentives make it plausible, per historical frequency, and not as a default strategy                                                                                                                                                                                             |
| Player as abettor, not as designer | The player may be unable to prevent atrocity (a weak polity, a strong faction); the game shows the failure to prevent it as an outcome with its record; it never offers a "pressing a button" route to do it                                                                                                                                             |
| War conduct                        | Doctrines of conduct (discipline, protection of non-combatants, siege terms) exist as policy settings with historically grounded effects (e.g. discipline lowers plunder income but raises legitimacy and lowers resistance); "no-quarter" outcomes are consequences of breakdown (logistics failure, unpaid troops, ideology), not an optimizing option |

### 9.4 Topic-Specific Guidance

| Topic                              | Policy                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| ---------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Slavery, serfdom, bonded labor** | Modeled as institutions (legal clauses with enforcement costs) that arise from conditions (labor scarcity, land abundance, weak society power) and persist by path dependence. Enslaved people are pops with agency: resistance, flight, revolt, culture preservation. Chronicle voices include enslaved and abolitionist perspectives in the Archive. Slave-trade protocols appear with their mortality and demographic damage to source regions (Eltis & Richardson, 2010). Terminology: "enslaved people", not "slaves", in system text. Abolition is a lawful lever with realistic transition costs and resistance.                                                                                                                                                                       |
| **Genocide and mass killing**      | Never a player verb. Appears as catastrophic outcomes in the Era Ledger and in templates conditional on ideology, war and weak constraints; presented in a documentary tone with victims' perspective, no tactical detail, no perpetrator "efficiency" framing. The term follows international legal usage (Lemkin, 1944) and the scholarship on settler colonialism (Wolfe, 2006), and uses "mass atrocity" where status is contested. The Holocaust and other 20th-century genocides are represented in the S1 scenario as contextual events with consequences and memorial entries in the Archive; no playable mechanics model them, and perpetrator regimes' symbols follow the strictest legal and ethical standard of the target markets (educational context only, no use as styling). |
| **Colonialism and imperialism**    | Avoid the "explore, expand, exploit, exterminate" frame (Ford, 2016) and the treatment of colonization as neutral resource acquisition (Magnet, 2006; Mir & Owens, 2013). Colonial protocols (chartered company, colonial extraction, unequal treaty) show costs and conflict on the colonized side and are viewable from that side's lens. Indigenous, colonized and non-state peoples are playable with fully realized lenses (Band, Chiefdom, Nomadic, etc.), so colonial encounters are two-sided. Colonial famines and extraction are modeled with the entitlement perspective (Sen, 1981; Davis, 2001), not as natural disasters only.                                                                                                                                                  |
| **Religion**                       | Beliefs are social facts in the simulation, never "true" or "false" by game design ([CultureAndReligion.md](./CultureAndReligion.md)). No parody of sacred texts; founders and figures whose tradition forbids depiction are not depicted figuratively; doctrine acts as constraints and legitimacy sources. Religious violence appears as consequence (schism, persecution templates with costs), not as an optimal conversion mechanic. Equal analytic treatment across traditions, including secular ideologies.                                                                                                                                                                                                                                                                           |
| **Contemporary politics**          | For 1990 onward the game uses offices, parties and polities in fictionalized or abstracted form when needed, and does not predict real futures. Future eras (2050+) are explicitly speculative and are not presented as forecasts. Disputed territories use a **neutral display policy**: layers for de facto control and for each claimant's claim, names in plural variants; no single-authority map; local legal requirements honored at distribution.                                                                                                                                                                                                                                                                                                                                     |
| **Real living persons**            | Never depicted, named in events, or used as advisors. Offices appear with generated holders. Recently deceased persons (less than 30 years) appear as offices only.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| **Ideologies and regimes**         | No regime is branded the "bad" or "good" ending. Strengths and pathologies are literature-cited (P6). Ideological content (e.g. propaganda) appears only as quoted in-world documents tagged with distortion annotations in hindsight.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| **Disease and disability**         | Epidemics are shown through consequences for pops and institutions, with attention to unequal impacts; no stigmatizing language.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| **Gender and family**              | Gender systems are institutions (kinship law, succession); women's power and roles are represented with evidence rather than modern assumptions; no depiction of sexual violence (Tier X).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |

### 9.5 Real Persons, Dating and Naming Rules

| Person category                           | Rule                                                                                                    |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| Died before 1900                          | Eligible by name after review; sourced attributes; sensitivity tier applies to their role               |
| Died 1900–1990 and more than 30 years ago | Eligible by name only in explicit historical mode after review; no invented private dialogue; no satire |
| Died within the last 30 years             | Office-holder only (generated name and traits)                                                          |
| Living                                    | Never                                                                                                   |
| Victims of atrocities                     | Never as named gameplay tokens; commemorative texts only, with consent or documentary basis             |

Legal frameworks on personality rights and publicity vary (including Japan's publicity-right case law); legal review applies to all Tier 4 and recent-person content.

### 9.6 Lessons From Game Studies

| Insight (source)                                                                                                                                   | Design response                                                                                          |
| -------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| Rules are rhetoric: the simulation's procedures make arguments (Bogost, 2007)                                                                      | Audit mechanics, not just text; atrocity-dominance test; full-cost accounting                            |
| Strategy games often carry a teleological, Western-progress bias (Schut, 2007; Ford, 2016)                                                         | P3 and P6; no tech ladder; indigenous and non-state lenses are playable                                  |
| Games present "selective authenticity"; what is made authentic and what is omitted shapes the claim (Salvati & Bullinger, 2013)                    | Evidence grades, Archive, and explicit abstraction lists in each design document                         |
| Colonization games can treat Indigenous peoples as obstacles or resources (Magnet, 2006; Mir & Owens, 2013)                                        | Two-sided colonial encounters; protocols with costs for both sides                                       |
| Counter-hegemonic play can bring marginalized pasts into commemoration (Hammar, 2017); game perspectives can be subaltern (Mukherjee, 2018)        | Perspective views in the Archive; chronicle voices from marginalized authors                             |
| Some topics test the limits of play and representation (Chapman & Linderoth, 2015; Friedlander, 1992)                                              | Tier 3 has no player verbs; documentary tone; consultation                                               |
| Selective realism filters violence and hides costs (Pötzsch, 2017)                                                                                 | Human costs are displayed; no sanitized "clean" war                                                      |
| Ethics of games concerns the player's complicity and moral reflection (Sicart, 2009)                                                               | Players face responsibility through consequence ledgers and the after-action report, not via moralizing  |
| Histories are produced through silences (Trouillot, 1995)                                                                                          | Show what chroniclers omit (distortion reveal)                                                           |
| Games offer access to historical practice by counterfactual and systemic reasoning (Chapman, 2016; Metzger & Paxton, 2016; Kapell & Elliott, 2013) | Counterfactual labels (§8); evidence notes; classroom scenarios ([Multiplayer.md](./Multiplayer.md) §11) |

### 9.7 Review Process

| Stage                 | Activity                                                                                                                                                                                     | Gate                                                     |
| --------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------- |
| Authoring             | Template authors tag `sensitivity` and write evidence notes (sources, contested points, whose perspective)                                                                                   | Tags required by schema; lint fails without them         |
| Automated lint        | Checks: verb names against a blocklist; tier-2/3 templates require consequence ledger entries and victim-perspective text keys; term list for dehumanizing language; localization key parity | CI                                                       |
| Peer review           | Second reviewer applies the checklist below                                                                                                                                                  | Merge                                                    |
| Expert review         | Historians for the region and period; economists for mechanisms; consultants from affected communities where feasible; sensitivity readers; legal for Tier 4                                 | Required for Tier 2–4 before each vertical slice release |
| Playtest and red team | Look for exploit strategies, tone failures, unintended jokes; run the atrocity-dominance test                                                                                                | Release candidate                                        |
| Localization review   | EN and JA reviewed by native speakers for tone and terminology, including period registers                                                                                                   | Release                                                  |
| Post-release          | Feedback channel; errata policy with a public changelog; incident process (fast removal or revision)                                                                                         | Ongoing                                                  |

Each template carries a `review` record (status, reviewers, date, notes) stored with the data and shown in the Archive's evidence note. Reviewer checklist for Tier 2–3 content:

1. Are the sources and the evidence grade correct, and the contested points marked?
2. Whose perspective does the text take, and is a victim or affected perspective present?
3. Is any player reward, score or unlock attached to harm? (Must be no.)
4. Is the consequence ledger complete (demographic, institutional, legacy, protocol trust)?
5. Does language dehumanize, essentialize or euphemize without annotation?
6. Does the same standard apply to comparable harms under other regimes (C7)?
7. Is graphic detail absent (Tier X) and tone documentary?
8. Is the content correctly gated by tier and classroom setting?
9. Have affected communities or their scholarship been consulted?

### 9.8 Player-Facing Controls

- **Content notes** shown before scenarios containing Tier 2–3 content.
- **Documentary distance setting**: Standard, Reduced detail (fewer descriptive details), Expanded context (more background and sources). The fact of harm and its ledger entries remain in all settings (C10).
- **Classroom mode**: teachers may limit tiers and require debrief prompts after Tier 3 events ([Multiplayer.md](./Multiplayer.md) §11).
- **Report and correct**: in-game link to report factual or sensitivity problems.

## 10. Authoring and Tooling

- **Data-driven**: templates are data files with schema validation (serde) and a per-locale text bundle; scenario designers and historians can edit without code.
- **Simulation tests**: reachability (every template can trigger under some plausible state), hazard sanity (no per-tick probabilities above a cap), frequency calibration versus baseline, effect traceability (every effect has a cause tag; no state jump without a recorded term), and the atrocity-dominance test (§9.3).
- **Template coverage dashboard**: shows decks by archetype and era, evidence grade distribution and review status, to find missing regimes or eras.
- **Cause records**: effects emit contribution records consumed by the Why? inspector and narrative layer (see [UserInterface.md](./UserInterface.md) §7).

## 11. Interaction With Other Documents

| Document                                                 | Interaction                                                                                    |
| -------------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| [RegimeSystem.md](./RegimeSystem.md)                     | Crisis decks per lens; regime transitions as events                                            |
| [InterRegimeExchange.md](./InterRegimeExchange.md)       | Diplomatic and economic events from channel state; protocols in colonial and coercive contexts |
| [CultureAndReligion.md](./CultureAndReligion.md)         | Belief dynamics behind religious and cultural templates; perceived-cause vocabularies          |
| [WarAndDiplomacy.md](./WarAndDiplomacy.md)               | Military event templates and war conduct                                                       |
| [LegalCode.md](./LegalCode.md)                           | Coercive institutions as law clauses; abolition levers                                         |
| [ArtificialIntelligence.md](./ArtificialIntelligence.md) | AI use of templates and restraint from coercive strategies                                     |
| [EraDetails.md](./EraDetails.md)                         | Era-specific deck contents                                                                     |
| [PresentationDirection.md](./PresentationDirection.md)   | Tone, audio and art for sensitive content                                                      |
| [EvaluationPlan.md](./EvaluationPlan.md)                 | Perceived plausibility, atrocity-dominance test, content review metrics                        |
| [UserInterface.md](./UserInterface.md)                   | Delivery, Why?, diegetic documents                                                             |

## 12. Realism vs. Abstraction

| Abstraction                                                         | Why                                                                                                                                                                                                                                        |
| ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Templates compress many real processes into recognizable situations | Players need decision frames; simulation variation supplies the diversity                                                                                                                                                                  |
| Hazard rates are calibrated approximations                          | Historical databases have gaps; evidence grades make this visible                                                                                                                                                                          |
| Figure attributes are bounded estimates                             | Sources are partial and biased; ranges express this                                                                                                                                                                                        |
| Perceived-cause vocabularies are authored                           | Needed for immersion; checked by historians                                                                                                                                                                                                |
| Atrocity-dominance requirement                                      | A deliberate normative constraint on calibration: the model must not make coercion a free win, even though some historical perpetrators profited in narrow ways. Realism is preserved by modeling the short-term gains and the full ledger |
| Template-based narrative                                            | Deterministic, localizable, fact-faithful; less fluent than human prose                                                                                                                                                                    |
| Baseline for counterfactual labels                                  | A simplified "real history" with evidence grades; contested events are marked                                                                                                                                                              |

## 13. Proposed Changes to Existing Docs

- [Overview.md](./Overview.md) §10: expand the sensitive-content risk to point to the tier system and the atrocity-dominance test in this document.
- [RegimeSystem.md](./RegimeSystem.md) §4: add `Crisis deck` detail by reference to §5 here, and `perceived cause vocabulary` as a lens attribute.
- [CoreSimulation.md](./CoreSimulation.md) §0: add tracked variables, hazard functions and cause records to the shared world model.
- [InterRegimeExchange.md](./InterRegimeExchange.md) §5: mark colonial extraction and unequal treaty as Tier 2 with required two-sided consequence ledgers.
- [EraProgression.md](./EraProgression.md): note that date-pinned items are limited to natural drivers.

## 14. Open Questions

1. What is the right threshold for naming recently deceased figures (30 years proposed), and does it differ in Japanese and English markets?
2. How to calibrate hazard coefficients when Seshat coverage is thin (pre-Axial eras)? Use ensemble priors with wide uncertainty and label evidence C.
3. Is the atrocity-dominance test sufficiently well-defined (which composite indicator, which horizon)? To be fixed with [EvaluationPlan.md](./EvaluationPlan.md).
4. How should the game treat players who deliberately seek out harm-focused play (e.g. by exploiting AI weaknesses)? Telemetry and design review rather than prohibition.
5. Should the LLM presentation layer exist at all given the sensitivity risk? Default recommendation: not in the first releases.
