# Lab: War and Bargaining

> Japanese version: [Warfare.ja.md](./Warfare.ja.md). Design source: [WarAndDiplomacy.md](../Design/WarAndDiplomacy.md). Launcher id: `warfare`.

## 1. Experience under test

After about five minutes the designer should have felt four things:

1. **Battles are lost when cohesion breaks, not when HP hits zero.** A smaller, drilled army that surprises and flanks a larger levy wins; most of the loser's casualties fall in the pursuit.
2. **Armies starve beyond their supply radius.** The map shows where supply ends; going past it costs strength and cohesion.
3. **Orders arrive late, so the player gives intent, not micromanagement.** The field commander acts on the last order he holds and on what he can see.
4. **War itself is a bargaining failure, and the panel shows why talks failed:** private information, a commitment problem (shifting power) or an indivisible stake.

## 2. Design sections prototyped

| Design section (`WarAndDiplomacy.md`)                           | Where in the lab                                                                               |
| --------------------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| §3.1 Logistics: `S(d) = S0 * max(0, 1 - d/Dmax)`, supply radius | Campaign view: depots, two supply rows, fed/strained/starving attrition                        |
| §4.1-4.3 Command delay, intent, fog of war                      | Campaign view: draft order, orders in transit with ETA, held order age, noisy enemy report     |
| §5.3 Resolver: cohesion dynamics, pursuit, battle report        | Battle view: cohesion bars with break threshold, loss breakdown by factor, causal report       |
| §10.1 War aims by regime                                        | Bargaining view: one line naming each side's regime and aims (text only)                       |
| §11.5 Fearon / Powell bargaining model, signals                 | Bargaining view: beliefs, range bars, offer, mobilization, information reveal, limited battles |

## 3. Controls

Keys differ slightly per view; the footer shows the ones that apply and `F1` lists them all.

| Key     | Battle                                   | Campaign                                            | Bargaining                              |
| ------- | ---------------------------------------- | --------------------------------------------------- | --------------------------------------- |
| `Tab`   | next view                                | next view                                           | next view                               |
| `Space` | one battle hour                          | one campaign day                                    | one year (power shifts; talks may fail) |
| `←` `→` | choose scenario                          | change the threshold of a conditional intent        | move the offer slider                   |
| `i`     | switch to Campaign and cycle the intent  | cycle the intent                                    | reveal information (cheap talk)         |
| `Enter` | -                                        | send the drafted order                              | table the offer                         |
| `b`     | start a battle, press again to finish it | fight the pending battle when armies are in contact | fight a limited battle (information)    |
| `m`     | -                                        | -                                                   | mobilize (costly signal)                |
| `n`     | -                                        | -                                                   | next bargaining case                    |
| `r`     | reset                                    | reset                                               | reset                                   |

## 4. A suggested five-minute script

**Battle view (1 min).** The first scenario is 6,000 drilled men against 10,000 levies. Press `Space` three times and watch the red cohesion bar fall toward its break marker `┃` while the casualties stay small. Read the "Why cohesion falls" table: surprise and the flank do most of the work, casualties only a little. Press `b`: after the break, the loser's losses jump (the report says what share fell in the pursuit). Press `→` to try the other scenarios: the even fight takes many hours and ends by a cohesion break at modest losses; the river line shows a fortified minority beating a larger attacker; the starved scenario breaks quickly by hunger and fatigue.

**Campaign view (2 min).** Press `Tab`. Blue (you) stands at node 3, Red at node 9. The two rows under the map show where each side is fed (█), strained (▒) or without supply (░). With the default draft "Hold the river", press `Enter`, then `Space` repeatedly: the order needs 3 days, so Red reaches the river first. Notice the "Commander holds" age and the ETA of orders in transit. Reset with `r`, then press `i` until "Advance on enemy depot", send it and keep pressing `Space`: after contact (`b` fights it) the army pushes toward the supply limit, goes hungry, and the commander falls back on his own initiative ("STARVING: uses initiative"). Try "Withdraw if outnumbered" and change the threshold with `←` `→`: the stand-off shows how the supply radius also stops Red.

**Bargaining view (2 min).** Press `Tab` again. The default case has both sides underrating each other: the bar "as you both see" is a red gap, and the panel names "Private information". Press `Space`: war breaks out. Press `b` three or four times: each limited battle costs both sides, and both update their beliefs, so the gap closes until the message "A settlement exists" appears. Press `Enter` to table an offer inside the green range. Press `n` to see the other cases: "Rising rival" (accurate beliefs but a power shift, so a commitment problem), "Holy city" (a range exists but the stake is indivisible) and the control case where peace simply works. Try `m` (mobilize: a costly, credible signal) and `i` (reveal: cheap, only partly believed) in the first case and compare how far the rival's belief moves.

## 5. Model summary

- **Battle (`lab/warfare/battle.rs`).** Per hour, Lanchester-like casualties (`kappa * e * N_enemy^(1-theta) * N_own^theta`, with `theta` from terrain) feed cohesion loss together with surprise, flanking, fatigue, hunger, fortification, odds and commander loss; training scales the loss. A side breaks below its threshold; the winner then pursues for six hours with `rho * (mobility gap) * (1 - C_loser) * openness` of the loser lost per hour. The report lists each factor's share of the loser's cohesion loss.
- **Campaign (`lab/warfare/campaign.rs`).** A line of 13 nodes, two depots, supply by distance with half cost for river steps, one day per tick. Strained supply costs 0.4% of men per day, starving 2%, plus cohesion; fed armies recover. Orders travel `1 + ceil(0.5 * distance)` days; the commander decides daily with the order he holds and an enemy report that has noise and age. Red is controlled by the same rules with a fixed intent.
- **Bargaining (`lab/warfare/bargaining.rs`).** The player's winning chance is a contest function of capabilities. Each side holds a log-normal belief about the other. The player accepts any share above its estimated war payoff in every year within a 10-year horizon; the rival accepts any share below the player's chance in its eyes plus its war cost. The set between is the settlement range. If it is empty the lab names which mechanism is responsible by testing the counterfactuals: beliefs replaced by the truth, power trends removed, a divisible stake.

## 6. Simplifications relative to the design document

- The three views are separate models; a battle in the Battle or Campaign view does not change the bargaining state, and the limited battle in Bargaining is an abstract draw, not a call to the resolver.
- One formation per side; no arms mix, doctrine profiles, sieges, naval, air or space forces, no war exhaustion or occupation.
- Cohesion terms are linear with hand-set coefficients; surprise and flanking come only from scenarios (the campaign never creates them, since the 3-node scout range makes surprise impossible on a line).
- Supply is a line distance to the nearest depot; no foraging, convoys or raiding of depots (depots can only be seized by occupying them).
- Command delay depends only on the army's distance from the capital; the enemy side has no delay and a fixed intent.
- The rival's bluff is a single cheap-talk pull on the player's belief; reputation, audience costs and third parties are absent.
- Mobilization raises capability by 8% decaying over years and burns treasury (a displayed counter), but the treasury does not feed back into the model.
- War aims by regime are text in each bargaining case; they do not change numbers.
- Atrocities are not modelled and are never a verb (design §12).

## 7. Questions the play test should answer

- Is the 24-hour hourly stepping watchable, or should a battle be run to the end by default?
- Does the player grasp "intent" from four orders, or is a richer vocabulary (route, rules of engagement, acceptable risk) needed before the field commander's reasoning feels earned?
- Is a 3-day order delay enough to feel the cost, and is the "commander overrides on initiative" behaviour read as helpful or as disobedience?
- Does the reason panel make the bargaining failure understandable without reading the design document, and do the counterfactual tests identify the right mechanism when two are active?
- Should the cohesion break threshold and training be visible for the enemy (fog of war), or only symptoms?
- Are costly signals (mobilization) distinguishable enough from cheap talk (reveal) in effect and cost?
- Should battle outcomes in the campaign feed the bargaining panel (war as information revelation across all views)?
