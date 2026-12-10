# Lab: Four New Regimes (`regimes`)

> Japanese version: [Regimes.ja.md](./Regimes.ja.md)

## What this lab checks

Each of the four archetypes added in the atlas is built around **one dilemma with one binding stock**. In about one minute of play the dilemma should be _felt_, not read. Every screen starts with the same three-line header: **You are ... / Dilemma ... / Binding stock ...**, then shows the scenario and a **cause log** ("why did this happen?"). After the last season a short summary says what the run demonstrated.

Design sections prototyped:

- [StagesAndSystems.md](../Design/StagesAndSystems.md) §4 (why these four archetypes) and §6 (rows for Segmentary society, Warlord domain, Patronal regime, Communal federation, with their literature).

Run: `cargo run -p histsim_lab`, then open "Four New Regimes" (or `cargo run -p histsim_lab -- regimes 42`). F2 switches English/Japanese.

## Controls

| Key       | Action                                     |
| --------- | ------------------------------------------ |
| 1-4       | Switch scenario (each keeps its own state) |
| n         | Restart the current scenario (same seed)   |
| Esc/F1/F2 | Menu / help / language (launcher)          |

Segmentary society:

| Key | Action                                                                      |
| --- | --------------------------------------------------------------------------- |
| c   | Call allies (every segment answers by its consent and by the quarrel level) |
| m   | Propose compensation in cattle through a mediator                           |
| r   | Retaliate with the allies who joined                                        |
| t   | Accept a truce                                                              |

Warlord domain:

| Key   | Action                                    |
| ----- | ----------------------------------------- |
| ↑ ↓   | Choose a district                         |
| p     | Toggle plunder / protect for the district |
| a / x | Protect all / plunder all                 |
| + / - | Tax rate on protected districts (5-50 %)  |
| Space | Play one season                           |

Patronal regime:

| Key   | Action                                                                     |
| ----- | -------------------------------------------------------------------------- |
| ↑ ↓   | Choose a client                                                            |
| + / - | Give or take one access point (16 points in total, at most 5 per client)   |
| t     | Term-limit referendum: resets the lame-duck clock, poll -8 (near term end) |
| Space | Play one season (elections every 4th season)                               |

Communal federation:

| Key   | Action                                                                |
| ----- | --------------------------------------------------------------------- |
| ← →   | Set the proposed sharing rate (0-100 %, steps of 10)                  |
| Enter | Put it to the congress; it passes if two thirds of mandates allow it  |
| m     | Cycle the share of output sold through the trade office (0/5/10/15 %) |
| b / a | Buy machinery (14) / arms (10) from the trade-office fund             |
| Space | Play one season                                                       |

## Screens and what to notice

1. **Segmentary society.** The lineage tree (2 maximal, 4 major, 8 minimal segments) with a consent bar and number under each segment; this is your whole influence (`S_c`), because there is no office. The incident line says who killed whom and which segments are _bound_ to stand with you. The "alliance ladder" (tall layout) highlights the current level. After `c`, each segment shows ✓ or ✗.
2. **Warlord domain.** Five districts, each with policy, output, and the **present value** of plunder against protection at your current expected horizon. Below: treasury (`S_f`), payroll, officers' loyalty (`S_c`), rival threat, hazard of falling and the horizon (1 / hazard). The line under the table gives the number of seasons you must expect to rule for protection to win.
3. **Patronal regime.** Eight clients with competence, access points, loyalty bar and the two numbers behind it: rents expected from you and from the rival. The tall layout shows the arithmetic of "belief you stay" (age, lame duck, poll, contagion by earlier defectors).
4. **Communal federation.** Six communes with members by skill class, income alone and inside the federation, the mandate range of each delegate (preferred sharing rate ± 20 points) and the vote on the current proposal. Below, the exit incentive per skill class (inside income against outside wage after the cost of leaving).

## Suggested five-minute play

1. **Segmentary (1 minute).** Read the incident line. Press `c`: if it is a quarrel with a sister segment (level 1) nobody answers, and a few consents fall; that is correct, the quarrel is local. Press `m` and compare the odds with a quarrel at level 3, where `c` brings in your whole maximal segment (S0-S3). Play on until the "outsiders raid all of you" season: every segment is bound, consent jumps. Two seasons later look at the numbers under the tree: the unity has melted back.
2. **Warlord (1.5 minutes).** First press Space with the defaults. The table says protection is only slightly better. Press Space until a "rival warlord masses on the border" line: threat and hazard rise, the horizon shortens, and the "plunder ✓" markers appear. Press `p` on one district and Space; read the loot, and next season's output of 25 %. Then try `x` for a whole season: the treasury is full, income collapses, and officers soon go unpaid and defect with a district.
3. **Patronal (1.5 minutes).** Press Space a few times: nothing happens while belief is high. Look at the rival's offers: able clients (oligarch, banker) cost most. Move access from the judge or the customs chief to the oligarch and watch their loyalty swap. Play to about season 8: "term ends in" drops, the yellow hint appears, and the first client defects; the others follow within the same season (rounds in the log). Restart with `n` and press `t` at season 8 instead.
4. **Communal (1 minute).** Raise the proposal to 90 % with `→` and press Enter: see which delegates' mandates refuse (the poor ones want it, the rich do not). Lower to a proposal that passes (about 50-60 %), play a few seasons, and watch the exit incentive table when the "outside boom" line appears: the high-skill row turns red first. Try `m` to build market income and buy arms before season 9.

## Model, and how it simplifies the design doc

- **Segmentary** (Evans-Pritchard 1940; Sahlins 1961): eight minimal segments; the coalition of a segment at opposition level L is every segment closer than L (`coalition()` in the model). A segment bound by the level joins with chance `0.35 + 0.6·consent`; others join with `0.04·consent`; an outside people unites all (97 %) and adds a temporary +0.3 to every consent that decays by 60 % a season. Compensation is 40 cattle; chance of acceptance falls with kin distance and rises with the player's influence and allies. No marriage alliances, no prophet-mediator, no wives or iron.
- **Warlord** (Olson 1993): plunder takes 2× the district's output once and leaves 25 %; protection collects `rate × output` and regrows output toward capacity with growth `10 % − 25 % × rate`. The present value of protection uses a discount of 0.9 and survival `1 − 1/horizon`. Hazard of falling = 3 % + 20 % × threat + 10 % × (1 − mean loyalty). Unpaid officers lose 0.3 loyalty, below 0.2 they take the richest district. No roving to new territory, no arms trade, no recognition by outsiders.
- **Patronal** (Hale 2015; Levitsky and Way 2010): loyalty = rents from you / (rents from you + rival's offer), where rents from you = access × 0.8 × belief you stay and the rival's offer rises with the client's competence. Belief falls with age, the lame-duck years before the term end, a poll below 50 % and the share of clients who already defected (a cascade is iterated to a fixed point each season). Growth depends on the competence of access holders, the poll follows growth plus seeded shocks, elections need the poll and loyal clients' mobilization. No asset-level model (licences, contracts, court, airtime are one number), no succession rule, no repression or fraud verb.
- **Communal** (Abramitzky 2018; Dolgoff 1974): three skill classes; income inside = `s × pool mean + (1 − s) × own product`; outside = wage × skill × (1 − 15 %). Exits per class are proportional to the relative gain up to 25 % of the class per season. A commune that gets less than 88 % of its solo income for two seasons withdraws. A mandate is the preferred rate ± 20 points; passing needs two thirds. Trade office: a share of output is sold, its proceeds buy machinery (+5 % output) and arms (needed by season 9). No recall of delegates as a mechanism (mandates are recomputed each season), no federation-level armed defence beyond the single event.
- All constants are illustrative and commented with their source in the model files under `Crates/HistSimCore/src/lab/regimes/`.

## Open questions the play test should answer

- Is the segmentary dilemma felt, or does `c` feel like a free action? Should a call cost cattle or consent every time even when it succeeds?
- Does the warlord need a harsher or more visible "roving" option (leave a ruined district and move on) so that plunder is a strategy and not only a mistake?
- Is it clear in the patronal scenario that the able are expensive and the loyal cheap? Should clients' competence be partly hidden, so choosing by competence is itself uncertain?
- Does the cascade feel like inevitable lame-duck drift, or does the player have enough levers (only `t` and re-allocation) to feel responsible for it?
- Do delegates' mandates in the communal scenario feel like a real constraint, or only a quirk of the voting display? Should a failed vote cost something (recall, a commune walking out)?
