# Prototype Architecture

> Japanese version: [Architecture.ja.md](./Architecture.ja.md). Design: [Design/Overview.md](./Design/Overview.md)

The prototype is a Cargo workspace with two crates:

| Crate          | Directory            | Responsibility                                                                                     |
| -------------- | -------------------- | -------------------------------------------------------------------------------------------------- |
| `histsim_core` | `Crates/HistSimCore` | UI-agnostic simulation: regimes, governance lenses, economy, exchange protocols, AI, 1840 scenario |
| `histsim_tui`  | `Crates/HistSimTui`  | Terminal frontend (ratatui + crossterm) on the real world map; binary `histsim`                    |

The core never depends on the frontend, so a graphical frontend (e.g. egui or Bevy) can be added later without touching the simulation.

## Prototype Scope

The prototype implements a reduced version of vertical slice S1 ([Design/Overview.md](./Design/Overview.md) §9):

- 1840–1991, monthly ticks, 8 polities and 22 regions on the real map.
- 5 lenses: Band, Tributary, Feudal, Liberal Capitalism, Central Planning.
- 5 protocols: Gift, Tribute, Port of Trade, Market (specie), Bilateral Clearing.
- 3 goods: Grain, Manufactures, Luxury, plus specie (hard currency).
- Not yet: war, culture, the other eras, Japanese localization.

## Core Modules

| Module        | Responsibility                                                                                                                                                                    |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `regime.rs`   | `RegimeVector` (allocation mix, despotic power, society power), `Archetype` prototypes, hysteretic classifier                                                                     |
| `lens.rs`     | `Lens` per archetype: agency currency name, `InfoMode`, success metric; `present()` turns true values into what the player may see                                                |
| `world.rs`    | `World`, `Polity`, `Region`, monthly `tick()`: labor allocation, production, Malthusian land pressure, demography, de jure → de facto drift, stability, revolutions, crisis decks |
| `exchange.rs` | `Protocol`, `TradePolicy` (gateway), regime-specific valuation, negotiation, per-tick flows, leakage and contamination                                                            |
| `verb.rs`     | Lens-specific verbs and law verbs, their costs and effects                                                                                                                        |
| `ai.rs`       | Heuristic AI: stabilize, reform, trade                                                                                                                                            |
| `scenario.rs` | The 1840 scenario data                                                                                                                                                            |
| `rng.rs`      | Deterministic SplitMix64 and stable display noise                                                                                                                                 |

## Class Diagram

```mermaid
classDiagram
  class World {
    year, month
    regions: Vec~Region~
    polities: Vec~Polity~
    channels: Vec~Channel~
    tick()
    shared_protocols(a, b)
  }
  class Polity {
    regime: RegimeState
    laws: Laws
    stocks, specie, prices
    stability, tech, info_capacity, agency
    lens() Lens
    de_jure() RegimeVector
    tension() f64
  }
  class RegimeState {
    vector: RegimeVector
    active: Archetype
    classify() Option~Archetype~
  }
  class RegimeVector {
    alloc[reciprocity, redistribution, market]
    despotic, society
  }
  class Lens {
    agency_name
    info_mode: InfoMode
    present(value) Shown
  }
  class Channel {
    terms: ChannelProposal
    months_left, balance
  }
  class Protocol {
    <<enum>>
    can_speak(polity)
    params()
  }
  class Verb {
    <<enum>>
    lens_verbs(archetype)
    cost(archetype)
  }
  World "1" *-- "many" Polity
  World "1" *-- "many" Region
  World "1" *-- "many" Channel
  Polity *-- RegimeState
  RegimeState *-- RegimeVector
  Polity ..> Lens : active archetype selects
  Channel ..> Protocol
  Verb ..> Polity : perform()
```

## Monthly Tick

```mermaid
sequenceDiagram
  participant W as World::tick
  participant E as exchange::run_channels
  participant A as ai::run
  W->>W: update_labor (blend reciprocity / plan / market targets by allocation mix)
  W->>W: produce_and_consume (efficiency per mode, land pressure, prices)
  W->>E: flows, settlement (specie / clearing balance / prestige)
  E->>E: tech leakage, regime contamination, lapse incompatible channels
  W->>W: demography and research
  W->>W: politics (de jure pull, stability incl. fitness penalty, classify lens, revolution)
  W->>W: crisis deck of the active lens
  W->>A: AI polities act every 4 months
```

## Commands

```bash
cargo run --release -p histsim_tui                    # play
cargo test                                             # all tests
cargo run -p histsim_core --example headless_run       # 150-year AI-only run with decade summaries
```

## TUI Modules

| File                                                               | Responsibility                                                   |
| ------------------------------------------------------------------ | ---------------------------------------------------------------- |
| `main.rs`                                                          | Terminal setup/teardown and the input/render loop                |
| `app.rs`                                                           | App state, input handling and real-time pacing (no drawing)      |
| `exchange_form.rs`                                                 | Exchange proposal form state                                     |
| `fog.rs`                                                           | Fog of war for the Band lens                                     |
| `view_preset.rs`                                                   | Map viewports                                                    |
| `ui/format.rs`                                                     | `LensView`: every own-polity figure goes through `Lens::present` |
| `ui/*_tab.rs`, `ui/map_view.rs`, `ui/*_screen.rs`, `ui/overlay.rs` | Drawing of each screen part                                      |
| `ui/text.rs`                                                       | Fixed UI strings (future localization)                           |
