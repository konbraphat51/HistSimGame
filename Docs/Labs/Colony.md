# Space Colony Lab

Lab id `colony` (menu title "Space Colony"). Run with `cargo run -p histsim_lab`, then open the lab from the menu (or press its number).

## Experience being checked

> In space I cannot rule directly. I write a charter in advance, my orders arrive years late into a situation that has changed, colonies drift toward autonomy as their interests diverge, and trade has to price the time goods spend in transit.

## Design documents prototyped

- [SpaceAndXenology.md](../Design/SpaceAndXenology.md) §6 (light-lag governance, control share, colony charters, drift into new regimes) and §16 (interstellar trade, Krugman).
- [LegalCode.md](../Design/LegalCode.md) (charters as clause sets; the colony self-governance clause SP8; amendment procedures).
- [EraProgression.md](../Design/EraProgression.md) (multi-rate time: here one tick is one year, and the lab only needs the slow clock).

## Controls

| Key        | Action                                                                               |
| ---------- | ------------------------------------------------------------------------------------ |
| Space      | Advance one year                                                                     |
| f          | Advance ten years                                                                    |
| Up / Down  | Select a colony site (in the charter editor: select a clause row)                    |
| Left/Right | Choose the order type (in the charter editor: change the clause; in trade: interest) |
| o          | Send the chosen order to the selected colony                                         |
| n          | Found a colony on the selected site with the current draft charter and ship speed    |
| c          | Open or close the charter editor (draft for the next founding)                       |
| t          | Open or close the trade calculator                                                   |
| g          | Toggle the designer's god view (true state of the colony next to what home knows)    |
| [ and ]    | Trade panel: ship speed 0.1c to 0.5c. Charter editor: choose the target site         |
| F1 / F2    | Help / language (English, Japanese)                                                  |

Order types (cycle with Left/Right): raise remittance +5 points, lower remittance -5 points, grant one level of devolution, send a commissioner.

## What you see

- **Colony list**: distance, one-way light-lag, and what home last heard ("news as of year X, N years old"). The truth is hidden unless god view is on.
- **What home knows**: home control share c = 1 / (1 + rho) (rho = round-trip lag / three-month decision window), governance class (L1 to L4), the last report (population, economy, reported unrest, remittance credit received), events heard of, and the charter as written.
- **Message queue and orders**: orders in flight with ETAs. After an order arrives, its result stays hidden until the reply could reach home (arrival + lag); then you see "issued Y, arrived Y+lag: outcome. situation: unrest believed 0.30, actual 0.71".
- **God view**: true population, economy, identity divergence, autonomy demand with the exit threshold and years above it, the drift breakdown (lag, identity, remittance, rigidity, trade, factions), the rigidity breakdown by clause, true events marked "home unaware" until their news arrives, and news in flight to home.
- **Charter editor**: remittance share, local legislature, emergency powers, amendment rule, governor succession, secession clause, trade protocol, plus ship speed, with a rigidity preview and the voyage times (Earth-time, ship-time, gamma, landfall year, year home hears of it).
- **Trade calculator**: for every site, Earth-time and ship-time of the trip, landed-cost multiplier with interest in Earth-time (correct), with the ship clock (the tempting wrong answer), and for information sent at light speed.

## Suggested five-minute play script

1. Look at the list. Mars is already founded; its lag is 13 light-minutes, so orders reach it immediately. Select Mars with Up, then press `o` once: it is applied at once ("Applied", remittance 10 to 15). This is the near-real-time baseline.
2. Press `t`. Raise the interest rate with Right. Notice that at 5% Alpha Centauri needs about 2x on the price but TRAPPIST-1 about 900x: bulk trade is dead, information (last column) survives. Compare the "OK" and "BAD" columns: ship time understates the cost. Press `[` to slow the ship and watch Earth-time grow.
3. Press `t` to close, select Alpha Centauri, press `c`. Try the default charter, then the other extreme: remittance 20, no legislature, narrow powers, home decree, home-appointed governor, no exit, home monopoly (watch the rigidity preview rise to 1.00). Press `c` again.
4. Press `n` to found Alpha Centauri. Press `f` until landfall (about 2215) and the confirmation reaches home (4.4 years later). Until then `o` is refused: home does not know the colony exists.
5. Send an order: `o` (for example "Raise remittance"). Note the ETA about 4.4 years away. Press Space until it arrives, then keep pressing Space: the result line only appears one lag later and may say "defied" or "refused" and list what had changed ("unrest believed 0.20, actual 0.55").
6. Press `g`. Compare reported unrest with the true autonomy demand; read the drift breakdown; find events marked "home unaware". Press `f` repeatedly and watch the colony's demand cross the exit threshold: independence is declared, and home hears of it years later.
7. Found Tau Ceti with the flexible charter (self-governing, broad powers, decadal review, elected governor, open ledger) and compare how long it stays loyal. Under the default charter the interstellar colonies eventually secede (about a century or two in); with devolution they usually do not. Mars stays.

## Model summary and simplifications

- Time: one tick is one year in the common (Earth/colony) frame, which is the frame governance and interest use. The ship clock is shown only for the voyage and in the trade table.
- Sites: Mars (13 light-minutes, in-system transit 0.7 years), Alpha Centauri (4.37 ly), Tau Ceti (11.9 ly), TRAPPIST-1 (40.7 ly). Messages travel at c; the founding ship at the chosen fraction of c with the correct Lorentz factor (0.5c gives gamma 1.1547).
- Colonies start from 2,000 people. Population is logistic, output per capita moves towards a target set by trade openness (damped by lag), remittance burden and discoveries.
- Identity divergence grows with lag (isolation) and is reduced by open trade (damped by lag).
- Autonomy demand moves 20% per year towards a target: lag (0.30 x rho/(1+rho), rho = round-trip lag / 5 y), identity (0.25 x), remittance (0.25 x share/40%), charter rigidity (0.30 x), trade-protocol grievance, plus transient pressure from factions and precedents. Rigidity is the weighted sum of how top-down each clause is.
- Local events (crisis, discovery, faction rise) are rolled yearly and resolved by the governor under the charter before home hears of them. A crisis under narrow emergency powers forces the governor either to wait the round trip (only if shorter than 0.25 years) or to act beyond the charter, which feeds drift (precedent) and identity.
- Orders arrive after delivery_year = issue + lag (near-real-time links of under one week deliver at once). On arrival the colony may apply, defy (burdensome orders when autonomy demand is above 0.6, or above 0.45 with a locally elected governor), refuse (joint-consent amendments that raise remittance when demand is above 0.35), or defer to the next decade boundary (decadal review). Differences between the premise (home's last news) and reality are recorded as "situation changed".
- Appointed governors under-report unrest by 25%.
- Secession needs the autonomy demand above the exit-clause threshold (no exit 0.70, negotiated 0.65, free 0.60) for five consecutive years. Without an exit clause the split is a revolt with an economic and population hit.
- Krugman (1978, tongue-in-cheek theorem): interest on goods in transit is charged in the common frame, so the multiplier is e^(rT) with T in Earth-time; using the ship's proper time would understate it by e^(r T (1 - 1/gamma)) and permit riskless looping arbitrage.

Not modelled: relativistic mass-energy cost of the ship, voyage failure probability, xenology, colonies founding colonies, multiplayer control of colonies, the full legal clause ladder of LegalCode.md (only seven representative clauses), the trade itself between colonies (the calculator only prices it), regime vector drift (replaced by the single autonomy demand), and the 2-week solar conjunction blackout for Mars.

## Open questions for the play test

- Is the unrest shown in reports (one lag old) enough to act on, or does the player feel they are steering blind? Should reports carry more or less information?
- Do the order types feel meaningful when they arrive late? Is "defied / refused" frustrating or an interesting consequence?
- Does the charter editor make the player think about consequences, or is it a hidden-optimum puzzle? Are rigidity and its breakdown clear enough?
- Is secession too inevitable (default charters usually secede within a century or two)? Should dependency (maintenance, imports) hold colonies longer, as in SpaceAndXenology.md §6.4?
- Is the trade table enough to make the Krugman result feel true, or should the lab let the player actually ship goods and watch the ledger?
- Does ten-year stepping with `f` hide too many events? Should events interrupt fast-forward?
