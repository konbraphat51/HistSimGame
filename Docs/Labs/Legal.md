# Lab: Law and Agency (`legal`)

> Japanese version: [Legal.ja.md](./Legal.ja.md)

## What this lab checks

Passing a law is a **procedure specific to my regime** (vassal assent, parliament, party congress) that **spends real stocks**. An enacted law is only _de jure_: enforcement and compliance decide the _de facto_ practice, and the gap shows up as **tension** that can backfire (evasion, revolt).

Design sections prototyped:

- [LegalCode.md](../Design/LegalCode.md) §3.3 (enactment pipeline), §4 (clause ladders), §6.1-6.3 (enforcement, compliance by power holders, tension `T`), §8.1 (customary law), §9.1-9.2 (veto-player model, procedure per archetype).
- [RegimeSystem.md](../Design/RegimeSystem.md) (agency currency of five stocks) and [ArchetypeCatalog.md](../Design/ArchetypeCatalog.md) (procedures, stocks, lens information mode).

Run: `cargo run -p histsim_lab`, then open "Law and Agency" (menu entry 6). F2 switches English/Japanese.

## Controls

| Key       | Action                                                                              |
| --------- | ----------------------------------------------------------------------------------- |
| Space     | Advance one season                                                                  |
| y         | Advance one year (4 seasons)                                                        |
| ↑ ↓       | Choose domain (Ladders/Stocks pane); choose veto player (Pipeline pane); scroll log |
| ← →       | Choose the target ladder level of the bill                                          |
| Enter     | Propose a bill moving the selected domain to the target level                       |
| b         | Patronage to the selected veto player (spends `S_f`, +0.5 support utility)          |
| B         | Promise to the selected veto player (spends `S_k`, +0.4, adds promise debt)         |
| e         | Enforcement push in the selected domain (spends `S_a`, `S_f`; costs goodwill)       |
| w         | Withdraw the pending bill (spent resources are lost)                                |
| a         | Cycle archetype: Feudal, Theocracy, Parliamentary, One-party, Customary             |
| Tab       | Cycle pane focus (Ladders, Pipeline, Stocks, Log)                                   |
| Esc/F1/F2 | Menu / help / language (launcher)                                                   |

If no veto player is selected manually, `b`/`B` address the least supportive player of the nearest stage that has players.

## Screen

- **Clause ladders**: five domains (property, labor/status, trade/FX, religion, justice), each a ladder of five rungs. `■` de jure law, `◆` de facto practice (rounded to a rung; the exact number is in the summary line), `▷` the target of the next bill, `○` the population norm (tall layout). In the tall layout each domain also shows its own tension contribution and whether power holders resist.
- **Law-change procedure**: stages of the archetype, each with pass probability, per-attempt cost (`c a k f l` = `S_c S_a S_k S_f S_l`), decision mode (veto/vote) and duration in seasons. Before proposing it is a preview with the chance of passing everything. For the current stage every player is listed with `ΔU` (utility change), `pay` (patronage/promise received) and the resulting assent probability; majority stages show the expected seat support.
- **Agency stocks**: `S_c`, `S_a`, `S_k`, `S_f`, `S_l` with the change since the last season and its causes (regeneration, bill stage, patronage, tension, unkept law, ...). Tab to the pane to see more causes.
- **Legitimacy tension T**: with the risk of evasion and revolt per season. Under the one-party archetype the ruler sees only the _reported_ tension, the true value is shown in parentheses so the gap is visible (lens information mode).
- **Why practice moves** (tall layout): the enforcement formula with numbers for the selected domain, the strongest losing power holder, and the list of closed bills across archetypes (to compare cost and duration).
- **Event log**: every pass, block, stall, bargain, enactment, exemption, practice shift, evasion and revolt in plain words.

## Suggested five-minute play

1. **Feudal monarchy, first bill.** Labor is selected (Serfdom, `■`). The preview already shows three stages: the middle one, "Assent of the great vassals", has a few percent chance. Read the `ΔU` of each vassal: the two lords lose, the burghers and the bishop are about neutral. Press Enter, then Space until "Blocked", then `b` a few times (the least supportive vassal is addressed). Notice: the stage costs `S_c` and `S_k`, patronage drains `S_f`, a stalled stage means a stock is too low. _Notice that no number is hidden: the log says who blocked and with what probability._
2. **Enacted, but not real.** When "ENACTED" appears, press `y` several times. `■` moved to the new rung, `◆` is still on the old one, and `T` rose. Open the detail pane (tall layout) and read why practice moves so slowly: low infrastructural power, weak agents (the vassals' own officials), the strongest loser resists.
3. **Enforce.** Press `e`: `S_a` and `S_f` drop, `S_l` and `S_c` fall a little more the more the losing lord resists, practice speeds up for a few seasons. Is it worth it?
4. **Compare the polities.** Press `a` to Theocracy (jurists and clergy; costs `S_a`, `S_l`), again to Parliamentary (five stages, seat-weighted chambers, a court; costs `S_c`, `S_f`) and propose the same rung change on the same domain. Compare the stage list, probabilities and costs, and later the "Closed bills" list. In the parliament practice follows the law within a year; in the feudal polity it takes much longer.
5. **One-party.** Press `a` again. The politburo is three factions, the plenum counts seats, the congress is a stamp (about 95%). The law passes quickly, but local cadres are unreliable and reports are rosy: compare the reported and the true tension, and watch what `◆` shows (reported practice).
6. **Customary band.** Press `a` once more, then Enter: "No writing". Press Space repeatedly: the `◆` markers drift with culture, with no law and no tension. Law only starts to exist once a polity can write.
7. **Backfire.** In any polity with a strong norm gap (e.g. try to push religion or labor by several rungs against the norm, `←→` then Enter and bargain), let seasons pass without enforcing: when `T` exceeds about 0.15 evasion events appear, above 0.4 revolts, which cut `S_c`, `S_l` and push practice back toward the norm.

## Model, and how it simplifies the design docs

- **Veto-player model** (LegalCode.md §9.1): a veto stage passes with `Π σ(β(ΔU + transfers − inertia) + b)`, a majority stage with `σ(10 (Σ seat·support − ½))`. `ΔU = salience × (distance of the current law to the player's ideal − distance of the proposal to it)`. Players, interests and seats are hand-written per archetype instead of generated from the polity.
- **Stages cost stocks at every attempt** (×(1 + 0.5 × earlier failures)); a stage that cannot be paid stalls without a roll. A stage fails the bill after three failed attempts ("lapses").
- **Stocks** are scalars in [0, 1] with fixed regeneration toward an archetype-specific equilibrium (`S_a` fast, `S_k` slow); `S_f` equilibrium scales with compliance; `S_k` is further eroded by promise debt and by unkept law; `S_c` and `S_l` are eroded by tension (LegalCode.md §6.3 `dS_l/dt −= λ_T·T`).
- **De facto movement**: practice moves toward the law at `0.8·e` per season with `e = infra × (0.3 + 0.7·S_a) × agent loyalty × (0.4 + 0.6·S_l) × (1 − 0.8·resistance) + 0.35·push`, and is pulled toward the norm in proportion to how weak the state is. Resistance is the strongest losing player's remaining disutility after side payments (the "acceptance by power holders", LegalCode.md §6.2); bargaining before enactment therefore reduces later non-compliance.
- **Tension**: `T = Σ ω_d [α·gap + β·|law − norm| + γ·exemption] / 3`, with `α=1.0, β=0.8, γ=0.5` as in §6.3; the exemption index is resistance times a saturating gap. Norms adapt slowly to practice (1% per season).
- **Customary mode**: no de jure at all; norm and practice are one value that drifts with a seeded trend plus noise. Nothing can be proposed or enforced.
- Left out: 10 of the 15 domains, codification events, constitutions and judicial independence as a state variable (the court is just a veto player), cross-border law, delays by distance, loopholes, per-region or per-group compliance, a time-limited agenda. The population norm is not generated from culture; it is a fixed starting value.

## Open questions the play test should answer

- Is the veto-player breakdown (`ΔU`, `pay`, probability) enough to answer "why did it fail?", or should the player also see who would _gain_ from a clause in the longer term?
- Are the stock costs balanced so that a feudal king feels constrained (can only afford one reform per decade) without feeling blocked? Is "stalled for lack of `S_c`" understandable?
- Is the de jure/de facto gap legible with a rounded `◆`, or should the continuous practice value be on the ladder itself?
- Does the reported tension under the party lens make the player distrust the display in a good way, or just feel cheated?
- Does `e` (enforcement push) feel like a real choice against waiting? Should pushes against a strong losing holder risk elite defection (`S_c` collapse) in addition to the goodwill loss?
- Should customary polities allow the player some verb (e.g. "make an example", "sponsor a rite") instead of only watching drift?
