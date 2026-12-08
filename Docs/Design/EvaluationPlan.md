# Evaluation Plan

> Design draft v0.2. Japanese version: [EvaluationPlan.ja.md](./EvaluationPlan.ja.md). Overview: [Overview.md](./Overview.md)

## 1. Purpose and Scope

[Overview.md](./Overview.md) §11 listed four evaluation items. This document expands them into a research-grade plan. The project is also a research artifact: its central claims are empirical, so they should be tested.

The claims follow the owner's priority order (**realism > immersion > plausibility > entertainment**):

1. The simulation is _realistic_ (reproduces historical baselines; reviewed by experts).
2. The regime lens produces _distinct, immersive_ experiences.
3. Outcomes feel _plausible_: players can find and accept causes.
4. Prioritizing realism does not make the game unplayable or joyless (non-inferiority claim).

Simulation validity (calibration against HYDE, Maddison, Seshat) is specified in [ProgressionAndBalance.md](./ProgressionAndBalance.md) §7. This document covers **expert review of historical accuracy** and **studies with players**.

## 2. Evaluation Framework

```mermaid
flowchart TB
  subgraph L1["Level 1: Model validity"]
    A1["Calibration and validation<br/>(headless runs; ProgressionAndBalance §7)"]
  end
  subgraph L2["Level 2: Historical review"]
    B1["Expert review panels<br/>(§7)"]
    B2["Accuracy Register<br/>(source, confidence, reviewer)"]
  end
  subgraph L3["Level 3: Player experience"]
    C1["Scale development<br/>(PRD, plausibility; §5)"]
    C2["Experiments<br/>(lens comparison, info honesty; §6)"]
    C3["Qualitative studies and telemetry"]
  end
  A1 --> B1 --> B2
  B2 --> C2
  C1 --> C2 --> C3
  C3 -->|findings| A1
```

Evidence from lower levels gates higher ones: a lens is not tested with players until its mechanics pass expert content review and its simulation passes calibration, because a bug in the model is not a finding about players.

## 3. Research Questions and Hypotheses

| RQ      | Question                                                                                   | Hypotheses (directional; to be preregistered)                                                                                                                                                                                                                                                                     |
| ------- | ------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **RQ1** | Does the regime lens produce perceived distinct experiences?                               | **H1a** Players rate different lenses as more different from each other than repeat sessions of the same lens (PRD, similarity ratings). **H1b** Players can identify the lens from blinded screen recordings above chance. **H1c** Lens UI is rated more distinct than a unified-UI control for the same polity. |
| **RQ2** | Does information honesty (era-limited, noisy information) feel fair rather than arbitrary? | **H2a** With explanations ("Why?" traces, confidence bands), perceived fairness is not lower than with full information (equivalence/non-inferiority). **H2b** Without explanations, limited information lowers perceived fairness. **H2c** Explanation × honesty interaction on perceived fairness.              |
| **RQ3** | Does the realism priority increase immersion and plausibility?                             | **H3a** Plausibility (perceived causal plausibility; Slater's plausibility illusion adapted) is higher for the realism-grounded build than for a gamified control (abstract points, flat modifiers). **H3b** Immersion (IEQ) is higher. **H3c** Enjoyment (PENS/GEQ) is non-inferior.                             |
| **RQ4** | Do players understand why things happen (causal understanding)?                            | **H4a** Players' causal attributions match simulation ground truth better with the "Why?" trace than without. **H4b** Understanding improves over sessions. **H4c** Hindsight appendix improves post-hoc understanding.                                                                                           |
| **RQ5** | Is cognitive load acceptable, and lower with the lens than with a unified UI?              | **H5a** NASA-TLX (raw) is lower for the lens UI than for a unified UI at equal task performance (Sweller, 1988 rationale). **H5b** Time-to-competence after a lens switch is shorter with progressive disclosure.                                                                                                 |
| **RQ6** | Do goals without a single victory (Ambitions, Era Ledger) sustain motivation?              | **H6a** Self-concordant, player-authored Ambitions yield higher autonomy satisfaction (PENS) than catalog Ambitions (Sheldon & Elliot, 1999). **H6b** Players find the Ledger meaningful (qualitative). **H6c** Continuity-based succession is accepted as "the same game".                                       |
| **RQ7** | Is the simulation judged historically plausible by experts?                                | **H7** Panels rate sampled mechanics and playthrough traces above a preset threshold; contested points are documented (§7).                                                                                                                                                                                       |

Each hypothesis is registered with its analysis plan before data collection (preregistration), and results are reported whether confirmatory or null.

## 4. Measures

### 4.1 Instruments

| Construct                        | Instrument                                                                                                                                                                                                                                | Format / timing                                      | Notes                                                                                                                                            |
| -------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| Need satisfaction, motivation    | **PENS** (Ryan, Rigby & Przybylski, 2006); validity discussed in Johnson et al. (2018)                                                                                                                                                    | Post-session                                         | Competence, autonomy, presence/immersion, intuitive controls; relatedness is dropped for single-player                                           |
| Immersion                        | **Immersive Experience Questionnaire, IEQ** (Jennett et al., 2008; verify current item count and factor structure); the **Game Experience Questionnaire, GEQ** (IJsselsteijn, de Kort & Poels, 2013) in-game module for repeated measures | Post-session (IEQ); mid-session (GEQ in-game module) | IEQ covers cognitive involvement, real-world dissociation, emotional involvement, challenge, control. We add custom "situatedness" items (below) |
| Presence and plausibility        | Place illusion and **plausibility illusion** (Slater, 2009), adapted to a strategy-game context; presence questionnaire (Witmer & Singer, 1998) as reference                                                                              | Post-session                                         | Plausibility illusion (the sense that events are really happening and relate to the participant) is the theoretical home of **納得性**           |
| Narrative engagement             | Narrative engagement scale (Busselle & Bilandzic, 2009); transportation (Green & Brock, 2000)                                                                                                                                             | Post-session; for narrative-heavy lenses only        | Exploratory                                                                                                                                      |
| Cognitive load                   | **NASA-TLX** (Hart & Staveland, 1988), raw (unweighted) subscales: mental, physical, temporal demand, performance, effort, frustration                                                                                                    | After each task block                                | Raw TLX shortens administration                                                                                                                  |
| Perceived Regime Distinctiveness | **PRD** (new; §5)                                                                                                                                                                                                                         | After each lens session                              | Validated before use as an outcome                                                                                                               |
| Perceived Causal Plausibility    | **PCP** (new; §5.5)                                                                                                                                                                                                                       | After outcome events                                 | Item-level, per event                                                                                                                            |
| Fairness of uncertainty          | Custom 5-item scale (e.g., "When the numbers were wrong, I could see why")                                                                                                                                                                | Post-session                                         | Part of the same validation program                                                                                                              |
| Trust calibration                | Reliance on UI information vs. its actual reliability (Lee & See, 2004)                                                                                                                                                                   | Behavioral + self-report                             | Do players trust noisy figures in proportion to reliability?                                                                                     |
| Causal understanding             | **Causal Understanding Score (CUS)** against simulation ground truth (§4.2)                                                                                                                                                               | Task-based, post-event                               | Objective; uses the engine's own "Why?" trace                                                                                                    |
| Decision quality                 | Outcomes against position (Ledger indicators relative to counterfactual AI-only run)                                                                                                                                                      | Telemetry                                            | Context: starting position (Position Brief) controls                                                                                             |
| Intrinsic motivation             | Intrinsic Motivation Inventory (McAuley, Duncan & Tammen, 1989) subscales (interest/enjoyment, value/usefulness)                                                                                                                          | Post-session                                         | Optional                                                                                                                                         |
| Behavior                         | Telemetry (§6.4): session length, rewinds, "Why?" panel opens, protocol use, lens switches                                                                                                                                                | Continuous, opt-in                                   | Event schema is versioned                                                                                                                        |

### 4.2 Causal Understanding Score (CUS)

The simulation provides **ground truth** that human-subject studies rarely have: each outcome has a ranked list of causal contributions (the "Why?" trace; [EventsAndNarrative.md](./EventsAndNarrative.md)). We use it directly.

- **Attribution task**: after an event (e.g., a revolt), ask the player to select or rank the top three causes from a list including distractors. `CUS_attr = overlap(player's top-k, ground-truth top-k)` (e.g., Jaccard or rank-weighted overlap).
- **Prediction task**: shown a state snapshot, predict the direction of change of an indicator over the next period; scored against the simulation (calibrated with Brier score if probabilistic).
- **Counterfactual task**: "Would the revolt have occurred if the granary had held two more years of grain?" The answer is computed by running the counterfactual branch (the seed-keyed exogenous shocks of [ProgressionAndBalance.md](./ProgressionAndBalance.md) §9.4 make this clean).
- **Mental-model elicitation**: players draw a causal map of the polity; compare its edges with the engine's causal graph (precision/recall).

This addresses a known difficulty: humans handle delays and feedbacks poorly (Dörner, 1996; Sterman, 1994; Diehl & Sterman, 1995). If explanations work, CUS should exceed what unaided players achieve. Hindsight bias is a risk in post-hoc questions (Fischhoff, 1975), so attribution tasks are posed before revealing the trace.

### 4.3 Custom situatedness items (immersion)

Beyond IEQ, items probe the central immersion claim ("I feel inside the situation of a real ruler of that regime"): e.g., "I felt I could only know what my officials told me", "The constraints I faced felt like those a real ruler of this kind would face", "I felt the pull of the people I depend on". They enter the PRD/plausibility validation program (§5).

## 5. Perceived Regime Distinctiveness (PRD) Scale

### 5.1 Construct

**Definition**: the degree to which a player experiences the active regime's play as qualitatively different in verbs, information, currency, goals, crises, tempo and presentation from the other regimes they know. It is distinct from (a) enjoyment, (b) difficulty, and (c) novelty.

### 5.2 Dimensions and item pool

Dimensions mirror the eight Governance Lens slots ([RegimeSystem.md](./RegimeSystem.md) §4), plus presentation. Initial pool: 3–4 items per dimension, 7-point agreement scale (Strongly disagree – Strongly agree); about 35 items, to be reduced.

| Dimension                  | Example items (draft)                                                                                                                                                        |
| -------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Verbs (what I can do)      | "The kinds of actions available to me felt different from those of other governments I have played."; "I could not simply give orders the way I did under the other regime." |
| Information                | "What I could see about my realm felt different from other regimes."; "Different regimes made me trust different kinds of information."                                      |
| Agency currency            | "What I had to earn in order to act felt different."; "Acting required different kinds of support from people around me."                                                    |
| Goals (yardstick)          | "I judged my success by different things than in other regimes."                                                                                                             |
| Crises                     | "The kinds of trouble that threatened me were characteristic of this regime."                                                                                                |
| Tempo                      | "The rhythm of decisions (how often, how heavy) felt different."                                                                                                             |
| Law and decision procedure | "Changing the rules required a different process than in other regimes."                                                                                                     |
| Presentation               | "The look and sound of the game made the regime feel different."                                                                                                             |
| Overall                    | "Playing this regime felt like playing a different game."; "I could tell which regime I was playing without being told."                                                     |

### 5.3 Validation plan

Following scale-development practice (Churchill, 1979; DeVellis, 2017; Boateng et al., 2018):

| Step | Activity                                                                                                                                           | Sample / criterion                                                                           |
| ---- | -------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| 1    | Item generation from lens slots and think-aloud transcripts                                                                                        | Design documents; 8–12 players                                                               |
| 2    | **Content validity**: expert panel rates item relevance (content validity ratio; Lawshe, 1975)                                                     | ≥ 8 experts (game researchers, historians); retain items above the CVR cutoff for panel size |
| 3    | **Cognitive interviews** on item wording (EN and JA)                                                                                               | 10–15 per language                                                                           |
| 4    | **Exploratory factor analysis** on video-based or short-session ratings                                                                            | N ≥ 200 (and ≥ 5–10 respondents per item)                                                    |
| 5    | **Confirmatory factor analysis**, fit indices (Hu & Bentler, 1999 cutoffs as guidance, not rules); reliability (Cronbach's α, McDonald's ω ≥ .70)  | New sample N ≥ 250                                                                           |
| 6    | **Known-groups validity**: lens UI vs. unified-UI control; different lenses vs. same lens repeated                                                 | Experiment S-A (§6.1)                                                                        |
| 7    | **Convergent/discriminant validity**: correlates with PENS autonomy and IEQ cognitive involvement moderately; weakly with difficulty and enjoyment | Same sample                                                                                  |
| 8    | **Measurement invariance** across language (EN/JA) and across game-experience level (configural → metric → scalar)                                 | Both language samples ≥ 200                                                                  |
| 9    | **Test–retest** over 1–2 weeks (stability)                                                                                                         | N ≈ 60                                                                                       |
| 10   | Release the final short form (target 12–15 items) and document norms                                                                               | —                                                                                            |

### 5.4 Behavioral validity checks for PRD

Complement self-report with a **lens identification task**: blinded 60-second screen recordings of four lenses; participants identify the lens, accuracy compared to chance (25%). Multidimensional scaling of pairwise similarity ratings checks whether lenses separate along the expected dimensions.

### 5.5 Perceived Causal Plausibility (PCP) and plausibility judgments

For each major outcome event: (a) "This outcome makes sense given what happened before" (7-point), (b) "I could find the cause if I looked" (7-point), (c) "A real ruler in this position could have seen this coming" (7-point; relates to information honesty). Averages per player and per event type. PCP is validated analogously to PRD (steps 2–8, with smaller samples), and interpreted with Slater's distinction: plausibility is not graphic realism but the match between events and what the player's actions and the situation lead them to expect (Slater, 2009).

## 6. Study Designs

### 6.1 S-A: Lens comparison (within-subject)

| Item       | Design                                                                                                                                                                                                                                                                                   |
| ---------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Question   | RQ1, RQ5; partly RQ3                                                                                                                                                                                                                                                                     |
| Conditions | **S-A1** Four lenses (Tributary, Feudal, Liberal capitalism, Central planning) in the S1 slice. **S-A2** Lens UI vs. unified-UI control for the same polity, between-subjects (to avoid learning carryover)                                                                              |
| Procedure  | Counterbalanced order (Latin square) over 4 sessions of about 45 minutes; same world seed, different polity per lens; tutorial per lens; PRD, IEQ/GEQ, NASA-TLX, PENS, PCP after each session; lens identification at the end                                                            |
| Analysis   | Linear mixed-effects models with a random intercept per participant (and per polity/scenario if sampled); lens as fixed effect; order and scenario as covariates; pairwise contrasts with correction; effect sizes with CIs. Equivalence tests for non-inferiority claims (Lakens, 2017) |
| Threats    | Scenario confounds (polity difficulty differs by lens); fatigue and carryover; novelty. Mitigations: Position Brief matched on capability; order counterbalanced; practice sessions                                                                                                      |

### 6.2 S-B: Information honesty (A/B)

2 × 2 between-subjects design on one scenario (central planning and liberal capitalism lenses tested separately).

| Factor             | Levels                                                         |
| ------------------ | -------------------------------------------------------------- |
| Information regime | (i) Era-limited, noisy (design), (ii) Omniscient (true values) |
| Legibility support | (a) "Why?" traces and confidence bands on, (b) off             |

- **Primary outcomes**: perceived fairness of uncertainty; frustration (NASA-TLX); plausibility; CUS; immersion.
- **Predictions**: omniscient arm yields the highest decision quality but the lowest situatedness/immersion; limited + legible matches omniscient on fairness; limited + illegible lowers fairness and increases frustration (H2).
- **Ethics**: participants in the omniscient arm get a different game than the intended one, which is disclosed in the debrief; no deception regarding the data collected (§8).

### 6.3 S-C: Realism vs. gamified control

A reduced scenario built twice: realism-grounded mechanics versus a gamified variant (abstract points for agency, flat modifiers, simplified information) — matched on difficulty by pilot. Between-subjects; outcomes: plausibility, immersion, enjoyment (non-inferiority), CUS. This is the most direct test of the owner's priority order and the costliest, because the control build must be created; it is scheduled once the S1 slice is stable (§10).

### 6.4 S-D: Qualitative and telemetry

- **Think-aloud** (Ericsson & Simon, 1993) sessions, 5–8 participants per round, three rounds per major UI (e.g., planning-economy statistics UI with confidence bands: "is the noise perceived as fair?"). Small iterative rounds are efficient at finding usability problems (Virzi, 1992). Coding by thematic analysis (Braun & Clarke, 2006) with two coders.
- **Retrospective interviews** after sessions for plausibility surprises ("When did something happen that you could not explain?").
- **Telemetry** (opt-in; event schema versioned): regime adoption, transition frequency, protocol usage, time-to-competence after a lens switch (time to first successful use of a new verb), "Why?" opens per failure, abandonment points, rewinds (§9.4 of [ProgressionAndBalance.md](./ProgressionAndBalance.md)). Telemetry follows game-analytics practice (Seif El-Nasr, Drachen & Canossa, 2013). In-game online experiments are limited to UI variants that do not alter world rules, with design discipline for online experiments (Kohavi, Tang & Xu, 2020).
- **Diary / longitudinal**: a small group plays a full era over weeks; interviews at Ledger moments.

### 6.5 S-E: Ledger and succession acceptance

Interviews and a short survey after a polity ends: Was the Ledger meaningful? Did succession feel like continuity or loss? Did the Legacy epilogue add meaning (H6)?

## 7. Historical-Accuracy Expert Review Protocol

### 7.1 Definitions

- **Historical accuracy** (of a parameter or rule): it agrees with the best available evidence or a defensible scholarly model.
- **Historical plausibility** (of an outcome): it could have happened given the causal structure scholars accept. Games often rely on "selective authenticity" (Salvati & Bullinger, 2013), and historical games differ in what they claim (Chapman, 2016; Metzger & Paxton, 2016); we state our claim: _accurate mechanisms, plausible counterfactuals_.

### 7.2 Panel composition

| Panel domain          | Experts                                                                                        |
| --------------------- | ---------------------------------------------------------------------------------------------- |
| Era × region          | At least 3 historians/archaeologists per era-and-region cluster (e.g., Early modern East Asia) |
| Economics             | Economic historians, comparative economists (planning, markets, trade)                         |
| Demography and health | Historical demographers                                                                        |
| Anthropology          | Anthropologists (band, chiefdom and state formation)                                           |
| Cartography           | Historians of cartography                                                                      |
| Culture and audio     | Art historians, ethnomusicologists                                                             |
| Community advisors    | Descendant or living-community representatives where relevant (§8.3)                           |

Experts are paid, credited (with consent), and disclose conflicts of interest. Panels are diverse in school of thought and region (P6) and include scholars from the regions represented, not only about them.

### 7.3 Procedure

```mermaid
flowchart LR
  P["1. Prepare dossier<br/>(mechanics, parameters, sample traces)"] --> R1["2. Independent blinded ratings<br/>(Round 1)"]
  R1 --> D["3. Aggregate and share<br/>(anonymous feedback)"]
  D --> R2["4. Revised ratings<br/>(Round 2, Delphi-style)"]
  R2 --> W["5. Workshop on contested items"]
  W --> REG["6. Accuracy Register update<br/>(and design changes)"]
```

1. **Dossier**: for each lens and era slice, (a) the mechanism specification with sources, (b) parameter tables with their class (A–D; [ProgressionAndBalance.md](./ProgressionAndBalance.md) §8), (c) **sampled "Why?" traces** (10 random from AI-only runs, 5 chosen as "surprising" by the team, stratified by archetype), (d) a one-page timeline of 3 AI-only runs.
2. **Independent ratings** (Round 1): per item, 1–5 on:
   - **Factual correctness** of parameters and rules
   - **Causal plausibility** of the sampled traces
   - **Information realism** ("could a ruler of this regime and era have known this?")
   - **Representativeness and even-handedness** (P6: strengths and pathologies fair?)
   - **Sensitivity** (stereotypes, trivialization)
   - Free-text corrections and sources.
3. **Delphi-style iteration** (Dalkey & Helmer, 1963): anonymized group statistics are shared; experts revise ratings or justify.
4. **Workshop** for items still contested.
5. **Outputs**: the **Accuracy Register** and design changes.

### 7.4 Quantitative criteria

| Item            | Criterion (initial)                                                                                                                                                                                                      |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Item acceptance | Median ≥ 4 and ≥ 70% of ratings ≥ 4 → accepted; median ≤ 2 → must change; otherwise flagged "contested"                                                                                                                  |
| Agreement       | Krippendorff's α (ordinal) reported; α ≥ .667 considered tentative minimum, ≥ .80 desirable (Krippendorff, 2004); below → more discussion; also ICC. Landis & Koch (1977) benchmarks for secondary categorical agreement |
| Rubric validity | Rubric items checked by content validity ratio (Lawshe, 1975) in a pilot with 3–5 reviewers                                                                                                                              |

### 7.5 Accuracy Register

Each mechanic/parameter receives an **evidence tier**:

| Tier | Meaning                           | Example                                                      |
| ---- | --------------------------------- | ------------------------------------------------------------ |
| A    | Direct empirical data             | Life-table shape; sea-level curve                            |
| B    | Scholarly consensus model         | Malthusian dynamics; secular cycle model (with debate noted) |
| C    | Contested model or interpretation | Foragers' violence levels; causes of Bronze Age collapse     |
| D    | Necessary design abstraction      | Continuity weights; Ambition framework                       |

The register is public in the Codex. For tier-C items the game shows alternative positions rather than silently choosing one.

### 7.6 Exploratory: plausibility discrimination test

Experts read short narratives of AI-only run outcomes mixed with real historical episodes of similar scale, and rate plausibility and guess which are generated. Failure to discriminate is not the goal (the engine produces counterfactuals), but systematic cues (e.g., "too clean") expose modeling blind spots. Exploratory only.

## 8. Ethics

### 8.1 Research with participants

| Issue            | Policy                                                                                                                                                                                                                |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Oversight        | Institutional ethics review (or an equivalent independent committee) before any human-subject data collection; principles of the Belmont Report (1979): respect for persons, beneficence, justice                     |
| Informed consent | Plain-language consent in EN and JA; right to withdraw without penalty; consent for screen/audio recording separate from participation                                                                                |
| Data protection  | Minimal personal data; pseudonymized IDs; storage and retention limits; compliance with applicable law (e.g., the EU GDPR and Japan's Act on the Protection of Personal Information as relevant)                      |
| Telemetry        | Opt-in, documented, no content of free text sent without consent, no personally identifying data; ability to delete                                                                                                   |
| Minors           | Not included in early studies; separate protocol if ever                                                                                                                                                              |
| Distress         | Sessions may include war, famine, slavery or genocide as consequences. Content notes in the consent form; breaks allowed; debrief with resources; players can adjust explicitness (never removing causal information) |
| Deception        | Avoid. In S-B the participants are told that interface variants exist; specifics (which arm) revealed in debrief                                                                                                      |
| Compensation     | Fair payment or credit; experts and community advisors paid at professional rates                                                                                                                                     |
| Reproducibility  | Preregistration, open materials and anonymized data where permitted; analysis code archived; deviations reported                                                                                                      |

### 8.2 Sampling and generalization

Most psychological samples are from WEIRD populations (Henrich, Heine & Norenzayan, 2010), and game studies tend to sample young, experienced gamers. We deliberately sample (a) grand-strategy players, (b) strategy-novices, (c) history/economics students, and (d) Japanese- and English-language users, and test measurement invariance (§5.3). Findings are reported with the sample's limits.

### 8.3 Cultural and community consultation

- Consultation is **research ethics as well as design**: for the representation of living communities we follow community-governed practices, including benefit sharing, consent, and control over data and imagery concerning them (e.g., the CARE Principles for Indigenous Data Governance; Carroll et al., 2020).
- Community advisors can **veto depictions** of sacred or restricted material in their domain; the game then uses abstraction or omission ([PresentationDirection.md](./PresentationDirection.md) §9).
- Advisors are credited as they wish, and their reviews are recorded in the Accuracy Register.
- A **grievance channel** lets communities and players report misrepresentation after release.

### 8.4 Dual-use and responsibility

The simulation models regime dynamics. Documentation states that it is an explanatory toy model with calibrated but uncertain parameters, not a forecasting tool, and the game's educational claims are limited accordingly (cf. Chapman, 2016 on how games make historical claims).

## 9. Sample Sizes and Power (Rough Guidance)

Indicative numbers for two-sided α = .05, power = .80; final values to be determined by simulation-based power analysis for mixed models (Westfall, Kenny & Judd, 2014) and a sensitivity analysis for the smallest effect size of interest (Lakens, 2022; Brysbaert, 2019). G*Power is a common tool (Faul et al., 2007).

| Design / test                              | Effect size assumed (Cohen, 1988) | N required (approx.)                                                         |
| ------------------------------------------ | --------------------------------- | ---------------------------------------------------------------------------- |
| Paired (within-subject, two conditions)    | d_z = 0.5 (medium)                | 34                                                                           |
| Paired                                     | d_z = 0.4                         | 52                                                                           |
| Paired                                     | d_z = 0.3 (small–medium)          | 90                                                                           |
| Two independent groups                     | d = 0.5                           | 64 per group (128 total)                                                     |
| Two independent groups                     | d = 0.3                           | 176 per group (352 total)                                                    |
| 2 × 2 between-subjects (interaction)       | f = 0.25 (medium)                 | 128 total (32 per cell)                                                      |
| Correlation                                | r = .30                           | 84                                                                           |
| Correlation                                | r = .20                           | 194                                                                          |
| Equivalence test (TOST) with bound ±0.5 SD | true difference 0                 | ≈ 70 per group (verify with software)                                        |
| Scale development: EFA                     | —                                 | ≥ 200 and ≥ 5–10 per item                                                    |
| Scale development: CFA / invariance        | —                                 | ≥ 200–250 per group                                                          |
| Think-aloud rounds                         | —                                 | 5–8 per round, 3 rounds per UI; add rounds until new problems stop appearing |
| Expert panels                              | —                                 | ≥ 3 per era-region cluster; ≥ 8 for content validity                         |

Mixed models with repeated measures usually gain power over the figures above (multiple sessions per participant) but require sampling of stimuli (scenarios/polities) as well as participants (Westfall et al., 2014); the number of distinct polities per lens should be ≥ 5 so that conclusions do not rest on one scenario.

**Practical plan.** Because grand-strategy sessions are long (45 minutes or more), we use **short-session and video-based paradigms** for scale development (N ≥ 200 online) and **in-game experiments** only for confirmatory studies of smaller N (34–128 depending on design).

## 10. Milestone Schedule (aligned with the roadmap in Overview §9)

| Milestone | Roadmap link ([Overview.md](./Overview.md) §9)  | Evaluation activities                                                                                                                                                                              | Exit criteria                                                                  |
| --------- | ----------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| **E0**    | Before S1: paper/spreadsheet protocol prototype | Expert content review of exchange protocols (Round 1); think-aloud with paper prototype (N = 5–8); first item pool for PRD; preregistration of H1–H3                                               | Protocol mechanics rated ≥ 4 (median) or revised                               |
| **E1**    | S1 pre-alpha (headless + TUI)                   | Calibration and validation vs. HYDE/Maddison/Seshat on the 1840–1991 window (ProgressionAndBalance §7); Accuracy Register v1; cognitive interviews for PRD; telemetry schema                       | Targets met within bands for S1 window                                         |
| **E2**    | S1 alpha                                        | Think-aloud rounds on lens UIs (3 rounds × 5–8); PRD EFA on video ratings (N ≥ 200); Delphi expert Round 1–2 for four lenses                                                                       | Usability issues resolved; PRD factor structure plausible                      |
| **E3**    | S1 beta                                         | **S-A** (lens comparison, N ≈ 40–60, 4 sessions each); PRD CFA (N ≥ 250); CUS pilot; PRD invariance EN/JA                                                                                          | H1, H5 tested; scale validated                                                 |
| **E4**    | S1 release candidate                            | **S-B** information-honesty 2×2 (N ≈ 128–160); expert Round 3 and workshop; Ledger/succession interviews (S-E); public telemetry (opt-in)                                                          | Fairness criterion met (§11); Accuracy Register v2 published                   |
| **E5**    | S1 post-release; S2 prologue slice              | **S-C** realism vs. gamified control (N ≈ 128 per arm if medium effect is relevant); replication of lens measures on the band/chiefdom/state lenses; community consultation for pre-state material | RQ3 result documented regardless of direction                                  |
| **E6**    | Middle eras                                     | Rolling expert panels per era cluster; telemetry-driven balance checks; long-term diary study                                                                                                      | Register coverage ≥ 90% of mechanics                                           |
| **E7**    | Space era                                       | Plausibility of alien-regime generation (expert panel: xenology, astrobiology, SF scholars); light-lag governance usability; Galactic Ledger review                                                | Alien plausibility rated by panel; no stereotype of existing fictional species |

```mermaid
gantt
  title Evaluation timeline (illustrative start; durations relative)
  dateFormat YYYY-MM
  axisFormat %Y-%m
  section Pre-S1
  E0 paper prototype and protocol review :e0, 2027-01, 4M
  section S1
  E1 calibration and Accuracy Register v1 :e1, after e0, 5M
  E2 alpha usability and PRD EFA :e2, after e1, 4M
  E3 beta lens study and PRD CFA :e3, after e2, 5M
  E4 information honesty and RC review :e4, after e3, 5M
  section Later slices
  E5 realism-vs-gamified and S2 slice :e5, after e4, 6M
  E6 middle eras rolling :e6, after e5, 12M
  E7 space era :e7, after e6, 6M
```

Dates are illustrative; milestones are gated by exit criteria, not by calendar.

## 11. Decision Rules (Preregistered Thresholds, Initial)

| Decision                                       | Rule                                                                                                                                                                              | If not met                                                                                                        |
| ---------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| Lenses are distinct enough (H1)                | Mean PRD between-lens difference ≥ medium effect (d ≥ 0.5) and lens identification accuracy ≥ 60% (chance 25%)                                                                    | Strengthen lens differences (verbs/info/pacing); do not add cosmetic skins                                        |
| Information honesty is perceived as fair (H2a) | With legibility support, fairness not lower than omniscient by more than d = 0.5 (equivalence bound; 90% CI inside the bound; a tighter bound of 0.3 needs roughly 190 per group) | Improve explanations and warnings; do not remove information honesty without owner review                         |
| Realism priority does not hurt enjoyment (H3c) | PENS/GEQ enjoyment non-inferior to gamified control within d = 0.5 (tighten if N allows)                                                                                          | Review pacing and legibility; consider assistance options (ProgressionAndBalance §6.3) rather than fake mechanics |
| Causal understanding supported (H4a)           | CUS with traces exceeds CUS without by d ≥ 0.4                                                                                                                                    | Redesign traces (fewer causes; contrastive wording)                                                               |
| Cognitive load acceptable (H5)                 | Raw TLX not higher for the lens UI than for the unified UI; mean frustration below midpoint                                                                                       | Reduce disclosed verbs/information per screen                                                                     |
| Expert acceptance (H7)                         | ≥ 80% of sampled items accepted; no unresolved sensitivity flags                                                                                                                  | Fix or reclassify tier; withhold content                                                                          |

A null or negative result on RQ3 would **not** by itself change the priority order (the owner's choice), but would shift effort toward presentation and legibility.

## 12. Realism vs. Abstraction

| Where we abstract                                     | Why                                                                                                  |
| ----------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| PRD as a self-report scale                            | The construct is subjective by definition; supplemented by behavioral identification tasks           |
| Short sessions and video stimuli in scale development | Long sessions are impractical; confirmatory in-game studies follow                                   |
| Gamified control build                                | A real counterfactual game is needed to test the realism priority; it is a controlled simplification |
| Expert ratings on sampled traces                      | Full review of every outcome is infeasible; sampling is stratified and documented                    |
| Ground-truth causal structure from the engine         | The engine's causality is a model, not history; CUS measures understanding of the model              |
| Initial thresholds                                    | Chosen to be revisited after pilots                                                                  |

## 13. Proposed Changes to Existing Docs

- [Overview.md](./Overview.md) §11: replace the bullet list with a pointer to this document and add the evaluation of **plausibility/causal understanding** and **expert historical review**.
- [Overview.md](./Overview.md) §9: add evaluation milestones E0–E7 to the slice table.
- [ProgressionAndBalance.md](./ProgressionAndBalance.md): keep the evidence tiers (§7.5) aligned with parameter classes A–D (§8).

## 14. Open Questions

1. Who funds and hosts the ethics review for a hobby/independent project? Options: a partner university lab; an independent ethics board.
2. Is the realism-vs-gamified control (S-C) feasible within resources, or should a smaller within-scenario manipulation (e.g., agency currency as measurable support vs. abstract points) replace it?
3. How are alien-civilization plausibility judgments evaluated when no ground truth exists? (Expert panel plus internal consistency checks.)
4. Should telemetry on rewinds be used for player-facing comparisons? (Currently no.)
