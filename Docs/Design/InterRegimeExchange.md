# Inter-Regime Exchange

> Design draft v0.2. Japanese version: [InterRegimeExchange.ja.md](./InterRegimeExchange.ja.md). Overview: [Overview.md](./Overview.md)

## 1. Problem

Each regime runs a different internal allocation logic and a different unit of account: obligations in a band, grain and tribute in a tributary empire, dues and services in a feudal polity, money and prices in a market economy, plan units and administrative prices in a planned economy. Polities with different regimes still need to exchange **goods, people, knowledge, money and recognition**. The game therefore needs explicit means for exchange _across_ economic systems.

## 2. Approach — Options

| Option | Description                                                                                                                             | Pros                                                                               | Cons                                                                       |
| ------ | --------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| A      | **Universal hidden value**: every good has a world reference value; regimes only apply multipliers                                      | Simple AI and balancing                                                            | Regimes feel the same at the border; no strategic choice of _how_ to trade |
| **B**  | **Protocol-based exchange**: a polity can only trade through protocols it can "speak"; each protocol has its own costs and side effects | Historically rich; strategic depth; one framework from prehistory to alien contact | Complex AI negotiation and UI                                              |
| C      | **Intermediary agents**: merchants, diasporas and trading companies arbitrage between systems; the player licenses them (Curtin, 1984)  | Emergent and low-micro                                                             | Little direct player control                                               |

**Recommendation: B as the core, C as an automation layer, A only as an internal tool.** Intermediaries execute routine trade under protocols the player has authorized, so the player decides _which bridges exist_ rather than micro-managing every shipment. The hidden reference value of A is used only by the balancing simulator and telemetry, never shown to players.

## 3. Concepts

| Concept                 | Definition                                                                                                                                                                                                     |
| ----------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Valuation function**  | Each regime values goods by its own metric: market price (market), plan priority × shortage (planning), need and prestige (band, tributary), elite demand (feudal). **There is no universal price on screen.** |
| **Exchange protocol**   | Rules for how an exchange is proposed, valued, settled and enforced                                                                                                                                            |
| **Gateway institution** | An institution that lets a regime speak a protocol it cannot speak natively (foreign trade monopoly, chartered company, port of trade, customs house, hard-currency reserve, embassy, xeno-contact bureau)     |
| **Channel**             | An instantiated relationship: protocol + partner + basket + duration                                                                                                                                           |

A deal is acceptable when **each side gains in its own valuation**: `U_i(received) − U_i(given) + S_i > 0`, where `S_i` are strategic terms (dependency created, contamination aversion, prestige). Because the two sides measure gains differently, trade can be mutually beneficial even when "prices" do not match — this is the core of cross-system exchange.

The player sees the partner's valuation only as an estimate `Ũ_j = U_j + ε, ε ~ N(0, σ²)`, where σ shrinks with **Knowledge of Partner** (embassies, past channels, anthropology / xenology research).

## 4. Protocol Parameters

| Parameter            | Meaning                                                                                                          | Grounding                              |
| -------------------- | ---------------------------------------------------------------------------------------------------------------- | -------------------------------------- |
| Volume               | Maximum flow per tick                                                                                            | —                                      |
| Friction             | Share lost to transaction costs                                                                                  | North (1990); Williamson (1985)        |
| Trust requirement    | Minimum mutual trust needed to open the channel                                                                  | —                                      |
| Settlement           | Immediate (currency), ledger (clearing balance), obligation (gift), status (tribute)                             | Mauss (1925); Sahlins (1972)           |
| Information leakage  | How much technology, price and weakness information flows                                                        | —                                      |
| Regime contamination | Pull of each side's regime vector toward the partner's                                                           | Acemoglu, Johnson & Robinson (2005)    |
| Dependency           | Asymmetric reliance that becomes leverage                                                                        | Hirschman (1945); Keohane & Nye (1977) |
| Gains capture        | Which domestic actor receives the gains (state, merchants, lords, kin network) — and therefore whose power grows | Acemoglu, Johnson & Robinson (2005)    |

Contamination is applied to the de facto regime vector each tick:

```
Δa_self = κ_p × (V_channel / V_domestic) × (a_partner − a_self) × (1 − q_gateway)
```

`κ_p` is the protocol's contamination coefficient and `q_gateway` is the quarantine provided by the gateway (high for a port of trade, low for open markets). Because de jure laws do not move, contamination widens the de jure / de facto gap (see [RegimeSystem.md](./RegimeSystem.md) §2).

## 5. Protocol Catalog

| Protocol                                  | Historical basis                                                | Volume | Friction | Leakage             | Contamination          | Notes                                                                                                      |
| ----------------------------------------- | --------------------------------------------------------------- | ------ | -------- | ------------------- | ---------------------- | ---------------------------------------------------------------------------------------------------------- |
| **Gift exchange**                         | Mauss (1925); Kula ring (Malinowski, 1922); Sahlins (1972)      | Low    | Low      | Low                 | Low                    | Settles as obligation; builds trust and alliances. **Universal fallback**: needs no shared unit of account |
| Silent trade / border barter              | Herodotus, _Histories_ 4.196                                    | V. low | High     | Minimal             | None                   | Works with zero trust                                                                                      |
| Raid                                      | Negative reciprocity (Sahlins, 1972)                            | Var.   | —        | Medium              | Low                    | Destroys trust                                                                                             |
| **Tribute and investiture**               | Chinese world order (Fairbank, 1968)                            | Medium | Medium   | Low                 | Low                    | Exchanges status as well as goods; the suzerain often returns more in gifts; grants trade licenses         |
| **Port of trade / administered trade**    | Polanyi, Arensberg & Pearson (1957); Canton system; Dejima      | Medium | Medium   | Low                 | **Quarantined**        | Fixed administered prices inside an enclave; lets market and non-market systems trade safely               |
| **Market trade in currency**              | Commodity money, gold standard, reserve currency                | High   | Low      | High                | High                   | Requires hard currency on the non-market side; prices reveal scarcity                                      |
| **Bilateral clearing / barter agreement** | Hirschman (1945); Holzman (1976); Soviet–Finnish clearing trade | Medium | Medium   | Medium              | Low                    | Multi-year fixed lists in an accounting unit; imbalances accumulate; leverage for the larger partner       |
| Multilateral clearing union               | European Payments Union; COMECON transferable ruble             | High   | Medium   | Medium              | Medium                 | Bloc-level institution                                                                                     |
| Concession / joint venture                | Soviet NEP concessions; Fiat–AvtoVAZ plant                      | Medium | Medium   | **High** (intended) | Medium                 | Foreign firm operates inside your system; technology transfer                                              |
| **Special Economic Zone**                 | Shenzhen (1980)                                                 | High   | Low      | High                | Concentrated → spreads | An internal enclave running the partner's rules                                                            |
| Unequal treaty / forced opening           | Treaty of Nanking (1842); Perry expedition (1853–54)            | High   | Low      | High                | High                   | Imposed after war; extraterritoriality; legitimacy loss for the opened side                                |
| Smuggling (illicit market)                | Shortage-economy black markets (Kornai, 1980)                   | Medium | High     | Medium              | Medium                 | Emerges spontaneously when demand is blocked; also exists **inside** a polity                              |
| Aid and development finance               | Marshall Plan; Soviet aid                                       | Medium | Low      | Medium              | Medium                 | Gift logic in modern form; creates alignment and dependency                                                |
| Interstellar delayed trade                | Krugman (2010 [1978])                                           | Low    | High     | Info only           | Low                    | Light-lag settlement; information goods dominate                                                           |
| **Xeno-protocol**                         | Lincos (Freudenthal, 1960) as inspiration                       | Var.   | Var.     | Var.                | Var.                   | Must be discovered by decoding the alien valuation function; first contact starts with gift exchange       |

## 6. Native Compatibility (examples)

✓ native, G needs a gateway institution, △ restricted or one-sided, – not available.

| Protocol        | Band | Tributary | Feudal | Liberal capitalism | Central planning | Post-scarcity |
| --------------- | ---- | --------- | ------ | ------------------ | ---------------- | ------------- |
| Gift            | ✓    | ✓         | ✓      | △                  | △                | ✓             |
| Raid            | ✓    | ✓         | ✓      | –                  | –                | –             |
| Tribute         | △    | ✓         | ✓      | △                  | –                | –             |
| Port of trade   | –    | G         | G      | ✓                  | ✓                | ✓             |
| Market          | –    | G         | G      | ✓                  | G                | G             |
| Clearing        | –    | –         | –      | G                  | ✓                | ✓             |
| Concession / JV | –    | –         | –      | ✓                  | G                | G             |
| SEZ (host)      | –    | G         | G      | –                  | G                | G             |
| Xeno-protocol   | G    | G         | G      | G                  | G                | G             |

## 7. Negotiation Flow

```mermaid
sequenceDiagram
  participant P as Proposer
  participant G as Gateway check
  participant V as Valuation (each side)
  participant A as Partner AI
  participant W as World
  P->>G: choose protocol + partner
  G-->>P: allowed? (lens compatibility, gateway, trust)
  P->>V: build basket
  V-->>P: own gain (exact) + partner gain (estimate ± σ)
  P->>A: propose channel
  A->>V: evaluate own gain + strategic terms
  A-->>P: accept / counter / reject
  P->>W: open channel
  loop every tick
    W->>W: flows, friction, settlement
    W->>W: leakage, contamination, dependency, gains capture
  end
```

## 8. Domestic Side Effects

- **Contamination** moves the de facto regime vector (formula in §4).
- **Gains capture** shifts domestic power: an open market enriches merchants and raises society power; a state monopoly raises despotic power. Historically, Atlantic trade strengthened merchants against monarchs where initial institutions already constrained them (Acemoglu, Johnson & Robinson, 2005).
- **Dependency** on critical goods becomes diplomatic leverage (embargo effectiveness) (Hirschman, 1945).
- **Internal borders**: black markets inside a shortage economy and SEZs inside a planned economy are protocol borders too.

## 9. Example Scenarios

1. **A band meets an agrarian state**: gift exchange → tribute demands → absorption, or flight into the hills (Scott, 2009).
2. **Tributary empire vs. market empire (1830s–40s)**: the empire restricts trade to a port of trade; the market power runs a trade deficit; smuggling grows; war; an unequal treaty forces open markets.
3. **Planned economy and market neighbor**: bilateral clearing keeps both sides insulated but inflexible.
4. **Planned economy opening up**: an SEZ is opened; contamination spreads from the zone; the regime drifts toward a developmental / state-capitalist archetype.
5. **Interstellar**: a colony that drifted into a different regime trades with the home world by delayed clearing. First contact with aliens starts with gift exchange — the only protocol that needs no shared unit of account, mirroring the band era.

## 10. Multiplayer and AI

- Each player sees exact own valuations and estimated partner valuations. Protocol choice is a social contract; breaking a channel costs reputation.
- AI maximizes its own valuation plus strategic terms, with ideological aversion to contamination as a regime-specific weight.

## 11. Integration with the Detailed Designs

| Extension                    | Rule                                                                                                                                        | Source                                                  |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------- |
| Recognition                  | Protocols that require trust also require that each side recognizes the other at level 2 or higher                                          | [WarAndDiplomacy.md](./WarAndDiplomacy.md) §11.1        |
| Blockade and raid            | A blockade is an event that cuts a channel's flows; Raid is a low-intensity form of war handled by the war system                           | [WarAndDiplomacy.md](./WarAndDiplomacy.md)              |
| Receptiveness                | Effective contamination is $\kappa_{eff} = \kappa_p \cdot \chi$, with separate elite and mass receptiveness $\chi$ and a nativist backlash  | [CultureAndReligion.md](./CultureAndReligion.md)        |
| Transferability              | Technology leakage is scaled by the transferability $T_k$ of each knowledge node (codified knowledge travels, tacit knowledge needs people) | [Technology.md](./Technology.md)                        |
| Currency gate and dual track | Settlement in currency requires a hard-currency reserve $H$; SEZ and clearing interfaces produce dual-track prices                          | [Economy.md](./Economy.md) §5.4                         |
| Words travel with goods      | Every channel is also a borrowing route for words and practices, so the names of goods record the routes that delivered them                | [LanguageAndHeritage.md](./LanguageAndHeritage.md) §4.5 |
| Human negotiation            | In multiplayer, a structured proposal board translates terms between regimes and keeps a ledger of promises                                 | [Multiplayer.md](./Multiplayer.md)                      |
| Xeno-protocols               | Contact follows a ladder: gift → information swap → ledger → market; physical goods carry in-transit interest                               | [SpaceAndXenology.md](./SpaceAndXenology.md)            |
| Sensitive protocols          | Colonial extraction and unequal treaties are content tier 2 and always show a two-sided consequence ledger                                  | [EventsAndNarrative.md](./EventsAndNarrative.md)        |
