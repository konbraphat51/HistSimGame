# Lab: Firm as Gateway (`gateway`)

> Japanese version: [Gateway.ja.md](./Gateway.ja.md)

## What this lab checks

A trading house sits between two systems that value things differently. **One deal is a gain for each side in its own terms, and each side sees the deal in its own vocabulary.** The house, the player, is the gateway institution: it keeps exact books in its own unit, can only estimate how each partner values the basket, and sees the domestic side effects (contamination, leakage, dependency, who inside each side gets richer) only after the season.

Design sections prototyped:

- [PlayableFirms.md](../Design/PlayableFirms.md) §6 (firms as gateways; the cross-system deals row of the instrument table).
- [StagesAndSystems.md](../Design/StagesAndSystems.md) §8.1 (valuation classes N, P, A, M), §8.2 (cells A-M, N-M, P-A), §8.3 (protection payment, silent trade), §8.4 (encounters 1, 2, 3).
- [InterRegimeExchange.md](../Design/InterRegimeExchange.md) §3 (acceptance rule `U_i(received) − U_i(given) + S_i > 0`, estimate `Ũ = U + ε`, Knowledge of Partner), §4 (parameters and the contamination formula), §8 (domestic side effects).

Run: `cargo run -p histsim_lab`, then open "Firm as Gateway" (menu entry 10). F2 switches English/Japanese.

## Controls

| Key       | Action                                                                                    |
| --------- | ----------------------------------------------------------------------------------------- |
| 1 2 3     | Choose the scenario (A x M, N x M, P x A); restarts it                                    |
| ↑ ↓       | Choose a basket line                                                                      |
| ← → / - + | Change the quantity of the line by one step                                               |
| Enter     | Propose the basket to both sides; one season (one year) passes                            |
| Space     | Let a season pass with no basket                                                          |
| c         | Empty the basket                                                                          |
| p         | Cycle the house policy: diversion (A x M), post markup (N x M), vassal dress (P x A)      |
| x         | Close or reopen the border market (P x A; an edict can also close it)                     |
| v         | Toggle the **true view** (real values, marked `▸`, instead of what each side perceives)   |
| Tab       | Compact layout only: page through vocabulary, allocation and gains capture of both panels |
| Esc/F1/F2 | Menu / help / language (launcher)                                                         |

## Screen

Left: the first system in its vocabulary. Middle: the house ledger. Right: the second system.

- **Basket** (middle): each line is one item flowing in one direction; the number after the arrow is what the receiver gets after the house keeps its cut (the cut is paid in kind and is the house's margin).
- **House (exact)**: margin, black-market share (A x M), accrued interest (N x M), licence cost, net. This is the only exact number the player has.
- **Its gain (est.) ± σ** (each side panel): the estimate of that side's gain in its own unit. σ is relative to the gross value moved and shrinks with Knowledge of Partner, which grows each year the channel stays open (faster in years with a deal). The error is a fixed draw per season, so it does not flicker while you edit the basket.
- **Allocation**: reciprocity / redistribution / market share of each side with the change in the last season and since the start (percentage points). In the wide layout the middle column shows the contamination formula with the numbers of the current basket (`Δa = κ × V/V_dom × (a_partner − a_self) × (1 − q)`).
- **Dependency** (reliance on the partner's critical goods), **leakage** (information flowing in, damped by the quarantine `q`), **gains capture** (cumulative share of gains going to three domestic actors per side).
- **Season log**: every deal, refusal (with gain, strategic terms and their sum), block, inspection, clearing crisis, raid, edict, default.
- **True view**: true gain `U`, strategic terms `S` (dependency, contamination, rank, sharing) and who would accept, plus the hidden state of each scenario.

## Scenarios

1. **A x M (plan and market).** You hold the foreign-trade licence. Timber (plan surplus) goes out, machine tools (plan shortage) come in; settle by countertrade or by cash (cash paid by the plan is limited by its hard-currency reserve). Value of a tool to the plan is priority times shortage, and falls as tools are delivered. Press `p` to divert part of the tools to the black market: the house earns half of the spread, but the quarantine weakens, the inspection chance rises, and a caught diversion means a fine and a suspended licence. Unbalanced countertrade builds a clearing imbalance and ends in a forced settlement. The market side's cabinet sees only **delivery reliability**.
2. **N x M (band and company).** You are the post. Prices are in a unit of account made from the local staple (a generated name). The band's panel has **no prices**: a named trader, what he asks, what he gives, what is owed. Line 4 advances kettles on credit against next season's pelts (20 % interest; the first half of delivered pelts service the old debt). Hidden: the fur animal stock regrows logistically and is depleted by trapping; the band sees hunters sharing less as private debts grow, but not the depletion (only in the true view). A thin stock cuts what the hunters can deliver; a depleted stock with large debts ends in a default.
3. **P x A (steppe and empire).** You are the border-market guild. Horses go to the court, silk and grain go to the khan. The khan needs goods to keep the clans loyal; unmet expectations and a closed market raise the raid probability (Barfield 1989), a raid in turn leads the court to close the market. `p` lets the court dress the payments as gifts to a "vassal": the court gains status, the khan gives up some rank, and more of the gains stay with the khan. `x` closes the market on purpose, and edicts close it at random.

## Suggested five-minute play

1. **A x M, the first deal.** Press Enter with the starter basket (timber 40 for tools 12). Both sides gain, each in its own unit. Press `v`: the true gains differ in size and unit; the strategic terms of the plan are negative (new dependency, contamination).
2. **A side rejects what the house likes.** Lower the timber to 10 (`←` six times) and press Enter. The market side refuses: its own valuation rates the deal negative though the house margin is positive. Read the log line: gain, strategic terms, sum.
3. **Watch the estimates.** In the first year the ± σ is wide enough that a close call looks either way; after five or six seasons it narrows. Notice the verdict is hidden until you propose (unless the true view is on).
4. **Contamination.** Repeat the deal for a few years and watch the plan's market share of allocation rise by a few points a year, the market side's barely move (it is large). Press `p` twice (30 % diversion) and compare the quarantine `q` and the preview formula: black-market money costs the quarantine.
5. **Clearing.** The starter basket over-delivers timber against tools at the house's prices; the imbalance (true view) grows until a forced settlement hits the house. Add cash paid by the plan to settle, if the reserve allows.
6. **N x M.** Press `2`. Raise the pelts with `→` (+2 each), go to the credit line with `↓↓↓` and add credit kettles with `→` a few times. The band accepts: its gain in felt need is large. Over several seasons the debt grows, the hunters' sharing bar falls (the band perceives that), the log reports the thin trapline. Press `v` to see the fur stock the band never sees.
7. **P x A.** Press `3`, then `x` and Enter: the market is closed, the clans receive nothing, the chance that the clans ride jumps. Reopen with `x` and compare. Try `p` (vassal dress) and compare the gains capture of the khan against the clans.

## Model, and how it simplifies the design docs

- **Valuation** is linear per line with a fixed unit value for each side, except the plan's value of tools (shortage-dependent). Gain `= Σ received × v − Σ given × v`; the house keeps a share of every flow in kind (`friction`), so the receiver gets `(1 − friction) × quantity`. Acceptance: `gain + S > 0` for both sides. All constants are illustrative and named in `Crates/HistSimCore/src/lab/gateway/mod.rs` and `spec.rs`.
- **Strategic terms** `S_i`: new dependency (EMA toward the share of the annual critical need that was received), contamination aversion (size of the allocation shift), rank (vassal dress), sharing (band's cohesion drop). Weights are per side and scenario.
- **Estimate** `Ũ = U + ε`: a uniform error with standard deviation `σ = gross × 0.45 / (1 + 5 K)`, drawn from a hash of seed, year and side. The partner's strategic terms are never part of the estimate.
- **Contamination** follows InterRegimeExchange §4 literally on the three-component allocation simplex, with `V` as half of the gross value in the side's own unit and `V_dom` a per-side constant. `q_gateway` is a scenario constant, reduced by the diverted share in A x M. Leakage and dependency are cumulative indicators; leakage has no feedback yet.
- **Gains capture** is a fixed split rule per scenario (e.g. the khan's share rises with the vassal dress, trader-chiefs' share with debt, enterprise managers' with diversion); it does not feed back into politics.
- **World randomness** (inspection, raid, edict) uses one seeded stream per scenario with a fixed number of draws per season, so the same seed and the same moves give the same history.
- Left out: price formation (values are fixed per unit and do not respond to volume), several partners, the house's own inventory and transport, taxes and the licence renegotiation, the court's memorial debate as a decision, hostages and marriage as gifts, sub-yearly seasons (a season is a year).

## Open questions the play test should answer

- Does the estimate ± σ give enough to decide, or does the player simply learn the accept region by trial? Should σ differ per good (silk is harder to value than grain)?
- Is the "perceived / true" toggle enough to feel what the band cannot see, or should the band panel also show things that are misleading (e.g. the unit-of-account price as the band is told it)?
- Do the strategic terms make rejections feel principled (aversion to dependency or contamination) or arbitrary? Are the weights too large in A x M?
- Is gains capture legible as "who inside gets richer", or does it need a political consequence (e.g. trader-chiefs' share raising their power in the band) to matter?
- Is the raid loop in P x A (closure, loyalty fall, raid, plunder, closure) too punishing or too easy to avoid? Should the house be able to buy off a closure?
- Should the black-market diversion be a per-season decision with a visible price, instead of a policy level?
