# Lab: Allocation (Economy)

> Japanese version: [Allocation.ja.md](./Allocation.ja.md). Design source: [Economy.md](../Design/Economy.md) §5, [RegimeSystem.md](../Design/RegimeSystem.md).

Launcher id `allocation`, menu title "Economy". Run it with `cargo run -p histsim_lab` and press the number of the "Economy" entry.

## Experience to check

The same small economy (5 goods, 7 groups) feels different under different allocation mixes:

- **Reciprocity**: sharing works inside kin communities, but free-riding grows with community size and falls with monitoring capacity; nothing is shared across communities, and a drought hits everyone at once, so there is nothing to pool.
- **Redistribution**: the center collects a quota and distributes it by priority tier. It acts on _reported_ numbers that producers bias (hidden capacity, padded output) and on a noisy estimate of need, so reported and true plan fulfilment diverge and queues form.
- **Market**: prices move toward clearing, queues almost vanish, but purchasing power decides who eats, and wealth inequality grows.
- **Mixed**: dual-track prices, arbitrage by well-connected groups, black-market prices and forced substitution appear without special code (Economy.md §5.4).

## Design sections prototyped

| Design section                                  | In the lab                                                                                       |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| Economy.md §5.1 reciprocity solver              | `ReciprocitySolver`: share ratio `phi`, free-rider loss `tau = 1 - 1/(1+(N/N_c)^2)`, kin pools   |
| Economy.md §5.2 redistribution and plan solver  | `RedistributionSolver`: quota, ratchet under-reporting, knowledge error `sigma`, tiers, leakage  |
| Economy.md §5.3 market solver                   | `MarketSolver` plus tatonnement in `Economy`: Stone-Geary demand, sticky price steps, rationing  |
| Economy.md §5.4 blending and dual-track pricing | sector weights `w_k = a_k u_k / sum`, price regimes (unified, dual-track, controlled), diversion |
| Economy.md §5.2 shortage economy (Kornai)       | queue length, unfilled demand share, shadow (black-market) price, forced substitution of budget  |
| RegimeSystem.md allocation mix `a`              | the three mix sliders; the mix is global and applied per good through sector aptitudes           |

All three solvers implement the `Solver` trait (Strategy pattern); the model lives in `Crates/HistSimCore/src/lab/allocation/`, the UI in `Crates/HistSimLab/src/labs/allocation/`.

## Screen

- **Allocation mix**: three bars (reciprocity, redistribution, market); the selected one is changed with `+`/`-`, the other two rescale. The line below shows the blend weights of the selected good.
- **Indicators**: welfare (needs met), consumption and wealth Gini, shortage index, price index, plan fulfilment as reported versus true, planner error, audit level and attention.
- **Goods**: blend weights R/D/M, supply, demand, plan price, market price (with the black-market price in brackets when a price control creates a queue), queue length and unfilled share, price regime, quota rate.
- **Groups**: priority tier, needs-met bar, income, wealth, consumption, arbitrage income, needs met per good.
- **Causes**: loss breakdown (free-riding, leakage, planner mismatch, unaffordable demand, queues, diversion) and, for the selected good, plan target, reported and true delivery, hidden capacity, and prices.
- **Event log**: why things changed (queue forms, producers hide capacity, arbitrage starts, ...).

## Controls

| Key       | Action                                                            |
| --------- | ----------------------------------------------------------------- |
| Space / n | advance one tick / five ticks                                     |
| 1 2 3     | select reciprocity / redistribution / market                      |
| + -       | raise / lower the selected mode's weight (others rescale)         |
| ↑ ↓       | select a good                                                     |
| ← →       | select a group                                                    |
| q / Q     | raise / lower the selected good's quota rate (share of est. need) |
| [ ]       | lower / raise the selected good's plan price                      |
| d         | cycle the selected good's price regime: unified, dual, control    |
| p         | move the selected group to the next plan priority tier            |
| a / A     | raise / lower the audit level (costs planner attention)           |
| h         | harvest shock (grain output halves, recovers over a few ticks)    |
| r         | reset                                                             |

## Suggested 5-minute play script

1. **Reciprocity.** Press `1`, then `+` until the bar is 100%, then `n` twice. Notice: officials (outside any large kin pool) go hungry, the free-riding loss is large, and the 360-person valley community loses most of what it pools. Press `a` four times and `n`: the community loss falls because monitoring capacity `N_c` rises. Press `h` and `n`: the welfare of the farmers falls; their own drought cannot be pooled away.
2. **Redistribution.** Press `2`, `+` until 100%, then `n` four times. Notice: "Plan: reported" climbs above "Plan: true", the log says producers hide capacity, the queue column turns red, and "Leakage" appears in the causes. Press `a` three times and `n` four times: hiding shrinks, but planner error `sigma` grows because audits eat attention. Press `p` on a group to move it up or down the queue.
3. **Market.** Press `3`, `+` until 100%, then `n` ten times. Notice: queues are near zero and prices have moved; farmers have low income while the elite's wealth grows (watch the wealth Gini over more ticks with `n`). Press `h`: the grain price jumps, the poor lose first.
4. **Mixed and dual-track.** Press `r`, then `2` and `+` three times, then `3` and `+` twice, then `n` a few times. Select Grain (↑↓), press `d` once (dual) and `[` four times, then `n`: connected groups (officials, elite) resell planned grain at the higher market price, an arbitrage income appears, and the log says so. Press `d` again (control): the plan price is enforced on the whole flow, the queue for grain grows, a black-market price appears in brackets, and supply falls because producers face the low price.

## Simplifications versus the design doc

- One region and one tick per "season"; no inventories (unsold goods return to producers, unallocated goods are wasted), no storage-based famine relief, no transport costs or infrastructural-power decay with distance (infra is a single number raised by audits).
- Money is neutral: a weak anchor pulls the nominal price level back toward the reference basket each tick, so the price index mainly shows shocks and thin-market effects; wealth levelling and rents are simple per-tick rules.
- The mix is global; per-good weights come only from sector aptitudes (no local enforceability `m_k,r`). Reciprocity pools only inside the fixed kin communities: officials and elite form one small pool, the valley, river and town communities are separate.
- Redistribution charges the plan price for allocations (so arbitrage has a margin) but does not ration by income; the reporting ratchet and over-reporting are driven by one hidden-capacity state per good and group.
- Black-market volume is only the diverted planned goods; the shadow price is an implied estimate from the queue, not a second tatonnement.
- Audits are a single knob that raises community monitoring capacity, lowers hiding and diversion, and costs planner attention; the design doc treats these as separate institutions.

## Open questions for the play test

- Does the reporting gap grow slowly enough to be noticed as a _process_, or should the ratchet react faster to a quota increase?
- Is it clear why audits help the plan yet make it less accurate (the attention trade-off), or does it need an explicit "attention" bar?
- Are officials going hungry under pure reciprocity a fair lesson ("no center without surplus extraction") or a distraction that needs a gift-exchange channel?
- Is the dual-track wedge noticeable without watching the log; should arbitrage income be shown per good?
- Should the player see the planner's estimate of need next to the true need to make knowledge error tangible?
