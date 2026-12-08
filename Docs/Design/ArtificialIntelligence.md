# Artificial Intelligence of Non-Player Polities

> Design draft v0.2. Japanese version: [ArtificialIntelligence.ja.md](./ArtificialIntelligence.ja.md). Overview: [Overview.md](./Overview.md)

Related documents: [RegimeSystem.md](./RegimeSystem.md) (lenses, archetypes), [InterRegimeExchange.md](./InterRegimeExchange.md) (valuation and negotiation), [WarAndDiplomacy.md](./WarAndDiplomacy.md) (war, bargaining), [CoreSimulation.md](./CoreSimulation.md), [Economy.md](./Economy.md), [LegalCode.md](./LegalCode.md), [CultureAndReligion.md](./CultureAndReligion.md), [UserInterface.md](./UserInterface.md), [Multiplayer.md](./Multiplayer.md), [ProgressionAndBalance.md](./ProgressionAndBalance.md), [EvaluationPlan.md](./EvaluationPlan.md). The prototype's heuristic AI is in `Crates/HistSimCore/src/ai.rs`; this document describes its successor.

## 1. Problem and Principles

Hundreds of non-player polities, from bands to alien civilizations, must behave like their regimes and eras, not like copies of one "AI personality". With the design priority (realism > immersion > plausibility > entertainment), the AI follows these rules:

1. **Each AI pursues its own regime's success metrics**, not a universal score (P1, P6). A tributary court cares about granary stability and mandate; a band about survival and cohesion; a capitalist government about growth and re-election.
2. **No cheating.** An AI sees only what its regime and era could know, through the same Lens information interface as the player ([RegimeSystem.md](./RegimeSystem.md) §4). It pays the same costs in agency currency, uses the same verbs, and is bound by the same command delays and logistics.
3. **Bounded rationality** (Simon, 1955): limited information, limited attention, heuristics and biases that differ by culture and ruler.
4. **Wars and reforms are caused**, not rolled: war decisions follow bargaining failure (Fearon, 1995); reforms and revolutions come from simulated internal factions.
5. **Deterministic and explainable.** Every decision is logged with reasons so that the player's "why" traces can show a believable cause (plausibility), and so runs are exactly reproducible.
6. **Affordable.** The design must run thousands of polities in the early eras and hundreds later, at the fastest game speed.

## 2. Architecture

### 2.1 Approach — Options

| Option | Description                                                                                                                                | Pros                                                                                                       | Cons                                                                                                |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| A      | Finite-state machines / behavior trees per archetype                                                                                       | Predictable, cheap, easy to author                                                                         | Brittle; combinatorial blow-up of regimes × eras; weak explanations; hybrids unsupported            |
| **B**  | **Utility-based decision with shallow lookahead over the AI's own beliefs**, fed by a faction model (Millington & Funge, 2009; Mark, 2009) | Continuous regime space handled by weights; every term is loggable; cheap; hybrids fall out of the weights | Needs careful scale of utilities; can oscillate (needs commitment/inertia)                          |
| C      | Goal-oriented planning (GOAP/HTN) for multi-step plans (Orkin, 2006)                                                                       | Good for multi-step campaigns and projects                                                                 | Planner cost; needs action models                                                                   |
| D      | Monte Carlo tree search over a simulator (Browne et al., 2012)                                                                             | Strong tactical play                                                                                       | Needs full-fidelity forward model; omniscience temptation; expensive; poor explanations             |
| E      | Learned policies (reinforcement learning)                                                                                                  | Potentially strong                                                                                         | Opaque; non-deterministic training artifacts; learns to exploit sim quirks; no historical grounding |

**Recommendation: B as the core, C for multi-step "campaign plans" built from B's choices, D only inside a narrow tactical/battle-planning module using the AI's _belief_ state, and E only offline as a tool for finding balance exploits (never as shipped AI).** B is the only option whose decision rule is a transparent sum of regime-specific terms, which satisfies explainability and the "own yardstick" requirement directly.

### 2.2 Layers

```mermaid
flowchart TB
  W["World (ground truth)"] --> L["Lens information filter<br/>(what this regime could know)"]
  L --> BS["Belief state<br/>(estimates with age and uncertainty)"]
  BS --> FA["Faction model<br/>(interests, power, grievances)"]
  FA --> OBJ["Objective model<br/>(regime yardstick + ruler personality)"]
  BS --> OPT["Option generator<br/>(lens verbs, protocols, orders)"]
  OBJ --> SC["Scorer<br/>(expected utility, risk, cost, inertia)"]
  OPT --> SC
  SC --> PL["Plans and commitments"]
  PL --> ACT["Actions through the SAME verb API as the player"]
  ACT --> W
  SC --> LOG["Decision log<br/>(reason codes)"]
```

The structural guarantee against cheating is a **type-level barrier**: AI decision functions receive a `BeliefState` produced by the Lens information filter, never a reference to the `World`. Actions go through the same `perform(verb)` API as the player (as the current `ai.rs` already does through `verb::perform`). CI tests enforce both (§16.2).

## 3. Perception: Belief State

Each polity maintains a **belief state** about the world, updated incrementally:

| Belief item                        | Source / channel                                                  | Representation                                                                 |
| ---------------------------------- | ----------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| Own state (stocks, population)     | Own records, filtered by the lens (e.g. planning: biased reports) | Estimate with variance from the regime's information capacity                  |
| Neighbors' strength and intentions | Scouts, embassies, trade, spies, rumors                           | Estimate `x̂ = x·exp(ε)`, `ε ~ N(0, σ(K_ij)²)`, timestamp                       |
| Other polities' valuations         | Past channels and negotiations (Bayesian update)                  | `Ũ_j` with variance, see [InterRegimeExchange.md](./InterRegimeExchange.md) §3 |
| Map knowledge                      | Exploration, trade, reports                                       | Known regions; unknown ones are blank                                          |
| Reputation of others               | Treaty record, observed behavior                                  | Type belief per observer                                                       |
| Forecasts                          | Simple trend extrapolation (power shifts)                         | Linear / saturating trend with noise                                           |

Rules:

- **Staleness is explicit.** Each belief carries the date of the last update; its variance grows with age (the unknown does not remain frozen).
- **The same Knowledge of Partner `K_ij`** governs AI and player (§11.2 in [WarAndDiplomacy.md](./WarAndDiplomacy.md)).
- **Culture-specific misperception.** A cultural prior biases belief (e.g., a tributary court assumes foreign rulers are potential tributaries; a band reads unknown people through kin categories), producing historically plausible misunderstandings (Jervis, 1976).
- **Rumor channels.** Bands and early states receive world information as rumor along marriage and exchange networks; the AI treats them with noise and may act on false rumors.

## 4. Objectives: Regime-Specific Yardsticks

### 4.1 Utility form

For polity `i` with ruler/faction structure, utility is a weighted sum of concave terms plus a survival floor:

```
U_i = Σ_k  w_k · u_k(x_k)  −  ρ · P(ruin)         u_k concave (diminishing returns); w from regime × ruler × factions
```

`P(ruin)` represents existential failure (extinction of the band, dynastic fall, bankruptcy, revolution, conquest) and creates **risk aversion near ruin**, whereas rulers with a large buffer take more risk (loosely in the spirit of prospect theory; Kahneman & Tversky, 1979, e.g., gambles in losses).

### 4.2 Yardsticks by archetype (own success metrics)

| Archetype                 | Main terms (`u_k`)                                                                         | Notes                                                                                                |
| ------------------------- | ------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------- |
| Band egalitarianism       | Survival (food buffer), cohesion, group size within carrying capacity, cultural repertoire | Leader cannot pursue personal ambition: proposals that disproportionately benefit him cost consensus |
| Chiefdom                  | Prestige (feasting capacity), followers, tribute                                           | Competitive feasting spiral                                                                          |
| Tributary empire          | Granary stability, mandate, territorial integrity, monuments, dynastic continuity          | Prefers hierarchy recognition over conquest when cheap                                               |
| Nomadic confederation     | Herd size, loot and tribute flow, clan loyalty, trade-market access                        | Predation on sedentary neighbors scales with their weakness                                          |
| Feudal                    | Dynastic prestige, loyalty network, demesne income, heirs                                  | Marriages and claims                                                                                 |
| City-state republic       | Assembly satisfaction, trade income, security                                              | Faction politics shape weights                                                                       |
| Mercantile absolutism     | Treasury, royal credit, monopolies, bullion balance                                        | Colonial and trade-war objectives                                                                    |
| Liberal capitalism        | Growth, employment, approval, financial stability, profits (for capitalists)               | Electoral cycle modulates risk                                                                       |
| Central planning          | Plan fulfillment, priority-sector output, security, party cohesion                         | Reports are biased: its own beliefs are biased                                                       |
| CME / developmental state | Export competitiveness, social partnership, targeted industries                            | —                                                                                                    |
| Post-scarcity commons     | Flourishing index, resilience, exploration                                                 | Trust in assemblies; AI stewards' value charters                                                     |
| Alien regimes             | Same axes plus hidden axes (e.g., individuation, discounting)                              | Behavior shaped by hidden axes — the player must infer them                                          |

**Hybrids** use the weighted mixture of archetype weights `w_k` from the regime classifier ([RegimeSystem.md](./RegimeSystem.md) §3): a developmental state mixes capitalist and planning terms.

### 4.3 Whose utility? Selectorate

The weight on public vs private goods depends on the size of the group whose support the ruler needs. In **selectorate theory**, small winning coalitions favor private goods and corruption; large ones favor public goods (Bueno de Mesquita et al., 2003). The AI computes weights from the polity's _winning-coalition size_ `W` and _selectorate_ `S`, which come from the lens and the legal code ([LegalCode.md](./LegalCode.md)), instead of assuming a single national utility.

## 5. Decision Pipeline

Each polity decides at the **tempo of its lens** (a band per season-decade, a feudal court per campaign season, a modern government per month/week) and on **trigger events** (crisis, invasion, expiring treaty).

```mermaid
sequenceDiagram
  participant T as Tick scheduler
  participant B as Belief updater
  participant F as Factions
  participant O as Option generator
  participant S as Scorer
  participant C as Commitments
  participant A as Verb API
  participant L as Decision log
  T->>B: update beliefs (events, reports)
  B->>F: update faction state
  F->>S: weights and constraints
  B->>O: situation features
  O->>S: candidate options (pruned top-K)
  S->>S: score with sampled belief scenarios
  S->>C: select (softmax, inertia)
  C->>A: perform verbs / issue orders
  C->>L: record reasons
```

**Option generation.** Candidates are generated from lens verbs, available protocols, standing relations (renew/cancel a channel), and plan steps already committed. Per-lens generators supply 10–60 options; pruning keeps `K ≤ 12` after heuristics (urgency, affordability in agency currency).

**Scoring.**

```
Score(o) = Σ_k w_k · E[Δu_k | o, beliefs]  −  λ_risk · Std[Δu | o]  −  cost_agency(o)  +  λ_inertia · committed(o)  −  λ_regret · exposure
```

- `E[Δu_k | o]` is computed over `M` belief scenarios (8–32) sampled from the belief uncertainty, with a _shallow rollout_ (horizon per §9) using the AI's own simplified model of the world, not the true simulator.
- `cost_agency` is the real price in the regime's agency currency (consensus, mandate, favor, political capital, plan authority...); an AI cannot spend currency it does not have.
- `λ_inertia` provides **commitment**: it prevents oscillation between plans and models bureaucratic momentum.

**Selection.** Softmax over scores with a temperature `T` that depends on ruler competence and information quality: `P(o) ∝ exp(Score(o)/T)`. The random draw uses the deterministic stream (§14). A low-competence ruler or poor information yields more noise; a polished professional bureaucracy yields less.

## 6. Valuation and Negotiation of Exchange

The AI negotiates under [InterRegimeExchange.md](./InterRegimeExchange.md) §3–7 and uses **its own valuation function** `U_i`:

- _Own valuation exact, partner's estimated_: `Ũ_j = U_j + ε`. The AI never sees the partner's true `U_j`.
- _Acceptance_: `U_i(received) − U_i(given) + S_i > 0`, where `S_i` includes dependency risk (Hirschman, 1945), contamination aversion (an ideological weight), prestige, and reputation effects.
- _Proposal generation_: starting from the lens-specific wish (planning: material-balance shortfall; band: gift obligations; tributary: status), a greedy search adds goods and sweeteners until the _estimated_ partner gain is positive with margin `m`, where `m` is wider when `σ` is large. The AI offers more generous baskets to partners with unknown valuation, which is a realistic cost of ignorance.
- _Learning_: accept/reject/counter updates `Ũ_j` (Bayesian update of the partner's valuation parameters). The player has access to the same inference through the UI.
- _Protocol choice_: restricted by native compatibility ([InterRegimeExchange.md](./InterRegimeExchange.md) §6); gateway institutions are built when expected gains exceed cost.
- _Bargaining style by regime_: bands - gift sequences that build obligation; tributary - ritual protocols; feudal - personal contracts; capitalist - market and legal contracts; planning - multi-year lists and clearing.

A polity under a **delayed channel** (space era) bargains by pre-committed policies (charters), since it cannot react in time.

## 7. Bounded Rationality and Information Limits

| Limit                       | Mechanism                                                                                                                                                                                                       |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Attention budget            | Each polity has `A_i` units of administrative attention per decision tick, proportional to bureaucratic capacity (a band: a few issues; a modern state: many). Issues compete; neglected issues worsen silently |
| Satisficing                 | For low-stake choices the AI accepts the first option above its aspiration level (Simon, 1955; Gigerenzer & Selten, 2001)                                                                                       |
| Heuristics                  | Rules of thumb as default policies: "never accept fewer gifts than given", "keep 2 years of grain", "do not fight in winter"; encoded as lens-specific priors                                                   |
| Misperception               | Cultural priors and paranoia trait bias threat assessment (Jervis, 1976)                                                                                                                                        |
| Delay                       | Beliefs lag by report time; orders have command delay ([WarAndDiplomacy.md](./WarAndDiplomacy.md) §4)                                                                                                           |
| Information capacity (plan) | Planning AIs set only as many variables as their information capacity allows; the rest are filled in by bureaucracy defaults with errors ([RegimeSystem.md](./RegimeSystem.md) §5.5)                            |
| Domestic constraint         | Decisions must be passed through the law procedure (decree, vassal assent, parliament), a two-level game (Putnam, 1988)                                                                                         |

## 8. Personalities and Ruler Types

A ruler (or ruling council) has a **trait vector** `θ`, partially heritable and shaped by upbringing, that modulates the objective weights and noise.

| Trait                | Effect on decisions                                                                   |
| -------------------- | ------------------------------------------------------------------------------------- |
| Ambition             | Weight on expansion and prestige vs. security                                         |
| Risk tolerance       | Slope of risk penalty `λ_risk`; willingness to gamble in losses                       |
| Vengefulness / honor | Weight on grievance memory; refusal of humiliating terms (stronger in honor cultures) |
| Patience             | Discount rate and planning horizon                                                    |
| Paranoia             | Threat inflation in belief state; coup-proofing preference                            |
| Piety                | Weight on religious legitimacy, schism sensitivity                                    |
| Mercantile outlook   | Weight on trade income and bargaining over conquest                                   |
| Competence           | Noise `T`, quality of delegation, ability to read advice                              |
| Flexibility          | Ability to change course under new information (inertia)                              |

Constraints: **regime filters personality.** In a liberal government the leader's influence is limited by institutions, parties and the electorate (small weight on personal traits); in an absolute monarchy or a band's charismatic leader the trait vector matters more. **Succession** re-samples traits (heritability mixed with random draw, plus the educational environment), producing the historically familiar turning points ("the next ruler was different") without scripting. Traits are visible to others only as imperfect estimates (`K_ij`), shown as qualitative impressions ("reputed cautious").

## 9. Planning Horizons by Regime

The planning horizon `H` and discount factor `δ` come from the lens and ruler patience:

| Regime                | Natural horizon `H`                                     | Typical discounting                                              | Implication                                                         |
| --------------------- | ------------------------------------------------------- | ---------------------------------------------------------------- | ------------------------------------------------------------------- |
| Band                  | Seasonal cycle, 1–2 generations for taboos              | Steep for the future beyond the season; strong for stored custom | Mobility and risk-sharing; long-term only through ritual and custom |
| Chiefdom              | Years (feast cycles)                                    | Moderate                                                         | Prestige races                                                      |
| Tributary empire      | Harvest year; dynastic generations                      | Low on dynastic goals; high within court factions                | Monuments and canals (long); campaigns constrained by harvest       |
| Feudal                | Campaign season; lord's life; inheritance               | High (life-bounded), but dynastic claims persist                 | Marriage and claim planning over decades                            |
| Mercantile absolutism | Treasury cycle, fleet voyages (years)                   | Moderate                                                         | Credit and colonies                                                 |
| Liberal capitalism    | Election cycle (4–5 yr); central bank multi-year        | Moderate to high for politicians; low for strategic institutions | Short-termism vs. long-term agencies (central bank, military)       |
| Central planning      | Annual plan, five-year plan; perspective plans 15–20 yr | Low within plan, high when campaigns demand                      | Large projects; rigid review points                                 |
| Post-scarcity         | Deliberative cycles; centuries                          | Very low                                                         | Long-horizon projects (exploration)                                 |
| Alien regimes         | Hidden axis (temporal discounting)                      | Unknown                                                          | Misreading a partner's horizon is a realistic source of misjudgment |

Implementation: `H` sets rollout depth and which projections (power shifts, demographic trends, treaty expiries) enter the scorer; `δ` weights future utility. Hierarchical planning is used for long goals: a **campaign plan** (C, HTN-like) decomposes into steps whose _next step_ is scored each tick by B.

## 10. War Decision as Bargaining Failure

War is decided by the model in [WarAndDiplomacy.md](./WarAndDiplomacy.md) §11.5 (Fearon, 1995; Powell, 2006), applied to the AI's beliefs.

### 10.1 The calculation

For a dispute over stake `V` (a province, tribute, protocol terms):

```
EU_war(A)    = p̂_A · V − c_A − Δ_exhaustion − Δ_legitimacy + option_value(win)
EU_settle(A) = x_best_acceptable − 0                                (what A believes B would accept)
A prefers war   iff   EU_war(A) > EU_settle(A)   [after domestic approval]
```

`p̂_A` is A's _belief_ about winning: it includes force ratio, supply and doctrine terms as estimated (with noise), plus an **optimism bias** `b_A` linked to the ruler's trait and culture. When `p̂_A + p̂_B > 1`, the bargaining range looks empty to both: this is the first Fearon mechanism, produced by **noise and bias, not by a "war chance" die roll**.

### 10.2 The three failure channels as explicit reason codes

| Channel (Fearon)                        | AI detection logic                                                                                                                                                                                                             | Reason code                                           |
| --------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------- |
| Private information / misrepresentation | A's belief about B's strength has high variance and B's signals are suspected bluffing; or A's `p̂` jumps after a signal; B bluffing incentive is high                                                                          | `WAR_INFO_ASYMMETRY`                                  |
| Commitment problem                      | Projected power shift `Δpower(H) > θ_shift` unfavorable to A, and B cannot credibly promise concessions later (no enforcer, first-strike advantage) → **preventive war**; or A is rising and the other will strike while ahead | `WAR_COMMITMENT_PREVENTIVE` / `WAR_COMMITMENT_WINDOW` |
| Indivisibility                          | The stake has a strong cultural/ritual value (holy site, capital, succession) that makes splitting costly in the lens-specific utility                                                                                         | `WAR_INDIVISIBLE_STAKE`                               |
| Domestic / agency                       | Ruler gains personally or domestic faction (military, elites) benefits more than the polity (selectorate); diversion (note: evidence on diversionary war is mixed, so low weight)                                              | `WAR_DOMESTIC_FACTION`                                |
| Opportunity / predation                 | Nomadic or raiding regimes: the _extraction_ payoff exceeds cost because the target is weak; no bargaining range sought                                                                                                        | `WAR_PREDATION`                                       |
| Norm / honor                            | Honor and revenge obligations (band, feudal): not fighting would cost consensus or favor                                                                                                                                       | `WAR_HONOR_OBLIGATION`                                |
| Alliance                                | Casus foederis triggered; entrapment                                                                                                                                                                                           | `WAR_ALLIANCE`                                        |

### 10.3 During the war

- **Belief updating.** Battle results and the war score update `p̂` (Bayesian update with a learning rate depending on the information quality); the information gap shrinks and the bargaining range reappears, giving the _inverse_ dynamic: wars end when beliefs converge (Fearon, 1995; Weisiger, 2013 on why wars sometimes continue to the bitter end when stakes are existential or commitment is lacking).
- **Peace offers.** Proposed when `EU_settle > EU_war` under updated beliefs, including exhaustion. Offers are sized to the _estimated_ bargaining range; commitment problems lead the AI to demand safeguards (occupation, demilitarization, hostages).
- **Coalitions.** Third parties decide to join based on balance-of-power threat assessment, alliance duties, legitimacy of the casus belli and opportunism — each with a reason code.
- **Constraints** at all times: command delay, supply, exhaustion; the AI cannot order what it cannot supply.

### 10.4 Example log

```
[1648-03] Polity: Duchy of Alder  Decision: DECLARE_WAR(target=Margraviate of Brink, goal=claim:Eastmarch)
 Reasons: WAR_COMMITMENT_WINDOW (power ratio trend -0.04/yr over 6 yr; Brink fortress program not credible to freeze),
          WAR_INFO_ASYMMETRY (σ(K)=0.35 on Brink cavalry; optimism bias +0.06)
 Beliefs: p̂=0.58 (estimated Brink levy 3,200±900, age 41 d), c_A=0.14
 Constraints: agency favor 18/25 spent 9; vassals promised 2,100 (3 of 7 refused: Rothe 'cause not defensive')
 Alternatives rejected: SEEK_MARRIAGE(Brink) score 0.31 vs 0.44; SEEK_ALLY(Hallen) infeasible (K_ij 0.1)
```

## 11. Factions: Internal Politics Drive Reform and Revolution

### 11.1 Model

Each polity contains **factions** (interest groups) whose joint behavior sets constraints and sometimes the decision-maker:

| Faction                  | Interests                                                          | Power resources                              | Typical actions                              |
| ------------------------ | ------------------------------------------------------------------ | -------------------------------------------- | -------------------------------------------- |
| Elites / nobles          | Land, titles, tax exemption, offices                               | Land, arms, legal privilege                  | Lobby, refuse levies, rebel, elite conflict  |
| Merchants / capitalists  | Property security, trade access, low tariffs, contract enforcement | Wealth, credit, information                  | Fund, lobby, capital flight, demand charters |
| Military                 | Budget, status, autonomy, war                                      | Arms, cohesion, prestige                     | Support war, coup, praetorian demands        |
| Clergy                   | Doctrine, tithes, jurisdiction, legitimacy                         | Moral authority, literacy, networks          | Sanction or oppose rulers, schism            |
| Workers / peasantry      | Wages, food prices, land, safety, rights                           | Numbers, organization (low unless organized) | Strike, flight, riot, revolt, vote           |
| Bureaucracy / cadres     | Career, stability, status, rents                                   | Information, administration                  | Obstruct, distort reports, reform            |
| Regional / ethnic groups | Autonomy, cultural rights                                          | Territorial base                             | Secede, bargain                              |

Band regimes use **kin groups and age/gender councils** as the faction set; party-states add party factions (reformers/hardliners); AI-era commons add assemblies and stewards.

State of faction `f`: size `n_f`, organization `o_f` (collective action capacity, Olson, 1965), wealth `w_f`, arms `a_f`, satisfaction `s_f` (comparison of material share and rights with expectations), loyalty `ℓ_f`, **mobilization potential** `M_f = n_f · o_f · grievance_f · opportunity`, and its relation to the legitimacy mix.

### 11.2 Influence on decisions

Faction weights enter the ruler's objective by the regime's power structure (§4.3): `w_k = Σ_f φ_f · interest_{f,k}`, where `φ_f` is the effective political weight of faction `f` in this regime: sociopolitical resources × institutional access (a legislature gives merchants a channel; a feudal system gives nobles veto on levies).

### 11.3 Reform

When dissatisfied factions become strong enough, the ruler faces a choice (Acemoglu & Robinson, 2000; 2006): **concede** (reform: extend franchise, charter towns, tax relief, constitution), **repress** (costly, depends on despotic power and military loyalty), or **ignore** (risk). The AI picks by expected utility; the **commitment problem** matters: promises of reform are not credible unless institutionalized, so elites prefer concessions that _change the institution_ (franchise extension) when the revolutionary threat is temporary but strong. Reforms use the regime's _law procedure_ ([RegimeSystem.md](./RegimeSystem.md) §4) — the AI cannot decree what the regime requires a parliament to pass.

### 11.4 Revolution, coup and breakdown

```mermaid
flowchart LR
  G["Grievance<br/>(inequality, fiscal strain, defeat)"] --> M["Mobilization potential M_f"]
  O["Opportunity<br/>(state weakness, elite split, foreign support)"] --> M
  M --> T{"M_f > threshold<br/>and coalition?"}
  T -- yes --> R["Revolt / coup / secession"]
  T -- no --> C["Concession or repression"]
  R --> DP["Dual power phase<br/>(RegimeSystem §7)"]
```

State breakdown tends to require fiscal crisis, elite fragmentation and popular mobilization together (Skocpol, 1979; Goldstone, 1991), which is the structural-demographic cycle in [CoreSimulation.md](./CoreSimulation.md) (Turchin & Nefedov, 2009). The simulation does not script revolutions: when `M_f` and opportunity coincide, the event arises; the outcome (success, partial, suppression) is a contest of faction resources and military loyalty. The player's polity is subject to the _same faction machinery_; the faction state is part of the player's Lens information (as rumors, reports or polls depending on the regime).

### 11.5 Reproducing the regime-specific crisis decks

Each lens's crisis deck ([RegimeSystem.md](./RegimeSystem.md) §5) is a _signature of faction dynamics_: tributary secular cycles (elite overproduction and peasant flight), feudal vassal revolts (nobles' power vs. the crown), capitalist populism (workers vs. inequality), planning cadre corruption (bureaucracy distorting reports).

## 12. AI for the Player's Own Bureaucracy

The player does not micromanage; the polity's apparatus acts on his behalf. The same engine (B) is applied with _the player's directives as the objective plus the agent's own interests_ — a principal–agent relation.

| Element                                    | Mechanism                                                                                                                                                                                                                                                                             |
| ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Auto-filled plan variables (planning lens) | The player sets the variables within his _information capacity_; the bureaucracy fills the rest using defaults, previous-year values and heuristics, with errors that are visible as confidence bands ([RegimeSystem.md](./RegimeSystem.md) §5.5)                                     |
| Governors / viceroys / vassals             | Agents with competence, loyalty, ambition and local faction ties. They implement orders, but skim, misreport and pursue local interests in proportion to distance and weak oversight (legibility). The player's levers: inspections, rotation, hostages, rewards, delegated authority |
| Standing orders (policies)                 | The player writes **rules** ("if granary < 1.5 years, raise quota by 5%; if enemy force > 2× at border, request levy") that execute at tempo; AI fills unspecified details by defaults. Rules are the player's way to cope with the tempo / span-of-control limit                     |
| Advisors                                   | Advisors (court, ministry, staff) make recommendations from the same belief state, with their own biases and factions. Each recommendation carries its reasoning terms; advisors can be wrong; reliability is learned                                                                 |
| Escalation                                 | The apparatus asks the player when a decision exceeds its authority, costs agency currency above a threshold, or violates a standing rule                                                                                                                                             |
| Autopilot modes                            | Optional "delegate to steward" for sub-systems, labeled openly; its decisions are logged as an AI polity's would be                                                                                                                                                                   |

**Alternatives for delegation granularity.**

| Option | Description                                | Pros                            | Cons                                   |
| ------ | ------------------------------------------ | ------------------------------- | -------------------------------------- |
| A      | Full manual control of everything          | Maximum agency                  | Unrealistic span of control; overload  |
| **B**  | Rules + agents with interests + escalation | Realistic; fits each lens tempo | Needs UI to inspect and refine rules   |
| C      | Full autopilot                             | Easy                            | Removes the playing experience; opaque |

**Recommendation: B**, with C available only for explicitly chosen subsystems.

## 13. Difficulty Without Cheating

| Option | Description                                                                                                             | Pros                                                           | Cons                                                                         |
| ------ | ----------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| A      | Resource and information bonuses for AI on hard difficulty                                                              | Easy to tune                                                   | Violates realism and plausibility; destroys trust                            |
| **B**  | **Competence parameters**: noise `T`, attention budget `A_i`, planning depth `H`, belief variance, coordination ability | Same rules for all; explainable ("this AI is poorly informed") | Less predictable difficulty; AI stupidity looks odd when unrealistically low |
| C      | Scenario difficulty: harsher starting conditions or historical situations for the player                                | Honest; realism preserved                                      | Not a continuous knob                                                        |
| D      | Open player assists (extra advisor attention, forecasting aids)                                                         | Helps beginners; transparent                                   | Slightly reduces purity                                                      |

**Recommendation: B + C as the main axes; D as an openly labeled assist (marked on the scoreboard); never A.** Difficulty presets map to a bundle of competence parameters, scenario choice and the amount of assist; the settings are visible in the game, and replay logs record them. The _historical_ mode uses calibrated historical competence distributions (not tuned for challenge). Balance by situational fitness and real constraints, not by equalizing: some starts are legitimately hard ([ProgressionAndBalance.md](./ProgressionAndBalance.md)).

## 14. Determinism and Explainability

### 14.1 Determinism

- **Seeded random streams** are derived per `(world_seed, tick, polity_id, subsystem)` (counter-based generation), so adding an AI call in one polity does not change draws elsewhere. The existing `rng.rs` is extended accordingly.
- **Fixed iteration order** (IDs sorted); no data-race-dependent reductions; parallel regions use order-independent reductions or fixed partitioning; avoid hash-order iteration.
- **Numerics**: use a consistent floating-point policy per platform or fixed-point for state critical to lockstep ([Multiplayer.md](./Multiplayer.md)); cross-platform determinism is tested by hash comparison of world state per tick.
- **Saves and replays** store the seed and the sequence of player commands; replaying reproduces the AI exactly.

### 14.2 Decision log

```rust
struct DecisionRecord {
    tick: Tick, polity: PolityId, ruler: RulerId,
    chosen: OptionId, alternatives: Vec<(OptionId, ScoreBreakdown)>, // top-K with per-term scores
    beliefs_used: Vec<BeliefRef>,        // with age and σ
    reason_codes: Vec<ReasonCode>,       // e.g. WAR_COMMITMENT_WINDOW
    faction_pressures: Vec<(FactionId, f32)>,
    personality_terms: Vec<(Trait, f32)>,
    constraints: Vec<Constraint>,        // agency, supply, law procedure
    outcome_ref: Option<EventId>,        // link to what happened
}
```

Logging is cheap (top-K only) and compressed into a ring buffer per polity; major decisions (war, treaty, reform, revolution) are kept permanently.

### 14.3 "Why" traces for the player

The player asks "why did X attack me?" and gets an answer bounded by **what the player could know**:

| View                     | Content                                                                                                             | Availability                                                                                                                                 |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| **Inferred motive**      | Estimated reasons from observable signals, with confidence: "likely preventive (power trend), moderately confident" | Always; accuracy rises with `K_ij`                                                                                                           |
| **Reported reasons**     | The official casus belli and declared aims (may be false)                                                           | Always                                                                                                                                       |
| **Historian's view**     | The true decision record (with beliefs, the _other side's_ actual constraints)                                      | Unlocked after the fact (after the war ends, via historiography/archives research, era ledger), mirroring how historians reconstruct motives |
| **Own polity's records** | Complete logs for the player's own bureaucracy                                                                      | Always                                                                                                                                       |

This respects the principle that the player knows what a real ruler could know while still giving **plausibility** (every outcome has a traceable cause) through delayed revelation. A debug/"god view" mode exists for developers and testers only.

## 15. Performance Budget

Polity counts vary: thousands of bands in the Paleolithic, hundreds of polities mid-game, tens of major powers later, plus colonies and aliens. Target: at 1× speed, AI uses ≤ 10% of the frame budget; at maximum speed the simulation runs headlessly and AI must not be the bottleneck.

| Mechanism           | Description                                                                                                                                                                                                                    |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Tiered LOD          | **Tier 1** (major powers, neighbors of the player, active wars): full B pipeline; **Tier 2** (regional): reduced options/scenarios (K=6, M=8); **Tier 3** (isolated bands or distant polities): aggregate statistical behavior |
| Tempo staggering    | Polities decide at lens tempo and at staggered phases (as in prototype `ai.rs` which staggers by month/id); event triggers wake sleeping polities                                                                              |
| Incremental beliefs | Update only changed items; cache option feature vectors                                                                                                                                                                        |
| Pruning             | Option generators emit top-K by cheap heuristics; scenario sampling uses common random numbers for variance reduction                                                                                                          |
| Budget              | Typical cost per Tier-1 decision ≤ 1 ms, Tier-2 ≤ 0.2 ms; per tick budget enforced with a deferral queue (deferred decisions are older, which is realistic latency)                                                            |
| LOD consistency     | Switching tiers must not change aggregate outcomes materially; tested by running the same seeds with all-Tier-1 vs mixed tiers and comparing distributions                                                                     |
| Parallelism         | Decisions are computed in parallel on a snapshot of beliefs and applied in fixed order (determinism §14.1)                                                                                                                     |

The simulator's per-tick cost is dominated by the economy; AI cost is bounded by `Σ budget_tier × count_tier`.

## 16. Testing and Balancing

### 16.1 Headless ensembles against historical baselines

The existing `cargo run -p histsim_core --example headless_run` prints decade summaries of an AI-only run; it will be extended into **ensembles**: hundreds to thousands of seeds, AI-only and mixed. The target is **distributions and patterns, not a historical script** (P3, P5): Pattern-oriented modeling (Grimm et al., 2005) checks that the model reproduces multiple independent patterns at once.

| Pattern (baseline)                                         | Source / datum                                        | Metric                                             |
| ---------------------------------------------------------- | ----------------------------------------------------- | -------------------------------------------------- |
| Frequency and duration of interstate wars                  | Correlates of War (Sarkees & Wayman, 2010)            | Wars per century; duration distribution            |
| Size and duration distribution of large polities / empires | Taagepera (1997); Turchin et al. (2013)               | Peak area distribution, lifetimes                  |
| Secular cycles (about 2–3 centuries for agrarian states)   | Turchin & Nefedov (2009)                              | Cycle length distribution in tributary/feudal runs |
| Polity complexity trends (Old World)                       | Seshat (Turchin et al., 2015)                         | Complexity indicators vs. time                     |
| Population / land use trajectories                         | HYDE 3.2 (Klein Goldewijk et al., 2017)               | Regional population curves                         |
| Battle outcome statistics (casualties, rout share)         | Historical studies (Keegan, 1976; Biddle, 2004)       | Loser/winner casualty ratio; pursuit share         |
| Share of wars ending by negotiation vs. conquest           | Wars dataset (Sarkees & Wayman, 2010; Weisiger, 2013) | Termination type distribution                      |
| Regime transitions frequency                               | Seshat; comparative histories                         | Transition rates by archetype                      |

Methods: quantile comparison and KS tests between simulated and reference distributions; global sensitivity analysis (e.g., Sobol indices) to see which parameters drive mismatches; approximate Bayesian calibration with held-out patterns to avoid overfitting. Mismatches generate **issues to the design**, not just parameter tweaks.

### 16.2 AI-specific tests

| Test                                  | Purpose                                                                                                                                                                                                                     |
| ------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Metamorphic no-cheat test**         | Perturb hidden world state the AI cannot observe (e.g., an enemy's true strength beyond its estimate bound) and assert AI decisions are identical; run in CI. Also a compile-time boundary (AI crate has no `World` import) |
| Determinism test                      | Same seed and commands → identical state hash, across platforms and thread counts                                                                                                                                           |
| Reason-code coverage                  | Every war/treaty/reform in an ensemble has non-empty, consistent reasons; unexplained events fail the build                                                                                                                 |
| Scenario unit tests                   | Scripted situations: preventive war when a rival rises; peace when beliefs converge; feudal levy refusal; planning AI under-reporting; first-contact gift exchange                                                          |
| Exploit hunting                       | Learned bots (RL) and scripted adversaries attempt to exploit AI (e.g., repeated lopsided trades, border cheese); discovered exploits become bug reports or design changes                                                  |
| AI vs. AI tournaments                 | Rank regime-specific AI under different conditions; verify no archetype wins everywhere (situational fitness) — see [ProgressionAndBalance.md](./ProgressionAndBalance.md)                                                  |
| Human playtest "believability" survey | Players rate whether AI decisions look plausible given their explanation view ([EvaluationPlan.md](./EvaluationPlan.md))                                                                                                    |

## 17. Data Structures (Sketch)

```mermaid
classDiagram
  class Polity { +regime: RegimeVector +factions: Vec~Faction~ +belief: BeliefState +ruler: Ruler +commitments: Vec~Plan~ }
  class BeliefState { +estimates: Map~EntityId, Estimate~ +valuations: Map~PolityId, PartnerValuation~ +reputation: Map~PolityId, TypeBelief~ }
  class Estimate { +value +sigma +last_update }
  class Faction { +size +organization +satisfaction +mobilization() }
  class Ruler { +traits: TraitVector +competence }
  class ObjectiveModel { +weights(regime, ruler, factions) +utility(state) }
  class Scorer { +score(option, beliefs) }
  class DecisionRecord
  Polity --> BeliefState
  Polity --> Faction
  Polity --> Ruler
  Polity --> ObjectiveModel
  ObjectiveModel --> Scorer
  Scorer --> DecisionRecord
```

The AI module is a Rust crate that depends on `histsim_core`'s public information interface but not on its mutable world; verbs are invoked through the common command API.

## 18. Realism vs. Abstraction

| Abstraction                                      | Why                                                                                                              | Grounding                                                                |
| ------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| Polity-level decision-maker with faction inputs  | Simulating every individual is infeasible; the faction model carries the main internal causal structure          | Selectorate theory; resource mobilization; structural-demographic theory |
| Utility scoring as a decision rule               | Real rulers use heuristics and narratives; utility terms are a transparent proxy, with bounded rationality added | Simon (1955); Mark (2009)                                                |
| Scenario sampling uses AI's own simplified model | Avoid omniscient forward simulation                                                                              | Bounded rationality                                                      |
| Personality as nine traits                       | Real psychology is richer; we need controllable, legible parameters                                              | Jervis (1976)                                                            |
| Fearon's three channels as reason codes          | A simplified taxonomy of war causes; real wars are mixtures                                                      | Fearon (1995)                                                            |
| Competence knobs                                 | Real quality of governance varies by many factors                                                                | —                                                                        |
| Tiered LOD                                       | Performance; validated by distributional equivalence                                                             | —                                                                        |
| Historian's-view reveal                          | Enables plausibility without breaking information limits                                                         | Historiography practice                                                  |

## 19. Proposed Changes to Existing Docs

- [InterRegimeExchange.md](./InterRegimeExchange.md) §10: the one-line AI description should link here and record that the AI estimates partner valuations with the same Bayesian updating available to players.
- [RegimeSystem.md](./RegimeSystem.md): add a "Faction set" row to each archetype's lens (who the relevant interest groups are) and an explicit "winning coalition / selectorate" parameter in the regime vector `l` (legitimacy mix) or state power `s`.
- [CoreSimulation.md](./CoreSimulation.md): add a section "AI and decision-making" pointing here; mention the deterministic RNG stream policy as a core rule.
- Architecture.md: when the AI crate is created, document the belief-state boundary.

## 20. Open Questions

- What is the minimum faction granularity for bands (kin groups vs. individuals) that still produces fission dynamics?
- How should "historian's view" unlocks be gated to avoid being a free oracle? (Candidate: time delay + archive research points tied to a real quantity: scholarly capacity.)
- Is a shared "hidden axes" interface for alien AI feasible without hand-authored behavior?
- Cross-platform floating-point determinism: fixed-point throughout, or per-platform guarantees for single-player and fixed-point for multiplayer only?
