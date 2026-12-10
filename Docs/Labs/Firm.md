# Lab: Firm under Host Regimes (`firm`)

> Japanese version: [Firm.ja.md](./Firm.ja.md)

## What this lab checks

**The same plant plays as a different game depending on the host regime**, and the player is a **house** that can outlive the legal entity. One house owns one cloth mill (same capacity, workforce and technology in every host). You choose the host with keys `1`-`5` and live one year per turn.

Design sections prototyped:

- [PlayableFirms.md](../Design/PlayableFirms.md) §3 (what a firm is), §4 (the Organization lens: five stocks, verbs, success metrics), §4.1 (the house and continuity), §5 (host table), §7 (experience by era: liberal corporation, planning director, national champion).
- [StagesAndSystems.md](../Design/StagesAndSystems.md) §8.1 (host classes M, A, R).

Run: `cargo run -p histsim_lab`, then open "Firm under Host Regimes" (menu entry 9). F2 switches English/Japanese. `cargo run -p histsim_lab -- firm 7` style seed arguments make plays reproducible (see the launcher).

## Controls

| Key       | Action                                                                             |
| --------- | ---------------------------------------------------------------------------------- |
| 1-5       | Choose the host and restart: liberal, developmental, planning, tributary, patronal |
| ↑ ↓       | Choose a verb (offered ones first, then the ones this host lacks)                  |
| Enter     | Perform the verb (each verb once per year)                                         |
| Space / n | End the year: the world and the host act                                           |
| f         | Refound: the house founds a new entity from the capital it kept                    |
| c         | Comparison table: a default policy under all five hosts for 20 years               |
| [ ]       | Scroll the year log                                                                |
| r         | Restart the current host                                                           |
| Esc/F1/F2 | Menu / help / language (launcher)                                                  |

## Screen

- **Left: host, house and verbs.** The host selector, the firm's role and class, **the house's yardstick** (profit and share / export target and growth / plan fulfilment and tenure / secured wealth and court favour / assets retained), the house capital split into entity equity and capital kept outside it, and the verbs. Each offered verb shows what it spends (`a` = `S_a`, `f` = `S_f` cash, `k`, `c`, `l`); a blocked verb shows `✗` and the stock that is short. Verbs the host removes are listed under "Not in this host"; select one to read why (for example "prices are set by the committee"). The detail text gives the verb's effect, what it needs and, if blocked, the reason.
- **Centre: stocks and causes.** The five stocks `S_c S_a S_k S_f S_l` with bars; Control is renamed per host (votes, ministry confidence, court faction, patron's favour). The **binding stock** is marked with `▶` and a highlighted label, and its reason is written out: the verbs it blocks now, or, if none is blocked, which verb is closest to being blocked. Below, "Why: last year's figures": world conditions (demand, harvest, input arrival, court treasury, rival strength), the ledger (sales, costs, interest, dividend, levies, profit) or the plan table (target, inputs, output, defects, reported, fulfilment), the state numbers you can influence (price, debt, collection rate, patron strength...), and the **risks rolled with their probabilities**.
- **Right: year log**, newest first, with verbs you performed, results and the causes of endings. When the entity ends the log says what the house keeps in that ending.
- At 80x24 the centre and right are stacked; at 120x40 all three columns are shown.

## The five hosts

| Key | Host (class)                                  | Verbs                                                                                    | Characteristic risk                                                                                                                       |
| --- | --------------------------------------------- | ---------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | Liberal corporation (M liberal)               | set price, invest on credit, cut wages/lay off, lobby for a tariff, acquire the rival    | price war, hostile takeover at a low share price, antitrust above 42 % share, the business cycle                                          |
| 2   | National champion (M developmental)           | accept the export target, policy loan, diversify, lobby the ministry                     | missing the target twice (merged into a rival), over-borrowing in a downturn; refusing targets erodes confidence                          |
| 3   | Enterprise director (A industrial)            | bargain the plan down, hoard inputs, send an expediter, storm at period end, pad reports | the ratchet, inputs that do not arrive, two years below 95 % (dismissal), inspection; no price, hiring or investment verbs; no bankruptcy |
| 4   | Tax farmer / licensed monopolist (A agrarian) | bid for the tax farm, set the collection rate, gift a court faction, hide wealth         | confiscation (court treasury low, visible wealth high, faction falls); complaints from the province                                       |
| 5   | Client of a patron (R)                        | pay the patron, switch patron, partner with an insider, move assets offshore             | raids by a rival's patron, the patron falls (more likely at election years)                                                               |

## Suggested five-minute play

1. **Liberal, doing nothing.** Press Space a few times. Read "Why": sales follow the business cycle (demand %), the dividend flows to the house capital. Note the binding stock and the sentence below the bars.
2. **Invest on credit** (↑↓ to "Invest on credit", Enter, Space). Attention drops by 0.35 and the capacity cap on attention tightens (Penrose): after a second investment `S_a` no longer recovers fully, and verbs go `✗S_a`. Try "Acquire the rival" when cash is at 60: share jumps, antitrust risk appears in "Risks rolled".
3. **Press `3` (planning).** The same mill, but the verbs for price, wages and investment are gone ("Not in this host"). Run two years with no verb and watch "Inputs arrived": the allocated inputs do not all come. Then use "Hoard inputs" and "Send expediter" each year and compare. Overfulfil once and read the **ratchet** line in the log. Try "Toggle report padding": reported output rises, but each padded year adds inspection risk.
4. **Press `4` (tributary).** Bid for the tax farm (needs cash 60). Cycle the collection rate with "Set collection rate": revenue rises, compliance falls, complaints rise. Watch "confiscation x %" in "Risks rolled" rise when the court treasury is low. Use "Hide wealth" early.
5. **Let the entity end** (on host 4 or 5 this usually happens within ten years). The log says what the house keeps; the left column says "The house lives on: press f to refound". Press `f`: mill 2 starts smaller, funded from kept capital. With no kept capital the house ends. Compare this with `1`, where a bankrupt or taken-over entity leaves only the dividends already paid out.
6. **Press `c`.** The default policy under the same seed and the same world shocks in all five hosts: years survived, end cause, house capital, the stock that was binding most often. That is "same plant, five games".

## Model, and how it simplifies the design docs

- **Two random streams.** The world stream (demand with a 9-year cycle, harvest, input delivery, court treasury, rival strength and the uniform draws for price war, antitrust, takeover, ministry, faction fall, confiscation, patron fall and raid) depends only on the seed; each host also has its own stream for outcomes of your actions (lobbying, diversification, complaints, inspection). The same seed therefore gives the same shocks in every host, but the effect of a draw depends on the host (the confiscation draw does nothing in the liberal host).
- **Stocks.** Attention is spent by verbs and recovers by 0.45 a year up to a cap that falls as capacity grows; Liquidity is cash / 100; Control, Reputation and Effort follow simple drifts documented in `year.rs`. Verbs require and spend stocks (`Verb::requirements`); the binding stock is computed from these requirements (the stock that blocks the most open verbs, else the one with the smallest relative margin).
- **House and entity (§4.1).** The house keeps dividends (liberal 30 %, developmental 20 % of positive profit), bonuses (planning), hidden wealth (tributary) and offshore assets (patronal). Takeover pays 30 % and merger 20 % of equity. The house ends when the entity has ended and the kept capital is below 5, or when the group is lost (confiscation with nothing hidden: 40 %; dismissal for padding: 30 %). Refounding invests up to 60 of the kept capital.
- **Constants are illustrative** (each is named and cited in `year.rs`): elasticity 2.5, rival capacity 300, tax-farm rent 50 with a 6-year lease, plan ratchet `1.02 + 0.6 × overfulfilment`, 4-year election period, and so on.
- Left out: the mill's inputs as a separate market, wages bargaining beyond one wage level, share issues and dividends policy as verbs, the other 10+ firm forms, multinational structures, and firm-to-polity exchange (see the `gateway` lab). Only one mill and one rival exist; the rival is a capacity number.

## Open questions the play test should answer

- Does the binding-stock sentence tell the player what to do, or does it only describe? Is "closest to blocking X" a useful reading when nothing is blocked?
- Is the planning host fun without selling? Is the ratchet punishing enough or too punishing (default play is dismissed in about 6 years; hoard plus expediter survives)?
- Is confiscation in the tributary host felt as a consequence of visible choices (treasury, wealth, faction) or as an arbitrary dice roll? Should the court treasury be visible before the roll?
- Does "house outlives entity" create a different feeling of loss than game over, or is refounding too cheap? Should a refounded house inherit reputation?
- Does the liberal host look too safe (a default policy often survives 20 years with large capital)?
