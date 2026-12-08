# Core Simulation: Economy, Culture, War, Technology, Law

> Design draft v0.1. Japanese version: [CoreSimulation.ja.md](./CoreSimulation.ja.md). Overview: [Overview.md](./Overview.md). Code architecture of the prototype: [../Architecture.md](../Architecture.md)

## 0. Shared World Model

Entities: **Region** (province), **Pop** (population group: culture, occupation, beliefs), **Polity** (regime vector, legal code, agency currency, stocks), **Good**, **Channel** (exchange relationship), **Knowledge** (technology fields), **Law clause**. All regimes run on this same model; only the allocation solvers, lenses and protocols differ.

## 1. Economy

- **Production**: labor × productivity × regional resource yield × technology.
- **Allocation by pluggable solvers**, one per Polanyi mode, blended by the polity's allocation mix **a**:
  - _Reciprocity solver_: need-based sharing inside kin / community networks.
  - _Redistribution solver_: the center collects (tribute or plan) and redistributes by priority, with reporting noise and leakage.
  - _Market solver_: prices adjust to excess demand; labor and investment follow profitability.
- **Growth regimes emerge**: Malthusian stagnation → post-Malthusian → modern growth with demographic transition (Galor & Weil, 2000; Galor, 2011).
- **Crisis models**: structural-demographic secular cycles (Turchin & Nefedov, 2009); financial instability (Minsky, 1986); shortage (Kornai, 1980).
- **Money is an institution, not a universal**: commodity money / specie is needed only by protocols that settle in currency (see [InterRegimeExchange.md](./InterRegimeExchange.md)).

## 2. Culture

- Traits are transmitted with conformist and prestige biases (Boyd & Richerson, 1985).
- Cultural complexity depends on effective population size and connectivity (Henrich, 2004).
- Culture shapes valuation functions (prestige goods, taboos), legitimacy beliefs and receptiveness to regime contamination.

## 3. War

- Military organization follows the regime: raiding parties, levies, feudal levies that require vassal consent, standing armies, mass conscription, automated forces.
- Combat is abstract Lanchester-type attrition (Lanchester, 1916) modified by technology, terrain and morale; logistics limit reach (van Creveld, 1977).
- Inter-polity military pressure and the diffusion of military technology drive institutional complexity (Turchin et al., 2013).
- War aims follow the regime (revenge, tribute, dynastic claims, market access, security buffers). Peace terms can **impose protocols** (unequal treaties).

## 4. Technology

- A **knowledge graph**, not a fixed tree. Discovery rate ∝ researchers × connectivity × institutional fit (Kremer, 1993; Romer, 1990).
- Diffusion travels along channels according to each protocol's leakage.
- Regression is possible under isolation (Henrich, 2004).
- Regime research styles differ: mission-oriented (planning), diffuse and incremental (markets), guarded (theocracy), slow but robust (band).
- **Meta-technologies change the game itself**: writing (codified law, records → infrastructural power), statistics, printing, telegraph (shorter command delay), computing (planning information capacity; Medina, 2011), AI, spaceflight.

## 5. Law (Legal Code)

- A code is a set of clauses across domains: property, labor and status, family and kinship, succession, religion, trade and foreign exchange, citizenship and migration, justice, governance, and (later) space and commons.
- Before writing exists there is only **customary law**, which drifts with culture and cannot be enacted.
- **De jure vs. de facto**: each clause has an enforcement cost (needs infrastructural power) and must be accepted by power holders (North, 1990; Acemoglu & Robinson, 2006). Laws set the _de jure_ regime target; the _de facto_ regime vector moves toward it at a rate set by enforcement, while exchange contamination and crises push it away. The gap is **legitimacy tension**.
- The procedure for changing law is defined by the regime's lens (consensus, decree, vassal assent, parliament, party congress, deliberative assembly).
- In the space era, the player writes **charters** for colonies because light-lag prevents direct control.
