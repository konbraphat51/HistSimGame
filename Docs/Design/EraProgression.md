# Era Progression and Scale

> Design draft v0.2. Japanese version: [EraProgression.ja.md](./EraProgression.ja.md). Overview: [Overview.md](./Overview.md)

## 1. Adaptive Time Resolution

The game runs in real time with pause. What changes per era is **how much in-game time one tick represents** and therefore what a "decision" means. Era boundaries are soft: each polity has an **Era Readiness** vector (energy capture per capita, information technology, social complexity) that switches its local era with hysteresis ([EraDetails.md](./EraDetails.md) §1.2). Time is **multi-rate**: one calendar, with each subsystem updating at its own period, buffers between rates and decision-point interrupts, so polities in different eras coexist without forcing the whole world to the finest tick. The table gives the default tick per era; content per era is in [EraDetails.md](./EraDetails.md).

| Era                               | Approx. span      | 1 tick ≈        | Spatial unit                         | Typical regimes                                                     | Protocols introduced                      | Target play time |
| --------------------------------- | ----------------- | --------------- | ------------------------------------ | ------------------------------------------------------------------- | ----------------------------------------- | ---------------- |
| 0. Emergence and dispersal        | 300,000–12,000 BP | 1,000 → 100 yrs | Eco-region cells, dynamic coastlines | Band egalitarianism                                                 | Gift, silent trade, raid, intermarriage   | 1–2 h            |
| 1. Neolithic and early complexity | 10,000–3,000 BCE  | 10 yrs          | Provinces appear with settlement     | Band, chiefdom, early state                                         | Tribute                                   | 2–3 h            |
| 2. Antiquity                      | 3,000 BCE–500 CE  | 1 yr            | Provinces                            | Tributary empire, city-state, nomadic confederation                 | Port of trade, coin market                | ~10 h            |
| 3. Post-classical                 | 500–1450          | 1 month         | Provinces                            | Feudal, theocracy, nomadic empire                                   | Bills of exchange, trade diasporas        | ~10 h            |
| 4. Early modern                   | 1450–1800         | 1 month         | Provinces                            | Mercantile absolutism, city republics                               | Chartered company, colonial extraction    | ~10 h            |
| 5. Industrial                     | 1800–1945         | 1 week → 1 day  | Provinces                            | Liberal capitalism, central planning (after c. 1928)                | Unequal treaty, clearing, smuggling       | ~10 h            |
| 6. Modern and information         | 1945–2050\*       | 1 day           | Provinces                            | CME / LME, developmental state, market socialism                    | SEZ, aid, multilateral clearing, JV       | ~10 h            |
| 7. Solar                          | 2050–2300         | 1 day           | Orbital nodes                        | + corporate sovereignty, cybernetic planning, post-scarcity commons | Space resource regimes                    | ~10 h            |
| 8. Interstellar                   | 2300–             | 1 month         | Real nearby stars                    | + alien regimes                                                     | Interstellar delayed trade, xeno-protocol | ~10 h            |

\* After the present (c. 2026) the era runs on a **reference trajectory, not a forecast**: demographic, climate and technology series are shown as uncertainty cones with their source and vintage ([EraDetails.md](./EraDetails.md) §10).

## 2. Prologue: Emergence and Dispersal

- Start: _Homo sapiens_ in Africa, c. 300,000 years ago (Hublin et al., 2017).
- Sea level follows a reconstructed curve; land bridges open and close (Lambeck et al., 2014).
- **Other humans**: encounters with Neanderthals and Denisovans, including interbreeding (Green et al., 2010), are the first "other species" contact — a deliberate rhyme with alien contact at the end of the game.
- Technology follows population and connectivity (Kremer, 1993; Henrich, 2004): isolated bands can _lose_ technology.
- **All languages and cultures are generated** until a historical bookmark seeds real ones ([LanguageAndHeritage.md](./LanguageAndHeritage.md)); which regions get ahead is emergent ([GeographyAndDivergence.md](./GeographyAndDivergence.md)).

## 3. Map Level of Detail

| Stage           | Unit                                              | Data                                                                   |
| --------------- | ------------------------------------------------- | ---------------------------------------------------------------------- |
| Paleolithic     | Eco-region cells; coastlines from sea level       | Bathymetry + sea-level curve (Lambeck et al., 2014)                    |
| Holocene–modern | Land provinces (target 5,000–10,000)              | HYDE 3.2 (Klein Goldewijk et al., 2017); Seshat (Turchin et al., 2015) |
| Solar           | Planets, moons, Lagrange points, transfer windows | Orbital elements                                                       |
| Interstellar    | Real stars within ~50–100 light years             | Gaia DR3 (Gaia Collaboration, 2023)                                    |

## 4. Space Era

- **Light-lag governance**: orders travel at light speed (Earth–Mars 3–22 minutes; Alpha Centauri 4.37 years). Colonies are governed by **charters** — a legal code, valuation directives and protocol permissions written before departure. Long lag raises colony autonomy and lets colonies drift into new regimes, which become new polities.
- **Space property law** is a central Law decision: commons versus appropriation (Outer Space Treaty, 1967).
- **Interstellar trade** is dominated by information goods (designs, culture, science); physical goods carry in-transit interest problems (Krugman, 2010).
- **Energy scale**: civilizations are framed on the Kardashev scale (Kardashev, 1964).

## 5. Extraterrestrial Civilizations

- **Whether aliens exist at all is a scenario setting** (Drake-equation parameters). The default draws from calibrated uncertainty, so many games contain no other civilization; silence and extinction are valid outcomes. An explicit "Contact" preset guarantees contact ([SpaceAndXenology.md](./SpaceAndXenology.md)).
- Alien histories are generated by running **the same simulation engine with different biological and environmental parameters** — no hand-authored alien empires, and no recreation of existing fictional species.
- Their regimes are points on the same regime axes plus up to two **hidden alien-specific axes** (e.g. degree of individuation, temporal discounting). Until decoded, the player's estimate of their valuation function has large variance.
- **Xenology research** reduces that variance and unlocks xeno-protocols. First contact always starts with gift exchange.
- The endgame has no single victory: a final **Galactic Ledger** evaluates each civilization by its own yardstick and by shared indicators, as a profile with the same panels as the Era Ledger, not a score (see [Overview.md](./Overview.md) §7; [ProgressionAndBalance.md](./ProgressionAndBalance.md)).
