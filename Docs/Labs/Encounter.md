# Lab: System Encounter (`encounter`)

> Japanese version: [Encounter.ja.md](./Encounter.ja.md)

## What this lab checks

**Pick any two systems in history; the game tells you how they can exchange, what upgrades it and how it typically fails, and then you watch decades of it.** The lab checks that the atlas of 26 archetypes, the six valuation classes and the 28 exchange protocols give a _readable_ answer for every pair, with each number traceable to a cause.

Design sections prototyped:

- [StagesAndSystems.md](../Design/StagesAndSystems.md) §3 (capability bands C0–C8 gate what is possible), §4–§6 (the 26 archetypes with "you are / you do", dilemma, offers ⇄ wants, native protocols), §8.1 (six valuation classes N, P, A, R, M, X), §8.2 (class-by-class matrix: default protocol, upgrading gateway, characteristic failure), §8.3 (13 added protocols †).
- [InterRegimeExchange.md](../Design/InterRegimeExchange.md) §3 (valuation, gateway institution, channel), §4 (protocol parameters and the contamination formula), §5 (the 15 protocols) and §6 (native compatibility).
- [ArchetypeCatalog.md](../Design/ArchetypeCatalog.md) for the 22 archetypes and their stocks.

Run: `cargo run -p histsim_lab`, then open "System Encounter" (menu entry 11). F2 switches English/Japanese.

## Controls

| Key       | Action                                                                                 |
| --------- | -------------------------------------------------------------------------------------- |
| Tab       | Switch the focused side (A or B)                                                       |
| ↑ ↓       | Choose the focused side's system (cycles through the 26 archetypes; restarts the pair) |
| ← →       | Move the protocol cursor (PageUp/PageDown jump by five)                                |
| [ ]       | Lower/raise the focused side's capability band inside its archetype's range            |
| g         | Build the gateways the selected protocol lacks, or (second press) the pair's upgrade   |
| Enter     | Open a channel with the selected protocol (replaces a running one)                     |
| x         | Close the channel                                                                      |
| Space     | Run 10 years                                                                           |
| r         | Run 50 years                                                                           |
| y         | Run 1 year                                                                             |
| z         | Start the same pair over (fresh allocations, treasury, trust and log)                  |
| Esc/F1/F2 | Menu / help / language (launcher)                                                      |

## Screen

- **Two capsules** (A left, B right; the focused one has a coloured border): name, valuation class, capability band gauge (`█` current, `▒` range of the archetype), the one-line "you are / you do" (`▸`), the dilemma with its binding stock (`⚖`), offers ⇄ wants (`⇄`), the allocation mix on the reciprocity / redistribution / market simplex, a sparkline of the market share of allocation over the years, treasury, dependency and built gateways.
- **Class-matrix cell** (yellow box): the pair's class cell, symmetric in lookup, with the default protocol, the upgrading gateway, and the characteristic failure with the hazard it would have if run now.
- **Protocols**: all 28 with availability; `●` marks the running channel. Codes: `✓ open`, `◐ makeshift` (the pair's default protocol without its gateway), `needs C4`, `needs gateway`, `trust 0.50`, `needs lead`, `– cannot`.
- **Selected protocol**: the full reason ("needs band C4", "needs gateway: foreign-trade monopoly (side A)", "trust too low (0.31 < 0.50)", "side A cannot speak it at all"), the protocol's parameters (volume, friction, leakage, κ, trust requirement), how each side speaks it, the volume breakdown `V = cap × trust factor × knowledge factor [× makeshift] [× upgrade]`, and the predicted market-share drift per year with the quarantine `q` of each side.
- **Why this year** (tall layout): trust bar with its ceiling, Knowledge of Partner, imbalance; the trust change broken into protocol, fairness and imbalance; gains, dependency and trade ledger; the allocation change of each side per component (contamination); the failure hazard split into volume, imbalance and distrust terms.
- **Events and causes**: newest first; every failure shows the hazard that rolled it and who bore the loss. In the compact layout (80×24) the "Why" panel is folded into a short summary.

## Suggested five-minute play

1. **Band × liberal capitalism (N × M).** The matrix box says the default is a trading post with a made unit of account, upgraded by a company post, failing by debt dependence and depletion. Press `→` five times to _Market trade_: "side A cannot speak it at all". The only things the band can do natively are gift, silent trade, raid, marriage alliance. Notice: no protocol that needs a shared unit of account is open to the band.
2. **Gift first.** Press `←` back to _Gift_, Enter, then Space. Read "Why this year": trust rises (protocol +0.03, fairness +0.02) but never above its ceiling, which falls with the band gap and with unlike classes. The band's market share hardly moves (κ of gift is low). Knowledge of Partner rises, which raises later volume.
3. **The default without its gateway.** Move the cursor to _Port of trade_: `◐ makeshift`, half volume and no quarantine. Press `g`: A builds a company trading post (treasury drops). The log says so; volume doubles and the quarantine `q` of A jumps to about 0.8. Press Enter, then `r`. Watch A's dependency grow and the log's first _Debt dependence_ failure: it prints its hazard as volume + imbalance + distrust, the loss to the weaker side, and the channel is suspended for years.
4. **Open contamination.** Press Tab (side B stays), then ↑ or ↓ until A is the _Tributary empire_ (A × M). Gift until trust passes 0.5, then select _Market trade_ and open it. Run 50 years. A's market share (sparkline) climbs far more than under the port, and the "Why this year" panel lists the contamination per component. Compare with Port of trade for the same pair: same partner, very different internal drift. The larger economy (B) hardly moves: `V / V_domestic` is tiny for it.
5. **Gateways are asymmetric.** Choose _Central planning_ on A (↓ fifteen times from the start, or ↑ eleven times). Gift until trust is 0.5. _Market trade_ says "needs gateway: foreign-trade monopoly (side A)". Press `g`, then Enter and run 50 years: A is quarantined (`q` 0.75) while liberal B, with no gateway, is the one that drifts toward redistribution.
6. **Power and coercion.** Choose _Liberal market capitalism_ on both sides: _Unequal treaty_ says "needs a band lead". Press `]` on one side (Tab to switch) and it opens, although trust is low: coercion needs a lead, not trust. Run a few years: trust falls, treasury moves from the weaker to the stronger side. _Raid_ and _Captive trade_ behave the same way.
7. **The edges.** Try _Post-scarcity commons_ × _Algorithmic technocracy_ and find which protocols open at C7–C8 (data and compute, licensing, xeno-protocol); and _Algorithmic technocracy_ × itself, which says "not designed".

## Model, and how it simplifies the design docs

- **Data.** 26 archetypes, 6 classes, 28 protocols (15 of InterRegimeExchange §5 and the 13 † of StagesAndSystems §8.3, with "marriage, fosterage, hostage" as one protocol), 17 gateway institutions. Class-level access per protocol (native ✓, gateway G, unavailable –) is overridden per archetype with the "Speaks" column of the atlas. Variants, strata and overlays are not selectable. All numbers (volume "low/medium/high" → 4/10/30% of the smaller economy, κ → 0.012/0.03/0.06, friction, leakage, trust requirements, gateway costs and quarantines) are illustrative.
- **Band gating.** A protocol needs its minimum band on the stronger side (someone has to be able to run the institution); the weaker side's ability to speak it is the access question (native / gateway / no). The atlas does not specify this; it lets a C1 band and a C4 company meet at a port.
- **Default protocol.** Per §8.2 it always works at low volume: without its gateway it runs at 0.5 volume, no quarantine, and needs only half the usual trust. Where the design table lists several defaults (e.g. "silent trade, tribute demanded") one was chosen. The "gateway" of a cell is an upgrade built by pressing `g` a second time: ×1.4 volume and its own quarantine.
- **Volume.** `V = cap × (0.3 + 0.7·trust) × (0.6 + 0.4·knowledge) × makeshift × upgrade` of the smaller economy; economy size is 2.5 per band, so the weaker side is far more exposed (`V/V_domestic`).
- **Contamination.** Exactly the formula of InterRegimeExchange §4 per component of the allocation simplex, with `q` combining the protocol's own quarantine, the side's gateway and the pair's upgrade. Only the allocation mix moves; the regime vector, de jure laws and receptiveness χ are not modelled.
- **Trust, knowledge, dependency, ledger.** Trust moves by protocol drift (gift +, raid −), fairness and imbalance, and is capped by a ceiling; a channel lapses below 60% of its trust requirement. Knowledge of Partner grows with years and leakage and reduces the noise of the partner-gain estimate. Dependency grows with `V/V_domestic`. A trade ledger random-walks and persists under ledger/tribute/credit settlement (imbalances accumulate).
- **Failure.** One yearly roll with hazard `0.12 × (w_v · volume + w_i · imbalance + w_d · (1−trust)²)`, weights per cell; effects are a trust drop, a suspension of 2–4 years and a treasury loss of the weaker side. Specific consequences (smuggling, forced opening, expropriation) are only named, not simulated.
- **Left out:** channels with several partners, baskets of goods, valuation estimates `Ũ` as a decision input (only the gain estimate noise is computed), recognition levels, receptiveness, transferability `T_k`, hard-currency reserve, intermediary automation, gains capture by domestic actor, firms and zones as members of other classes, content-tier handling of sensitive protocols (captive trade is listed with its tier and hostile effect only).

## Open questions the play test should answer

- Is "default works makeshift, gateway upgrades" understandable, or should the player see a clear threshold ("you need a post to trade at all")?
- Do the reason strings answer "why can't I do this?" quickly enough, especially "needs gateway" in the list versus the full text below?
- Is the hostile pair of protocols (unequal treaty, sanction, raid) too cheap? They only need a band lead and no trust.
- Is 50 years enough for contamination to matter? A band with a quarantined port barely drifts; open market trade moves a tributary empire by about a quarter of its mix. Is that the right order of magnitude?
- Should the gateway protect the _partner_ as well (e.g. a port of trade is a shared enclave) rather than only the side that built it?
- Is the single characteristic failure per pair enough, or should two or three failure modes compete?
