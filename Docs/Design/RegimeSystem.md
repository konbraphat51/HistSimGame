# Regime System and Governance Lenses

> Design draft v0.2. Japanese version: [RegimeSystem.ja.md](./RegimeSystem.ja.md). Overview: [Overview.md](./Overview.md)

## 1. Problem

The player's regime (band egalitarianism, capitalism, central planning, ...) must produce a **different game experience**, while polities with different regimes coexist on the same map and keep interacting. Two things are therefore needed:

1. A **regime model** that is rich enough to drive different experiences but continuous enough to allow reform, hybrids and revolutions.
2. A **presentation layer** (the Governance Lens) that turns the regime into concrete verbs, information and goals.

## 2. How a Regime Is Modeled — Options

| Option | Description                                                            | Pros                                                       | Cons                                                                           |
| ------ | ---------------------------------------------------------------------- | ---------------------------------------------------------- | ------------------------------------------------------------------------------ |
| A      | Discrete regime types chosen from a list                               | Easiest to give each type a strong identity                | Rigid; invites a ladder of history (violates P3); no hybrids                   |
| **B**  | Continuous regime space; named **archetypes** are basins in that space | Hybrids, gradual reform and revolutions fall out naturally | Needs a classifier and hysteresis; harder to explain                           |
| C      | Regime fully emergent from enacted laws                                | Maximum freedom                                            | Weak identity; hard to guarantee a distinct experience; ignores de facto power |

**Recommendation: B, with the position computed from laws (de jure) and from the actual distribution of power and practice (de facto).** This takes C's strength (laws matter) while keeping A's strength (recognizable archetypes). The de jure / de facto split follows North (1990) and Acemoglu & Robinson (2006): a constitution can promise democracy while military or oligarchic power holders ignore it, and the gap itself becomes gameplay (legitimacy tension, black markets).

## 3. Regime Space

A polity's regime is a vector **R** composed of five components.

| Component            | Representation                                                                    | Grounding                                                                              |
| -------------------- | --------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| Allocation mix **a** | Simplex over **Reciprocity / Redistribution (command) / Market exchange**         | Polanyi's forms of integration (Polanyi, 1944; Polanyi, Arensberg & Pearson, 1957)     |
| Ownership mix **o**  | Shares of key assets held as **Commons / Private / State / Collective**           | Distinguishes e.g. market socialism from capitalism; commons governance (Ostrom, 1990) |
| State power **d, i** | **Despotic** power (over society) and **Infrastructural** power (through society) | Mann (1984)                                                                            |
| Society power **s**  | Organized capacity of society to constrain the state                              | Acemoglu & Robinson (2019), _The Narrow Corridor_                                      |
| Legitimacy mix **l** | **Tradition / Charisma / Legal-rational / Performance**                           | Weber (1922), extended with output ("performance") legitimacy                          |

**Archetype classification.** Each archetype _k_ has a prototype vector **p_k**. Archetype weights are computed as `w_k = softmax(-dist(R, p_k) / τ)`. The **active lens** is the top archetype, but it only switches when a challenger's weight exceeds the current one by a margin _h_ for _T_ consecutive ticks (hysteresis), so lenses do not flicker. Secondary archetypes above a threshold lend some of their verbs to the active lens, which produces playable hybrids (e.g. a developmental state borrows planning verbs).

## 4. The Governance Lens

A lens is the bundle that makes a regime _feel_ different. Every archetype defines all eight slots.

| Slot                | Question it answers                                                                 |
| ------------------- | ----------------------------------------------------------------------------------- |
| **Verbs**           | What can I do?                                                                      |
| **Information**     | What can I see, at what resolution and with what noise?                             |
| **Agency currency** | What do I spend to act, and how is it earned?                                       |
| **Success metrics** | By whose yardstick am I doing well?                                                 |
| **Crisis deck**     | How does this regime typically fail?                                                |
| **Tempo**           | How often, and at what time scale, do I make decisions?                             |
| **Law procedure**   | How are laws changed?                                                               |
| **UI paradigm**     | Which primary screen embodies the regime (map, ledger, graph, matrix, rule editor)? |

## 5. Archetypes in Detail

Six archetypes are specified in full because they span the widest range of experiences. Others are summarized in section 6.

### 5.1 Band Egalitarianism ("Primitive Communism")

Grounding: generalized reciprocity (Sahlins, 1972); reverse dominance hierarchy (Boehm, 1999); population size and cultural complexity (Henrich, 2004); escape from states (Scott, 2009).

| Slot            | Design                                                                                                                                                                                                                  |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Move camp / migrate; allocate foraging and hunting effort; hold rituals; arrange exogamous marriages (alliances); host feasts and gift exchanges; split or merge the band; adopt or reject an innovation; raid / avenge |
| Information     | Local radius only. Distant lands appear as **rumors** carried along marriage and gift networks (they can be wrong). No numbers: qualitative indicators (hunger, tension, mood)                                          |
| Agency currency | **Consensus** — earned when proposals succeed and needs are met. Proposals that disproportionately benefit the leader trigger leveling (ridicule, ostracism, desertion)                                                 |
| Success metrics | Survival; staying within a sustainable group size; size of the cultural repertoire; cohesion                                                                                                                            |
| Crisis deck     | Climate shocks and famine; fission; feud spirals; cultural loss under isolation; encounter with expanding farmers or states                                                                                             |
| Tempo           | Generational — few, heavy decisions per in-game century                                                                                                                                                                 |
| Law procedure   | Customary law only; it changes through repeated practice and elder consensus, never by decree                                                                                                                           |
| UI paradigm     | Campfire council + trail map                                                                                                                                                                                            |

**Feels like** a survival / roguelite game crossed with a social puzzle: "first among equals". **Strengths**: resilience, mobility, very low overhead, ability to escape states. **Weaknesses**: a scale ceiling and limited storage.

### 5.2 Tributary Empire

Grounding: tributary mode of production (Wolf, 1982); high despotic but low infrastructural power (Mann, 1984); legibility (Scott, 1998) and grain states (Scott, 2017); secular cycles (Turchin & Nefedov, 2009).

| Slot            | Design                                                                                                                                                                                                                                                  |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Set tribute and tax quotas per province; levy corvée for granaries, canals, walls and monuments; appoint and rotate governors; perform state rituals; grant titles; run a census or cadastral survey; resettle populations; conquer and receive tribute |
| Information     | **Legibility**: you only see what your census and surveys have recorded. Remote provinces show stale estimates; governors skim and misreport                                                                                                            |
| Agency currency | **Mandate** (legitimacy from rituals, harvests and victories) plus **grain reserves** as the hard currency of the state                                                                                                                                 |
| Success metrics | Granary stability; territorial integrity; monuments (prestige); dynastic continuity                                                                                                                                                                     |
| Crisis deck     | Secular cycle (population pressure → elite overproduction → fiscal crisis → revolt); peasants fleeing to non-state hills; succession crises; overextension                                                                                              |
| Tempo           | Annual (harvest cycle) and generational (dynasty)                                                                                                                                                                                                       |
| Law procedure   | Decree, constrained by tradition and religious authorities                                                                                                                                                                                              |
| UI paradigm     | Granary ledger + legibility overlay on the map                                                                                                                                                                                                          |

**Feels like** balancing extraction against sustainability while control decays with distance.

### 5.3 Feudal Polity

Grounding: fragmented sovereignty and personal bonds (Bloch, 1939–40); chartered towns as seeds of society power (Acemoglu & Robinson, 2019).

| Slot            | Design                                                                                                                                                                                                             |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Verbs           | Grant or revoke fiefs; arbitrate disputes; arrange marriages; summon a council or assembly; **call levies** (each vassal decides how many to send); negotiate with the church; charter towns (rights to merchants) |
| Information     | Own demesne in detail; vassal lands only through what vassals report plus their visible temper; an obligations ledger                                                                                              |
| Agency currency | **Favor** — a ledger of personal debts and loyalty; honor                                                                                                                                                          |
| Success metrics | Dynastic prestige; strength of the loyalty network; demesne income                                                                                                                                                 |
| Crisis deck     | Vassal revolts; succession wars; overmighty subjects; conflict with the church; plague shocks                                                                                                                      |
| Tempo           | Seasonal campaigns; the life cycles of lords                                                                                                                                                                       |
| Law procedure   | Custom and charters; changes require the consent of the great vassals                                                                                                                                              |
| UI paradigm     | Relationship graph                                                                                                                                                                                                 |

**Feels like** network management where all power is borrowed. Chartering towns is a classic trade-off: income now, a stronger merchant class (and regime drift) later.

### 5.4 Liberal Market Capitalism

Grounding: prices as information (Hayek, 1945); financial instability (Minsky, 1986); the political business cycle (Nordhaus, 1975); liberal market economies (Hall & Soskice, 2001); capital and inequality (Piketty, 2014).

| Slot            | Design                                                                                                                                                                                                                                                                                                                                                                        |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Fiscal policy (tax and spend); regulation (labor, environment, finance); tariffs; public goods (infrastructure, education, R&D grants); property and contract enforcement; appoint the central bank governor (an independent bank sets rates itself); bailouts; antitrust. **You cannot order private production**; state-owned enterprises are possible at a legitimacy cost |
| Information     | Rich, near-real-time price signals (prices, profits, unemployment, interest rates). Hidden: expectations and sentiment; leverage in the financial system is partly opaque                                                                                                                                                                                                     |
| Agency currency | **Political capital** (approval, spent on reforms) plus **fiscal space** (budget and borrowing capacity)                                                                                                                                                                                                                                                                      |
| Success metrics | Growth; employment; approval and elections; financial stability. Capitalists measure profitability                                                                                                                                                                                                                                                                            |
| Crisis deck     | Booms and financial crises; inequality → class conflict and populism; electoral cycles; capital flight                                                                                                                                                                                                                                                                        |
| Tempo           | Quarterly data, electoral cycles                                                                                                                                                                                                                                                                                                                                              |
| Law procedure   | Parliamentary procedure; courts can strike laws down; lobbying                                                                                                                                                                                                                                                                                                                |
| UI paradigm     | Market dashboard                                                                                                                                                                                                                                                                                                                                                              |

**Feels like** steering a ship with lag through indirect levers and managing expectations. **Strengths**: innovation, information efficiency, adaptability. **Weaknesses**: instability, inequality, short-termism.

### 5.5 Central Planning

Grounding: shortage economy and the socialist system (Kornai, 1980; 1992); soft budget constraint (Kornai, 1986); ratchet effect (Weitzman, 1980); the knowledge problem (Hayek, 1945) versus computational planning (Cockshott & Cottrell, 1993); the politics of planning networks (Gerovitch, 2008; Peters, 2016); catch-up industrialization (Gerschenkron, 1962).

| Slot            | Design                                                                                                                                                                                                                                                                                                              |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Draft the multi-year plan (sector and regional output targets, investment allocation); set administrative prices and wages; allocate inputs (material balances); set priority sectors; launch mobilization campaigns; reorganize ministries; reform enterprise incentives; build statistical and computing capacity |
| Information     | Everything is reported — through enterprise reports biased by incentives: managers under-report capacity and over-report output to obtain easier targets. Values are shown **with confidence bands**; inspections remove bias locally at a cost; statistics and computing technology narrow the bands               |
| Agency currency | **Plan authority** (cohesion of party and state) plus **information capacity** (how many plan variables you can set precisely; the rest is filled in by the bureaucracy, with errors)                                                                                                                               |
| Success metrics | Plan fulfillment; heavy-industry and mission output; full employment; security                                                                                                                                                                                                                                      |
| Crisis deck     | Shortages, queues and hoarding; zombie enterprises; black markets (an internal market protocol, see [InterRegimeExchange.md](./InterRegimeExchange.md)); cadre corruption; consumer-sector stagnation; legitimacy crisis                                                                                            |
| Tempo           | Annual and five-year plans; campaigns                                                                                                                                                                                                                                                                               |
| Law procedure   | Party congress and decree                                                                                                                                                                                                                                                                                           |
| UI paradigm     | Plan matrix (input–output table)                                                                                                                                                                                                                                                                                    |

**Feels like** a flow-optimization puzzle under uncertain numbers, with the potential for dramatic catch-up and mission megaprojects. **Strengths**: mobilization, focus on priorities, insulation from market crises. **Weaknesses**: information and incentive problems, consumer variety. **Technology hook**: computing and networked statistics raise information capacity and open a path to the Cybernetic Planning archetype — but bureaucratic factions that profit from opacity can block it, as happened historically with the Soviet OGAS proposals (Gerovitch, 2008; Peters, 2016).

### 5.6 Post-scarcity Commons (future)

Grounding: commons governance (Ostrom, 1990); the non-linear "return" of egalitarian forms (Graeber & Wengrow, 2021).

| Slot            | Design                                                                                                                                                                                                                                                           |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs           | Design commons rules for what is still scarce (energy, compute, rare matter, attention); configure reputation systems; convene mission assemblies; write **value charters for AI stewards**; fund cultural projects and exploration; write charters for colonies |
| Information     | Near-perfect material data. Opaque: social meaning and the internal reasoning of AI stewards (interpretability technology reduces this)                                                                                                                          |
| Agency currency | **Trust** of deliberative assemblies                                                                                                                                                                                                                             |
| Success metrics | Flourishing indices; cultural creation; exploration; resilience                                                                                                                                                                                                  |
| Crisis deck     | Free-riding on scarce commons; value drift of AI stewards; apathy and crises of meaning; capture of reputation systems                                                                                                                                           |
| Tempo           | Deliberative cycles                                                                                                                                                                                                                                              |
| Law procedure   | Deliberative assemblies with AI-assisted drafting                                                                                                                                                                                                                |
| UI paradigm     | **Rule editor** — the player writes rules that then run on their own                                                                                                                                                                                             |

**Feels like** constitutional design as a meta-game. Its allocation mix returns to the reciprocity corner of the simplex, but at very high capacity — a deliberate rhyme with the band era.

## 6. Other Archetypes (Summary)

| Archetype                                     | Verb twist                                                         | Agency currency              | Signature crisis                            | Grounding                                    |
| --------------------------------------------- | ------------------------------------------------------------------ | ---------------------------- | ------------------------------------------- | -------------------------------------------- |
| Chiefdom / Big-man                            | Redistributive feasting                                            | Prestige                     | Competitive feasting overreach              | Sahlins (1972)                               |
| Nomadic confederation                         | Mobile herds; raiding and extracting tribute from sedentary states | Clan loyalty, charisma       | Fragmentation at succession                 | Turchin et al. (2013)                        |
| City-state republic                           | Citizen assembly; trade                                            | Assembly votes, civic virtue | Factional strife                            | —                                            |
| Theocracy                                     | Doctrine constrains technology and law                             | Sanctity                     | Schism and heresy                           | Weber (1922)                                 |
| Mercantile absolutism                         | Chartered companies; bullion                                       | Treasury and royal credit    | Sovereign debt crisis                       | Acemoglu, Johnson & Robinson (2005)          |
| Coordinated market economy / social democracy | Tripartite bargaining (state, unions, employers)                   | Social partnership trust     | Fiscal strain, ageing, global competition   | Hall & Soskice (2001)                        |
| Developmental state                           | Guided credit and industrial targets for private firms             | Bureaucratic capacity        | Capture by conglomerates                    | Johnson (1982); Gerschenkron (1962)          |
| Market socialism / self-management            | Worker councils run enterprises                                    | Council approval             | Regional imbalance, inflation               | Kornai (1992)                                |
| Corporatist authoritarianism                  | State-organized interest groups                                    | Cohesion and coercion        | Succession and legitimacy collapse          | —                                            |
| Corporate sovereignty (future)                | The polity is a firm; shareholder votes                            | Market capitalization        | Hostile takeover                            | —                                            |
| Cybernetic planning (future)                  | Real-time data-driven planning                                     | Compute and data integrity   | Model-error cascades; surveillance backlash | Medina (2011); Cockshott & Cottrell (1993)   |
| Algorithmic technocracy (future)              | AI-drafted policy ratified by humans                               | Trust in the algorithm       | Opacity and value drift                     | —                                            |
| Alien regimes                                 | Defined on the same axes plus hidden alien-specific axes           | (varies)                     | (varies)                                    | See [EraProgression.md](./EraProgression.md) |

## 7. Regime Transitions

```mermaid
stateDiagram-v2
  [*] --> Stable
  Stable --> Drifting: laws / practice / exchange side effects move R
  Drifting --> Stable: R stays inside the current basin
  Drifting --> DualPower: challenger archetype exceeds margin h for T ticks
  Stable --> Crisis: crisis deck event + organized opposition
  Crisis --> DualPower: revolution or coup succeeds
  Crisis --> Stable: crisis suppressed or reformed
  DualPower --> Stable: new lens fully adopted
```

- **Drift** (continuous): laws, economic structure (e.g. storable surplus breeds inequality), technology (e.g. computing raises planning capacity), and exchange side effects (e.g. Atlantic-style trade enriching merchants, Acemoglu, Johnson & Robinson, 2005).
- **Reform** (lawful): uses the current regime's law procedure.
- **Revolution / coup** (discontinuous): triggered by a crisis plus an organized opposition. The player stays with the polity.
- **Dual power phase**: the old and new lenses are partly active for a while; new verbs are disclosed progressively. This is the main mitigation for competence loss (see [Overview.md](./Overview.md) §8).

## 8. Internal Heterogeneity

One polity can contain zones running different regimes: special economic zones, frontiers with non-state peoples (Scott, 2009), vassals, colonies and autonomous regions. The map has a per-province regime layer. **Internal regime borders are also protocol borders** and use the same exchange machinery as international ones.

## 9. Balance Principles

- **Situational fitness, not equal power.** Each regime is strongest in different environments: planning in catch-up industrialization and mobilization (Gerschenkron, 1962), markets in frontier innovation and information processing (Hayek, 1945), bands in resilience under low density, tributary empires in mobilizing labor for large public works.
- **Every strength has a literature-grounded pathology** (section 5 crisis decks).
- **No regime is a dead end.** Every archetype has outgoing transitions; none is terminal.

## 10. Integration with the Detailed Designs

The full archetype catalog is in [ArchetypeCatalog.md](./ArchetypeCatalog.md). The detailed documents proposed further lens fields. **Decision: they become fields inside the existing eight slots, not new slots**, so the lens stays an eight-concept model for players (cognitive load, [Overview.md](./Overview.md) §8).

| Slot            | Added fields                                                                                                                                                                                    | Source                                                                             |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| Information     | Epistemic form: which kinds of `Shown` appear (exact, approximate, range, word, stale, rumor, unknown, contested), staleness drivers, rumor channels; command style; perceived-cause vocabulary | [UserInterface.md](./UserInterface.md), [WarAndDiplomacy.md](./WarAndDiplomacy.md) |
| Agency currency | War exhaustion as an input                                                                                                                                                                      | [WarAndDiplomacy.md](./WarAndDiplomacy.md) §9.1                                    |
| Success metrics | Ambitions: public commitments of the decision locus to measurable targets                                                                                                                       | [ProgressionAndBalance.md](./ProgressionAndBalance.md)                             |
| Verbs           | Research style: how the lens acts on knowledge (adopt or reject, academies and patents, markets, missions)                                                                                      | [Technology.md](./Technology.md)                                                   |
| UI paradigm     | Presentation voice: tone, pacing, sound and primary screen; transitions blend between voices                                                                                                    | [PresentationDirection.md](./PresentationDirection.md)                             |

Further decisions from [ArchetypeCatalog.md](./ArchetypeCatalog.md) and [LegalCode.md](./LegalCode.md):

- **Agency currency = five real stocks** (coalition support, administrative attention, credible commitment, fiscal and material capacity, quasi-voluntary compliance). Each lens names the stock that binds it; a constraint view shows the raw state. This replaces abstract per-lens scalars.
- **InfoMode vocabulary** gains `Testimony` (named sources, no tallies), `Telemetry` (sensor data with blind spots and Goodhart distortion) and `ModelOutput` (forecasts with limited explanation); each mode requires its institutions.
- **Law procedure** is a veto-player model with stage templates per archetype ([LegalCode.md](./LegalCode.md) §9); legitimacy tension $T$ is a first-class quantity computed from clause enforcement, norm distance and exemptions (§6); infrastructural power is never legislated, only required.
- §6 below is a summary; the full set of 22 archetypes with prototype vectors is in the catalog.

Regime-vector refinements, kept as **derived quantities, not new axes**:

- Society power **s** is the sum of named organized components (churches, assemblies, guilds, press, parties, unions; [CultureAndReligion.md](./CultureAndReligion.md)).
- Infrastructural power **i** is a composite of fiscal and legal capacity ([Economy.md](./Economy.md)); class power is the formal driver of regime drift.
- The size of the winning coalition (selectorate) is derived from the regime vector and factions ([ArtificialIntelligence.md](./ArtificialIntelligence.md) §11).
- Per-province regime layers (§8) are implemented as Zone objects ([MapAndPopulation.md](./MapAndPopulation.md)).
- Early space habitats measure air and water exactly, which biases colony lenses toward planning or commons ([SpaceAndXenology.md](./SpaceAndXenology.md)).
