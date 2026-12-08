# Multiplayer

> Design draft v0.2. Japanese version: [Multiplayer.ja.md](./Multiplayer.ja.md). Overview: [Overview.md](./Overview.md)

## 1. Scope and Principles

Multiplayer is a natural stress test of the core design: players under different regimes see different games, depend on each other through exchange protocols (P2), and share one world (P4). The design priority (realism > immersion > plausibility > entertainment) gives these rules:

| Rule                                      | Meaning                                                                                                                                                                                           |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| M1 Same world, same causality             | Humans and AI polities obey the same simulation. No multiplayer-only rules that change economics, information or distance.                                                                        |
| M2 Each player sees only their own lens   | The server sends each player a view model filtered by their regime and era ([UserInterface.md](./UserInterface.md) §2, §6). Nobody sees ground truth during play.                                 |
| M3 Asymmetry is accepted                  | Balance comes from situational fitness and shared goals, not from equalizing regimes ([RegimeSystem.md](./RegimeSystem.md) §9). A band beside an empire may be outmatched, and that is realistic. |
| M4 Distance and delay apply to humans too | Messages and orders between human players obey in-game transit delay unless the session opts into table talk outside the fiction (§5.4).                                                          |
| M5 Multiplayer is optional                | Every scenario runs single-player with AI standing in for absent players ([ArtificialIntelligence.md](./ArtificialIntelligence.md)).                                                              |

## 2. Modes

| Mode                       | Description                                                                                                                | Pros                                                  | Cons                                                      |
| -------------------------- | -------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------- | --------------------------------------------------------- |
| Hotseat                    | One device, players take turns during pauses ("sealed orders" then resolve)                                                | Zero infrastructure; classroom-friendly               | Information leakage by sight; slow; needs a trusted table |
| Async (play-by-mail style) | Each player acts when convenient; the world advances at a turn window (e.g. 24 h real time or when all have sealed orders) | Fits long grand strategy and different time zones     | Slow campaigns; drop-out risk; needs a server             |
| Real-time with pause       | Shared clock; pause by rule (§8); orders sealed in-game                                                                    | Matches the single-player experience                  | Scheduling; tempo mismatch between lenses (§7)            |
| Co-op on one polity        | Several humans fill roles in one polity (e.g. chancellor, treasurer, marshal)                                              | Natural for classrooms and mentoring; models factions | Needs role-based lens views                               |
| Spectator / game master    | Observers with delayed or full view; a GM who can inject scenario events                                                   | Teaching, streaming, research                         | Full-view spectators need delay in competitive sessions   |

**Recommendation.** Three first-class modes: **Async turn-window** for campaigns, **Real-time with pause** for evening sessions, and **Hotseat** for classrooms and local play. Co-op and GM modes are added after (the role split reuses the _vassal / minister_ structures of lenses). All use the same command and view-model protocol, so adding a mode adds scheduling policy, not simulation code.

Turn resolution in async/hotseat: **simultaneous sealed orders**. Each player drafts and seals commands during the window; the world then runs _N_ ticks (window length in game time, set by the era's tempo) in one pass. Order delay clocks start at the moment of sealing (see [UserInterface.md](./UserInterface.md) §4), so a player who seals late does not gain from having seen others' state in that window.

## 3. Asymmetric Play Between Regimes

Asymmetric roles create interdependence and varied experience when the asymmetry is built into abilities, information and goals (Harris, Hancock & Scott, 2016). HistSimGame's asymmetry is **structural** — it falls out of the regimes — rather than an added feature.

| Asymmetry dimension (Harris et al., 2016) | How it appears here                                                                                                      | Interdependence created                                                  |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------ |
| Abilities (verbs)                         | Lens verbs: a band proposes, a tributary empire decrees, a market economy steers                                         | A band cannot build a canal, an empire cannot move camp overnight        |
| Information                               | Each lens sees different information and noise (Word, Approx, Range, Exact)                                              | Players trade information (reports, intelligence) and doubt each other's |
| Goals and metrics                         | Own yardsticks (survival, granary stability, loyalty, growth, plan fulfillment) plus shared indicators at the Era Ledger | Cooperation is rational when yardsticks do not conflict                  |
| Resources                                 | Different agency currencies and stocks                                                                                   | Complementary needs (grain vs. manufactures vs. prestige goods)          |
| Tempo                                     | Annual, seasonal, generational or quarterly                                                                              | See §7                                                                   |
| Interface                                 | Different home screens (campfire, ledger, graph, dashboard, matrix)                                                      | Each player must explain their situation to others in words              |

**Interlock through protocols.** The exchange protocol layer ([InterRegimeExchange.md](./InterRegimeExchange.md)) is the main designed interdependence mechanism: a market player needs a gateway to deal with a planner; a tributary empire's state-owned trade needs a port of trade with a barbarian merchant; and a human negotiating partner must understand the other's valuation function (`Ũ_j`).

**Fairness.** Per design priority, no artificial equalization. Instead:

| Option | Mechanism                                                                                                                                         | Pros                                     | Cons                                   |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------- | -------------------------------------- |
| A      | Handicaps and bonuses per seat                                                                                                                    | Familiar                                 | Violates M1 and realism                |
| B      | **Scenario-level fairness**: the scenario designer picks start positions and shows each seat's difficulty class and "expected challenge"          | Realism intact; players choose knowingly | Some seats are hard by design          |
| C      | Scoring against each seat's own yardstick and the **surprise over expectation** (how well it did compared with an AI baseline from the same seat) | Unwinnable seats remain meaningful       | Needs baseline runs; harder to explain |

**Recommendation: B for matchmaking and C for any score shown.** Seat cards show the lens, the strengths and pathologies, the expected tempo, and the difficulty rating from AI baselines (see [ProgressionAndBalance.md](./ProgressionAndBalance.md)). Optional explicit victory conditions (Overview §7 option B) are enabled only as scenario rules.

**Mentoring and mixed experience.** A new player seated in a lens with a gentle rhythm (tributary empire in a stable decade) can play beside an expert in a complex lens. Co-op seats allow an experienced player to be the "advisor" of a polity.

## 4. Information Hiding

| Information class  | Who sees it                                                                      | How it is delivered                                           |
| ------------------ | -------------------------------------------------------------------------------- | ------------------------------------------------------------- |
| Own polity         | Owner, through their lens (`Shown` values)                                       | Server-filtered view model                                    |
| Public world facts | Everyone who could observe them (e.g. a visible border, a war declaration)       | Event with source and delay; maybe `Rumor` for far observers  |
| Bilateral channels | The two parties (exact within their lens); third parties estimate or hear rumors | Observer's estimate; smuggled flows invisible                 |
| Intelligence       | Whoever invested in it (embassy, spies, anthropology)                            | Estimates with variance; reduced by Knowledge of Partner      |
| True world state   | Nobody during play                                                               | Revealed in the Archive and Era Ledger after the fact         |
| Chat and treaties  | Participants                                                                     | Treaties are visible to participants; secret clauses possible |

- **Server-side filtering is mandatory.** The server never sends a client information the lens would not allow. This also defeats map hacks.
- **Spectators and GMs.** A GM has full view; spectators have a delayed and filtered view in competitive sessions; full view with a delay in teaching sessions.
- **Same-screen hotseat.** The device blanks between players; a "pass the device" screen; a lens-specific summary of "what happened since your last turn" prevents the player from needing to look at others' screens.
- **Replays** reveal true state only when the game ends (or per-session setting), labeled as hindsight.

## 5. Negotiation UX Between Humans

Negotiations about protocols are the game's core multiplayer interaction. They must carry the idea that **each side measures gains differently** (`U_i(received) − U_i(given) + S_i > 0`).

### 5.1 Alternatives

| Option | Description                                                                                                       | Pros                                  | Cons                                               |
| ------ | ----------------------------------------------------------------------------------------------------------------- | ------------------------------------- | -------------------------------------------------- |
| A      | Free chat only; the players type what they agree; the game applies terms                                          | Natural for humans                    | Ambiguity; the game cannot validate protocol terms |
| B      | Structured proposals only (protocol, basket, duration, gateway settings)                                          | Precise; easy for AI and validation   | Dry; no persuasion or relationship                 |
| **C**  | **Structured proposal board plus chat**; chat is free, but only proposals sealed on the board bind the simulation | Natural talk with precise commitments | Needs a clear "this is binding" ritual             |

**Recommendation: C**, with a diplomatic form such as an in-fiction **instrument** (treaty text, tribute list, clearing schedule, gift ceremony) generated from the proposal and rendered diegetically ([UserInterface.md](./UserInterface.md) §15).

### 5.2 Proposal Board

Each proposal is a record with: protocol, partners, basket of goods and non-goods (people, knowledge, recognition), volume and duration, settlement mode, gateway settings (what institution speaks the protocol for each side), special clauses (contamination quarantine, technology transfer), **and a verification clause** (how compliance is observed). The board shows, for each side:

- **Own terms in own vocabulary**: a band sees "gifts to bind kinship"; the empire sees "tribute and investiture".
- **A translation of the other side's terms**: e.g. the tributary empire shows its "granting of titles" as a gift of prestige, and the partner sees the "expectation of return gifts".
- **Estimated partner valuation** `Ũ_j` as a range with the current variance σ. The panel provides a "probe" action (ask a question, send an envoy, offer a small gift) that reduces σ at a cost.
- **Own side's acceptance score** (`U_i` terms and `S_i` strategic terms such as dependency or contamination), calculated by the simulation from the player's own valuation function. The player sees a preview ("this deal pushes your market share of imports to ≈ 40%, dependency rising"). This calculation is the player's "advisor's view" and is not shown to the partner.

### 5.3 Flow

```mermaid
sequenceDiagram
  participant A as Player A (market lens)
  participant G as Server (simulation)
  participant B as Player B (planning lens)
  A->>G: Draft proposal (protocol: clearing, gateway: trade bank)
  G->>A: Preview: own acceptance, estimated B valuation (range), contamination estimate
  A->>G: Seal and send
  G-->>B: Deliver after in-game delay (envoy time)
  B->>G: View translated terms and own preview
  B->>G: Counter-proposal / accept / reject / ask question
  G-->>A: Deliver response after delay
  A->>G: Accept
  G->>G: Open channel (binding), record in public registry if public
```

### 5.4 Delay and Table Talk

| Setting          | Behavior                                                                                    | Use                       |
| ---------------- | ------------------------------------------------------------------------------------------- | ------------------------- |
| In-fiction delay | Messages and proposals take in-game transit time and arrive when the world clock passes it  | Default in campaigns      |
| Table talk       | Out-of-fiction voice or text is allowed but cannot bind; binding proposals still obey delay | Real-time sessions        |
| Instant          | Delay waived for negotiations (classroom, tutorial)                                         | Teaching, short scenarios |

Delay makes the realism concrete: an envoy to a distant empire needs months, and the world continues meanwhile. Fisher & Ury (1981) describe interest-based bargaining; the board encourages it by exposing each side's own "interests" (valuation terms) rather than positions. Schelling (1960) is the source for the credible commitment problem; the channel's enforcement design (trust, bonds, hostages in the form of gateway institutions) gives players tools for commitment.

### 5.5 Deception and Trust

- **Allowed**: misrepresenting own valuations, bluffing, withholding information, delaying.
- **Not enforced by the UI**: truthfulness of chat.
- **Enforced by the simulation**: terms sealed on the board are binding as channels; a broken term (arrears, unilateral cancellation) lowers **mutual trust**, which is a public state variable (observable by third parties as a reputation word). The reputation consequence is the realistic cost of lying about commitments.
- **Evidence.** A shared "ledger of promises and fulfilment" (public) lets third parties and later players check records.

## 6. Synchronization and Determinism

### 6.1 Alternatives

| Option | Description                                                                                                                                                                           | Pros                                                                    | Cons                                                                                                                                                  |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| A      | **Deterministic lockstep**: every client simulates the full world; only commands are sent (Bettner & Terrano, 2001)                                                                   | Very low bandwidth; trivial replays                                     | Every client holds the true world state: **hidden information cannot be protected** (M2); one desync breaks the game; needs cross-machine determinism |
| B      | **Server-authoritative state** with filtered view-model updates (snapshots or deltas) to clients                                                                                      | Information hiding by construction; cheating is hard; late joiners easy | Server compute and bandwidth; client prediction is trivial because the game is deliberative                                                           |
| **C**  | **Server-authoritative, deterministic simulation**: the server runs a deterministic engine with an input log; clients receive filtered views; the log gives replays, audits and tests | B plus reproducible replays and regression tests                        | Determinism discipline cost; still needs a server                                                                                                     |

**Recommendation: C for networked play.** Lockstep (A) is retained **only for trusted modes** (hotseat on one machine, friends' LAN) where information hiding is by agreement. The determinism discipline is needed anyway for balancing and for science (reproducible experiments).

Why lockstep is a poor fit: it was designed for games where all state is public among players (Bettner & Terrano, 2001); here the key value of the game is that each player sees a **different** filtered world. A client that simulates the full world can always be inspected or modified to reveal it, and distributed protections (mental-poker style commitments; Shamir, Rivest & Adleman, 1981; cheat-proof playout; Baughman & Levine, 2001) are too heavy for a world of 10⁴ provinces.

### 6.2 Determinism Requirements

| Concern         | Rule                                                                                                                                                                                                                                           |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Random numbers  | Seeded, per-subsystem streams (SplitMix64 or similar, as in the prototype `rng.rs`) so that adding a feature to one subsystem does not shift draws in another; no thread-local randomness                                                      |
| Floating point  | One server binary per session; no fast-math; avoid platform-dependent transcendental functions in the simulation core (use a software implementation or fixed-point for state that feeds decisions); sorting and reductions in canonical order |
| Iteration order | Ordered collections (`BTreeMap`) or explicit sorted vectors; no hash-order dependence                                                                                                                                                          |
| Parallelism     | Region-parallel loops allowed only with deterministic partitioning and ordered reduction                                                                                                                                                       |
| Time            | Simulation time derives from tick counters only; wall-clock is used for pacing only                                                                                                                                                            |
| Display noise   | Derived from stable hashes (already so in the prototype) and computed server-side in the view model                                                                                                                                            |
| Versioning      | Session header contains engine version and content hash (data files); replays are valid only against the same pair                                                                                                                             |
| Verification    | Periodic state checksums in the server log; in tests, replay-and-compare in CI; AI decisions are inputs (their random draws come from per-polity streams)                                                                                      |

### 6.3 Protocol Sketch

- **Commands** are small typed records (`polity`, `verb`, `target`, `args`, `sealed_at_tick`) validated by the server: cost, availability, delay, and whether the issuer's _lens_ includes the verb.
- **Command frames.** Commands are collected per tick window; the server applies them in canonical order (by tick, then polity id, then sequence).
- **View updates.** After each tick (or at the session's refresh cadence) the server sends a per-player **view delta**: changed `Shown` values, new messages, new map layer tiles. Typical size is small because the lens limits what is visible.
- **Persistence.** Snapshot every N ticks plus the input log. Late join or reconnection: send the latest snapshot's view and recent messages.
- **AI regents.** Disconnected or absent players are controlled by an AI regent with a conservative policy (maintain, no irreversible action) until they return (see §8).

```mermaid
flowchart LR
  C1["Client 1<br/>(lens view only)"] -- "commands" --> S["Server<br/>deterministic engine<br/>+ input log + snapshots"]
  C2["Client 2"] -- "commands" --> S
  S -- "filtered view deltas" --> C1
  S -- "filtered view deltas" --> C2
  S --> R["Replay / audit / balancing"]
  AI["AI regents / AI polities"] -- "commands" --> S
```

## 7. Time-Resolution Conflicts Between Eras

[EraProgression.md](./EraProgression.md) §1 says the world runs at the finest resolution any player needs. In a multiplayer world this raises two distinct problems.

**Problem 1: tempo mismatch at the same date.** In 1840 a band (generational decisions) shares a world with an industrial economy (quarterly decisions). The band player faces very few, very heavy decisions while the world runs monthly ticks.

**Problem 2: different dates.** If seats start at different "bookmarks" (e.g. one at 8,000 BCE, one at 1840) they are not in the same world. This is not allowed within one world (P4, M1).

### 7.1 Options for Problem 1

| Option | Description                                                                                                                                                                                                       | Pros                                                                  | Cons                                                                     |
| ------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| A      | **Global clock at finest tempo**; slow tempo players wait                                                                                                                                                         | Simple                                                                | Coarse-tempo players idle for hours of wall-time; poor experience        |
| B      | **Multi-rate simulation with one calendar**: each polity subsystem updates at its own period (a multiple of the base tick); cross-border flows are accumulated and delivered at the slower side's update boundary | Faithful: a band's collective decisions really are slow; no one waits | Requires inter-rate buffers and careful coupling; more engine complexity |
| C      | **Delegation**: while the world runs fast, a slow-tempo player's standing policies and an **AI regent** act within their lens; the player is called by interrupts at decision points                              | Keeps the player engaged and in control of the big choices            | Regent decisions need design and trust                                   |
| D      | **Era-windowed scenarios**: matchmaking only seats lenses with a tempo ratio below a limit                                                                                                                        | Smooth experience                                                     | Loses the cross-era contact the game is about                            |

**Recommendation: B + C, with D as the default for competitive lobbies.**

- **B** (multi-rate) is also what realism wants: the slow actor's slowness is real. A band's response to a trade offer takes a council cycle (a season or a year), and the industrial partner sees "no answer yet" with a probable-reply-time range. The inter-rate buffer: for each channel, flows are aggregated over the slower side's period; negotiation messages sit in the slower side's inbox until its next _decision point_.
- **C** (delegation): decision points of a slow-tempo polity are _interrupts_ (council scenes) rather than periodic turns; between them the player can browse, plan, chat, and set standing policies (migration routes, hunting priorities, trade stances), which operate through the lens. The AI regent applies those policies and never takes irreversible actions without the player (unless the player is absent).
- **D**: lobbies show a "tempo ratio" and warn about large mismatches; mixed-tempo sessions are tagged "asymmetric tempo" and recommend co-op mentoring.

### 7.2 Real-Time Clock Rules

| Concern                  | Rule                                                                                                                                                                                    |
| ------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| World speed              | One speed per session, chosen by the host or by vote (the minimum requested wins when someone needs slower for a decision)                                                              |
| Personal decision window | When a player hits a decision point, only they hold a **real-time decision window** (e.g. 5 min; configurable); on timeout the AI regent chooses the default (most conservative) option |
| Cross-era contact        | When two polities of tempo classes differ, the faster one's UI shows the slower side's expected reply horizon (range)                                                                   |
| Era-boundary slowdown    | When any polity crosses an era boundary that changes the resolution, the world auto-slows and shows a one-time notice                                                                   |

## 8. Pause and Time Policy

| Mode       | Pause rule                                                                                                     | Rationale             |
| ---------- | -------------------------------------------------------------------------------------------------------------- | --------------------- |
| Hotseat    | Time passes only during resolution after all orders are sealed                                                 | Turn-based by design  |
| Async      | World advances at the end of the turn window or when everyone has sealed                                       | Tolerates time zones  |
| RT-friends | Any player may request a pause; unanimous resume; limited drafting during pause (orders sealed on resume)      | Cooperative tables    |
| RT-ranked  | No pause; fixed speed; decision windows and AI regents; disconnect grace period (e.g. 3 minutes) before regent | Fair; avoids stalling |
| Classroom  | Teacher controls pause and speed                                                                               | Pedagogical control   |

See [UserInterface.md](./UserInterface.md) §10 for the controls.

## 9. Cheating Prevention

| Threat                             | Description                                         | Mitigation                                                                                                                          |
| ---------------------------------- | --------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Map hack / information leak        | Reading hidden state from client memory or network  | Server-authoritative filtered views (§6); clients never hold hidden state                                                           |
| Modified client / illegal commands | Issuing verbs not in the lens, ignoring costs/delay | Server validates every command against lens, costs, delay and state                                                                 |
| Speed or time hacks                | Manipulating pacing                                 | Server owns the clock and tick counts                                                                                               |
| Rollback / save scumming           | Reloading to retry outcomes                         | Server-side autosaves; no client saves in networked sessions; seeded randomness that does not re-roll by reloading in single-player |
| Collusion and multi-accounting     | Players sharing information                         | Ranked sessions anonymize seats; replays audited for improbable information use (a decision correlating with data the lens hides)   |
| Simultaneous-order peeking         | Seeing others' sealed orders                        | Commit-reveal for sealed orders (hash on send; opened at resolution), inspired by cheat-proof playout (Baughman & Levine, 2001)     |
| Desync exploitation                | Using divergence to cheat                           | Authoritative server; checksums; deterministic replays for audit                                                                    |
| AI-assisted play                   | External bots reading the screen                    | Not prevented technically; ranked sessions label the policy; the Why? and legibility rules limit information to what the lens gives |
| Harassment and griefing            | Chat abuse, deliberate sabotage in co-op            | Mute/report; co-op roles with reversible vetoes; moderation tools                                                                   |

The classification follows Yan & Randell (2005), who list cheating by exploiting game rules, misplaced trust, protocol, and collusion. The priority for a deliberative, low-stakes strategy game is **information protection** and **command validation**; costly anti-cheat is out of scope for friends and classroom modes.

## 10. Session Lengths and Persistence

| Format             | Duration (wall time) | Game content                                                                  | Mode                       |
| ------------------ | -------------------- | ----------------------------------------------------------------------------- | -------------------------- |
| Classroom scenario | 45–90 min            | A single vignette (e.g. a border encounter, 20–40 years of in-game time)      | Hotseat or RT with teacher |
| Evening session    | 2–4 h                | A half era or a century at antiquity tempo; S1 episodes                       | RT-friends                 |
| Campaign (async)   | Weeks to months      | A whole era; one turn window per day                                          | Async                      |
| Long campaign      | Many sessions        | Era sequence with seat handover (players may switch polity at a regime break) | Async + RT                 |

- **Drop-in/drop-out** is expected: a polity without a player is run by an AI regent; a player may take back control with a **briefing** (what happened, using the lens filter and the Archive).
- **Saves:** server snapshots plus input log; resumable from any snapshot; the save is bound to engine and content versions.
- **Seat handover:** in dual power or regime change the same player stays with the polity (as in single player).
- **Win conditions:** off by default. At session end the Era Ledger appears per seat, with each seat's own yardstick and the shared indicators (Overview §7).

## 11. Research and Educational Uses

### 11.1 Classroom Scenarios

Scenarios are data packages (map region, date, polities, seats, objectives, injected events, evaluation sheet). Candidate scenarios:

| Scenario                               | Seats / protocols                                              | Learning aim                                                                                     |
| -------------------------------------- | -------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| Kula ring and gift economies           | Several bands/chiefdoms; gift exchange                         | Reciprocity as an economic system, not "primitive barter" (Malinowski, 1922; Sahlins, 1972)      |
| Canton and Dejima                      | Market economy, tributary empire, port of trade                | Why the port of trade quarantines contamination; the later unequal treaty (Polanyi et al., 1957) |
| Soviet–Finnish clearing                | Planning lens, market lens; bilateral clearing                 | Valuation differences and leverage (Holzman, 1976; Hirschman, 1945)                              |
| Frontier contact: farmers and foragers | Band, early state; tribute, raid, intermarriage                | State formation and avoidance (Scott, 2009)                                                      |
| Feudal levy and charter                | Feudal lord, great vassals (co-op), towns                      | Borrowed power and consent (Bloch, 1939–40)                                                      |
| Planning vs. market catch-up           | Planner and market economy over decades                        | Information and incentive problems (Hayek, 1945; Kornai, 1980)                                   |
| First contact (space)                  | Human polity and an alien civilization generated by the engine | Xeno-protocols and uncertainty ([SpaceAndXenology.md](./SpaceAndXenology.md))                    |

### 11.2 Teacher Tools

- **Scenario editor** (data-driven; no code): set seats, events, objectives, which uncertainty and Why? profile applies.
- **Teacher dashboard**: live view of every seat, with the ability to pause, set speed, inject GM events, and toggle information profile.
- **Debrief tools**: replay with annotations; side-by-side "what you saw" vs. "what was true" for each seat (hindsight reveal); Why? Analyst traces for key turning points; exportable summaries. Debriefing is central to learning from simulation games (Crookall, 2010).
- **Assessment**: rubrics tied to scenario learning goals; no grade is derived from game score.
- **Sensitive-history safeguards**: see [EventsAndNarrative.md](./EventsAndNarrative.md) §9; in classroom mode, teachers can limit content tiers, and sensitive roles (e.g. colonial administrator, enslaving polity) are assigned with a briefing and mandatory debrief, never as a competitive objective.

Educational use should be framed around historical thinking rather than recall (Wineburg, 2001) and around the way strategy games frame the past as counterfactual systems (Chapman, 2016; Squire, 2011).

### 11.3 Research Uses

- **Experiments**: reproducible seeds, scripted scenarios and the input log allow controlled comparisons (e.g. does legibility-based UI change trading outcomes? Do humans negotiate differently under delay?).
- **Human–AI comparisons**: log human decisions vs. AI heuristics for validating the AI's protocol negotiation.
- **Data export**: pseudonymized telemetry and logs, with consent screens; research ethics review for studies; no personal data in logs.
- **Model validation**: scenarios with known historical outcomes used to check whether human players can reproduce plausible paths and whether the simulation yields implausible exploits ([EvaluationPlan.md](./EvaluationPlan.md)).

## 12. Interaction With Other Documents

| Document                                                 | Interaction                                                                |
| -------------------------------------------------------- | -------------------------------------------------------------------------- |
| [InterRegimeExchange.md](./InterRegimeExchange.md)       | Protocols as the interdependence layer; negotiation board                  |
| [ArtificialIntelligence.md](./ArtificialIntelligence.md) | AI regents and AI polities share the command protocol and the lens filters |
| [WarAndDiplomacy.md](./WarAndDiplomacy.md)               | Envoys, treaties, alliance rules in multiplayer                            |
| [EraDetails.md](./EraDetails.md)                         | Era tempo and decision densities                                           |
| [ProgressionAndBalance.md](./ProgressionAndBalance.md)   | Seat difficulty ratings, baseline AI runs                                  |
| [EvaluationPlan.md](./EvaluationPlan.md)                 | Multiplayer telemetry and classroom studies                                |
| [UserInterface.md](./UserInterface.md)                   | View models, time controls, negotiation UI                                 |

## 13. Realism vs. Abstraction

| Abstraction                                            | Why                                                                                                       |
| ------------------------------------------------------ | --------------------------------------------------------------------------------------------------------- |
| Players are the decision locus, not individual persons | Co-op roles are a partial model of factions                                                               |
| Table talk outside the fiction (optional)              | Human social play needs it; binding terms still obey in-game delay                                        |
| AI regent as a stand-in for an absent player           | Real polities do not stop; the regent maintains continuity conservatively                                 |
| Decision windows in real-time                          | The simulation needs bounded waits; the window is the abstraction of the ruler's finite deliberation time |
| Sealed simultaneous orders                             | Real rulers did not act in turns; sealing models decisions made without knowing the others' current moves |
| Seat difficulty ratings                                | Honest labeling of asymmetry instead of balancing it away                                                 |

## 14. Proposed Changes to Existing Docs

- [EraProgression.md](./EraProgression.md) §1: replace "the world runs at the finest resolution any player currently needs" with a **multi-rate** formulation (one calendar, per-subsystem update periods, inter-rate buffers) and a note on decision-point interrupts for slow-tempo lenses.
- [InterRegimeExchange.md](./InterRegimeExchange.md): add a "human negotiation board" section referencing the translation of terms and the promise ledger.
- [CoreSimulation.md](./CoreSimulation.md): state the determinism requirements (§6.2) as engine rules.
- [Overview.md](./Overview.md) §7: explicit victory conditions "only offered as optional multiplayer scenario rules" should mention seat difficulty ratings.

## 15. Open Questions

1. Is multi-rate simulation (B in §7.1) tractable with the economy solvers, or should coupling be restricted to protocol channels?
2. What should the default decision window be per lens (generational lenses need longer deliberation than quarterly lenses)?
3. How are secret clauses in treaties represented in the public promise ledger without leaking them?
4. Should ranked play exist at all, given the asymmetric, situational balance? A cooperative "history lab" mode may be the primary community offering.
