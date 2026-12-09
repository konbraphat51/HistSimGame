# LONGUE DURÉE — Game Design Overview

> Working title. Design draft v0.3 (2026-12-08). Japanese version: [Overview.ja.md](./Overview.ja.md)

## 1. Pitch

A grand strategy game played on the real Earth — and later on the real Solar System and stellar neighborhood — spanning from the emergence of _Homo sapiens_ (c. 300,000 years ago; Hublin et al., 2017) to interplanetary expansion and competition with extraterrestrial civilizations. The player leads one polity through **economy, culture, war, technology, and law**.

The defining feature: **the polity's regime (band egalitarianism / "primitive communism", tributary empire, feudalism, market capitalism, central planning, ...) changes _how the game is played_** — its verbs, the information the player sees, the currency the player spends to act, the measure of success, the typical crises, and the tempo. All regimes coexist in one world, so they must trade, negotiate and fight across incompatible economic logics. This is handled by an explicit layer of **exchange protocols** (gift, tribute, port of trade, market, clearing, special economic zone, ...).

## 1.1 Design Priority

When goals conflict, decisions follow this order (set by the project owner):

| Rank | Priority                  | Meaning in practice                                                                                                                                     |
| ---- | ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | **Realism**               | Mechanics are derived from real historical, economic and physical processes and published models; no abstract "gamey" resources without a real referent |
| 2    | **Immersion**             | The player stands where a real decision-maker of that regime and era stood: same information limits, delays, logistics and administrative capacity      |
| 3    | **Plausibility (納得性)** | Every outcome has a traceable cause the player can inspect ("why?" traces) and accept as believable                                                     |
| 4    | Entertainment and balance | Pursued only within the limits above; balance comes from situational fitness, not from equalizing regimes                                               |

Consequences: unequal and even hopeless starting positions are acceptable if historical; frustration is mitigated by legibility (causal traces, honest uncertainty, early warnings), never by fake fairness. Every design document contains a "Realism vs. abstraction" section listing where and why it abstracts.

## 2. Design Pillars

| #   | Pillar                           | Meaning                                                                                                                                                                                                                                                    |
| --- | -------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| P1  | **The regime is the controller** | A regime is not a set of +5% modifiers. It swaps the player's verbs, information, agency currency, success metrics, crisis deck and tempo ("Governance Lens", see [RegimeSystem.md](./RegimeSystem.md)).                                                   |
| P2  | **The border is the game**       | Interaction between heterogeneous regimes is mediated by exchange protocols with distinct costs and side effects. The same framework covers band-to-band first contact and first contact with aliens ([InterRegimeExchange.md](./InterRegimeExchange.md)). |
| P3  | **No ladder of history**         | Regimes are regions in a continuous space, not rungs of a ladder. Reversals, side paths and long coexistence are normal (Wolf, 1982; Graeber & Wengrow, 2021). This answers the teleology critique of 4X games (Ford, 2016).                               |
| P4  | **One world, many scales**       | One continuous world whose temporal and spatial resolution changes with the era ([EraProgression.md](./EraProgression.md)).                                                                                                                                |
| P5  | **Model-grounded emergence**     | Macro dynamics come from published models (Kremer, 1993; Galor & Weil, 2000; Henrich, 2004; Turchin et al., 2013; Turchin & Nefedov, 2009) and are calibrated against datasets (HYDE 3.2, Seshat) ([CoreSimulation.md](./CoreSimulation.md)).              |
| P6  | **Even-handed representation**   | Every regime has literature-grounded strengths and pathologies. No regime is the "correct ending of history"; fitness depends on circumstances (Gerschenkron, 1962).                                                                                       |

## 3. The Player's Role

"Head of state" is generalized to **the decision-making locus of a polity**. How much that locus can do is itself bounded by the regime:

- In a band, you **propose** and the group decides; overreaching triggers leveling mechanisms (Boehm, 1999).
- In a tributary empire, you **decree**, but you only see what your census makes legible (Scott, 1998).
- In a liberal market economy, you **steer** indirect levers, face elections, and may not control the central bank.
- In a planned economy, you **command** everything, but see the economy through statistics distorted by the incentives of those who report them (Weitzman, 1980; Kornai, 1980).

Each regime gives a different **agency currency** (consensus, mandate, favor, political capital, plan authority, trust ...). These are not mana bars: each name is the regime's label for whichever of five real stocks binds it — coalition support, administrative attention, credible commitment, fiscal and material capacity, quasi-voluntary compliance — and the raw state behind it can always be inspected ([ArchetypeCatalog.md](./ArchetypeCatalog.md) §2). Details are in [RegimeSystem.md](./RegimeSystem.md).

## 4. Campaign Structure

Three structures were considered.

| Option | Description                                                                               | Pros                                                                                | Cons                                                                   |
| ------ | ----------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| **A**  | One seamless campaign with adaptive time resolution, plus "bookmarks" to start at any era | Only option that delivers P4; long-term consequences of regime choices stay visible | Largest scope; hardest balancing across eras                           |
| **B**  | Separate era games connected by save conversion                                           | Each era can be tuned independently; shippable in parts                             | Continuity breaks at seams; regime drift across eras is lost           |
| **C**  | Roguelite "era runs" with legacy carry-over                                               | Short sessions; good for onboarding                                                 | Weak sense of a single history; conflicts with grand strategy audience |

**Recommendation: A as the target experience, built era by era.** Development proceeds through vertical slices (section 9), so the internal milestones look like B, but the data model is continuous from day one. C is kept as an optional "Challenge" mode for onboarding.

## 5. Map

- **Real Earth** with **dynamic coastlines** driven by a sea-level curve: at the Last Glacial Maximum sea level was roughly 120 m lower, exposing land bridges such as Beringia, Sunda, Sahul and Doggerland (Lambeck et al., 2014).
- **Level of detail by era**: eco-region cells in the Paleolithic → land provinces from the Neolithic onward → orbital nodes in the Solar era → real nearby stars in the interstellar era (see [EraProgression.md](./EraProgression.md)).
- **Knowledge maps**: the player sees the world as their polity knows it, drawn in the cartographic style of the era; borders and blank areas appear as contemporaries knew them ([PresentationDirection.md](./PresentationDirection.md)).
- **Physical inputs only**: regions differ only by physical and biological layers; which continent gets ahead emerges from geography, contingency and decisions ([GeographyAndDivergence.md](./GeographyAndDivergence.md)). Before a historical bookmark seeds real cultures, all languages, names and cultures are generated ([LanguageAndHeritage.md](./LanguageAndHeritage.md)).
- **Calibration data**: historical population and land use from HYDE 3.2 (Klein Goldewijk et al., 2017, covering 10,000 BCE–2015 CE); polity-level attributes from the Seshat Global History Databank (Turchin et al., 2015).

## 6. Shared Core Loop

All regimes share one loop. What changes per regime is the content of each step.

```mermaid
flowchart LR
  O["Observe<br/>(regime-filtered information)"] --> D["Decide<br/>(regime verbs, spend agency currency)"]
  D --> S["Simulate<br/>(shared world: pops, goods, culture, tech, war)"]
  S --> E["Evaluate<br/>(regime's own metrics + common indicators)"]
  E --> R["Regime drift<br/>(laws, practice, exchange side effects)"]
  R --> O
```

## 7. Goals and Victory

| Option | Description                                                                                                              |
| ------ | ------------------------------------------------------------------------------------------------------------------------ |
| A      | Sandbox with regime-specific "Ambitions" (grand strategy convention)                                                     |
| B      | Explicit victory conditions (score, domination, etc.)                                                                    |
| C      | **Era Ledger**: at each era boundary the polity is judged by its own regime's yardstick and by common welfare indicators |

**Recommendation: A + C.** The Era Ledger makes the "different yardsticks" of each regime visible, which reinforces P1 and P6, while the sandbox keeps the counterfactual play that grand strategy players value (Apperley, 2018; Loban, 2021; Grufstedt, 2022). B is only offered as optional multiplayer scenario rules. Losing the polity does not end the game when a successor exists; otherwise an epilogue shows what persisted (continuity floor and Legacy; [ProgressionAndBalance.md](./ProgressionAndBalance.md)).

## 8. Experience Rationale

- **Self-Determination Theory.** Autonomy and competence predict enjoyment and continued play (Ryan, Rigby & Przybylski, 2006; Przybylski, Rigby & Ryan, 2010). Choosing a regime is a strong autonomy expression; each new lens is a fresh competence challenge, which supports long-term engagement.
- **Cognitive load.** Grand strategy games are notorious for complexity. A lens exposes only the controls and information relevant to the current regime, lowering extraneous load (Sweller, 1988), while the shared core (map, pops, goods) transfers between regimes.
- **Asymmetry.** Asymmetric roles create interdependence between players (Harris, Hancock & Scott, 2016). In multiplayer, players under different regimes need each other through protocols.
- **Designed uncertainty.** Noisy planning statistics and unknown alien valuations are intentional uncertainty sources (Costikyan, 2013). They must be legible (confidence bands, explained causes) so they feel fair rather than arbitrary.
- **Risk: competence loss on regime change.** Switching lens can feel like losing mastery. Mitigation: a "dual power" transition phase, progressive disclosure of new verbs, and an advisor explaining what changed.

## 9. Scope, Vertical Slice and Roadmap

| Slice  | Content                                                                                                                                                                           | Validates                                      | Risk                                                   |
| ------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------- | ------------------------------------------------------ |
| **S1** | 1840–1991, Europe + Russia + East Asia. Lenses: Tributary, Feudal, Liberal Capitalism, Central Planning. Protocols: Tribute, Port of Trade, Market, Unequal Treaty, Clearing, SEZ | P1 and P2 at maximum diversity                 | Heavy economy simulation; sensitive modern history     |
| S2     | 300,000 BP–3,000 BCE prologue. Lenses: Band, Chiefdom, Early State. Protocols: Gift, Silent Trade, Raid, Tribute                                                                  | P4 (time scaling) and emergent state formation | Little protocol diversity; no market vs. plan contrast |
| S3     | Space era only                                                                                                                                                                    | Novelty                                        | Detached from the historical core                      |

**Recommendation: S1 → S2 → fill the middle eras → space.** S1 tests the two features that make the game distinct (regime lenses and inter-regime exchange) where they are richest. Before S1, a paper/spreadsheet prototype of the exchange protocols is built to tune their parameters.

## 10. Risks

| Risk                                                 | Mitigation                                                                                                                                                                                                                                |
| ---------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Scope explosion (300,000 years × regimes × real map) | Data-driven lenses and protocols; vertical slices; level-of-detail simulation for distant regions                                                                                                                                         |
| Teleology and ideological bias                       | P3/P6 as review criteria; each regime's strengths and pathologies are cited from the literature; external review by historians and economists                                                                                             |
| Sensitive content (slavery, genocide, colonialism)   | Content policy: atrocities are shown through their consequences and are never the optimal mechanic; consultation with historians; content tiers and an atrocity-dominance release test ([EventsAndNarrative.md](./EventsAndNarrative.md)) |
| AI negotiation across protocols                      | Utility-based AI using each side's own valuation; offline balancing with a hidden reference value (see [InterRegimeExchange.md](./InterRegimeExchange.md))                                                                                |
| Performance                                          | Hierarchical aggregation of pops; coarse simulation for low-relevance regions                                                                                                                                                             |

## 11. Evaluation Plan

- **Player experience**: PENS (Ryan, Rigby & Przybylski, 2006) per regime; a custom "Perceived Regime Distinctiveness" scale (to be validated).
- **Cognitive load**: lens UI vs. unified UI, compared with NASA-TLX (Hart & Staveland, 1988).
- **Telemetry**: regime adoption, transition frequency, protocol usage, time-to-competence after a lens switch.
- **Qualitative**: think-aloud sessions on the planned-economy statistics UI (is the noise perceived as fair?).
- The full plan, including accessibility and uncertainty-calibration checks and milestones aligned to the roadmap, is in [EvaluationPlan.md](./EvaluationPlan.md).

## 12. Document Map

| Document                                                 | Content                                                                                     |
| -------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| **Foundations**                                          |                                                                                             |
| [RegimeSystem.md](./RegimeSystem.md)                     | Regime space, Governance Lenses, transitions                                                |
| [ArchetypeCatalog.md](./ArchetypeCatalog.md)             | Every regime archetype and its lens in detail                                               |
| [InterRegimeExchange.md](./InterRegimeExchange.md)       | Exchange protocols between different economic systems                                       |
| [StagesAndSystems.md](./StagesAndSystems.md)             | Capability stages, every system's experience capsule and exchange profile, exchange classes |
| [PlayableFirms.md](./PlayableFirms.md)                   | Companies as a playable actor kind: forms, host-regime experience, firm–state exchange      |
| [CoreSimulation.md](./CoreSimulation.md)                 | Conceptual architecture of the shared simulation                                            |
| **World and society**                                    |                                                                                             |
| [Economy.md](./Economy.md)                               | Goods, allocation solvers, money, fiscal systems, labor, crises                             |
| [MapAndPopulation.md](./MapAndPopulation.md)             | Map grid, physical layers, carrying capacity, migration, epidemics                          |
| [GeographyAndDivergence.md](./GeographyAndDivergence.md) | Why regions get ahead and fall behind; no built-in winners                                  |
| [LanguageAndHeritage.md](./LanguageAndHeritage.md)       | Generative languages and cultural artifacts, domestication, Heritage Codex                  |
| [CultureAndReligion.md](./CultureAndReligion.md)         | Identity, religion, ideology, legitimacy, propaganda and media                              |
| [Technology.md](./Technology.md)                         | Knowledge graph, discovery, diffusion and loss of technology                                |
| [LegalCode.md](./LegalCode.md)                           | Laws, legal procedure and the de jure / de facto gap                                        |
| [WarAndDiplomacy.md](./WarAndDiplomacy.md)               | Military organization, logistics, combat, diplomacy, international orders                   |
| [ArtificialIntelligence.md](./ArtificialIntelligence.md) | Decision-making of non-player polities                                                      |
| **Time and scope**                                       |                                                                                             |
| [EraProgression.md](./EraProgression.md)                 | Eras, time resolution, map level of detail                                                  |
| [EraDetails.md](./EraDetails.md)                         | Era-by-era content                                                                          |
| [SpaceAndXenology.md](./SpaceAndXenology.md)             | Space era and extraterrestrial civilizations                                                |
| **Player experience**                                    |                                                                                             |
| [UserInterface.md](./UserInterface.md)                   | Screens, lens-specific UI, "why?" traces                                                    |
| [EventsAndNarrative.md](./EventsAndNarrative.md)         | Events, chronicle and narrative                                                             |
| [ProgressionAndBalance.md](./ProgressionAndBalance.md)   | Goals, Era Ledger, difficulty, calibration and balance                                      |
| [PresentationDirection.md](./PresentationDirection.md)   | Visual, audio and cultural representation direction                                         |
| [Multiplayer.md](./Multiplayer.md)                       | Multiplayer modes and asymmetric interdependence                                            |
| [EvaluationPlan.md](./EvaluationPlan.md)                 | Player-experience research and validation plan                                              |
| [References.md](./References.md)                         | Bibliography                                                                                |
