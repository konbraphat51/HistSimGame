# Experience Labs

> Japanese version: [README.ja.md](./README.ja.md). Code architecture: [../Architecture.md](../Architecture.md)

Each lab is a small playable terminal prototype of one design aspect. It lets you check the _experience_ that a design document promises in about five minutes, with the causes of every outcome visible. The labs are not balanced game content: constants are illustrative, and each guide lists its simplifications and the open questions a play test should answer.

```bash
cargo run --release -p histsim_lab               # menu of all labs
cargo run --release -p histsim_lab -- heritage   # open one lab directly
cargo run --release -p histsim_lab -- legal 42   # ... with a fixed seed (reproducible)
```

Launcher keys: in the menu, `1`–`9` and `a`–`c` open a lab directly (the `#` column below); Esc returns to the menu, F1 shows all keys of the lab, F2 switches English/Japanese.

| #   | Lab id       | Lab                      | Experience to check                                                                                            | Guide                            | Design document                                                                                                  |
| --- | ------------ | ------------------------ | -------------------------------------------------------------------------------------------------------------- | -------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| 1   | `heritage`   | Language and Heritage    | A Slavic-like language reaches maize country; the dish and its name come from its own words, with an etymology | [Heritage.md](./Heritage.md)     | [LanguageAndHeritage.md](../Design/LanguageAndHeritage.md)                                                       |
| 2   | `divergence` | Geography and Divergence | Which continent leads varies by seed; deserts stay thin; "why here?"                                           | [Divergence.md](./Divergence.md) | [GeographyAndDivergence.md](../Design/GeographyAndDivergence.md)                                                 |
| 3   | `knowledge`  | Technology               | Discovery as a hazard, diffusion along contacts, loss under isolation, fog of knowledge                        | [Knowledge.md](./Knowledge.md)   | [Technology.md](../Design/Technology.md)                                                                         |
| 4   | `culture`    | Culture and Religion     | Culture as a distribution, contamination by contact, propaganda debt and preference-falsification cascades     | [Culture.md](./Culture.md)       | [CultureAndReligion.md](../Design/CultureAndReligion.md)                                                         |
| 5   | `allocation` | Economy                  | Reciprocity, redistribution and market solvers; biased plan reports, queues, dual-track arbitrage              | [Allocation.md](./Allocation.md) | [Economy.md](../Design/Economy.md)                                                                               |
| 6   | `legal`      | Law and Agency           | Regime-specific law-making procedure spending five stocks; de jure vs de facto and tension                     | [Legal.md](./Legal.md)           | [LegalCode.md](../Design/LegalCode.md), [RegimeSystem.md](../Design/RegimeSystem.md)                             |
| 7   | `warfare`    | War and Bargaining       | Cohesion and pursuit decide battles; supply radius; command delay with intent; Fearon bargaining               | [Warfare.md](./Warfare.md)       | [WarAndDiplomacy.md](../Design/WarAndDiplomacy.md)                                                               |
| 8   | `colony`     | Space Colony             | Rule by charter under light-lag; stale news, late orders, autonomy drift, interest in transit                  | [Colony.md](./Colony.md)         | [SpaceAndXenology.md](../Design/SpaceAndXenology.md)                                                             |
| 9   | `firm`       | Firm under Host Regimes  | The same mill under five host regimes plays as five games; the house outlives the legal entity                 | [Firm.md](./Firm.md)             | [PlayableFirms.md](../Design/PlayableFirms.md)                                                                   |
| a   | `gateway`    | Firm as Gateway          | A trading house between two systems that value goods differently; each side sees the deal in its own terms     | [Gateway.md](./Gateway.md)       | [PlayableFirms.md](../Design/PlayableFirms.md), [StagesAndSystems.md](../Design/StagesAndSystems.md)             |
| b   | `encounter`  | System Encounter         | Any two systems: valuation classes, the protocol that works, the gateway that upgrades it, the typical failure | [Encounter.md](./Encounter.md)   | [StagesAndSystems.md](../Design/StagesAndSystems.md), [InterRegimeExchange.md](../Design/InterRegimeExchange.md) |
| c   | `regimes`    | Four New Regimes         | Segmentary society, warlord domain, patronal regime and communal federation, each built around one dilemma     | [Regimes.md](./Regimes.md)       | [StagesAndSystems.md](../Design/StagesAndSystems.md)                                                             |

## How to give feedback

For each lab, its guide ends with open questions. The most useful play-test feedback answers them: did the experience feel real (realism), did you feel inside the situation (immersion), could you trace why things happened (plausibility), and only then, was it fun.
