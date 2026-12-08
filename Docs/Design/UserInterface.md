# User Interface

> Design draft v0.2. Japanese version: [UserInterface.ja.md](./UserInterface.ja.md). Overview: [Overview.md](./Overview.md)

## 1. Role of the Interface

Under the design priority (realism > immersion > plausibility > entertainment) the interface is not a neutral window onto the simulation. It is the **epistemic instrument of the ruler**: it decides what the player can know, how sure they may be, and how quickly they learn of it. A UI that displays the true world state would silently break the Governance Lens ([RegimeSystem.md](./RegimeSystem.md) §4), so the rules below are design requirements, not polish.

| Principle                       | Rule                                                                                                                                                                 |
| ------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| U1 Epistemic fidelity           | Every number or word shown is something the regime and era could plausibly know, in the form it could be known (a tally, a census figure, a price, a rumor). See §6. |
| U2 Honest uncertainty           | Uncertainty is part of the display, never hidden and never random-per-frame. See §6.                                                                                 |
| U3 Every outcome is explained   | Any change in a tracked quantity can be opened with "Why?" and shows its causes. See §7.                                                                             |
| U4 One lens, one primary screen | A lens exposes the verbs and information of its regime and nothing else by default (Sweller, 1988). See §5 and §12.                                                  |
| U5 Constraints are visible      | Distance, communication delay, administrative attention and agency currency are shown as the constraints they are, not hidden behind cooldown bars.                  |
| U6 Plain view always exists     | Every diegetic or stylised presentation has a plain data view (§15), so immersion never costs legibility or accessibility.                                           |

## 2. Target Platforms

| Option | Description                                                                                                                | Pros                                                                                      | Cons                                                                     |
| ------ | -------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| A      | TUI only                                                                                                                   | Cheap; runs in Windows Terminal; headless-testable with `TestBackend`                     | Poor fit for graphs, matrices, maps at province resolution, diegetic art |
| B      | GUI only (egui or Bevy)                                                                                                    | Best presentation; accessibility via platform APIs                                        | Loses the cheap regression harness; larger early cost                    |
| **C**  | **Two frontends over one UI-agnostic presentation layer**: TUI as reference and test frontend, GUI as the release frontend | Lens logic is written once; TUI keeps CI snapshot tests and a screen-reader-friendly mode | Must keep a feature matrix; some screens are GUI-only                    |

**Recommendation: C.** The prototype already enforces the split (`histsim_core` has no UI dependency; `Lens::present()` produces `Shown` values). The design extends this into a **Presentation Contract**: the core (or a thin `histsim_view` crate) emits _view models_ — typed records with values, uncertainty, provenance and localization keys — and a frontend only lays them out. Anything the player may know is decided in the view model, so a new frontend cannot leak information by mistake.

```mermaid
flowchart LR
  W["World state<br/>(true values)"] --> L["Lens + Epistemic filter<br/>(fog, legibility, delay, rumor)"]
  L --> VM["View models<br/>(Shown, Provenance, CauseTrace, i18n keys)"]
  VM --> T["TUI frontend<br/>(ratatui)"]
  VM --> G["GUI frontend<br/>(egui / Bevy)"]
  VM --> A["Accessible linear mode<br/>(plain text stream)"]
  I["Player input"] --> C["Command queue<br/>(delayed by distance)"] --> W
```

Feature matrix (target):

| Capability                                   | TUI (prototype → reference) | GUI (release) |
| -------------------------------------------- | --------------------------- | ------------- |
| Map with canvas, province resolution         | Coarse (braille canvas)     | Full          |
| Relationship graph, plan matrix, rule editor | Simplified (list/table)     | Full          |
| Why? inspector                               | Full (tree text)            | Full + graph  |
| Diegetic documents                           | Text frames                 | Typeset art   |
| Accessible linear mode                       | Yes (primary target)        | Via AccessKit |
| Replay / snapshot tests                      | Yes                         | Visual diff   |

## 3. Screen Inventory

| Screen                   | Purpose                                                                                                                     | Lens-specific?   | Prototype status                |
| ------------------------ | --------------------------------------------------------------------------------------------------------------------------- | ---------------- | ------------------------------- |
| Start / scenario select  | Choose scenario, polity, fidelity profile (§7), language                                                                    | No               | Exists (polity choice)          |
| **Primary lens screen**  | The regime's home screen (§5)                                                                                               | **Yes**          | Partly (Overview, Actions tabs) |
| Map                      | Spatial context; mode switcher (§8)                                                                                         | Filtered by lens | Exists (canvas map, 3 presets)  |
| Verbs / orders panel     | Available verbs with agency cost, delay and expected effect (range)                                                         | Yes              | Exists (Actions tab)            |
| Exchange (border) screen | Channels, protocol proposals, partner estimate `Ũ_j`, gateway settings ([InterRegimeExchange.md](./InterRegimeExchange.md)) | Partly           | Exists (Exchange tab, form)     |
| Law screen               | Clauses, de jure target, de facto drift, tension ([LegalCode.md](./LegalCode.md)); procedure per lens                       | Yes              | Planned                         |
| Diplomacy and war        | Envoys, treaties, campaigns, logistics ([WarAndDiplomacy.md](./WarAndDiplomacy.md))                                         | Partly           | Planned                         |
| Culture and religion     | Pops, beliefs, taboos, contamination ([CultureAndReligion.md](./CultureAndReligion.md))                                     | Partly           | Planned                         |
| Knowledge screen         | Knowledge graph, research focus ([Technology.md](./Technology.md))                                                          | Partly           | Planned                         |
| Inbox / reports          | Messages, dispatches, rumors, chronicle ([EventsAndNarrative.md](./EventsAndNarrative.md))                                  | Yes (form)       | Exists (Log tab, plain)         |
| **Why? inspector**       | Causal trace of any figure or event (§7)                                                                                    | No               | Planned                         |
| Regime and lens screen   | Regime vector, archetype weights, hysteresis state, dual-power status                                                       | Yes              | Partly (Overview)               |
| Era Ledger               | Own-yardstick and common indicators at era boundaries ([Overview.md](./Overview.md) §7); hindsight reveal of true values    | Yes              | Exists (end screen)             |
| Archive / hindsight      | Past reports compared with truth; counterfactual labels                                                                     | No               | Planned                         |
| Settings                 | Language, accessibility, fidelity profile, speed defaults, keybindings                                                      | No               | Minimal                         |
| Multiplayer lobby        | Session, seats, negotiation channel ([Multiplayer.md](./Multiplayer.md))                                                    | No               | Not started                     |

Common frame (all screens): top bar (date in the polity's own calendar, clock state, polity, active lens and agency currency), map or lens canvas on the left or center, tabbed panel, event ticker (latest three items), contextual help line. The prototype's layout (4-line top bar, 40/60 split map and panel, 5-line log, 1-line help) is the TUI instance of this frame.

## 4. Interaction Model

- **Selection → inspect → act.** Select an entity (region, vassal, enterprise, channel), see its lens-filtered card, open Why? if needed, then choose a verb. Verbs show agency cost, **delay** (how long until the order reaches the target and takes effect), and an effect _range_ computed with the player's own information, not the true outcome.
- **Orders are objects in flight.** An order issued to a distant governor appears as a token traveling on the map with an arrival date; the effect cannot occur before it. Standing orders and delegated agents (merchants, governors, AI stewards) reduce micromanagement and are the in-fiction form of automation (consistent with the intermediary layer, [InterRegimeExchange.md](./InterRegimeExchange.md) §2).
- **No hidden-information shortcuts.** Search, filters and sort operate on what the lens shows. A band cannot sort all regions by population.
- **Undo.** There is no free undo of simulated actions (realism), but unsent drafts (a plan, an edict, a proposal) can be edited freely until "Seal / Send". In the plan matrix and rule editor the player gets a **dry run** that runs the player's own model of the economy (with the player's noisy data) and states that it is an estimate.

## 5. Per-Lens UI Paradigms

Each paradigm is the _home screen_ that embodies the lens slot "UI paradigm". The table summarizes; subsections give the layout and interaction.

| Archetype              | Home screen                           | Core widget                            | What the screen forces the player to feel          |
| ---------------------- | ------------------------------------- | -------------------------------------- | -------------------------------------------------- |
| Band                   | Campfire council + trail map          | Council circle, mood words             | Persuasion within equals; local, rumor-based world |
| Chiefdom               | Feast hall + gift ledger              | Prestige scale of followers            | Redistribution as the source of authority          |
| Tributary empire       | Granary ledger + legibility overlay   | Ledger + province "legibility" shading | Control decays with distance; numbers are stale    |
| Nomadic confederation  | Route map + herd/clan roster          | Seasonal route planner                 | Movement as strategy; loyalty of clans             |
| Feudal polity          | Relationship graph                    | Graph of bonds and obligations         | Power is borrowed; every edge can break            |
| City-state republic    | Assembly floor                        | Factions and vote forecast             | Persuasion in public, factional strife             |
| Theocracy              | Calendar of rites + doctrine register | Ritual calendar, canon                 | Doctrine as a constraint on action                 |
| Mercantile absolutism  | Treasury and fleet ledger             | Credit and bullion book                | Income from monopolies; sovereign credit           |
| Liberal capitalism     | Market dashboard                      | Indicator panels with lag              | Steering with lag; expectations                    |
| CME / social democracy | Bargaining table                      | Three-party negotiation board          | Consensus-seeking among organized partners         |
| Developmental state    | Target board + credit map             | Sector targets vs. firm response       | Guiding private firms without commanding them      |
| Central planning       | Plan matrix (input–output table)      | Matrix with confidence bands           | Flow optimization under distorted numbers          |
| Market socialism       | Council board + enterprise map        | Council approval gauges                | Self-management and regional imbalance             |
| Cybernetic planning    | Live flow network                     | Model-vs-reality residual view         | Trusting a model that can fail in cascades         |
| Post-scarcity commons  | Rule editor                           | Rule graph + simulation sandbox        | Writing rules that then run on their own           |
| Alien                  | Decoding workbench                    | Hypothesis board with variance         | Acting on a poorly understood valuation function   |

### 5.1 Band: Campfire Council and Trail Map

- **Council circle.** Members (clusters of kin, elders, hunters, a few named individuals) are sat in a circle. Each shows a _mood word_ (eager, uneasy, resentful ...) and a stance on the current **proposal**. The player does not choose an order; they **propose**, and the circle responds. The visible consensus meter is the agency currency (Consensus); it fills when stances align, and an overbearing proposal makes members _level_ the leader (ridicule messages, desertions) per [RegimeSystem.md](./RegimeSystem.md) §5.1.
- **Trail map.** The map shows only the local radius (the prototype's `BAND_SIGHT_DEGREES` fog). Beyond it, **rumors** appear as hand-drawn hints ("people say there is a salt lake three moons east") with a reliability word and a source (which marriage or gift partner carried it).
- **No numbers.** Hunger, tension, cohesion and band size use ordinal words (Dire, Poor, Lean, Fair, Good, ...). Counts are shown as _tally marks, then a word_ ("about two hands of hunters"). The qualitative words come from `qualitative_word(value / typical)`; thresholds are in a localizable table.
- **Decision rhythm.** Few, heavy decisions: each camp move, ritual, marriage or split is a council scene with 2–3 stances to read before choosing.
- **TUI form.** A ring of labeled glyphs with mood words; the trail map as a coarse canvas. **GUI form.** Firelit scene with figures; cave-art map.

```
  CAMPFIRE COUNCIL                        Proposal: move camp to the river bend
        Aru (elder)  [wary]
  Neb [eager]    (  *  )    Sol [uneasy]        Consensus: ███░░░░ forming
        Ito [silent]  Kam [for]                 Hunger: Lean   Tension: Calm
  Rumor: "salt in the east" — heard from the Kam-kin, may be wrong
  [P]ropose  [L]isten to X  [W]ait a day  [S]plit band
```

### 5.2 Tributary Empire: Granary Ledger and Legibility Overlay

- **Ledger.** A columnar register per province: recorded households, recorded grain, quota, arrears, granary stock, and **as-of date** per row. Numbers are rounded to two significant figures (prototype `Legibility` mode) and shaded by age. A province never surveyed shows "unrecorded" and an estimate drawn from neighbors, labeled as such.
- **Legibility overlay on the map.** Each province is tinted by its _legibility_ (share of the true state captured by census and cadastre, 0–1; Scott, 1998). Hatching marks provinces whose governors are known to skim. The overlay is the player's main strategic instrument: investing in a census is "buying" legibility.
- **Verbs.** Quota sliders for tribute, corvée toggles for granary, canal and wall projects, appointments (governor cards with ability and a loyalty word), ritual calendar (Mandate income), census campaign.
- **Messenger delay.** Reports carry the travel time of a courier (days to months); the ledger rows state "reported 41 days ago".
- **Mandate** is shown as a seven-step band of the same ritual-vocabulary words (heaven's favor: waning … abundant) plus the three recent drivers (harvest, rites, victories).
- **TUI form.** Table with an age column and a legibility shading on the map. **GUI form.** Scroll register and a parchment-style map.

### 5.3 Feudal Polity: Relationship Graph

- **Graph.** Nodes are people (vassals, bishops, town councils), edges are typed bonds (fief, kinship, oath, debt, patronage) with a strength glyph. The player's own node sits at center; **edges are the interface**: selecting an edge shows the obligations ledger (service owed, levy size, arrears) and the verbs that apply (grant, revoke, marry, summon).
- **Reported lands.** A vassal's county node shows reported figures with an approximate marker (≈) and a _temper_ word (loyal, grudging, restless) based on visible behavior; the true levy a vassal will bring is not shown, only their stated promise and past reliability.
- **Favor** is a ledger of debts: a two-sided list of favors owed to and by each node. Overextending shows as a long list of debts due.
- **Law.** Changing a charter opens a consent panel listing the great vassals and their predicted assent as probabilities, labeled as the chancellor's estimate.
- **TUI form.** Indented adjacency list with bond glyphs; **GUI form.** Force-directed graph with filters by bond type.

### 5.4 Liberal Capitalism: Market Dashboard

- **Panels.** Prices, output, employment, interest rates, trade balance, approval, fiscal space. Each panel is a time series with the data's **publication lag** shown (e.g. "Q3 data, published 6 weeks later"; unemployment is a monthly figure, GDP quarterly and later revised).
- **Revisions.** Early estimates are revised; the dashboard shows revision ghosts, since real policymakers saw preliminary data (a source of policy error). This is exact information with realistic lag, not perfect knowledge.
- **Hidden:** expectations, sentiment and leverage are shown only through proxies (surveys, spreads, bank stress tests) with a confidence note.
- **Levers are indirect.** A lever row shows its transmission delay and an effect range ("rate cut: effect on investment after ~4 quarters, wide range"). Central bank governor appointment is a political action, not a slider.
- **Elections** appear as a countdown and a poll panel with a margin of error.

### 5.5 Central Planning: Plan Matrix

- **Matrix.** Rows are producing sectors and columns are consuming sectors and final demand (an input–output table; Kornai, 1980). Each cell shows the **planned flow**, the **reported fulfilment**, and a confidence band (prototype `Range { reported, low, high }`). Row and column sums show balance and shortage flags.
- **Information capacity** is a visible budget: only a limited number of cells can be edited precisely; the rest are filled by the bureaucracy and drawn in a lighter style marked "ministry estimate".
- **Inspection.** Selecting a cell and ordering an inspection spends authority, narrows that cell's band, and records the **bias** discovered (managers over-report: Weitzman, 1980). The discovered bias becomes a visible correction factor for that enterprise.
- **Material balance view.** Shortages (queues, hoarding, black-market flags) are shown as consequences, with the shortage-chain traced in Why? (§7).
- **TUI form.** Colored text matrix with ± bands; **GUI form.** Heat-matrix with zoom and a Sankey view of flows.

```
 PLAN 1840s-style matrix   (reported ± band)      authority 62/100   info capacity 14/40
              Steel     Coal     Machines   Final
 Coal         120±30    —        40±8       210±25
 Steel        —         30±6     95±22      60±15
 Machines     10±5      12±4     —          35±10    [ministry est.]
 Balance      -18 !     +4       -7 !       shortage chain: Coal→Steel→Machines   [Why?]
```

### 5.6 Post-Scarcity Commons: Rule Editor

- **Rule graph.** Rules are written as _condition → allocation/constraint_ statements about still-scarce resources (energy, compute, rare matter, attention) in a structured editor (blocks, not free text), with types and units.
- **Sandbox.** Before ratification the rule set is run on a scaled copy of the economy. The sandbox shows distribution outcomes and **exploit searches** (agents trying to game the rules, an echo of reputation capture). The result is a prediction with variance, and interpretability technology narrows the variance on AI stewards.
- **Assembly.** Ratification shows the deliberative assembly's trust, with unresolved objections listed by theme.
- **Value charters for AI stewards** use the same editor with an additional "audit trail" view showing observed behavior versus declared values (value drift indicator).

### 5.7 Other Lenses (Summary)

| Lens                | Home screen essentials                                                                                                                    |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Chiefdom            | Feast planner: guests, food demand, prestige return, debt to followers; overreach warning when feast cost approaches the surplus          |
| Nomadic             | Seasonal route planner with pasture quality, water, and winter shelter; clan roster with loyalty words; raid/tribute targets              |
| City-state          | Assembly floor: faction blocs, speakers, a vote forecast with margin; magistrate rotation                                                 |
| Theocracy           | Ritual calendar and doctrine register: what doctrine forbids shows as greyed verbs with the cited canon                                   |
| Mercantile          | Bullion book, fleet map with voyage timers, charter list; royal credit curve                                                              |
| CME                 | Bargaining table with three delegations and a package builder; wage-restraint trade-offs                                                  |
| Developmental       | Target board; guided-credit map; firm responses shown after lag; capture warning                                                          |
| Market socialism    | Council approval gauges per enterprise; regional balance map                                                                              |
| Cybernetic planning | Live network with model residuals; "trust the model" slider that governs how much of the plan is automated                                |
| Alien               | Decoding workbench: hypotheses about valuation, each with variance; probes shrink variance ([SpaceAndXenology.md](./SpaceAndXenology.md)) |

Archetype details and verbs are cataloged in [ArchetypeCatalog.md](./ArchetypeCatalog.md); this document defines only how they are presented.

### 5.8 Hybrids

When secondary archetypes lend verbs (a developmental state borrowing planning verbs), the borrowed verbs appear in a clearly separate **"borrowed" group** on the verbs panel, drawn in the style of the donor lens (e.g. a small plan table in a market dashboard). This keeps the active lens coherent and makes hybridity legible.

## 6. Information Honesty

### 6.1 Vocabulary of Certainty

Every figure is one of the following kinds (extending `Shown`):

| Kind        | Meaning                                                   | Example (EN)                                  | Used mainly by            |
| ----------- | --------------------------------------------------------- | --------------------------------------------- | ------------------------- |
| `Word`      | Ordinal word from a localizable scale                     | "Lean harvest"                                | Band, chiefdom            |
| `Approx`    | Rounded figure with ≈                                     | "≈ 48,000 households"                         | Tributary, feudal         |
| `Range`     | Reported value with a stated interval                     | "420 (350–510)"                               | Planning, polls           |
| `Exact`     | Precise figure from an instrument that really measures it | "Price 3.20"                                  | Market economies          |
| `Stale`     | Any of the above plus an as-of date                       | "≈ 48,000 (census of year 12)"                | All; mandatory with delay |
| `Rumor`     | Unverified, with source and a reliability word            | "Said to be rich in salt (Kam-kin, doubtful)" | Band, any frontier        |
| `Unknown`   | No data; may carry an _estimate from analogy_             | "Unrecorded — neighbors suggest ≈ 5,000"      | Any                       |
| `Contested` | Two reports disagree                                      | "Governor says 3,000; the temple says 9,000"  | Tributary, feudal         |

### 6.2 Rules

1. **Stable noise.** Display noise is a deterministic function of (figure id, time of observation) so that reloading or switching screens never re-rolls a number (the prototype uses a hash keyed per figure). A figure changes only when the world, the information source or the observation date changes.
2. **Calibrated intervals.** Ranges state a fixed coverage ("80% interval"). In expectation the truth falls inside the interval 80% of the time. Calibration is verified in the headless simulator and by telemetry ([EvaluationPlan.md](./EvaluationPlan.md)); a range that is systematically wrong would teach the player nothing.
3. **Bias is directional and discoverable.** Where the source has an incentive (managers over-reporting, governors skimming), the error is not symmetric. The player can discover the sign of the bias through audits and the Archive (hindsight comparison), which is the learning loop that mirrors how real administrations learned to discount reports (Scott, 1998; Kornai, 1980).
4. **Age is shown, not hidden.** Staleness of a value is `age = t_now − t_observation`; the displayed confidence widens with age according to a per-quantity drift rate: `σ(age) = sqrt(σ0² + (ρ × age)²)`, where `ρ` is how fast the quantity changes (granary stock fast; population slow). The row is dimmed as age grows.
5. **Rumor degradation.** A rumor passed through `k` hops has reliability `r_k = r_0 × q^k` and a distortion that grows with hops, in the manner of serial-reproduction effects (Allport & Postman, 1947). Corroboration by independent sources raises reliability. Its content is generated by the simulation (a distorted copy of a real fact or, rarely, a baseless claim), not invented text.
6. **No UI leaks.** Map tooltips, sort orders, search results, auto-complete lists, notification counts and even highlighted "recommended" actions are computed from lens-filtered data. Advice screens use advisor models with their own information (§9).
7. **Truth appears only after the fact.** True values are revealed in the **Archive**, Era Ledger and chronicle post-mortems, always labeled "not known at the time" with a comparison to what the player saw. This teaches the regime's blind spots without cheating the decision moment.
8. **Era-appropriate units and numerals.** Grain measures, regnal years, lunar months and local weights appear as the polity uses them; a plain-unit toggle shows modern equivalents on demand (marked as translation).
9. **Words are anchored.** Each ordinal word has a visible mapping in the help overlay to the underlying range ("Lean = 50–75% of typical harvest") so the vocabulary is learnable rather than vague.

### 6.3 Presenting Uncertainty

Following the visualization literature, ranges are shown with more than one encoding: text interval, bar with whiskers, and in the GUI a faded band; plain intervals ("between 8,000 and 14,000") are preferred to probability densities, which are hard for lay readers (Spiegelhalter, Pearson & Short, 2011; Hullman et al., 2019). Uncertain forecasts of the player's own actions (dry runs) use the same encoding.

## 7. Why? Inspector (Causal Trace)

### 7.1 Requirements

For plausibility (priority 3), any displayed quantity or event must be explainable: "why did grain fall?", "why did the vassal refuse?", "why did the price jump?". Explanations are **contrastive** (why this and not that; Lipton, 1990; Miller, 2019) and must not violate U1: the explanation must itself be knowable to the persona, or labeled otherwise.

### 7.2 Data Model

Each tracked quantity `X` updates by additive and multiplicative terms in the simulation. When a tracked variable updates, the engine records a **contribution record** `(variable, tick, term_id, signed_delta, cause_ref)` where `cause_ref` points to an upstream event, decision, state or exogenous driver. Records are kept in a ring buffer per variable for N ticks (N scales with era tempo: e.g. 24 monthly ticks, or 30 generations in prehistory). A trace is a walk over these references:

```mermaid
flowchart TD
  Q["Granary stock fell 18%"] --> A["Harvest shortfall -12%"]
  Q --> B["Tribute arrears collected late -4%"]
  Q --> C["Corvée diverted to canal repair -2%"]
  A --> A1["Dry spring (climate driver)"]
  A --> A2["Peasants fled to upland: legibility drop in Province 7"]
  A2 --> A3["Quota raised 2 years ago (your decree)"]
```

### 7.3 Alternatives and Recommendation

| Option | Description                                                                                                                                  | Pros                                    | Cons                                                                    |
| ------ | -------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------- | ----------------------------------------------------------------------- |
| A      | Always show true causes                                                                                                                      | Maximal plausibility and learnability   | Breaks immersion and U1: a Bronze Age ruler did not know epidemiology   |
| B      | Show only the persona's perceived causes (omens, rival's sabotage, "heaven's displeasure")                                                   | Strongest immersion                     | Frustrating: the player cannot learn the model; outcomes feel arbitrary |
| **C**  | **Two layers with fidelity profiles**: perceived cause by default; true cause accessible with era-appropriate gating and always in hindsight | Preserves immersion and allows learning | Needs authored perceived-cause vocabularies per culture                 |

**Recommendation: C**, with three profiles chosen at start (changeable, recorded in saves):

| Profile            | Why? shows                                                                                                                                                                                                            | Intended for                    |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------- |
| Immersive          | Perceived causes in-voice; mechanical causes only when the persona's institutions measure them (e.g. prices); true causes in the Archive after the event                                                              | Experienced players             |
| Balanced (default) | Perceived cause plus an "advisor's doubt" line ("the diviners say heaven; the granary clerks say the quotas") and true causes for anything the regime measures; hidden causes flagged "[cause unknown to your realm]" | General players                 |
| Analyst            | True causes with each tagged "known to your realm / not known"                                                                                                                                                        | Learning, classrooms, debugging |

Plausibility is thus never sacrificed: in all profiles the _simulation_ has a real cause, and the Archive shows it. The cost of the Immersive profile is a deliberate part of realism, not a bug.

### 7.4 Interface

- **Entry points.** Press `w` (Why?) on any figure, any notification, any region or entity card; also from the Archive on past events.
- **Trace tree** sorted by magnitude of contribution, with each node showing a one-line sentence from localized templates (§14), its size ("−12 pp"), age and a link to the originating decision, if the player's own ("your decree, year 214, quota +10%").
- **"Why not?"** For a missing outcome (why did the vassal _not_ send levies?) the inspector lists the **blocking conditions** and their margins ("promised 400; loyalty word: grudging; wartime burden: high; threshold 0.62, current 0.55").
- **"What if?" (limited).** The dry run (§4) can vary one lever and show the _estimated_ change using the player's model. It is clearly labeled an estimate and never a peek into the real simulation.
- **Responsibility tags.** Each contribution is tagged: _your decision_, _delegate's decision_, _external driver_, _structural_ (slow process such as secular cycle pressure; Turchin & Nefedov, 2009). Learning to read the structural tag is the intended understanding of long cycles.
- **Cost control.** Only variables with the "tracked" flag keep records (about 30–60 per polity), and the ring buffer is compact; traces for others are reconstructed on demand from their inputs and flagged "approximate".

## 8. Map Modes

The map is a shared canvas; the lens determines which modes exist and how they are filtered. The era sets LOD (eco-region cells, provinces, orbital nodes, stars; [EraProgression.md](./EraProgression.md) §3, [MapAndPopulation.md](./MapAndPopulation.md)).

| Mode                          | Shows                                                                                     | Availability / filtering                                                     |
| ----------------------------- | ----------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| Political                     | Polities, vassal lands, spheres, claimed vs. controlled                                   | All; unknown borders drawn as vague zones                                    |
| Terrain and ecology           | Biomes, rivers, passes, carrying capacity (in words for bands)                            | All                                                                          |
| Population                    | Density, urban centers                                                                    | By lens: word, ≈ or exact; census-based                                      |
| Food and granary              | Surplus, stores, famine risk                                                              | Tributary, feudal, market (prices); bands see local only                     |
| Trade and channels            | Active channels by protocol (color + pattern), gateway points, flows                      | Own channels exact; others estimated; smuggling hidden                       |
| Regime layer                  | Per-province regime (SEZ, frontier, vassal, colony) and internal protocol borders         | Where known                                                                  |
| Legitimacy tension            | De jure vs. de facto gap per province ([LegalCode.md](./LegalCode.md))                    | Revealed as "unrest" signals; the numeric gap in Analyst profile             |
| Legibility / information      | What the realm can see; staleness by province                                             | Tributary and feudal (primary), all (secondary)                              |
| Rumor                         | Unverified claims with reliability halos                                                  | Band, frontier states, early diplomats                                       |
| Culture and religion          | Language, belief, taboo, contamination ([CultureAndReligion.md](./CultureAndReligion.md)) | By knowledge                                                                 |
| Disease and climate           | Epidemic fronts, drought, sea-level scrubber (paleo)                                      | By knowledge; paleo curve as a timeline scrubber                             |
| Technology and diffusion      | Knowledge presence and spread paths ([Technology.md](./Technology.md))                    | By knowledge of others                                                       |
| War and logistics             | Armies, supply lines, reach                                                               | Own forces exact; others by scouts, rumors                                   |
| **Time-distance (isochrone)** | Contours of travel / message time from the capital by available transport                 | All; the geography of command ("distance is the first enemy"; Braudel, 1949) |
| Plan fulfilment               | Heatmap of reported plan fulfilment with confidence                                       | Central planning                                                             |
| Orbital / stellar             | Orbital transfer windows, light-lag rings                                                 | Space era                                                                    |

Map style follows era: sketch-map for bands, administrative map for states, portolan style for maritime states, survey map for industrial states (diegetic option; §15). The prototype's World / Europe / East Asia presets generalize to saved **named views**. Every layer has a legend and a pattern/hatching variant for color independence (§13).

## 9. Notifications and Information Flow

Notifications are **messages that travel**. An event in a distant province reaches the player after the courier's or telegraph's delay (the `Stale` rule) and through a channel appropriate to the regime: story at the fire (band), memorial to the throne (tributary), letters from vassals (feudal), press and ticker (market), bulletins and reports (planning). This conveys the difficulty of information flow (Innis, 1950).

| Tier        | Behavior                                                                           | Examples                                             | Auto-pause   |
| ----------- | ---------------------------------------------------------------------------------- | ---------------------------------------------------- | ------------ |
| 1 Crisis    | Modal card, requires acknowledgement                                               | Revolt in the capital, assassination, army routed    | Yes          |
| 2 Decision  | A prompt with options and a deadline (in game time)                                | Envoy request, council proposal, succession question | Yes (config) |
| 3 Report    | Ticker line; collected in the Inbox                                                | Harvest summary, channel balance, plan result        | No           |
| 4 Rumor     | Marked unverified; may later become a report or be disproved                       | "Enemy fleet seen near the strait"                   | No           |
| 5 Chronicle | Era-voice summary at period end ([EventsAndNarrative.md](./EventsAndNarrative.md)) | Annals of the year; generation summary               | No           |

Rules:

- **Interrupt budget.** The default allows at most about 3 auto-pausing notifications per in-game year in the early eras and per in-game quarter in the industrial era onward; surplus items fall to tier 3 with a "(deferred)" tag unless safety-critical. The budget is a UI tuning parameter evaluated with NASA-TLX (§12).
- **Batching and de-duplication.** Repeated similar events (five famines in five provinces) merge into one card with an expandable list and a combined Why?.
- **Attention follows the lens.** Planning gets periodic bulletins; markets get threshold alerts; feudal gets personal letters.
- **Advisors.** Each regime has advisor roles (shaman/elder, minister, chancellor, treasury secretary, planning chief). Advisors give opinions with their own information limits and biases, so advice itself carries uncertainty; they never reveal ground truth.
- **Acknowledge-and-act.** Cards have a primary verb button, a "Why?" link and a "Remind me" action which re-queues at a chosen date.

## 10. Time Controls

Real time with pause is the core ([EraProgression.md](./EraProgression.md) §1). The UI maps real seconds to ticks per era and keeps the clock readable.

| Control               | Behavior                                                                                                                                   |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| Pause (space)         | Stops the simulation; **orders can be drafted but are sealed on resume**, with delay clocks starting at the in-game moment they are sealed |
| Speed 1–5             | Real seconds per tick per era; default speed 2; the prototype's 1–5 scale persists                                                         |
| Fast forward until... | Next tier ≤ 2 notification; next season / harvest / plan end / election; arrival of a courier/order; a chosen date                         |
| Auto-slowdown         | Speed falls one level when a crisis tier arrives, when an army enters contact, or when an era boundary is near                             |
| Decision points       | In Band lens, time stops at each council scene (the tempo is generational: few, heavy decisions)                                           |
| Calendar display      | In the polity's own calendar (regnal year, lunar month, BCE/CE, Japanese era name where relevant), with the neutral date on hover          |

Reference speeds (target, tunable):

| Era                              | 1 tick ≈        | Speed 2 (default) shows ≈                | Notes                                                                            |
| -------------------------------- | --------------- | ---------------------------------------- | -------------------------------------------------------------------------------- |
| 0 Emergence                      | 1,000 → 100 yr  | 1 tick per 6 s; decision points dominate | Fast between scenes, slow in scenes                                              |
| 1–2 Neolithic, antiquity         | 10 yr → 1 yr    | 1 year per 3 s                           | Harvest-cycle pauses                                                             |
| 3–4 Post-classical, early modern | 1 month         | 1 month per 2 s                          | Seasonal campaigns                                                               |
| 5–6 Industrial, modern           | 1 week → 1 day  | 1 week per 1.5 s                         | Auto-slowdown on data release and crisis                                         |
| 7–8 Solar, interstellar          | 1 day → 1 month | Delay-aware                              | Light-lag order tokens visible; see [SpaceAndXenology.md](./SpaceAndXenology.md) |

Multiplayer constraints on time controls are in [Multiplayer.md](./Multiplayer.md) §8.

## 11. Onboarding and Tutorials

### 11.1 Principles

Learning goals per lens are fixed at three levels: (1) _read_ the home screen; (2) perform one core verb loop; (3) understand the signature crisis. The tutorial is **inside the scenario**, not a separate mode (situated learning; Gee, 2003), delivered by the regime's advisor, and always skippable. Each tutorial scenario is a short historical vignette with a single clear objective.

| Lens       | First 20 minutes                                                                                       | Primer card says                                         |
| ---------- | ------------------------------------------------------------------------------------------------------ | -------------------------------------------------------- |
| Band       | A drought year: read mood words, make one proposal, watch consensus form; a rumor of a distant spring  | "You cannot order. You can only propose."                |
| Tributary  | Set a quota, read the ledger's ages, order a census, see legibility change; a courier brings late news | "You see only what has been recorded."                   |
| Feudal     | Call a levy: see promises versus arrivals; one vassal reneges                                          | "Your army belongs to others."                           |
| Capitalism | Change a rate; wait for lagged data; read a revision                                                   | "You steer; you do not drive."                           |
| Planning   | Draft a plan; read a band; inspect one enterprise; see the bias                                        | "Every number was reported by someone with an interest." |

### 11.2 Scaffolding Mechanisms

- **Progressive disclosure.** Verbs unlock by exposure (first use of a province type, first crisis), not by an arbitrary tech wall; locked verbs are listed greyed with the reason ("requires a recorded census").
- **Annotated first events.** First occurrences of an uncertainty form (a range, a rumor, a stale date) trigger a one-time explanatory tooltip with the learning link to the help overlay.
- **Practice ground.** A sandbox polity per lens with no consequences and a "show truth" toggle for training calibration of uncertain data.
- **Glossary.** Each lens term (Mandate, Favor, Plan Authority) is explained in-line with its real-world reference.

### 11.3 Lens Switch: Dual Power Onboarding

A regime change (revolution, coup, reform, drift past the hysteresis margin) is a competence shock ([Overview.md](./Overview.md) §8). The transition follows the **dual power** phase of [RegimeSystem.md](./RegimeSystem.md) §7.

```mermaid
sequenceDiagram
  participant P as Player
  participant UI as Interface
  participant S as Simulation
  S->>UI: Challenger archetype passes margin h for T ticks
  UI->>P: Foreshadow: "factions of the new order gather" (tier 2)
  S->>UI: Dual power begins
  UI->>P: Before/after card: verbs lost, verbs gained, information changes, new agency currency
  UI->>P: Old home screen ghosted; new home screen partly active
  loop each period during dual power
    UI->>P: Unlock next verb group with advisor intro (new advisor persona)
    P->>S: Act using old verbs (weakening) or new verbs
  end
  S->>UI: New lens fully adopted
  UI->>P: Retrospective: what changed in your information (old numbers now Stale/Word)
```

- **Before/after card:** a three-column diff (Verbs, Information, Currency) with mapping hints: _which skills transfer_ (map reading, protocol negotiation, the Why? inspector) and which do not.
- **Visible exchange rate of agency currencies** at transition (Mandate becomes Plan Authority at a stated ratio derived from the old stock and the new coalition), so the player sees the continuity.
- **Ghosted legacy panels.** The old home screen stays accessible read-only, showing that the information it contained is no longer produced (planning bands appear where exact prices were).
- **Telemetry** of time-to-competence after a switch ([EvaluationPlan.md](./EvaluationPlan.md)).
- **Optional** "Transition coach" can be disabled in settings.

## 12. Cognitive Load Management

Cognitive load theory distinguishes intrinsic, extraneous and germane load (Sweller, 1988; Sweller, Ayres & Kalyuga, 2011). The design uses the lens to reduce extraneous load while keeping intrinsic complexity (the real mechanisms) intact.

| Load type  | Source in this game                                    | Tactic                                                                                                                                                 |
| ---------- | ------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Intrinsic  | Interacting systems (economy, law, war, culture)       | Layered models: show the dominant 3–5 causes first; deeper detail on demand (Why? tree)                                                                |
| Extraneous | Irrelevant UI, redundant numbers, inconsistent layouts | Lens filtering; shared layout frame; identical widgets for identical concepts across lenses; limit simultaneous panels to a primary plus two secondary |
| Germane    | Building schemas about regimes and causes              | Comparisons across lenses (Archive), the Why? inspector, hindsight reveals                                                                             |

Working targets (to be tested with NASA-TLX, Hart & Staveland, 1988; [EvaluationPlan.md](./EvaluationPlan.md)):

- At most about 7 top-level verb groups visible at once on a home screen (Miller, 1956, as a heuristic, not as a hard law); deeper verbs in grouped submenus.
- At most 3 simultaneous interrupts per in-game year (§9).
- A new figure kind (range, rumor) is introduced alone and rehearsed before other kinds appear.
- Consistent location for agency currency, date, alerts and Why? across lenses.
- **Delegation as load reduction _and_ realism.** The player has limited **administrative attention** (a bounded resource tied to bureaucratic size and the lens). Standing orders and delegates spend it once, which models how real rulers coped, and prevents micromanagement without an arbitrary cooldown.
- **Pace instead of difficulty.** The lens tempo (generational vs. quarterly) is the main load regulator; auto-slowdown and pause always allow thinking.

## 13. Accessibility

| Area                     | Requirement                                                                                                                                                                                                                                                                                                                               |
| ------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Color-blind safety       | Default categorical palette is the Okabe–Ito set (Okabe & Ito, 2002/2008); sequential and diverging scales use perceptually uniform, color-vision-safe ramps (Harrower & Brewer, 2003; Crameri et al., 2020). Never encode meaning by color alone                                                                                         |
| Redundant coding         | Every color has a secondary cue: glyph, hatching pattern, letter, position or text label (polity colors come with a 1–2 letter tag and border pattern; protocol colors with line patterns)                                                                                                                                                |
| Contrast and themes      | High-contrast theme and light/dark themes; WCAG 2.2 AA contrast targets for text and key UI (W3C, 2023); TUI themes limited to the 16 ANSI colors plus bold/underline so terminal themes apply                                                                                                                                            |
| Keyboard only            | Full keyboard operation in both frontends; map navigation by region list, "jump to" search, adjacency (n/e/s/w/in/out), and entity cycling; every mouse action has a keyboard path; rebindable keys                                                                                                                                       |
| Screen readers (TUI)     | Terminal full-screen redraws are poorly read by screen readers. A **linear mode** (`--accessible`) turns the UI into a sequential text stream: labeled lines, no box-drawing, no canvas; changes appended as events; commands typed as words. The map is rendered as a list (region, owner, neighbors, distance) and a "describe" command |
| Screen readers (GUI)     | Accessibility tree via AccessKit (supported by egui) with names, roles and live regions for notifications; graphs and matrices offer table equivalents                                                                                                                                                                                    |
| Uncertainty accessibly   | Ranges are always available as text ("between 8,000 and 14,000"); Why? trees as nested lists                                                                                                                                                                                                                                              |
| Motion and time pressure | Reduced-motion setting; slower default speeds; auto-pause options; no real-time reflex input is ever required (the game is deliberative)                                                                                                                                                                                                  |
| Text and fonts           | Scalable text; dyslexia-friendly font option; line length and spacing settings; plain-language mode for glossary terms                                                                                                                                                                                                                    |
| Audio                    | Captions and visual equivalents for any audio cue (see [PresentationDirection.md](./PresentationDirection.md))                                                                                                                                                                                                                            |
| Cognitive                | Adjustable verbosity; "simple" notification profile; guided mode with pausing explanations                                                                                                                                                                                                                                                |

Guidance sources: Yuan, Folmer & Harris (2011); the Game Accessibility Guidelines; WCAG 2.2.

## 14. Localization

English is the default; Japanese is fully supported in the UI, help, events and chronicle. Both languages are first-class in tests.

### 14.1 String Organization

| Option | Description                                                      | Pros                                                                                      | Cons                                                                           |
| ------ | ---------------------------------------------------------------- | ----------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| A      | Rust `const` strings (current `ui/text.rs`)                      | Zero dependencies; compile-time checked                                                   | No plural/gender/context; recompile per language; translators need code access |
| B      | gettext `.po` catalogs                                           | Mature tooling                                                                            | Weak for grammatical variants, parameterized sentences                         |
| **C**  | **Project Fluent `.ftl` bundles** (`fluent-rs`) with message IDs | Variants, selectors, terms and parameters; translators edit text only; per-locale grammar | Extra dependency; format learning                                              |

**Recommendation: C.** `ui/text.rs` is a staging file (all fixed strings are already centralized); it becomes `Locales/en/*.ftl` and `Locales/ja/*.ftl`.

- **IDs** are namespaced: `lens.band.verb.move-camp`, `lens.tributary.ledger.col-quota`, `word.scale.harvest.lean`, `why.template.harvest-shortfall`, `event.famine.title`.
- **Domain data** (event templates, chronicle phrases, rumor templates, historical-figure descriptions) holds IDs and parameters, not strings; texts live in locale bundles. A template variable can have formatter functions (`{ $amount | approx }`, `{ $date | calendar(culture) }`).
- **Ordinal word scales** (Dire ... Good) are localized lists with the numeric thresholds in data, so the mapping help (§6.2 rule 9) is generated.
- **Fallback.** Missing translation falls back to English and is logged; CI fails on missing keys for released languages and on unused keys; **pseudo-localization** (expanded, accented text) tests layout.
- **Glossary.** A shared EN–JA glossary governs key terms (Governance Lens: 統治レンズ; Agency currency: 権能通貨; Exchange protocol: 交換プロトコル; Legitimacy: 正統性; Dual power: 二重権力; Legibility: 読み取り可能性), identical to the Japanese design documents.
- **Japanese-specific issues.** No plural forms but counters and particles (the template system must allow classifiers per noun); no spaces between words (line breaking and TUI wrapping use a Unicode-aware breaker); full-width characters occupy two terminal cells (use `unicode-width` consistently in layout and in the canvas labels); number grouping by 万/億 for large numbers on request; year formats (西暦, 元号 where the culture uses them, BCE as 紀元前, BP as 年前); register for chronicle voice chosen per culture and era (see [EventsAndNarrative.md](./EventsAndNarrative.md)).
- **Names.** Place and person names use period-appropriate forms with modern names on hover; transliteration policy (Hepburn for Japanese in English UI, standard Japanese katakana conventions in JA UI) is documented in the glossary.
- **Document policy.** Following CLAUDE.md, every human-readable design doc has an English primary and Japanese secondary; UI texts follow the same priority.

## 15. Diegetic Presentation

### 15.1 Idea

Information arrives as **documents of the polity and era**, which supports immersion (Calleja, 2011; Ermi & Mäyrä, 2005) and is itself historically informative: the medium shapes what could be known (Innis, 1950; Scott, 1998). A diegetic interface is one that exists in the game world (Galloway, 2006; Jørgensen, 2013).

| Option | Description                                       | Pros                                                                                        | Cons                                                            |
| ------ | ------------------------------------------------- | ------------------------------------------------------------------------------------------- | --------------------------------------------------------------- |
| A      | Standard HUD for all eras                         | Clear, cheap                                                                                | Anachronistic; undermines immersion                             |
| B      | Fully diegetic (no abstract UI)                   | Maximum immersion                                                                           | Illegible, inaccessible, expensive to localize                  |
| **C**  | **Hybrid: diegetic skin over a plain data layer** | Immersion with legibility; "Plain view" toggle serves accessibility and the Analyst profile | Dual production effort (mitigated by template-driven documents) |

**Recommendation: C.**

### 15.2 Documents by Regime and Era

| Regime / era              | Document forms                                                                                              | Notes                                            |
| ------------------------- | ----------------------------------------------------------------------------------------------------------- | ------------------------------------------------ |
| Band                      | Told stories at the fire, tally sticks and knotted cords, painted marks; trail signs                        | Numbers become tallies, then words               |
| Early tributary           | Clay tablets and tokens (Schmandt-Besserat, 1992), bamboo slips, papyrus rolls, knotted cords (Urton, 2003) | Ledger rows as tablet lines; scribes as advisors |
| Tributary (classical)     | Census registers, memorials to the throne, edicts, tribute lists                                            | Courier delay visible on seals                   |
| Feudal                    | Charters, rolls, cartularies, heralds' letters, homage records (Clanchy, 1979)                              | Letters in the vassal's voice with a temper tone |
| Mercantile / early modern | Bills of exchange, ship manifests, gazettes, ambassadors' dispatches                                        | Dispatches arrive late and partial               |
| Industrial                | Telegrams, statistical yearbooks, parliamentary papers, press                                               | Reports with publication dates                   |
| Planning                  | Plan tables, balance sheets, party-congress theses, bulletins, enterprise reports                           | Boilerplate reports (the "reported" mark)        |
| Modern                    | Briefing notes, dashboards, polls                                                                           | Dashboard is already diegetic                    |
| Space                     | Time-stamped packets with light-lag, charters, probe telemetry                                              | Age stamps are the main UI element               |
| Alien                     | Decoded fragments with confidence marks                                                                     | See [SpaceAndXenology.md](./SpaceAndXenology.md) |

### 15.3 Rules

- **Paper under the glass:** each document opens with a "Plain view" showing the underlying `Shown` values and their provenance. Diegetic text is generated from the same view model; it never includes facts absent from it (no hidden information in flavor).
- **Voice from templates:** the era-voice phrases are template-driven and localized ([EventsAndNarrative.md](./EventsAndNarrative.md) §7). The voice of a document reveals the author's bias (the governor who flatters, the temple that exaggerates).
- **Writing systems:** fonts and layout mimic real writing direction and media only when legibility is retained (vertical text in East Asian documents only with a horizontal fallback).
- **TUI rendering:** boxed text frames with period headings (ASCII or Unicode borders); linear mode prints plain text.
- **Art direction** details are in [PresentationDirection.md](./PresentationDirection.md).

## 16. Prototype Status and Roadmap

| Item             | Prototype today                                                 | Next step                                               |
| ---------------- | --------------------------------------------------------------- | ------------------------------------------------------- |
| Epistemic filter | `Lens::present`, `Shown` (Word, Approx, Range, Exact); band fog | Add Stale, Rumor, Unknown, Contested; provenance        |
| Home screens     | Generic tabs (Overview, Actions, Exchange, World, Log)          | Per-lens home screen module for Band, Tributary, Plan   |
| Why? inspector   | None                                                            | Contribution records on tracked variables in `world.rs` |
| Map modes        | One political canvas with 3 views                               | Mode switcher; legibility and trade layers              |
| Localization     | Strings centralized in `ui/text.rs`                             | Fluent bundles; EN and JA                               |
| Accessibility    | None                                                            | Linear mode; ANSI 16-color high-contrast theme          |
| Time             | Pause, speed 1–5                                                | Fast-forward-until; auto-slowdown; order tokens         |

## 17. Realism vs. Abstraction

| Abstraction                                                         | Why                                                                                                                                                                   |
| ------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Calibrated noise models stand for the whole of real reporting error | Real errors have many idiosyncratic causes; directional bias plus age growth captures the structure that matters                                                      |
| Perceived-cause vocabularies are authored, not simulated            | Cognition about omens is cultural; authored vocabularies are checked by historians and anthropologists                                                                |
| Interrupt budget and auto-pause                                     | Real rulers were interrupted by events at the pace of messengers; a fixed budget keeps real-time play tractable                                                       |
| Plain-view toggle                                                   | A modern reader needs a way to see the underlying data; it is marked as translation                                                                                   |
| Dry runs use the player's model                                     | Real planners ran models, not the world; the estimate error is part of the experience                                                                                 |
| Single-player-like UI for a world of many regimes                   | Other polities' UIs are not modeled; AI actors use the same view-filtered information through the AI layer ([ArtificialIntelligence.md](./ArtificialIntelligence.md)) |

## 18. Proposed Changes to Existing Docs

- [RegimeSystem.md](./RegimeSystem.md) §4: add an explicit "epistemic form" field to the lens (which `Shown` kinds, staleness drivers, rumor channels), beyond `InfoMode`.
- [CoreSimulation.md](./CoreSimulation.md) §0: define tracked variables and contribution records as part of the shared world model, to support the Why? inspector.
- [Overview.md](./Overview.md) §11: add accessibility and screen-reader checks and the calibration check for uncertainty displays to the evaluation plan.
- `Docs/Architecture.md`: add the presentation layer (`histsim_view`) and the localization pipeline when implemented.

## 19. Open Questions

1. How much of the true cause should the Balanced profile reveal for non-measured quantities?
2. Should the interrupt budget scale with the number of polities the player controls (e.g. late game holdings)?
3. Is a pure-text linear mode adequate for blind players across the full game, or do we need a tutorial campaign tuned for non-visual play?
4. How should the lens-switch exchange rate between agency currencies be derived to be both plausible and not exploitable?
